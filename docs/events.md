# Events

The contract emits exactly two events, defined in `src/events.rs` with the `#[contractevent]` macro. Every event carries a
`version` field in its data (currently `1`, constant `EVENT_VERSION`). Topics are `Symbol` and address or bytes values; the data is
a map.

| Event | Topics | Data (map, keys sorted alphabetically) |
|---|---|---|
| `cascade_funded` | `[Symbol("cascade_funded"), plan_id: BytesN<32>]` | `payer: Address`, `recipients: u32`, `total: i128`, `version: u32` |
| `cascade_claimed` | `[Symbol("cascade_claimed"), plan_id: BytesN<32>, recipient: Address]` | `amount: i128`, `version: u32` |

The embedded contract spec lists them as `::cascade_contract::events::Funded` and `::cascade_contract::events::Claimed`, with
prefix topics `cascade_funded` / `cascade_claimed`, `plan_id` (and `recipient`) as topic parameters, the rest as data, and data
format `map`.

## When each is emitted

| Event | When | Once per |
|---|---|---|
| `cascade_funded` | At the end of a successful `fund`, after the plan is stored | Funded plan |
| `cascade_claimed` | At the end of a successful `claim`, after the transfer | Claimed share |

A failed call emits nothing that persists, because the whole invocation reverts. The funding and claim events are the contract's
own; the settlement token emits its own events (for example `transfer`) in the same transaction, with the token's contract id.
Filter by the Cascade contract id first.

## Decoded example

For the plan in `fund_moves_total_stores_plan_and_emits_event` (100 units, three recipients) the funding event decodes to:

```
topics: ["cascade_funded", plan_id]
data:   { payer: <payer address>, recipients: 3, total: 100, version: 1 }
```

and a claim of the 30-unit share of another plan, from `relayed_claim_needs_no_authorization_and_pays_the_stored_recipient`:

```
topics: ["cascade_claimed", plan_id, <recipient address>]
data:   { amount: 30, version: 1 }
```

Both tests compare the emitted event with the exported `Funded` / `Claimed` types converted with `to_xdr`, so the layout is checked on
every test run.

## Decoding

With the Cascade SDK (`decodeEvent(topics, data)` takes the event's topics and data as `xdr.ScVal`, as returned by RPC `getEvents`):

```ts
const ev = decodeEvent(event.topic, event.value);
// { kind: "funded",  planId, version, payer, total, recipients }
// { kind: "claimed", planId, recipient, version, amount }
// null for events that are not Cascade's
```

With the stellar CLI you can fetch events for a deployment (check `stellar events --help` for your version's flags) and read
the decoded topics and values in the JSON output.

Notes for indexers:

- Identify Cascade events by contract id **and** first topic. The SDK's `decodeEvent` checks only the first topic.
- The plan id topic is 32 bytes; render it as 64 lowercase hex characters to match `get_plan` and the SDK.
- `version` identifies the schema of that event. If a later release changes a layout, it bumps `EVENT_VERSION`; branch on it.
- A funding event does not list the recipients. Read them with `get_plan(plan_id)` (an issue to add per-recipient events is
  tracked in [Wave issues](wave-issues.md)).
- Soroban retains events for a limited window on RPC nodes. For history beyond it, use an archival source.

## Reconciling

For each plan, `cascade_funded.total` should equal the sum of the `cascade_claimed.amount` values plus the plan's unclaimed
shares, and the sum over all plans of unclaimed shares should equal `outstanding()`. The SDK's `reconcile(plan, onChain)` performs
the per-plan comparison against the signed plan.
