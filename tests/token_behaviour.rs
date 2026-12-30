//! Tokens that fail or misbehave: a failed payout stays claimable and a token that
//! delivers less than requested cannot fund a plan.
mod common;

use cascade_contract::{Cascade, CascadeClient, Error};
use soroban_sdk::{contract, contractimpl, symbol_short, testutils::Address as _, Address, Env};

/// A token whose transfers can be switched off, and which can keep a fee.
#[contract]
pub struct TestToken;

#[contractimpl]
impl TestToken {
    pub fn configure(env: Env, fail: bool, fee: i128) {
        env.storage().instance().set(&symbol_short!("fail"), &fail);
        env.storage().instance().set(&symbol_short!("fee"), &fee);
    }
    pub fn mint(env: Env, to: Address, amount: i128) {
        let balance = Self::balance(env.clone(), to.clone());
        env.storage().persistent().set(&to, &(balance + amount));
    }
    pub fn balance(env: Env, id: Address) -> i128 {
        env.storage().persistent().get(&id).unwrap_or(0)
    }
    pub fn transfer(env: Env, from: Address, to: Address, amount: i128) {
        from.require_auth();
        let instance = env.storage().instance();
        if instance.get(&symbol_short!("fail")).unwrap_or(false) {
            panic!("transfer disabled");
        }
        let fee: i128 = instance.get(&symbol_short!("fee")).unwrap_or(0);
        let from_balance = Self::balance(env.clone(), from.clone());
        assert!(from_balance >= amount, "insufficient");
        env.storage()
            .persistent()
            .set(&from, &(from_balance - amount));
        let to_balance = Self::balance(env.clone(), to.clone());
        env.storage()
            .persistent()
            .set(&to, &(to_balance + amount - fee));
    }
}

fn setup<'a>() -> (Env, TestTokenClient<'a>, CascadeClient<'a>, Address) {
    let env = Env::default();
    env.mock_all_auths();
    let token = env.register(TestToken, ());
    let cascade = env.register(Cascade, (token.clone(),));
    let payer = Address::generate(&env);
    let token = TestTokenClient::new(&env, &token);
    token.mint(&payer, &10);
    let cascade = CascadeClient::new(&env, &cascade);
    (env, token, cascade, payer)
}

#[test]
fn failed_payout_leaves_the_claim_available() {
    let (env, token, cascade, payer) = setup();
    let r = Address::generate(&env);
    let allocs = common::sorted(&env, std::vec![(r.clone(), 10)]);
    let id = cascade.fund(&common::job(&env, 1), &payer, &10, &allocs);

    token.configure(&true, &0);
    assert!(cascade.try_claim(&id, &r).is_err());
    let plan = cascade.get_plan(&id);
    assert_eq!(plan.claimed, 0);
    assert!(!plan.allocations.get_unchecked(0).claimed);
    assert_eq!(cascade.outstanding(), 10);

    token.configure(&false, &0);
    assert_eq!(cascade.claim(&id, &r), 10);
    assert_eq!(token.balance(&r), 10);
    assert_eq!(cascade.outstanding(), 0);
}

#[test]
fn fee_on_transfer_token_is_rejected_at_funding() {
    let (env, token, cascade, payer) = setup();
    token.configure(&false, &1);
    let allocs = common::sorted(&env, std::vec![(Address::generate(&env), 10)]);
    let err = cascade
        .try_fund(&common::job(&env, 1), &payer, &10, &allocs)
        .unwrap_err()
        .unwrap();
    assert_eq!(err, Error::TokenMismatch);
    assert_eq!(token.balance(&payer), 10);
    assert_eq!(cascade.outstanding(), 0);
}
