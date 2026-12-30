# Events

Every event carries a `version` field (currently `1`). Topics are `Symbol` values and addresses; data is a map.

| Event | Topics | Data |
|---|---|---|
| `cascade_funded` | `"cascade_funded"`, `plan_id` (`BytesN<32>`) | `version: u32`, `payer: Address`, `total: i128`, `recipients: u32` |
| `cascade_claimed` | `"cascade_claimed"`, `plan_id`, `recipient: Address` | `version: u32`, `amount: i128` |

`tests/funding.rs` and `tests/claims.rs` compare the emitted events with the `Funded` and `Claimed` types exported by the
crate, so the layout above is checked on every test run. The SDK decodes the same layout in `decodeEvent`.
