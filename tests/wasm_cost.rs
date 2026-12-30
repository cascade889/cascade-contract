//! Resource use of the compiled Wasm at the recipient cap. `Env::default()` enforces
//! mainnet per-transaction limits, so exceeding one fails the test.
//!
//! Build the Wasm first, then run:
//! `stellar contract build && cargo test --test wasm_cost -- --ignored --nocapture`
mod common;

use cascade_contract::{CascadeClient, MAX_RECIPIENTS};
use common::*;
use soroban_sdk::{testutils::Address as _, token::StellarAssetClient, Address, Env};
use std::path::PathBuf;

fn wasm() -> std::vec::Vec<u8> {
    let target = std::env::var_os("CARGO_TARGET_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target"));
    let path = target.join("wasm32v1-none/release/cascade_contract.wasm");
    std::fs::read(&path).unwrap_or_else(|e| {
        panic!(
            "run `stellar contract build` first ({}: {e})",
            path.display()
        )
    })
}

fn report(env: &Env, what: &str) {
    let r = env.cost_estimate().resources();
    println!(
        "{what}: instructions={} mem_bytes={} write_entries={} write_bytes={} memory_read_entries={} events_bytes={} fee_stroops={}",
        r.instructions,
        r.mem_bytes,
        r.write_entries,
        r.write_bytes,
        r.memory_read_entries,
        r.contract_events_size_bytes,
        env.cost_estimate().fee().total,
    );
    // Stay far below the instruction limit so there is headroom for costlier tokens.
    assert!(
        r.instructions < 50_000_000,
        "{what} used {}",
        r.instructions
    );
}

#[test]
#[ignore = "needs the compiled Wasm: run `stellar contract build` first"]
fn fund_and_claim_at_the_cap_fit_mainnet_limits() {
    let env = Env::default();
    env.mock_all_auths();
    let issuer = Address::generate(&env);
    let token = env.register_stellar_asset_contract_v2(issuer).address();
    let wasm = wasm();
    println!("wasm size: {} bytes", wasm.len());
    let id = env.register(wasm.as_slice(), (token.clone(),));
    let client = CascadeClient::new(&env, &id);

    let payer = Address::generate(&env);
    StellarAssetClient::new(&env, &token).mint(&payer, &1_000);
    let rs = addresses(&env, MAX_RECIPIENTS as usize);
    let allocs = sorted(&env, rs.iter().map(|r| (r.clone(), 10)).collect());
    let total = 10 * MAX_RECIPIENTS as i128;

    let plan = client.fund(&job(&env, 1), &payer, &total, &allocs);
    report(&env, "fund (16 recipients)");

    // The last recipient in canonical order is the longest search.
    let last = allocs.get_unchecked(MAX_RECIPIENTS - 1).recipient;
    client.claim(&plan, &last);
    report(&env, "claim (16 recipients)");

    client.get_plan(&plan);
    report(&env, "get_plan (16 recipients)");

    client.extend_plan(&plan);
    report(&env, "extend_plan (16 recipients)");
}
