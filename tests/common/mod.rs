#![allow(dead_code)]
use cascade_contract::{Allocation, Cascade, CascadeClient};
use soroban_sdk::{
    testutils::Address as _,
    token::{StellarAssetClient, TokenClient},
    Address, BytesN, Env, Vec,
};

pub struct Fixture<'a> {
    pub env: Env,
    pub client: CascadeClient<'a>,
    pub token: TokenClient<'a>,
    pub token_admin: StellarAssetClient<'a>,
    pub contract_id: Address,
}

/// A Cascade deployment settling in a Stellar Asset Contract.
pub fn setup<'a>() -> Fixture<'a> {
    let env = Env::default();
    env.mock_all_auths();
    let issuer = Address::generate(&env);
    let token_addr = env.register_stellar_asset_contract_v2(issuer).address();
    let contract_id = env.register(Cascade, (token_addr.clone(),));
    Fixture {
        client: CascadeClient::new(&env, &contract_id),
        token: TokenClient::new(&env, &token_addr),
        token_admin: StellarAssetClient::new(&env, &token_addr),
        contract_id,
        env,
    }
}

pub fn job(env: &Env, n: u8) -> BytesN<32> {
    BytesN::from_array(env, &[n; 32])
}

/// Build allocations sorted in canonical (host) address order.
pub fn sorted(env: &Env, mut items: std::vec::Vec<(Address, i128)>) -> Vec<Allocation> {
    items.sort_by(|a, b| a.0.cmp(&b.0));
    let mut v = Vec::new(env);
    for (recipient, amount) in items {
        v.push_back(Allocation { recipient, amount });
    }
    v
}

pub fn addresses(env: &Env, n: usize) -> std::vec::Vec<Address> {
    (0..n).map(|_| Address::generate(env)).collect()
}
