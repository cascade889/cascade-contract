# Cascade contract

The Cascade contract is a Soroban smart contract that funds a payout plan once and lets each recipient claim a fixed share.
One agent job that involves several services becomes one funding transaction and one claim per service.

This documentation covers the contract. The off-chain half (call-graph validation, exact allocation, transaction building,
reconciliation) is the [Cascade SDK](https://github.com/cascade889/cascade-sdk), whose
[documentation](https://github.com/cascade889/cascade-sdk/tree/main/docs) also explains the product from the payer's side.

## What the contract does

1. **Binds to one token.** At deployment the constructor stores one SEP-41 token address. Everything the contract holds and pays
   is in that token.
2. **Funds a plan.** `fund(job_ref, payer, total, allocations)` requires the payer's authorization of exactly those arguments,
   checks the plan, pulls `total` from the payer, stores the plan and emits `cascade_funded`. If any check fails, nothing
   moves and nothing is stored.
3. **Pays shares once.** `claim(plan_id, recipient)` pays the stored amount to the stored recipient, once, and emits
   `cascade_claimed`. Anyone can submit it, because the caller cannot change where the money goes or how much.
4. **Reports state.** `get_plan`, `get_share`, `outstanding`, `token`, `max_recipients` and `plan_id` are read-only helpers. `extend_plan`
   extends storage lifetimes.

## What the contract does not do

- It does not parse call chains, compute shares or know about agents: the SDK does that off-chain, and the contract only checks
  that the final list is well formed and sums exactly.
- It has no admin, no upgrade function, no pause and no cancellation or refund. After funding, each recipient keeps its share.
- It settles in one token per deployment, with at most 16 recipients per plan.
- It does not hold anything for tokens that charge fees on transfer: funding such a token is rejected.
- It has not been audited and has not been deployed to mainnet. Use testnet and local networks only.

## Status

Pre-1.0. The latest release is 0.1.0; this documentation describes `main`, which becomes 0.2.0 (see the
[changelog](https://github.com/cascade889/cascade-contract/blob/main/CHANGELOG.md)). Verified by 19 host tests and one ignored test that runs the compiled Wasm against mainnet
per-transaction resource limits. Built with `soroban-sdk` 30.0.0 (Protocol 30), Rust 1.91 or later, and `stellar-cli` 30 or later
for building Wasm. See [Development](development.md) for versions and commands.

## Interface at a glance

| Function | Auth | What it does |
|---|---|---|
| `__constructor(token)` | none | Binds the deployment to one SEP-41 token |
| `plan_id(payer, job_ref)` | none | `sha256(payer ScVal XDR \|\| job_ref)`, the id a plan is stored under |
| `fund(job_ref, payer, total, allocations)` | `payer` | Validates, pulls `total`, stores the plan, emits `cascade_funded`, returns the plan id |
| `claim(plan_id, recipient)` | none | Pays the stored share once, emits `cascade_claimed`, returns the amount |
| `get_plan(plan_id)` | none | The plan with per-recipient claim state |
| `get_share(plan_id, recipient)` | none | One recipient's amount and claim flag |
| `extend_plan(plan_id)` | none | Extends the TTL of the plan, the outstanding total and the contract instance |
| `outstanding()` | none | Sum of funded, unclaimed amounts across all plans |
| `token()` / `max_recipients()` | none | Deployment settings (token address; 16) |

Details: [Contract reference](reference.md).

## Where to go

| You want to | Read |
|---|---|
| Understand plans, ids, ordering and conservation with worked numbers | [Concepts](concepts.md) |
| Deploy to testnet and call the contract with `stellar contract invoke` | [Deployment](deployment.md) and [Integration guide](integration.md) |
| Look up a function, argument, authorization rule or error | [Contract reference](reference.md) and [Errors](errors.md) |
| Decode what the contract emits | [Events](events.md) |
| Know how long data lives and what to do about archival | [Storage and TTL](storage-and-ttl.md) |
| See resource use at 16 recipients | [Cost](cost.md) |
| Review what is guaranteed | [Security](security.md) |
| Change the contract | [Developer guide](development.md) |
| Something failed | [Troubleshooting](troubleshooting.md) |

## How it fits with the SDK

```
SDK (off-chain):  call graph + registry + policy -> exact allocations (canonical order) -> plan id, summary
                                                         |
                                  payer signs fund(job_ref, payer, total, allocations)
                                                         v
Contract:  validate -> pull total from payer -> store plan -> cascade_funded
                                                         |
                          recipient or relayer: claim(plan_id, recipient)
                                                         v
Contract:  flag share -> reduce outstanding -> transfer to recipient -> cascade_claimed
```

Both repositories share three vectors (plan id, canonical order, allocation) so that the SDK and the contract agree on the plan
id and the ordering. See [Concepts](concepts.md#plan-id) and the SDK's
[receipts and vectors reference](https://github.com/cascade889/cascade-sdk/blob/main/docs/reference/receipts-and-vectors.md).
