#![no_std]
//! Cascade: fund a payout plan once, let each recipient claim a fixed share.
//!
//! The contract is deliberately small. It does not parse call chains or compute
//! shares; the SDK does that off-chain. The contract only enforces that the plan
//! the payer authorized is stored immutably, fully funded, and paid out exactly once
//! per recipient.

mod events;
mod plan;
mod storage;

use soroban_sdk::{contract, contractimpl, token, xdr::ToXdr, Address, Bytes, BytesN, Env, Vec};

pub use events::{Claimed, Funded, EVENT_VERSION};
pub use plan::{Allocation, AllocationStatus, Error, Plan, MAX_RECIPIENTS};
pub use storage::{TTL_EXTEND_TO, TTL_THRESHOLD};

#[contract]
pub struct Cascade;

#[contractimpl]
impl Cascade {
    /// Bind this deployment to one SEP-41 token. Set once at deploy time.
    pub fn __constructor(env: Env, token: Address) {
        storage::set_token(&env, &token);
        storage::bump_instance(&env);
    }

    /// The id under which `payer`'s job `job_ref` is stored:
    /// `sha256(payer ScVal XDR || job_ref)`. Because the payer is part of the id, no
    /// other account can occupy it.
    pub fn plan_id(env: Env, payer: Address, job_ref: BytesN<32>) -> BytesN<32> {
        let mut preimage: Bytes = payer.to_xdr(&env);
        preimage.append(job_ref.as_ref());
        env.crypto().sha256(&preimage).to_bytes()
    }

    /// Fund a plan and return its id. Requires `payer` authorization for exactly these
    /// arguments, so the signed payload binds job reference, payer, total and the ordered
    /// allocations (plus the network and this contract through Soroban's auth preimage).
    ///
    /// `allocations` must be strictly ascending by canonical address order (no
    /// duplicates), every amount positive, at most [`MAX_RECIPIENTS`] entries, and the
    /// amounts must sum exactly to `total`.
    pub fn fund(
        env: Env,
        job_ref: BytesN<32>,
        payer: Address,
        total: i128,
        allocations: Vec<Allocation>,
    ) -> Result<BytesN<32>, Error> {
        payer.require_auth();
        let plan_id = Self::plan_id(env.clone(), payer.clone(), job_ref);
        if storage::has_plan(&env, &plan_id) {
            return Err(Error::PlanExists);
        }
        let me = env.current_contract_address();
        plan::validate(&allocations, total, &me)?;

        // Pull funds, then verify the full amount arrived (rejects fee-on-transfer tokens).
        let token = token::TokenClient::new(&env, &storage::get_token(&env));
        let before = token.balance(&me);
        token.transfer(&payer, &me, &total);
        let received = token
            .balance(&me)
            .checked_sub(before)
            .ok_or(Error::Overflow)?;
        if received != total {
            return Err(Error::TokenMismatch);
        }

        let mut statuses = Vec::new(&env);
        for a in allocations.iter() {
            statuses.push_back(AllocationStatus {
                recipient: a.recipient,
                amount: a.amount,
                claimed: false,
            });
        }
        let recipients = statuses.len();
        let plan = Plan {
            payer: payer.clone(),
            total,
            claimed: 0,
            allocations: statuses,
        };
        storage::set_plan(&env, &plan_id, &plan);
        storage::add_outstanding(&env, total)?;
        storage::bump_instance(&env);
        Funded {
            plan_id: plan_id.clone(),
            version: EVENT_VERSION,
            payer,
            total,
            recipients,
        }
        .publish(&env);
        Ok(plan_id)
    }

    /// Pay the stored share of `recipient`. Anyone (the recipient or a relayer) may call
    /// this; the destination and amount are fixed by the funded plan. If the token
    /// transfer fails the whole call reverts and the claim stays available.
    pub fn claim(env: Env, plan_id: BytesN<32>, recipient: Address) -> Result<i128, Error> {
        let mut plan = storage::get_plan(&env, &plan_id).ok_or(Error::PlanNotFound)?;
        let index = plan
            .allocations
            .iter()
            .position(|a| a.recipient == recipient)
            .ok_or(Error::NotRecipient)? as u32;
        let mut entry = plan.allocations.get(index).ok_or(Error::NotRecipient)?;
        if entry.claimed {
            return Err(Error::AlreadyClaimed);
        }
        let amount = entry.amount;
        entry.claimed = true;
        plan.allocations.set(index, entry);
        plan.claimed = plan.claimed.checked_add(amount).ok_or(Error::Overflow)?;
        storage::set_plan(&env, &plan_id, &plan);
        storage::add_outstanding(&env, -amount)?;
        storage::bump_instance(&env);

        let token = token::TokenClient::new(&env, &storage::get_token(&env));
        token.transfer(&env.current_contract_address(), &recipient, &amount);
        Claimed {
            plan_id,
            recipient,
            version: EVENT_VERSION,
            amount,
        }
        .publish(&env);
        Ok(amount)
    }

    /// Return the funded plan with per-recipient claim state.
    pub fn get_plan(env: Env, plan_id: BytesN<32>) -> Result<Plan, Error> {
        storage::get_plan(&env, &plan_id).ok_or(Error::PlanNotFound)
    }

    /// Return one recipient's amount and claim state, so a caller need not decode the plan.
    pub fn get_share(
        env: Env,
        plan_id: BytesN<32>,
        recipient: Address,
    ) -> Result<AllocationStatus, Error> {
        storage::get_plan(&env, &plan_id)
            .ok_or(Error::PlanNotFound)?
            .allocations
            .iter()
            .find(|a| a.recipient == recipient)
            .ok_or(Error::NotRecipient)
    }

    /// Extend the TTL of the plan, of the outstanding total and of the contract, so a
    /// claim of an unclaimed share finds every entry it needs. Anyone may call.
    pub fn extend_plan(env: Env, plan_id: BytesN<32>) -> Result<(), Error> {
        if !storage::has_plan(&env, &plan_id) {
            return Err(Error::PlanNotFound);
        }
        storage::bump_plan(&env, &plan_id);
        storage::bump_outstanding(&env);
        storage::bump_instance(&env);
        Ok(())
    }

    /// Total of all funded-but-unclaimed amounts across plans (held by this contract).
    pub fn outstanding(env: Env) -> i128 {
        storage::get_outstanding(&env)
    }

    /// The SEP-41 token this deployment settles in.
    pub fn token(env: Env) -> Address {
        storage::get_token(&env)
    }

    /// Largest number of recipients a plan may have.
    pub fn max_recipients(_env: Env) -> u32 {
        MAX_RECIPIENTS
    }
}
