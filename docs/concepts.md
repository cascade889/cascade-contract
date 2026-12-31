# Concepts

Every number on this page was produced by running the code in this repository or the SDK's `src/` (allocation and ids), or read
from the tests.

## Plan

A plan has four fields (struct `Plan`, `src/plan.rs`):

| Field | Type | Meaning |
|---|---|---|
| `payer` | `Address` | The account that authorized and funded the plan |
| `total` | `i128` | Token units pulled from the payer |
| `claimed` | `i128` | Sum of shares already paid, starting at 0 |
| `allocations` | `Vec<AllocationStatus>` | `{ recipient, amount, claimed }` per recipient, in canonical order |

The plan is immutable after funding: only `claimed` and the per-allocation `claimed` flags ever change, and only inside `claim`.

The input to `fund` is a `Vec<Allocation>` of `{ recipient, amount }`. Rules (`plan::validate`), all enforced before any token
moves:

| Rule | Error |
|---|---|
| At least 1 entry | `EmptyPlan` (5) |
| At most 16 entries | `TooManyRecipients` (6) |
| No recipient equals the contract's own address | `InvalidRecipient` (12) |
| Every amount is greater than 0 | `InvalidAmount` (7) |
| Recipients strictly ascending in canonical order (so no duplicates) | `NotSorted` (8) |
| The sum does not overflow `i128` | `Overflow` (11) |
| The sum equals `total` | `SumMismatch` (9) |

The self-recipient rule exists because a payout to the contract itself would mark the share paid while the tokens stayed in the
contract.

## Plan id

```
plan_id = sha256( XDR(ScVal::Address(payer)) || job_ref )        // 32 bytes
```

`job_ref` is any 32 bytes chosen by the payer. The payer is part of the id, so no one else can fund under the payer's id first.
Plans are never deleted, so a funded id stays occupied after the last claim: funding it again fails with `PlanExists`.

Worked example (shared with the SDK as `planIdVector`, test `plan_id_matches_sdk_vector`):

| Input | Value |
|---|---|
| payer | `GBB2OLTRIQAXMLPWNNUME3P334TIFKXMT4SHJ3FEME7EESQPXL6TZAU6` |
| `job_ref` | `026ab639c21df8aa80e5789370a9db1b8b524b776fd8a0c2ba71efb377ecc7d9` |
| `plan_id` | `8516ca937f7e37a1b972d1112befbb25ee0246560df2d5819314ad53fb044b6a` |

The preimage for a `G` address is 44 bytes of XDR (`00000012 00000000` and the key type, then the 32-byte key) followed by the 32
bytes of `job_ref`; for a `C` address it is 40 bytes (`00000012 00000001` then 32 bytes) plus the job reference. The SDK's
`deriveJobRef("invoice-42")` is `ccf3cfd5b910cf68eb379edbe12e76052db5de464659dc78266196557ebbe4ca`, one convenient way to
choose a `job_ref`; the contract does not care how it was made.

## Canonical address order

`fund` requires recipients in strictly ascending order of the host's `Address` comparison. It equals the byte order of the
address's XDR: first the kind (`G` accounts, discriminant 0, before `C` contracts, discriminant 1), then the 32 key bytes.
The shared vector covers `G` addresses only. Four `G` addresses in canonical order (`orderVector`, tested by `host_order_matches_sdk_order_vector`):

```
GBXHUHG5FGYLPD6RHL2MKWMP572O6KUXCZXDZJXS4T57ZTMAKBN7DWXN
GCATS5YOVB6ROX2WUNKGNQ2MP3GMXDMKSG2O4N5CLX3A6W4PZGZZI55U
GDFJHLAXAUMHA4OWPOB4P7YO72AQR2HMIUYFOXLXE2DZGM633K7HZDQP
GDWUSKGGFDI4FRXK5EBTRECZSVQSSWJHHJOGH6JWG3AUMFFMQ435DIAG
```

Requiring sorted input makes uniqueness a single linear check and makes the signed argument list canonical: the same recipients
and amounts always produce the same bytes. A reversed list fails with `NotSorted`; a list with the same recipient twice fails
with `NotSorted` too (`invalid_allocations_move_nothing` checks both).

## Worked example: a funded plan

Payer funds 100 units to three recipients: 50, 30 and 20, in canonical order. This is `fund_moves_total_stores_plan_and_emits_event`.

| Step | Payer balance | Contract balance | `outstanding()` | Plan `claimed` |
|---|---|---|---|---|
| Before `fund` | 100 | 0 | 0 | none |
| After `fund` | 0 | 100 | 100 | 0 |
| After `claim` of the 50 share | 0 | 50 | 50 | 50 |
| After `claim` of the 30 and 20 shares | 0 | 0 | 0 | 100 |

The recipients' balances end at 50, 30 and 20 (`partial_claims_keep_balances_and_plan_state_consistent`). Throughout,
`outstanding()` equals the sum of `total - claimed` over all plans and the contract's balance covers it. With two plans funded
with 5 + 6 and 7 units, `outstanding()` is 18; after claims of 6 and 7 it is 5, and the contract holds 5 tokens
(`outstanding_tracks_several_plans`).

## Fund and claim flow

`fund`:

1. `payer.require_auth()`.
2. Compute the plan id; if a plan exists, `PlanExists`.
3. Validate the allocations (table above).
4. Read the contract's token balance, `transfer(payer, contract, total)`, read the balance again; the difference must equal
   `total` or `TokenMismatch`.
5. Store the plan, add `total` to `Outstanding`, extend TTLs, emit `cascade_funded`, return the id.

`claim`:

1. Load the plan (`PlanNotFound`), find the recipient (`NotRecipient`), reject if already claimed (`AlreadyClaimed`).
2. Flag the share claimed, add to `claimed`, store, subtract from `Outstanding`, extend TTLs.
3. `transfer(contract, recipient, amount)`. If the token fails, the whole call reverts and the claim remains available.
4. Emit `cascade_claimed`, return the amount.

## Authorization

| Call | Who must authorize |
|---|---|
| `fund` | `payer`, for exactly `(job_ref, payer, total, allocations)` and for the nested `transfer(payer, contract, total)` |
| `claim` | nobody |
| everything else | nobody |

The authorization tree the payer signs (asserted by `payer_authorization_covers_the_complete_plan`):

```
fund(job_ref, payer, total, allocations)
  └── token.transfer(payer, contract, total)
```

An authorization for one recipient list cannot fund another: the arguments are part of what is signed
(`authorization_for_one_recipient_list_cannot_fund_another`). Soroban's authorization also binds the network and the contract id.

## Conservation

The contract keeps one invariant: `outstanding()` equals the sum, over all funded plans, of the shares not yet claimed, and the
contract's token balance is at least that. Conditions that could break it are guarded: a failing payout reverts the flag and
counter changes along with it; a fee-on-transfer token is rejected at funding; arithmetic is checked. Tokens sent to the contract
address outside `fund` raise the balance without raising `outstanding` and cannot be withdrawn.

## Glossary

| Term | Meaning |
|---|---|
| Allocation | One `(recipient, amount)` pair |
| Claim | The call that pays one stored share |
| Job reference | The payer's 32-byte value that, with the payer, determines the plan id |
| Outstanding | Funded-but-unclaimed total across all plans |
| Plan | The stored, immutable list of shares plus claim state |
| Relayer | Any account that submits a claim and pays its fee |
| SAC | Stellar Asset Contract: the built-in token contract for a classic asset |
| SEP-41 | The Soroban token interface |
| TTL | The ledger sequence until which a ledger entry stays live |
