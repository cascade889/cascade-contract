//! Claims: relaying, single payment, conservation across plans and TTL extension.
mod common;

use cascade_contract::{Claimed, Error, EVENT_VERSION, TTL_EXTEND_TO};
use common::*;
use soroban_sdk::{
    testutils::{storage::Persistent as _, Address as _, Events as _, Ledger as _},
    Address, BytesN, Event as _,
};

fn funded(f: &Fixture, n: u8, amounts: &[i128]) -> (BytesN<32>, std::vec::Vec<Address>) {
    let payer = Address::generate(&f.env);
    let total: i128 = amounts.iter().sum();
    f.token_admin.mint(&payer, &total);
    let rs = addresses(&f.env, amounts.len());
    let pairs = rs.iter().cloned().zip(amounts.iter().copied()).collect();
    let allocs = sorted(&f.env, pairs);
    let id = f.client.fund(&job(&f.env, n), &payer, &total, &allocs);
    (id, rs)
}

#[test]
fn relayed_claim_needs_no_authorization_and_pays_the_stored_recipient() {
    let f = setup();
    let (id, rs) = funded(&f, 1, &[70, 30]);
    f.env.set_auths(&[]);
    assert_eq!(f.client.claim(&id, &rs[1]), 30);
    assert!(f.env.auths().is_empty());
    assert_eq!(
        f.env.events().all().filter_by_contract(&f.contract_id),
        [Claimed {
            plan_id: id,
            recipient: rs[1].clone(),
            version: EVENT_VERSION,
            amount: 30,
        }
        .to_xdr(&f.env, &f.contract_id)]
    );
    assert_eq!(f.token.balance(&rs[1]), 30);
    assert_eq!(f.token.balance(&rs[0]), 0);
}

#[test]
fn partial_claims_keep_balances_and_plan_state_consistent() {
    let f = setup();
    let (id, rs) = funded(&f, 1, &[50, 30, 20]);
    assert_eq!(f.client.claim(&id, &rs[0]), 50);
    let plan = f.client.get_plan(&id);
    assert_eq!(plan.claimed, 50);
    for a in plan.allocations.iter() {
        assert_eq!(a.claimed, a.recipient == rs[0]);
    }
    assert_eq!(f.client.outstanding(), 50);
    assert_eq!(f.token.balance(&f.contract_id), 50);

    f.client.claim(&id, &rs[1]);
    f.client.claim(&id, &rs[2]);
    assert_eq!(f.token.balance(&rs[1]), 30);
    assert_eq!(f.token.balance(&rs[2]), 20);
    assert_eq!(f.token.balance(&f.contract_id), 0);
    assert_eq!(f.client.outstanding(), 0);
    assert_eq!(f.client.get_plan(&id).claimed, 100);
}

#[test]
fn outstanding_tracks_several_plans() {
    let f = setup();
    let (a, ra) = funded(&f, 1, &[5, 6]);
    let (b, rb) = funded(&f, 2, &[7]);
    assert_eq!(f.client.outstanding(), 18);
    f.client.claim(&a, &ra[1]);
    assert_eq!(f.client.outstanding(), 12);
    f.client.claim(&b, &rb[0]);
    assert_eq!(f.client.outstanding(), 5);
    assert_eq!(f.token.balance(&f.contract_id), 5);
}

#[test]
fn double_claim_stranger_and_unknown_plan_are_rejected() {
    let f = setup();
    let (id, rs) = funded(&f, 1, &[10, 10]);
    f.client.claim(&id, &rs[0]);
    let err =
        |plan: &BytesN<32>, who: &Address| f.client.try_claim(plan, who).unwrap_err().unwrap();
    assert_eq!(err(&id, &rs[0]), Error::AlreadyClaimed);
    assert_eq!(err(&id, &Address::generate(&f.env)), Error::NotRecipient);
    assert_eq!(err(&job(&f.env, 99), &rs[0]), Error::PlanNotFound);
    assert_eq!(f.token.balance(&rs[0]), 10);
    assert_eq!(f.token.balance(&f.contract_id), 10);
}

#[test]
fn get_share_returns_one_recipient_and_its_claim_state() {
    let f = setup();
    let (id, rs) = funded(&f, 1, &[70, 30]);
    f.client.claim(&id, &rs[0]);
    let paid = f.client.get_share(&id, &rs[0]);
    assert_eq!(
        (paid.recipient, paid.amount, paid.claimed),
        (rs[0].clone(), 70, true)
    );
    let open = f.client.get_share(&id, &rs[1]);
    assert_eq!(
        (open.recipient, open.amount, open.claimed),
        (rs[1].clone(), 30, false)
    );

    let err =
        |plan: &BytesN<32>, who: &Address| f.client.try_get_share(plan, who).unwrap_err().unwrap();
    assert_eq!(err(&id, &Address::generate(&f.env)), Error::NotRecipient);
    assert_eq!(err(&job(&f.env, 99), &rs[0]), Error::PlanNotFound);
}

#[test]
fn extend_plan_restores_the_full_ttl() {
    let f = setup();
    let (id, _) = funded(&f, 1, &[10, 10]);
    // Persistent entries are the plan and the outstanding total.
    let ttls = || {
        f.env.as_contract(&f.contract_id, || {
            let store = f.env.storage().persistent();
            let mut ttls: std::vec::Vec<u32> = store
                .all()
                .keys()
                .iter()
                // `all()` also lists the token contract's entries; keep this contract's own.
                .filter(|k| store.has(k))
                .map(|k| store.get_ttl(&k))
                .collect();
            ttls.sort();
            ttls
        })
    };
    assert_eq!(ttls(), [TTL_EXTEND_TO, TTL_EXTEND_TO]);
    let elapsed = 1_100_000;
    f.env.ledger().with_mut(|l| l.sequence_number += elapsed);
    assert_eq!(ttls(), [TTL_EXTEND_TO - elapsed; 2]);
    f.client.extend_plan(&id);
    assert_eq!(ttls(), [TTL_EXTEND_TO - elapsed, TTL_EXTEND_TO]);

    let missing = f.client.try_extend_plan(&job(&f.env, 99));
    assert_eq!(missing.unwrap_err().unwrap(), Error::PlanNotFound);
}
