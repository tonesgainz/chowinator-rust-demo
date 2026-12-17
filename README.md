# Chowinator · Rust demo

[![Rust checks](https://github.com/tonesgainz/chowinator-rust-demo/actions/workflows/ci.yml/badge.svg)](https://github.com/tonesgainz/chowinator-rust-demo/actions/workflows/ci.yml)

A small Rust CLI that turns synthetic research evidence into an auditable venture decision. It does not collect data, call a model, or assert real customers, payments, or traction.

```sh
cargo run --locked -- pilot-ready
```

This prints **70/100**, **PilotCandidate**, and the contribution from each evidence item, including items that scored zero because they are simulations or their category cap was reached. Try `simulation-only` for **Hold** or `research-only` for **Investigate**. No keys, network access, or dependencies beyond Rust 1.78 or newer.

## Design

Typed evidence categories → validation and deduplication → bounded scoring → a separate commercial gate → reason and contribution trace.

The scoring library is independent of the CLI. Simulations score zero, each category has a cap, and a high score does not substitute for both a buyer interview and a paid commitment. Ordering by item ID makes the trace reproducible. Duplicate IDs are rejected; the demo does not detect two different IDs that refer to the same event, independently verify receipts, or claim that its weights are calibrated.

All fixtures are fictional and this repository is standalone. It is a small companion to Chowinator and shares no code, history, private inputs or production integrations with it.

## Checks

```sh
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```

MIT licensed.

## Contributing

Good first contributions: a dependency-free evidence file format whose validation errors identify the input row, fixtures for contradictory evidence, and calibration of the policy using only permissioned evidence. Keep all fixtures synthetic.
