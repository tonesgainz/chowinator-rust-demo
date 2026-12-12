# Chowinator · Rust demo

[![Rust checks](https://github.com/tonesgainz/chowinator-rust-demo/actions/workflows/ci.yml/badge.svg)](https://github.com/tonesgainz/chowinator-rust-demo/actions/workflows/ci.yml)

Should a research team replicate a claim about seed germination? Four synthetic reports look promising at first glance. Two come from the same lab, and that changes the decision.

## Run it

With stable Rust installed, clone the repo and run the demo. It uses only the standard library and runs offline.

```sh
git clone https://github.com/tonesgainz/chowinator-rust-demo.git
cd chowinator-rust-demo
cargo run --quiet
```

```text
Synthetic claim: Seed coating improves germination.
4 reports from 3 labs
+1  Aspen Lab (Supports)
-1  Bay Lab (Contradicts)
+1  Cedar Lab (Supports)
Hold | score 1 | advance to replication at 2 or above
```

## Why count each lab once?

Counting reports would give Cedar two votes and bring the score to 2. I chose to group findings by lab in a `BTreeMap` so repeating a report cannot push a claim across the threshold. Sorted keys also keep the explanation reproducible. Conflicting findings from one lab become `Mixed` and contribute zero regardless of input order.

This illustrative rule assumes lab names identify independent sources. It loses detail when a single lab runs multiple independent trials. The score is a triage aid, not a probability.

## Try changing the decision

In [src/main.rs](src/main.rs), replace the second Cedar Lab entry with a supporting report from Pine Lab. Run `cargo run --quiet` again. The fourth independent lab brings the score to 2 and the decision becomes `Advance`.

## Verify

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```
