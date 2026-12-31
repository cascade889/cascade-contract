# Security

Cascade has not been audited and has not been deployed to mainnet. Use testnet and local networks only. To report a
vulnerability, use GitHub's "Report a vulnerability" on this repository's Security tab and do not open a public issue; see
[SECURITY.md](https://github.com/cascade889/cascade-contract/blob/main/SECURITY.md). The product-level
[threat model](https://github.com/cascade889/cascade-sdk/blob/main/docs/security/threat-model.md) in the SDK documentation covers
both repositories; this page is the contract's view.

## What the contract holds and guarantees

The contract holds the token balance for every unclaimed share. Funds move only:

- into the contract in `fund`, from the payer who authorized exactly that call (including the nested token transfer);
- out of the contract in `claim`, to the recipient stored in the plan, in the stored amount, at most once per share.

| Guarantee | Mechanism | Test |
|---|---|---|
| Only the payer can fund from its balance, for the arguments it authorized | `payer.require_auth()` | `payer_authorization_covers_the_complete_plan`, `authorization_for_one_recipient_list_cannot_fund_another` |
| No one can occupy another payer's plan id | The payer is part of the id | `another_payer_cannot_occupy_a_job_reference` |
| A plan is funded once | Existence check; plans are never deleted | `duplicate_job_rejected_without_a_second_transfer_even_after_final_claim` |
| The plan is well formed and exactly funded | `plan::validate` before the transfer; balance delta check after | `invalid_allocations_move_nothing`, `fee_on_transfer_token_is_rejected_at_funding` |
| A recipient is paid the stored amount, once, to the stored address | Lookup by recipient; flag before transfer | `double_claim_stranger_and_unknown_plan_are_rejected`, `relayed_claim_...` |
| A failed payout does not lose the claim | Whole invocation reverts | `failed_payout_leaves_the_claim_available` |
| Tracked obligations equal unclaimed shares | `Outstanding` updated with each state change | `outstanding_tracks_several_plans` |
| No arithmetic wraps | `checked_*` and `overflow-checks = true` | overflow case of `invalid_allocations_move_nothing` |
| No privileged role exists | There is no admin, upgrade, pause, cancel or refund function | Interface (`contractspecv0`) |

## Assumptions

- **The token is trusted.** It is chosen at deployment. A token can freeze accounts, claw back, or revert transfers; Cascade does
  not defend against an issuer with those powers. Balance misreporting beyond a fee on transfer is not detected. Soroban does not
  allow re-entry of a contract that is already on the call stack.
- **Payer and recipient addresses are correct.** There is no cancellation: a wrong or lost recipient address locks that share.
- **The host enforces authorization, networking and metering.**

## Risks to know

| Risk | Detail |
|---|---|
| Storage archival | Plans, `Outstanding` and the instance can be archived if untouched for their TTL. Funds stay, but calls need a restore first. `extend_plan` does not extend `Outstanding`. Archival and restoration are not tested; see [Storage and TTL](storage-and-ttl.md) |
| Contention | All `fund` and `claim` calls write `Outstanding`, so concurrent transactions on one deployment can conflict |
| Direct transfers | Tokens sent to the contract address outside `fund` are not tracked and cannot be withdrawn |
| Non-SAC tokens | Cost and behaviour are not measured with tokens other than the Stellar Asset Contract; the 50,000,000-instruction guard leaves headroom |
| Public data | Payer, recipients, amounts, plan ids and job references are public on the ledger |
| Unaudited | No audit, fuzzing or formal verification |

## Review aids

- Source is four files in `src/`, a few hundred lines with comments.
- The Wasm embeds its full interface (`contractspecv0`): nine functions, `Allocation`, `AllocationStatus`, `Plan`, the `Error` enum,
  two events and the `Key` enum. Compare it to [Reference](reference.md).
- Build metadata in the Wasm records the Rust version and soroban-sdk version used (`rsver`, `rssdkver`).
- Test with `cargo test --locked` and the cost test ([Development](development.md)).

## Hardening ideas tracked as work

An archival and restoration test, a second token in the cost test and decoded event fixtures are listed in
[Wave issues](wave-issues.md). Fuzz and property tests for the contract are not yet tracked there.
