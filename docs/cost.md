# Cost at the recipient cap

`MAX_RECIPIENTS` is 16. `tests/wasm_cost.rs` registers the compiled Wasm in a test environment that enforces mainnet
per-transaction limits, funds a 16-recipient plan, claims the last recipient in canonical order and reads the plan.

Measured with soroban-sdk 30.0.0 and a Stellar Asset Contract token (Wasm size 25,184 bytes):

| Call | Instructions | Write entries | Write bytes | Event bytes |
|---|---|---|---|---|
| `fund` (16 recipients) | 1,453,660 | 5 | 3,032 | 508 |
| `claim` (16 recipients) | 1,097,912 | 4 | 2,960 | 464 |
| `get_plan` | 515,470 | 0 | 0 | 0 |
| `extend_plan` | 467,821 | 0 | 0 | 0 |

The test fails if any call needs 50,000,000 instructions or more, which leaves room for tokens that cost more than the
Stellar Asset Contract. The `fund` fee in the test (about 41 million stroops) includes rent for 90 days of TTL.

Reproduce:

```sh
stellar contract build
cargo test --locked --release --test wasm_cost -- --ignored --nocapture
```
