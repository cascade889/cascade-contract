//! Funding: authorization, plan ids, validation and the recipient cap.
mod common;

use cascade_contract::{Allocation, Error, Funded, EVENT_VERSION, MAX_RECIPIENTS};
use common::*;
use soroban_sdk::{
    testutils::{
        Address as _, AuthorizedFunction, AuthorizedInvocation, Events as _, MockAuth,
        MockAuthInvoke,
    },
    Address, Event as _, IntoVal, Symbol, Vec,
};

#[test]
fn fund_moves_total_stores_plan_and_emits_event() {
    let f = setup();
    let payer = Address::generate(&f.env);
    f.token_admin.mint(&payer, &100);
    let rs = addresses(&f.env, 3);
    let allocs = sorted(
        &f.env,
        std::vec![
            (rs[0].clone(), 50),
            (rs[1].clone(), 30),
            (rs[2].clone(), 20)
        ],
    );
    let id = f.client.fund(&job(&f.env, 1), &payer, &100, &allocs);
    assert_eq!(
        f.env.events().all().filter_by_contract(&f.contract_id),
        [Funded {
            plan_id: id.clone(),
            version: EVENT_VERSION,
            payer: payer.clone(),
            total: 100,
            recipients: 3,
        }
        .to_xdr(&f.env, &f.contract_id)]
    );
    assert_eq!(id, f.client.plan_id(&payer, &job(&f.env, 1)));
    assert_eq!(f.token.balance(&payer), 0);
    assert_eq!(f.token.balance(&f.contract_id), 100);
    let plan = f.client.get_plan(&id);
    assert_eq!(plan.payer, payer);
    assert_eq!(plan.total, 100);
    assert_eq!(plan.claimed, 0);
    assert_eq!(plan.allocations.len(), 3);
    assert!(plan.allocations.iter().all(|a| !a.claimed));
    assert_eq!(f.client.outstanding(), 100);
}

#[test]
fn payer_authorization_covers_the_complete_plan() {
    let f = setup();
    let payer = Address::generate(&f.env);
    f.token_admin.mint(&payer, &10);
    let allocs = sorted(&f.env, std::vec![(Address::generate(&f.env), 10)]);
    let job_ref = job(&f.env, 2);
    f.client.fund(&job_ref, &payer, &10, &allocs);

    let transfer = AuthorizedInvocation {
        function: AuthorizedFunction::Contract((
            f.token.address.clone(),
            Symbol::new(&f.env, "transfer"),
            (payer.clone(), f.contract_id.clone(), 10i128).into_val(&f.env),
        )),
        sub_invocations: std::vec![],
    };
    let fund = AuthorizedInvocation {
        function: AuthorizedFunction::Contract((
            f.contract_id.clone(),
            Symbol::new(&f.env, "fund"),
            (job_ref, payer.clone(), 10i128, allocs).into_val(&f.env),
        )),
        sub_invocations: std::vec![transfer],
    };
    assert_eq!(f.env.auths(), std::vec![(payer, fund)]);
}

#[test]
fn authorization_for_one_recipient_list_cannot_fund_another() {
    let f = setup();
    let payer = Address::generate(&f.env);
    f.token_admin.mint(&payer, &10);
    let signed = sorted(&f.env, std::vec![(Address::generate(&f.env), 10)]);
    let tampered = sorted(&f.env, std::vec![(Address::generate(&f.env), 10)]);
    let job_ref = job(&f.env, 3);
    f.env.mock_auths(&[MockAuth {
        address: &payer,
        invoke: &MockAuthInvoke {
            contract: &f.contract_id,
            fn_name: "fund",
            args: (job_ref.clone(), payer.clone(), 10i128, signed.clone()).into_val(&f.env),
            sub_invokes: &[MockAuthInvoke {
                contract: &f.token.address,
                fn_name: "transfer",
                args: (payer.clone(), f.contract_id.clone(), 10i128).into_val(&f.env),
                sub_invokes: &[],
            }],
        },
    }]);
    assert!(f.client.try_fund(&job_ref, &payer, &10, &tampered).is_err());
    assert_eq!(f.token.balance(&payer), 10);
    // The same authorization funds the plan that was actually signed.
    f.client.fund(&job_ref, &payer, &10, &signed);
    assert_eq!(f.token.balance(&payer), 0);
}

