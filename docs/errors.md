# Errors

The contract returns `Result<_, Error>`. On failure the host reports `Error(Contract, #<code>)`. The numbers are part of the
public interface (`#[repr(u32)]`, documented in `src/plan.rs`) and must not change; new errors are appended with the next
number.

| Code | Name | Raised by | Cause | Fix |
|---|---|---|---|---|
| 1 | `PlanExists` | `fund` | A plan already exists under `sha256(payer || job_ref)`, including a fully claimed one | Use a new `job_ref`. If you are retrying after a lost response, read the plan with `get_plan` first |
| 2 | `PlanNotFound` | `claim`, `get_plan`, `get_share`, `extend_plan` | No plan with this id | Check the plan id (use `plan_id(payer, job_ref)` to recompute it), the contract id and the network |
| 3 | `NotRecipient` | `claim`, `get_share` | The address has no allocation in the plan | Use an address from `get_plan(...).allocations` |
| 4 | `AlreadyClaimed` | `claim` | That recipient's share was paid | Nothing to do; check the recipient's balance |
| 5 | `EmptyPlan` | `fund` | `allocations` is empty | Provide at least one |
| 6 | `TooManyRecipients` | `fund` | More than 16 allocations | Reduce to at most 16 (`max_recipients()` returns the limit) |
| 7 | `InvalidAmount` | `fund` | An amount is zero or negative | Use positive amounts |
| 8 | `NotSorted` | `fund` | Allocations are not strictly ascending by canonical address order (reversed, or an address repeated) | Sort by address XDR bytes and merge duplicates; the SDK does both |
| 9 | `SumMismatch` | `fund` | The amounts do not sum to `total` | Correct `total` or the amounts |
| 10 | `TokenMismatch` | `fund` | The contract's balance did not rise by exactly `total` | Use a token that delivers the full amount; fee-on-transfer tokens are rejected |
| 11 | `Overflow` | `fund`, `claim` | Summing amounts, `Outstanding` or `claimed` overflowed `i128`, or the balance difference was negative | Use amounts whose sum fits `i128` |
| 12 | `InvalidRecipient` | `fund` | The contract's own address is a recipient | Remove it |
| 13 | `NotInitialized` | `fund`, `claim`, `token` | The token entry is missing: the contract was deployed without running its constructor | Redeploy; normal deployments cannot reach this |

## Order of checks in `fund`

When several problems exist, the first of these is reported:

1. Authorization of `payer` (a host authorization error, not a numbered code)
2. `PlanExists` (1)
3. `EmptyPlan` (5)
4. `TooManyRecipients` (6)
5. For each allocation in order: `InvalidRecipient` (12), `InvalidAmount` (7), `NotSorted` (8), `Overflow` (11)
6. `SumMismatch` (9)
7. The token's transfer, then `TokenMismatch` (10) or `Overflow` (11)

Examples from `invalid_allocations_move_nothing`: an empty list with total 0 gives `EmptyPlan`; `(0, 10)` gives `InvalidAmount`;
`(-5, 15)` gives `InvalidAmount`; `(5, 5)` with total 11 gives `SumMismatch`; `(i128::MAX, 1)` gives `Overflow`; the same recipient
twice, or a reversed list, gives `NotSorted`; the contract as recipient gives `InvalidRecipient`. In every case the payer's balance
and `outstanding()` are unchanged.

## Errors that are not numbered codes

- **Authorization failures.** Missing or mismatched authorization for `fund` appears as an authorization error from the host
  (`Error(Auth, ...)`).
- **Token failures.** If the token's `transfer` fails (insufficient balance, a missing trustline, a deauthorized or frozen
  account, an issuer restriction), the token's own error or panic aborts the call. The diagnostic may show `Error(Contract, #N)`
  where `N` belongs to the **token** contract. Codes are scoped to the contract that raised them, so check the contract id in the
  diagnostic events before reading a number as Cascade's. In `claim`, a token failure reverts the whole call and leaves the share
  claimable.
- **Resource limits.** A transaction can fail for exceeding its declared resources or the network's limits. See [Cost](cost.md).
- **Archived entries.** Using a plan or `Outstanding` entry that has expired requires restoring it first; see
  [Storage and TTL](storage-and-ttl.md).

## Reading an error from the CLI

`stellar contract invoke` prints the failure from simulation, for example `Error(Contract, #1)`. Match the number to the table.
In JavaScript, the Stellar SDK's simulation response carries the same text in its `error` field; the Cascade SDK's `getPlan`
matches `Error(Contract, #2)` to return `null` for a missing plan.
