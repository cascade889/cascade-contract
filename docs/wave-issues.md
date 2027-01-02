# Wave issues

Open tasks, each sized for one contributor in a one-week Wave sprint.
Points: Trivial 100, Medium 150, High 200.

Every task starts from the same setup and must keep CI green:

```sh
cargo fmt --all --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```

`scripts/create-issues.sh` turns each `## ` section of this page into a GitHub
issue, so keep the layout: a commit-style title, the `Complexity` and `Type`
lines, then `### Summary`, `### Acceptance Criteria` and `### Tech Stack`.

---

## test(cost): measure claim cost with a token other than the Stellar Asset Contract

- Complexity: Medium
- Type: test

### Summary

`tests/wasm_cost.rs` measures `fund` and `claim` with a Stellar Asset Contract. Custom SEP-41 tokens cost more per
transfer. Add a minimal SEP-41 test token contract under `tests/` and report the cost at 16 recipients with it, so the
supported cap rests on more than one token.

Affected files: `tests/wasm_cost.rs`, `tests/common/`, `docs/cost.md`.

### Acceptance Criteria

- [ ] A test token implementing `transfer`, `balance` and the SEP-41 interface is registered as Wasm in the cost test
- [ ] The cost table in `docs/cost.md` lists both tokens
- [ ] The 50,000,000 instruction guard still applies to both

### Tech Stack

Rust, soroban-sdk 30, `stellar contract build`

---

## docs(events): decoded event fixtures

- Complexity: Trivial
- Type: docs

### Summary

`docs/events.md` lists the event layout. Add decoded fixtures: a JSON file per event with topics and data as an
indexer would see them, produced by a test, so integrators can copy them into their own tests.

Affected files: `docs/events.md`, `tests/funding.rs`, `tests/claims.rs`, `docs/fixtures/`.

### Acceptance Criteria

- [ ] One fixture for `cascade_funded` and one for `cascade_claimed`
- [ ] A test fails if the emitted event differs from its fixture
- [ ] `docs/events.md` links the fixtures

### Tech Stack

Rust, soroban-sdk testutils, serde_json (dev-dependency)

---

## feat(events): emit plan contents on funding

- Complexity: High
- Type: feature

### Summary

Indexers must call `get_plan` to learn who was funded. Evaluate and, if it fits the cost budget, add a
`cascade_allocated` event per recipient (plan id, recipient, amount) so an indexer can rebuild plans from events alone.
Depends on: docs(events): decoded event fixtures.
Measure the extra cost at 16 recipients and keep `fund` under the existing guard. Bump `EVENT_VERSION` if the layout of
existing events changes.

Affected files: `src/events.rs`, `src/lib.rs`, `tests/funding.rs`, `tests/wasm_cost.rs`, `docs/events.md`, `docs/cost.md`.

### Acceptance Criteria

- [ ] Events are emitted in canonical order and tested
- [ ] `docs/cost.md` shows the cost before and after
- [ ] SDK decoding is covered by a fixture listed in `docs/events.md`

### Tech Stack

Rust, soroban-sdk 30 (`contractevent`)

---

## feat(contract): claim several shares of one plan in one transaction

- Complexity: High
- Type: feature

### Summary

A relayer that pays out a whole plan sends one transaction per recipient today. Add
`claim_many(plan_id, recipients)` that pays each listed share once, emits one `cascade_claimed` event per share and
updates `Outstanding` once. Either every listed share is paid or none is.

Affected files: `src/lib.rs`, `tests/claims.rs`, `tests/wasm_cost.rs`, `docs/reference.md`, `docs/cost.md`, `README.md`.

### Acceptance Criteria

- [ ] All listed shares are paid, or the call fails and no balance or claim flag changes
- [ ] An address listed twice, already paid, or not in the plan returns the documented error
- [ ] `tests/wasm_cost.rs` measures 16 shares in one call under the 50,000,000 instruction guard
- [ ] The cost table compares one `claim_many` with 16 single claims

### Tech Stack

Rust, soroban-sdk 30

---

## test(plan): generated cases for plan validation and conservation

- Complexity: Medium
- Type: test

### Summary

The tests use hand-written allocation lists. Generate many lists from a fixed seed (valid, unsorted, duplicated,
overflowing, wrong sum) and check that `fund` accepts exactly the valid ones, and that after any order of claims the
contract's token balance equals `outstanding()`.

Affected files: new `tests/properties.rs`, `docs/development.md`.

### Acceptance Criteria

- [ ] At least 200 generated lists per run, from a seed printed on failure
- [ ] Rejected lists leave balances and `outstanding()` unchanged
- [ ] Claims in a random order keep the balance equal to `outstanding()` after every step
- [ ] The suite still finishes in under a minute in CI

### Tech Stack

Rust, soroban-sdk testutils

---

## feat(scripts): deploy to a local network

- Complexity: Medium
- Type: feature

### Summary

`scripts/deploy-testnet.sh` covers testnet. Contributors also need a network they can reset. Add
`scripts/deploy-local.sh` for the Stellar Quickstart container in local mode: check that the container answers, fund an
identity from its friendbot, deploy, and print the same two lines as the testnet script.

Affected files: `scripts/deploy-local.sh`, `docs/deployment.md`.

### Acceptance Criteria

- [ ] The script stops with a clear message when the container is not running
- [ ] It refuses any network other than the local one
- [ ] `docs/deployment.md` shows the commands from an empty machine to a funded plan

### Tech Stack

Bash, Docker, stellar-cli 30

---

## feat(scripts): keep unclaimed plans alive

- Complexity: Medium
- Type: feature

### Summary

`extend_plan` lets anyone extend a plan, but nobody is told when a plan needs it. Add a script that takes plan ids, reads
`liveUntilLedgerSeq` of each plan entry from RPC `getLedgerEntries`, and calls `extend_plan` for unclaimed plans with
fewer than 30 days left.

Affected files: `scripts/extend-plans.sh`, `docs/storage-and-ttl.md`.

### Acceptance Criteria

- [ ] It prints the remaining ledgers of every plan it was given
- [ ] `--dry-run` sends nothing
- [ ] Fully claimed plans and plans with enough time left are skipped
- [ ] `docs/storage-and-ttl.md` shows how to run it on a schedule

### Tech Stack

Bash, stellar-cli 30, jq