#[test]
fn duplicate_job_rejected_without_a_second_transfer_even_after_final_claim() {
    let f = setup();
    let payer = Address::generate(&f.env);
    f.token_admin.mint(&payer, &20);
    let r = Address::generate(&f.env);
    let allocs = sorted(&f.env, std::vec![(r.clone(), 10)]);
    let job_ref = job(&f.env, 4);
    let id = f.client.fund(&job_ref, &payer, &10, &allocs);

    let again = f.client.try_fund(&job_ref, &payer, &10, &allocs);
    assert_eq!(again.unwrap_err().unwrap(), Error::PlanExists);
    f.client.claim(&id, &r);
    let after_claim = f.client.try_fund(&job_ref, &payer, &10, &allocs);
    assert_eq!(after_claim.unwrap_err().unwrap(), Error::PlanExists);
    assert_eq!(f.token.balance(&payer), 10);
    assert_eq!(f.client.outstanding(), 0);
}

#[test]
fn another_payer_cannot_occupy_a_job_reference() {
    let f = setup();
    let victim = Address::generate(&f.env);
    let squatter = Address::generate(&f.env);
    f.token_admin.mint(&victim, &10);
    f.token_admin.mint(&squatter, &1);
    let job_ref = job(&f.env, 5);
    let r = Address::generate(&f.env);
    let one = sorted(&f.env, std::vec![(r.clone(), 1)]);
    let ten = sorted(&f.env, std::vec![(r, 10)]);
    let a = f.client.fund(&job_ref, &squatter, &1, &one);
    let b = f.client.fund(&job_ref, &victim, &10, &ten);
    assert_ne!(a, b);
    assert_eq!(f.client.get_plan(&b).payer, victim);
}

#[test]
fn invalid_allocations_move_nothing() {
    let f = setup();
    let payer = Address::generate(&f.env);
    f.token_admin.mint(&payer, &1_000);
    let rs = addresses(&f.env, 2);
    let pair = |x: i128, y: i128| sorted(&f.env, std::vec![(rs[0].clone(), x), (rs[1].clone(), y)]);
    let reject = |total: i128, allocs: &Vec<Allocation>| {
        f.client
            .try_fund(&job(&f.env, 6), &payer, &total, allocs)
            .unwrap_err()
            .unwrap()
    };

    assert_eq!(reject(0, &Vec::new(&f.env)), Error::EmptyPlan);
    assert_eq!(reject(10, &pair(0, 10)), Error::InvalidAmount);
    assert_eq!(reject(10, &pair(-5, 15)), Error::InvalidAmount);
    assert_eq!(reject(11, &pair(5, 5)), Error::SumMismatch);
    assert_eq!(reject(1, &pair(i128::MAX, 1)), Error::Overflow);

    let one = Allocation {
        recipient: rs[0].clone(),
        amount: 5,
    };
    let duplicate = Vec::from_array(&f.env, [one.clone(), one]);
    assert_eq!(reject(10, &duplicate), Error::NotSorted);

    let ordered = pair(5, 5);
    let reversed = Vec::from_array(&f.env, [ordered.get_unchecked(1), ordered.get_unchecked(0)]);
    assert_eq!(reject(10, &reversed), Error::NotSorted);

    let to_self = sorted(&f.env, std::vec![(f.contract_id.clone(), 10)]);
    assert_eq!(reject(10, &to_self), Error::InvalidRecipient);

    assert_eq!(f.token.balance(&payer), 1_000);
    assert_eq!(f.client.outstanding(), 0);
}

