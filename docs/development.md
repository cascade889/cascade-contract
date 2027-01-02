# Developer guide

## Setup

| Tool | Version |
|---|---|
| Rust | 1.91 or later (`rust-version` in `Cargo.toml`); CI uses stable. Documentation runs used 1.99.1 |
| Target | `wasm32v1-none` (`rustup target add wasm32v1-none`) |
| `soroban-sdk` | 30.0.0 (with `testutils` as a dev-dependency); `soroban-env-host` resolves to 30.0.1 in `Cargo.lock` |
| `stellar-cli` | 30 or later, only to build the Wasm (`stellar contract build`) |

```sh
git clone https://github.com/cascade889/cascade-contract
cd cascade-contract
cargo test --locked
```

On Windows, if the GNU toolchain fails to link the `cdylib`, run with the MSVC toolchain
(`cargo +stable-x86_64-pc-windows-msvc test --locked`). On a shared machine use a separate `CARGO_TARGET_DIR` to avoid
`Blocking waiting for file lock on build directory`.

## Commands

| Command | What it checks |
|---|---|
| `cargo fmt --all --check` | Formatting |
| `cargo clippy --locked --all-targets -- -D warnings` | Lints; warnings are errors |
| `cargo test --locked` | 19 host tests (the cost test is ignored) |
| `stellar contract build` | Compiles `target/wasm32v1-none/release/cascade_contract.wasm` |
| `cargo test --locked --release --test wasm_cost -- --ignored --nocapture` | Cost at 16 recipients against mainnet limits |

Results recorded for this documentation: `archival` 1 passed, `claims` 6 passed, `funding` 10 passed, `token_behaviour` 2 passed, `wasm_cost` 1 passed
when run with `--ignored` against the Wasm.

## Repository layout

```
Cargo.toml              crate metadata, soroban-sdk 30.0.0, release profile
src/lib.rs              #[contract] Cascade and its functions
src/plan.rs             MAX_RECIPIENTS, Error, Allocation, AllocationStatus, Plan, validate()
src/storage.rs          Key enum, TTL constants, storage helpers
src/events.rs           EVENT_VERSION, Funded, Claimed
tests/common/mod.rs     fixture (SAC token, registered contract, helpers)
tests/funding.rs        funding, auth, ids, validation, cap, vectors
tests/claims.rs         claims, relaying, conservation, TTL extension
tests/archival.rs       claims after entries were archived and restored
tests/token_behaviour.rs  failing and fee-charging tokens
tests/wasm_cost.rs      compiled-Wasm resource use (ignored by default)
docs/                   this documentation (published by guide/) and wave-issues.md
scripts/deploy-testnet.sh  builds and deploys to testnet
scripts/create-issues.sh  creates GitHub issues from docs/wave-issues.md
.github/workflows/ci.yml   CI
.github/workflows/docs.yml builds and publishes the documentation site
guide/                  generator and theme of the documentation site
```

`test_snapshots/` is written by test runs and is listed in `.gitignore`.

## Continuous integration

One job, "fmt, clippy, test, wasm", runs on pull requests and pushes to `main` on `ubuntu-latest` with read-only permissions:

1. checkout
2. Rust stable with `rustfmt`, `clippy` and the `wasm32v1-none` target; `Swatinem/rust-cache@v2`
3. `cargo fmt --all --check`
4. `cargo clippy --locked --all-targets -- -D warnings`
5. `cargo test --locked`
6. `stellar/stellar-cli@v30.0.1` (soroban-sdk 30 builds Wasm only through stellar-cli 30 or later)
7. `stellar contract build`
8. `cargo test --locked --release --test wasm_cost -- --ignored --nocapture`

`--locked` fails if `Cargo.lock` would change, so dependency updates must be explicit.

A second workflow, `docs.yml`, builds the documentation site from `docs/` whenever `docs/` or `guide/` changes, and deploys it
to GitHub Pages from `main`. It fails on a page that `SUMMARY.md` lists but that does not exist, and on a link to a missing
file. Preview locally with `cd guide && npm ci && npm run dev`.

## The tests

Fixture (`tests/common/mod.rs`): `setup()` creates an `Env`, enables `mock_all_auths`, registers a Stellar Asset Contract as the
token (`register_stellar_asset_contract_v2`) and registers `Cascade` with the token as constructor argument. Helpers: `job(&env, n)`
(a 32-byte reference of byte `n`), `sorted(&env, vec![(address, amount)])` (orders by host address order),
`addresses(&env, n)` (generated recipients).

