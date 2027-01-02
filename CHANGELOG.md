# Changelog

## 0.2.0 (2027-01-02)

- `get_share(plan_id, recipient)`: one recipient's amount and claim flag.
- `extend_plan` also extends the `Outstanding` entry. In 0.1.0 it could expire while plans were kept alive.
- Test that shares survive archival and restoration of every entry.
- `scripts/deploy-testnet.sh`: build, deploy and check a testnet contract.
- Cost figures measured again with the Wasm that stellar-cli 30.0.1 optimizes (10,678 bytes).
- Documentation site built from `docs/` by `guide/`.

## 0.1.0 (2026-12-30)

- `fund`: payer-authorized, immutable plan of up to 16 recipients, funded atomically from one SEP-41 token.
- `claim`: pays the stored share of one recipient once; anyone may relay it.
- `get_plan`, `extend_plan`, `outstanding`, `plan_id`, `token`, `max_recipients`.
- Versioned `cascade_funded` and `cascade_claimed` events.
- Persistent storage with TTL extension on every touch.
- Tests for authorization, plan ids, validation, the recipient cap, relayed claims, token failure and balance conservation.
- Wasm cost test at the recipient cap against mainnet per-transaction limits.
- Documentation: introduction, concepts with worked numbers, reference, errors, events, storage and TTL, cost, integration guide,
  deployment, security, troubleshooting and a developer guide (`docs/`, GitBook root in `.gitbook.yaml`).
