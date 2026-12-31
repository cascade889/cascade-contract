# Troubleshooting

## Build and test

| Symptom | Cause | Fix |
|---|---|---|
| `stellar contract build` fails, or `stellar contract info`/`inspect` reports `xdr value max length exceeded` | stellar-cli older than 30 reading soroban-sdk 30 output | Install stellar-cli 30 or later |
| Linker errors for the `cdylib` on Windows with the GNU toolchain | Toolchain limitation | `cargo +stable-x86_64-pc-windows-msvc test --locked` |
| `Blocking waiting for file lock on build directory` | Another cargo process uses the same target directory | Wait, or use a different `CARGO_TARGET_DIR` |
| The cost test panics with `run stellar contract build first (...)` | No Wasm at `$CARGO_TARGET_DIR/wasm32v1-none/release/cascade_contract.wasm` | Build it with the same `CARGO_TARGET_DIR` that the test sees |
| `cargo test` says the cost test is `ignored, needs the compiled Wasm` | Expected: it is `#[ignore]` | Run with `-- --ignored` after building the Wasm |
| `error: ... lock file needs to be updated` | `--locked` and a changed dependency | Update `Cargo.lock` deliberately and commit it |
| Test snapshots appear under `test_snapshots/` | Written by every run | They are in `.gitignore`; do not commit them |

## Funding

| Symptom | Cause | Fix |
|---|---|---|
| `Error(Contract, #1)` | `PlanExists` | The `(payer, job_ref)` was funded before. Read the plan; otherwise use a new `job_ref` |
| `Error(Contract, #5)` / `#6` | Empty list / more than 16 | Fix the list |
| `Error(Contract, #7)` | A non-positive amount | Use positive amounts |
| `Error(Contract, #8)` | Not strictly ascending in canonical order, or a repeated recipient | Sort by address bytes (not as strings) and merge duplicates; the SDK does this |
| `Error(Contract, #9)` | Amounts do not sum to `total` | Correct them |
| `Error(Contract, #10)` | The contract received less than `total` | The token takes a fee on transfer; use another token |
| `Error(Contract, #12)` | The contract's own address is a recipient | Remove it |
| `Error(Auth, ...)` | The payer's authorization is missing or covers other arguments | Sign for exactly these arguments; the payer must be the account named in `--payer` |
| A failure inside the token (insufficient balance, no trustline) | The payer cannot transfer the total | Fund the payer in the token; `Error(Contract, #N)` here may be the **token's** code, not Cascade's: look at the contract id in the diagnostic |
| Simulation succeeds but submission is rejected | Sequence number, fee or resource limit | Resimulate; check the account and fee |

## Claiming

| Symptom | Cause | Fix |
|---|---|---|
| `Error(Contract, #2)` | `PlanNotFound` | Wrong plan id, contract id or network. Recompute with `plan_id(payer, job_ref)` |
| `Error(Contract, #3)` | The address is not a recipient | Read the plan and use its address |
| `Error(Contract, #4)` | Already claimed | Nothing to do |
| The claim reverts and the share stays claimable | The token transfer failed (for example no trustline) | Fix the cause, claim again |
| The simulation reports archived entries or a restore | The plan, `Outstanding` or the instance expired | Restore, then retry; see [Storage and TTL](storage-and-ttl.md) |

## Reading state

| Symptom | Cause | Fix |
|---|---|---|
| `token` fails with `Error(Contract, #13)` | The constructor did not run | Redeploy |
| `outstanding` differs from your records | Other plans on the same deployment, or a different deployment | `outstanding` is the total across all plans of this contract |
| The contract's token balance is higher than `outstanding` | Tokens were sent to the address directly | They cannot be recovered |
| No events found | Outside the RPC retention window, wrong contract id, or filtering on the wrong topic | Use the contract id and the first topic (`cascade_funded` / `cascade_claimed`) |

## Still stuck

Reproduce with the host tests (`cargo test --locked`), then check the recorded figures in [Cost](cost.md). Open an issue with the
command, the full output and versions; never include keys. Security problems go through the private report flow
([Security](security.md)).