| Test | Guarantee |
|---|---|
| `fund_moves_total_stores_plan_and_emits_event` | Funding moves the total, stores the plan, `outstanding` rises, event matches `Funded` |
| `payer_authorization_covers_the_complete_plan` | The authorization tree is `fund` with a nested `transfer` |
| `authorization_for_one_recipient_list_cannot_fund_another` | A different list is not authorized |
| `duplicate_job_rejected_without_a_second_transfer_even_after_final_claim` | `PlanExists`, no second transfer |
| `another_payer_cannot_occupy_a_job_reference` | Ids are payer-scoped |
| `invalid_allocations_move_nothing` | Each validation error leaves balances and `outstanding` unchanged |
| `insufficient_balance_leaves_no_plan` | A failing token transfer stores nothing |
| `cap_accepted_and_one_more_rejected` | 16 accepted and claimable, 17 rejected with `TooManyRecipients` |
| `plan_id_matches_sdk_vector` | Plan id equals the SDK's `planIdVector` |
| `host_order_matches_sdk_order_vector` | Host ordering equals the SDK's `orderVector` |
| `relayed_claim_needs_no_authorization_and_pays_the_stored_recipient` | A claim needs no auth and pays the stored recipient and amount |
| `partial_claims_keep_balances_and_plan_state_consistent` | Balances, `claimed` and `outstanding` stay consistent |
| `outstanding_tracks_several_plans` | Conservation across plans |
| `double_claim_stranger_and_unknown_plan_are_rejected` | `AlreadyClaimed`, `NotRecipient`, `PlanNotFound` |
| `get_share_returns_one_recipient_and_its_claim_state` | One share before and after its claim; `NotRecipient`, `PlanNotFound` |
| `shares_survive_archival_and_restoration` | Totals and claim state are intact after every entry expired; the open share is paid once |
| `extend_plan_restores_the_full_ttl` | TTL after funding, after time passes, after `extend_plan`; `PlanNotFound` for an unknown id |
| `failed_payout_leaves_the_claim_available` | A failing token reverts the claim; a retry succeeds |
| `fee_on_transfer_token_is_rejected_at_funding` | `TokenMismatch`, nothing moves |
| `fund_and_claim_at_the_cap_fit_mainnet_limits` (ignored) | Resource use of the compiled Wasm |

`token_behaviour.rs` defines a small test token contract (`TestToken`) whose `transfer` can be switched to fail or to keep a fee.

## Making a change

1. Read the issue. Write a failing test first.
2. Implement in `src/`. No `unwrap()` outside tests, no floats, no secrets.
3. Run fmt, clippy and the tests. If `fund` or `claim` changed, build the Wasm and run the cost test; update [Cost](cost.md) and
   every document that quotes it.
4. Interface, error code, storage key or event changes:
   - Errors: append a new variant with the next number; never renumber.
   - Events: bump `EVENT_VERSION` if an existing layout changes; update [Events](events.md).
   - Storage keys or value types: changing them breaks data in existing deployments; treat as breaking and say so in the changelog.
   - Update the README interface table, [Reference](reference.md), [Errors](errors.md) and `CHANGELOG.md`.
5. If the plan id derivation, canonical ordering or the recipient cap changes, update the SDK repository too (its `src/vectors.ts`,
   `src/allocation.ts`, and tests) in a matching pull request.
6. Open a pull request with `Closes #<issue>`.

## Adding a function: checklist

- [ ] Decide authorization (who calls `require_auth`) and document it
- [ ] Return `Result<_, Error>` with documented errors, or a plain value for pure views
- [ ] Any persistent write extends the entry's TTL through `storage.rs`
- [ ] Tests for success, every error, authorization, and conservation if tokens move
- [ ] `docs/reference.md`, `docs/errors.md`, README table, `CHANGELOG.md`
- [ ] Cost re-measured if the function is on the fund or claim path
- [ ] The spec in the built Wasm shows the new function (inspect `contractspecv0`)

## Release checklist

- [ ] fmt, clippy (`-D warnings`), tests, Wasm build and cost test pass with the CI's stellar-cli version
- [ ] `Cargo.toml` version, `CHANGELOG.md`, README and docs updated; cost tables match the new output
- [ ] Shared vectors agree with the SDK repository
- [ ] No keys, `.env` files or mainnet identifiers in the tree
- [ ] Release notes state the Wasm hash, the SDK version it pairs with, and whether existing deployments are affected
- [ ] A new contract version is a new deployment: there is no upgrade path

## Contribution rules

One focused pull request per change, Conventional Commit messages, `Closes #<issue>`, tests with behaviour changes, docs and
changelog with interface changes. Open work is in [Wave issues](wave-issues.md); keep that file's section layout, because
`scripts/create-issues.sh` parses it. See also
[CONTRIBUTING.md](https://github.com/cascade889/cascade-contract/blob/main/CONTRIBUTING.md).