#[test]
fn insufficient_balance_leaves_no_plan() {
    let f = setup();
    let payer = Address::generate(&f.env);
    f.token_admin.mint(&payer, &9);
    let allocs = sorted(&f.env, std::vec![(Address::generate(&f.env), 10)]);
    let job_ref = job(&f.env, 7);
    assert!(f.client.try_fund(&job_ref, &payer, &10, &allocs).is_err());
    let id = f.client.plan_id(&payer, &job_ref);
    let missing = f.client.try_get_plan(&id).unwrap_err().unwrap();
    assert_eq!(missing, Error::PlanNotFound);
    assert_eq!(f.token.balance(&payer), 9);
    assert_eq!(f.client.outstanding(), 0);
}

#[test]
fn cap_accepted_and_one_more_rejected() {
    let f = setup();
    let payer = Address::generate(&f.env);
    f.token_admin.mint(&payer, &10_000);
    let cap = MAX_RECIPIENTS as usize;
    assert_eq!(f.client.max_recipients(), MAX_RECIPIENTS);
    let rs = addresses(&f.env, cap + 1);
    let at_cap = sorted(
        &f.env,
        rs.iter().take(cap).map(|r| (r.clone(), 10)).collect(),
    );
    let total = 10 * cap as i128;
    let id = f.client.fund(&job(&f.env, 8), &payer, &total, &at_cap);
    for r in rs.iter().take(cap) {
        f.client.claim(&id, r);
        assert_eq!(f.token.balance(r), 10);
    }
    assert_eq!(f.client.outstanding(), 0);

    let over = sorted(&f.env, rs.iter().map(|r| (r.clone(), 10)).collect());
    let err = f
        .client
        .try_fund(&job(&f.env, 9), &payer, &(total + 10), &over)
        .unwrap_err()
        .unwrap();
    assert_eq!(err, Error::TooManyRecipients);
}

fn hex32(s: &str) -> [u8; 32] {
    let mut out = [0u8; 32];
    for (i, byte) in out.iter_mut().enumerate() {
        *byte = u8::from_str_radix(&s[i * 2..i * 2 + 2], 16).unwrap();
    }
    out
}

/// Same vector as `planIdVector` in the SDK (`src/vectors.ts`): both sides must derive this id.
#[test]
fn plan_id_matches_sdk_vector() {
    let f = setup();
    let payer = Address::from_str(
        &f.env,
        "GBB2OLTRIQAXMLPWNNUME3P334TIFKXMT4SHJ3FEME7EESQPXL6TZAU6",
    );
    let job_ref = soroban_sdk::BytesN::from_array(
        &f.env,
        &hex32("026ab639c21df8aa80e5789370a9db1b8b524b776fd8a0c2ba71efb377ecc7d9"),
    );
    let expected = hex32("8516ca937f7e37a1b972d1112befbb25ee0246560df2d5819314ad53fb044b6a");
    assert_eq!(f.client.plan_id(&payer, &job_ref).to_array(), expected);
}

/// Same vector as `orderVector` in the SDK: the host orders these addresses ascending.
#[test]
fn host_order_matches_sdk_order_vector() {
    let f = setup();
    let list = [
        "GBXHUHG5FGYLPD6RHL2MKWMP572O6KUXCZXDZJXS4T57ZTMAKBN7DWXN",
        "GCATS5YOVB6ROX2WUNKGNQ2MP3GMXDMKSG2O4N5CLX3A6W4PZGZZI55U",
        "GDFJHLAXAUMHA4OWPOB4P7YO72AQR2HMIUYFOXLXE2DZGM633K7HZDQP",
        "GDWUSKGGFDI4FRXK5EBTRECZSVQSSWJHHJOGH6JWG3AUMFFMQ435DIAG",
    ];
    let addrs: std::vec::Vec<Address> = list.iter().map(|s| Address::from_str(&f.env, s)).collect();
    assert!(addrs.windows(2).all(|w| w[0] < w[1]));
}
