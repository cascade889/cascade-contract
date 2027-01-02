//! Plans whose entries outlive their TTL. The test host emulates the automatic
//! restoration of Protocol 23 and later: reading an archived entry restores it with
//! the minimum persistent TTL.
mod common;

use cascade_contract::{Error, TTL_EXTEND_TO};
use common::*;
use soroban_sdk::{
    testutils::{Address as _, Ledger as _},
    Address,
};

#[test]
fn shares_survive_archival_and_restoration() {
    let f = setup();
    let payer = Address::generate(&f.env);
    f.token_admin.mint(&payer, &100);
    let rs = addresses(&f.env, 2);
    let allocs = sorted(&f.env, std::vec![(rs[0].clone(), 60), (rs[1].clone(), 40)]);
    let id = f.client.fund(&job(&f.env, 1), &payer, &100, &allocs);
    f.client.claim(&id, &rs[0]);
    assert_eq!(f.client.outstanding(), 40);

    // One ledger past the longest TTL the contract sets, every entry is archived.
    f.env
        .ledger()
        .with_mut(|l| l.sequence_number += TTL_EXTEND_TO + 1);

    assert_eq!(f.client.outstanding(), 40);
    // The restoration is real work: the read-only view had to write the entry back.
    let plan = f.client.get_plan(&id);
    assert!(f.env.cost_estimate().resources().write_entries > 0);
    assert_eq!(plan.claimed, 60);

    // A paid share stays paid, an unpaid one is still payable, once.
    let again = f.client.try_claim(&id, &rs[0]);
    assert_eq!(again.unwrap_err().unwrap(), Error::AlreadyClaimed);
    assert_eq!(f.client.claim(&id, &rs[1]), 40);
    assert_eq!(f.token.balance(&rs[1]), 40);
    assert_eq!(f.token.balance(&f.contract_id), 0);
    assert_eq!(f.client.outstanding(), 0);
    let again = f.client.try_claim(&id, &rs[1]);
    assert_eq!(again.unwrap_err().unwrap(), Error::AlreadyClaimed);
}
