# Cascade contract

[![CI](https://github.com/cascade889/cascade-contract/actions/workflows/ci.yml/badge.svg)](https://github.com/cascade889/cascade-contract/actions/workflows/ci.yml)
[![License: Apache-2.0](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](LICENSE)

A Soroban contract that funds a payout plan once and lets each recipient claim a fixed share. One agent job that
involves several services becomes one funding transaction and one claim per service.

The off-chain half (call-graph validation, exact allocation, transaction building, reconciliation) is the
[Cascade SDK](https://github.com/cascade889/cascade-sdk). Documentation for this contract is in [docs/](docs/README.md): concepts with
worked numbers, the full contract reference, events, storage and TTL, cost, an integration guide with `stellar contract invoke`
examples, deployment and a developer guide.

## Why it matters for Stellar

Agent payment tooling on Stellar (x402, MPP) settles one payer to one payee. A job often passes through several
agents and tools, and each of them has to be paid its share. Cascade stores the payer-approved split on-chain, holds
the funds, and pays each recipient exactly once, using any SEP-41 token.

## Interface

| Function | Auth | What it does |
|---|---|---|
| `__constructor(token)` | none | Binds the deployment to one SEP-41 token |
| `plan_id(payer, job_ref)` | none | `sha256(payer ScVal XDR \|\| job_ref)`, the id a plan is stored under |
| `fund(job_ref, payer, total, allocations)` | `payer` | Checks the plan, pulls `total` from the payer, stores the plan, emits `cascade_funded` |
| `claim(plan_id, recipient)` | none | Pays the stored share of `recipient` once, emits `cascade_claimed` |
| `get_plan(plan_id)` | none | Plan with per-recipient claim state |
| `extend_plan(plan_id)` | none | Extends the TTL of the plan and the contract |
| `outstanding()` | none | Sum of funded, unclaimed amounts across all plans |
| `token()` / `max_recipients()` | none | Deployment settings |

Allocations must be strictly ascending by canonical address order, with positive amounts that sum exactly to `total`,
at most 16 recipients, and the contract itself is not a valid recipient. Errors (codes 1 to 13) are listed in
[`src/plan.rs`](src/plan.rs) and explained in [docs/errors.md](docs/errors.md). Events are described in
[docs/events.md](docs/events.md); the full reference is [docs/reference.md](docs/reference.md).

Because the payer is part of the plan id, nobody else can occupy it. The payer's authorization covers every argument
of `fund`, so the signature binds the job reference, payer, total and ordered allocations.

## Build and test

```sh
cargo fmt --all --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
stellar contract build
cargo test --locked --release --test wasm_cost -- --ignored --nocapture
```

`cargo test --locked` runs 17 tests (funding, claims, token behaviour); the cost test is ignored until the Wasm is built.
Requires Rust 1.91 or later and, to build Wasm with soroban-sdk 30, stellar-cli 30 or later. Resource use at the
16-recipient cap is in [docs/cost.md](docs/cost.md); deployment steps are in [docs/deployment.md](docs/deployment.md).

## Compatibility

soroban-sdk 30.0.0 (Protocol 30). Settles in one SEP-41 token per deployment. Tested with the Stellar Asset Contract.
Tokens that charge a fee on transfer are rejected at `fund`.

## Storage and TTL

The token address is instance storage. Plans and the outstanding total are persistent entries. Every touch extends
them to about 90 days (extend when fewer than 30 days remain, at 5 s ledgers); `extend_plan` lets anyone extend the plan and
the contract instance for plans nobody has claimed yet (it does not extend the `Outstanding` entry, which `fund` and `claim`
extend). Archived entries are restored with the usual restore operation before a claim. Details: [docs/storage-and-ttl.md](docs/storage-and-ttl.md).

## Current limitations

- No cancellation or refund after funding, by design in this release.
- One token per deployment; at most 16 recipients per plan.
- Verified with host tests and the Wasm cost test. A testnet deployment has not been verified from this repository.
- Archival and restoration of entries and tokens other than the Stellar Asset Contract are not covered by tests yet.
- Not audited. Testnet and local networks only.

## Related projects

Other Stellar contracts split payments between recipients, for example
[StellarSplit](https://github.com/Stellar-split/split-contracts) and
[soroban-split](https://github.com/Inherited-will/soroban-split). Cascade stores a payer-signed plan, pays each
recipient through a claim, and is used with an SDK for agent call graphs.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md), the [developer guide](docs/development.md) and the open tasks in
[docs/wave-issues.md](docs/wave-issues.md).
Security reports: [SECURITY.md](SECURITY.md).

## Maintainer

[cascade889](https://github.com/cascade889)

[![Contributors](https://contrib.rocks/image?repo=cascade889/cascade-contract)](https://github.com/cascade889/cascade-contract/graphs/contributors)

## License

Apache-2.0
