# Density Intelligence v0.4.2

![MORPH mark](../assets/logo.svg)

The selected mark is a 5×5 matrix of rounded blue, green and pale cells representing diversity and reorganization. SVG reconstructed from the visual reference, not a pixel-exact copy.

## Typed codecs

Delta: d_i = (x_i - x_{i-1}) mod 2^64, x_-1=0; inverse by modular addition. Not compression by itself; may precede bit packing or Zstd. Bit packing: width w from 0 to 64, size ceil(n*w/8), least significant bits first, zero padding. Dictionary: assign indices in first-occurrence order of exact UTF-8 strings; reconstruct by lookup. Estimated cost: sum of unique string bytes + metadata + ceil(n*w/8), w=ceil(log2(k)) for k>=1 unique values. Nulls require a separate bitmap in future integration.

## EXP-003 — protocol

Compare raw, RLE, Zstd, combined delta, bit packing and dictionary on monotonic, random, repetitive and variable-cardinality text distributions. Measure total size, encode/decode latency, bytes read, memory and MLID. Ten repetitions after warmup; publish CSV, hardware and commit. Hypothesis: typed codecs reduce cost for suitable distributions, not universally. Not yet executed.

## Status

v0.4.1 CI 109 passed: https://github.com/charlesmmorais/morph/actions/runs/50722372016 . Rust primitives and tests published; not yet integrated into MORPH004. Hybrid groups, automatic typed selection and EXP-003 benchmark pending. No new binary profile in this step. Dictionary encoder and delta allocation limits need hardening before hostile input.
