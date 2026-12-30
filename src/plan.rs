//! Plan types, error codes and allocation validation.

use soroban_sdk::{contracterror, contracttype, Address, Vec};

/// Most recipients per plan. `tests/wasm_cost.rs` checks the compiled contract against
/// mainnet resource limits at this size; see `docs/cost.md`.
pub const MAX_RECIPIENTS: u32 = 16;

/// Contract error codes. The numbers are part of the public interface.
#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum Error {
    PlanExists = 1,
    PlanNotFound = 2,
    NotRecipient = 3,
    AlreadyClaimed = 4,
    EmptyPlan = 5,
    TooManyRecipients = 6,
    InvalidAmount = 7,
    NotSorted = 8,
    SumMismatch = 9,
    TokenMismatch = 10,
    Overflow = 11,
    InvalidRecipient = 12,
    NotInitialized = 13,
}

/// One share in the plan the payer signs.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Allocation {
    pub recipient: Address,
    pub amount: i128,
}

/// A stored share and whether it has been paid.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AllocationStatus {
    pub recipient: Address,
    pub amount: i128,
    pub claimed: bool,
}

/// A funded plan. Only `claimed` and the per-share flags ever change.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Plan {
    pub payer: Address,
    pub total: i128,
    pub claimed: i128,
    pub allocations: Vec<AllocationStatus>,
}

/// Check count, recipients, positivity, strict ascending order (which implies
/// uniqueness) and exact sum. `contract` may not be a recipient: a payout to itself
/// would mark the share paid while the tokens stay locked.
pub fn validate(
    allocations: &Vec<Allocation>,
    total: i128,
    contract: &Address,
) -> Result<(), Error> {
    let n = allocations.len();
    if n == 0 {
        return Err(Error::EmptyPlan);
    }
    if n > MAX_RECIPIENTS {
        return Err(Error::TooManyRecipients);
    }
    let mut sum: i128 = 0;
    let mut prev: Option<Address> = None;
    for a in allocations.iter() {
        if a.recipient == *contract {
            return Err(Error::InvalidRecipient);
        }
        if a.amount <= 0 {
            return Err(Error::InvalidAmount);
        }
        if let Some(p) = &prev {
            if a.recipient <= *p {
                return Err(Error::NotSorted);
            }
        }
        sum = sum.checked_add(a.amount).ok_or(Error::Overflow)?;
        prev = Some(a.recipient);
    }
    if sum != total {
        return Err(Error::SumMismatch);
    }
    Ok(())
}
