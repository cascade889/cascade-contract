# Contributing

## Setup

Rust 1.91 or later with the `wasm32v1-none` target. Building Wasm with soroban-sdk 30 needs stellar-cli 30 or later.

```sh
cargo fmt --all --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
stellar contract build
cargo test --locked --release --test wasm_cost -- --ignored --nocapture
```

On Windows, if the GNU toolchain fails to link the `cdylib`, run the host tests with the MSVC toolchain.

## Guidelines

- One focused change per pull request, with [Conventional Commit](https://www.conventionalcommits.org) messages.
- Say `Closes #<issue>` in the pull request.
- Behaviour changes need a test. Changes to the public interface, error codes or events need an update to `docs/` and `CHANGELOG.md`.
- No `unwrap()` outside tests, no floats, no secrets. Testnet and local networks only.

The [developer guide](docs/development.md) describes the layout, CI, the tests and the checklist for adding a function. Open work is
listed in [docs/wave-issues.md](docs/wave-issues.md); keep that file's section layout because `scripts/create-issues.sh` parses it.
