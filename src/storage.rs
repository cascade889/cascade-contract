//! Storage layout and TTL policy.
//!
//! The token address lives in instance storage and is written only by the constructor.
//! Plans and the outstanding total are persistent entries.

use crate::plan::{Error, Plan};
use soroban_sdk::{contracttype, panic_with_error, Address, BytesN, Env};

/// Extend an entry once fewer than this many ledgers remain (30 days at 5 s ledgers).
pub const TTL_THRESHOLD: u32 = 518_400;
/// Extend to this many ledgers from now (90 days at 5 s ledgers).
pub const TTL_EXTEND_TO: u32 = 1_555_200;

#[contracttype]
enum Key {
    Token,
    Outstanding,
    Plan(BytesN<32>),
}

pub fn set_token(env: &Env, token: &Address) {
    env.storage().instance().set(&Key::Token, token);
}

pub fn get_token(env: &Env) -> Address {
    // The constructor always writes the token; a missing value means the deployment is broken.
    env.storage()
        .instance()
        .get(&Key::Token)
        .unwrap_or_else(|| panic_with_error!(env, Error::NotInitialized))
}

/// Keep the contract instance and its code alive.
pub fn bump_instance(env: &Env) {
    env.storage()
        .instance()
        .extend_ttl(TTL_THRESHOLD, TTL_EXTEND_TO);
}

pub fn has_plan(env: &Env, id: &BytesN<32>) -> bool {
    env.storage().persistent().has(&Key::Plan(id.clone()))
}

pub fn get_plan(env: &Env, id: &BytesN<32>) -> Option<Plan> {
    let plan = env.storage().persistent().get(&Key::Plan(id.clone()));
    if plan.is_some() {
        bump_plan(env, id);
    }
    plan
}

pub fn set_plan(env: &Env, id: &BytesN<32>, plan: &Plan) {
    env.storage().persistent().set(&Key::Plan(id.clone()), plan);
    bump_plan(env, id);
}

pub fn bump_plan(env: &Env, id: &BytesN<32>) {
    env.storage()
        .persistent()
        .extend_ttl(&Key::Plan(id.clone()), TTL_THRESHOLD, TTL_EXTEND_TO);
}

pub fn get_outstanding(env: &Env) -> i128 {
    env.storage()
        .persistent()
        .get(&Key::Outstanding)
        .unwrap_or(0)
}

/// Keep the outstanding total equal to `sum(total - claimed)` over all plans.
pub fn add_outstanding(env: &Env, delta: i128) -> Result<(), Error> {
    let next = get_outstanding(env)
        .checked_add(delta)
        .ok_or(Error::Overflow)?;
    env.storage().persistent().set(&Key::Outstanding, &next);
    bump_outstanding(env);
    Ok(())
}

/// The entry exists once any plan has been funded.
pub fn bump_outstanding(env: &Env) {
    env.storage()
        .persistent()
        .extend_ttl(&Key::Outstanding, TTL_THRESHOLD, TTL_EXTEND_TO);
}
