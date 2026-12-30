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

## test(storage): claim after archival and restoration

- Complexity: Medium
- Type: test

### Summary

An unclaimed share must stay claimable after its plan entry expires and is restored. Add a test that advances the
ledger past the TTL, checks the plan entry is archived, restores it with a restore footprint and claims successfully.
Show that a finalized (claimed) share stays claimed after restoration.

Affected files: `tests/claims.rs` or a new `tests/archival.rs`.

### Acceptance Criteria

- [ ] A test expires and restores the plan entry through the test ledger
- [ ] An unclaimed share pays after restoration
- [ ] A claimed share still returns `AlreadyClaimed` after restoration
- [ ] `outstanding()` matches the unclaimed sum before and after

### Tech Stack

Rust, soroban-sdk testutils (`Ledger`, snapshot source)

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

## feat(contract): view for one recipient's claim state

- Complexity: Trivial
- Type: feature

### Summary

Integrators often need one recipient's amount and claim flag, not the whole plan. Add `get_share(plan_id, recipient)`
returning `AllocationStatus`, with `PlanNotFound` and `NotRecipient` errors.

Affected files: `src/lib.rs`, `tests/claims.rs`, `README.md`, `CHANGELOG.md`.

### Acceptance Criteria

- [ ] `get_share` returns the stored amount and claim flag
- [ ] Unknown plans and non-recipients return the documented errors
- [ ] The interface table in the README lists the function

### Tech Stack

Rust, soroban-sdk 30

---

## feat(deploy): testnet deployment script

- Complexity: Medium
- Type: feature

### Summary

Add `scripts/deploy-testnet.sh`: build the Wasm, create a throwaway Friendbot-funded identity, deploy with the native
Stellar Asset Contract as the token, and print the contract id. Keys stay in the stellar CLI keystore, never in the
repository. Document the output and how to point the SDK example at it.

Affected files: `scripts/deploy-testnet.sh`, `README.md`, `.env.example`.

### Acceptance Criteria

- [ ] The script prints the contract id and the token address
- [ ] It refuses any network other than `testnet`
- [ ] README shows the commands and a sample run

### Tech Stack

Bash, stellar-cli 30

---

## feat(events): emit plan contents on funding

- Complexity: High
- Type: feature

### Summary

Indexers must call `get_plan` to learn who was funded. Evaluate and, if it fits the cost budget, add a
`cascade_allocated` event per recipient (plan id, recipient, amount) so an indexer can rebuild plans from events alone.
Measure the extra cost at 16 recipients and keep `fund` under the existing guard. Bump `EVENT_VERSION` if the layout of
existing events changes.

Affected files: `src/events.rs`, `src/lib.rs`, `tests/funding.rs`, `tests/wasm_cost.rs`, `docs/events.md`, `docs/cost.md`.

### Acceptance Criteria

- [ ] Events are emitted in canonical order and tested
- [ ] `docs/cost.md` shows the cost before and after
- [ ] SDK decoding is covered by a fixture listed in `docs/events.md`

### Tech Stack

Rust, soroban-sdk 30 (`contractevent`)
