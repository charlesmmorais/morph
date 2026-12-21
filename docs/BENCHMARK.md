# Benchmark Lab — EXP-002

Goal: measure morphology effects on full reads, one-field and two-field projections, and conversion between layouts. Hypothesis: narrow projections read fewer bytes in smaller groups, but CPU and metadata costs may change the advantage. Not an external-format comparison.

## Protocol

The Rust example generates eight non-null i64 fields with value (row × 31 + column × 17) mod 1009. Run at 10000 and 100000 rows within Structure limits. Layouts: one group, eight singleton groups, hybrid 2/3/3 groups. Verify each file's MLID before timing. Two warmup rounds and ten measurements; rotate layout order. Measure in-memory decoding time, bytes actually read by an instrumented reader, file size and conversion time (decode and re-encode). No disk, network, energy or peak memory measurements. Cryptographic verification is outside timed operations. Do not extrapolate to production.

```sh
cargo run --release --example benchmark_lab -- 10000 > benchmark.csv
```

CI publishes per-OS CSV. Record CPU, RAM, OS, Rust version and commit for local runs. Compute median and p95 per operation/layout, retaining raw samples. Results not yet confirmed.

## EXP-001 — correction and evidence

[CI 76](https://github.com/charlesmmorais/morph/actions/runs/50721479194) returned success for v0.3.1. The independent vector contains rows (1, Olá) and (2, NULL). Recalculated sizes: 90 and 98 bytes (correcting previously stated 86/94). Shared MLID: 0eddcd3afd8e62cdeed968c9a306d8e4c588b0a5ecfb16e675e7a8cfc5ef9487. Python generates bytes and hashes from the specification; Rust decodes and compares identities and rejects truncated prefixes. This validates a reference case, not every possible dataset.

![Conformance flow](../assets/conformance.svg)

## Next steps

Confirm v0.3.2 CI, collect results, extend distributions and types, measure memory and disk, add fuzzing and typed CLI. Density must measure compression and decoding costs without changing MLID.

## Architecture and analytical prediction

![Laboratory](../assets/benchmark-lab.svg)

For 10,000 records, eight fields and nine bytes per cell, first-field projection theoretically reads 720 kB in Row, 180 kB in Hybrid and 90 kB in Column, excluding metadata. Savings: 75% and 87.5%. $B=nkg$, with n records, k fields in the group and g bytes per cell. Lower volume does not guarantee lower latency. CI 87 passed; measured CSV not retrieved.
