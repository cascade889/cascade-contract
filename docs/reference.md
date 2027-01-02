# Contract reference

Derived from `src/lib.rs`, `src/plan.rs`, `src/storage.rs` and `src/events.rs`, and checked against the interface embedded in the
compiled Wasm (the `contractspecv0` custom section): ten functions, three structs, one error enum, two events and one storage key
enum. Wasm built with soroban-sdk 30.0.0.

## Types

```rust
pub struct Allocation        { pub recipient: Address, pub amount: i128 }
pub struct AllocationStatus  { pub recipient: Address, pub amount: i128, pub claimed: bool }
pub struct Plan {
    pub payer: Address,
    pub total: i128,
    pub claimed: i128,
    pub allocations: Vec<AllocationStatus>,
}
pub const MAX_RECIPIENTS: u32 = 16;
pub const EVENT_VERSION: u32 = 1;
pub const TTL_THRESHOLD: u32 = 518_400;
pub const TTL_EXTEND_TO: u32 = 1_555_200;
```

On the wire, structs are maps with alphabetically sorted symbol keys: `Allocation` is `{amount, recipient}`,
`AllocationStatus` is `{amount, claimed, recipient}`, `Plan` is `{allocations, claimed, payer, total}`.

## Functions

### `__constructor(token: Address)`

Runs once when the contract is deployed. Stores `token` in instance storage and extends the instance TTL. There is no way to change
the token afterwards. Authorization: none. If a deployment ever lacks the token (it cannot, because the constructor always runs),
functions that read it fail with `NotInitialized`.

### `plan_id(payer: Address, job_ref: BytesN<32>) -> BytesN<32>`

Pure helper: `sha256(XDR(payer ScVal) || job_ref)`. Authorization: none. Does not read storage and cannot fail.

### `fund(job_ref: BytesN<32>, payer: Address, total: i128, allocations: Vec<Allocation>) -> Result<BytesN<32>, Error>`

Authorization: **`payer`**, for exactly these arguments. The token's `transfer(payer, contract, total)` appears as a sub-invocation
of the same authorization.

Steps:

1. `payer.require_auth()`.
2. `plan_id = plan_id(payer, job_ref)`. If `Key::Plan(plan_id)` exists: `PlanExists`.
3. `plan::validate`: `EmptyPlan`, `TooManyRecipients`, then per entry `InvalidRecipient`, `InvalidAmount`, `NotSorted`, `Overflow`,
   then `SumMismatch`.
4. Record the contract's token balance, `transfer(payer, contract, total)`, read the balance again; a difference other than
   `total` is `TokenMismatch` (a negative difference is `Overflow`).
5. Store the plan with `claimed = 0` and every share unclaimed; extend its TTL.
6. `Outstanding += total` (`Overflow` on overflow) and extend its TTL.
7. Extend the instance TTL.
8. Publish `cascade_funded`.
9. Return the plan id.

A failure at any step reverts everything, including the token transfer. Failures of the token itself (insufficient balance, missing
authorization, frozen account) abort the call with the token's own error.

### `claim(plan_id: BytesN<32>, recipient: Address) -> Result<i128, Error>`

Authorization: none. Any account may submit the transaction and pays its fee.

Steps: load the plan (`PlanNotFound`; also extends its TTL); find `recipient` (`NotRecipient`); if flagged, `AlreadyClaimed`; flag
the share and add the amount to `claimed` (`Overflow`); store the plan; `Outstanding -= amount`; extend the instance TTL;
`transfer(contract, recipient, amount)`; publish `cascade_claimed`; return the amount.

State is written before the token call, and any failure after it (including the transfer) reverts the whole invocation, so a
failed payout leaves the claim available (`failed_payout_leaves_the_claim_available`). Soroban does not allow a contract that is
already on the call stack to be called again, so the token cannot re-enter `claim`.

### `get_plan(plan_id: BytesN<32>) -> Result<Plan, Error>`

Authorization: none. Returns the stored plan or `PlanNotFound`. Reading a plan extends its TTL (when fewer than
`TTL_THRESHOLD` ledgers remain); simulating the call does not persist anything.

### `get_share(plan_id: BytesN<32>, recipient: Address) -> Result<AllocationStatus, Error>`

Authorization: none. Returns one recipient's amount and claim flag, so a caller does not have to decode the whole plan.
`PlanNotFound` if the plan does not exist, `NotRecipient` if the address has no share in it. It reads the plan entry and extends its
TTL under the same rule as `get_plan`.

### `extend_plan(plan_id: BytesN<32>) -> Result<(), Error>`

Authorization: none; anyone may pay to keep a plan alive. Returns `PlanNotFound` if the plan entry does not exist. Otherwise extends
the plan entry, the `Outstanding` entry and the contract instance: everything a later `claim` of that plan reads.

### `outstanding() -> i128`

Authorization: none. The sum of funded-but-unclaimed amounts over all plans (0 if the entry has never been written).

### `token() -> Address`

Authorization: none. The settlement token address. `NotInitialized` is raised as a panic with that error code if it is missing.

### `max_recipients() -> u32`

Authorization: none. Returns 16.

## Authorization summary

| Function | Requires auth from |
|---|---|
| `fund` | `payer` |
| all others | nobody |

## Return values and state changes

| Function | Writes | Emits |
|---|---|---|
| `__constructor` | instance (`Token`) | nothing |
| `fund` | plan, `Outstanding`, instance TTL | `cascade_funded` |
| `claim` | plan, `Outstanding`, instance TTL | `cascade_claimed` |
| `get_plan`, `get_share` | plan TTL | nothing |
| `extend_plan` | plan TTL, `Outstanding` TTL, instance TTL | nothing |
| `plan_id`, `outstanding`, `token`, `max_recipients` | nothing | nothing |

## Errors

See [Errors](errors.md). In short:

| Code | Name |
|---|---|
| 1 | `PlanExists` |
| 2 | `PlanNotFound` |
| 3 | `NotRecipient` |
| 4 | `AlreadyClaimed` |
| 5 | `EmptyPlan` |
| 6 | `TooManyRecipients` |
| 7 | `InvalidAmount` |
| 8 | `NotSorted` |
| 9 | `SumMismatch` |
| 10 | `TokenMismatch` |
| 11 | `Overflow` |
| 12 | `InvalidRecipient` |
| 13 | `NotInitialized` |

## Events

`cascade_funded` and `cascade_claimed`: see [Events](events.md).

## Storage

`Token` (instance), `Outstanding` and `Plan(plan_id)` (persistent): see [Storage and TTL](storage-and-ttl.md).

## Limits

| Limit | Value | Where |
|---|---|---|
| Recipients per plan | 1 to 16 | `plan::validate`, `MAX_RECIPIENTS` |
| Allocation amount | 1 to `i128::MAX`, and the sum must equal `total` | `plan::validate` |
| Tokens per deployment | 1 | constructor |
| Compiled size | 10,678 bytes in the recorded build | [Cost](cost.md) |

## Build profile

`opt-level = "z"`, `overflow-checks = true`, `panic = "abort"`, LTO, one codegen unit, debug info and symbols stripped.
`release-with-logs` inherits it with debug assertions on. `crate-type = ["cdylib", "rlib"]`; doc tests are disabled.
