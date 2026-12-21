# Density v0.4.5 · Measured results

[Português](DENSITY-RESULTS.pt-BR.md) · [CI run](https://github.com/charlesmmorais/morph/actions/runs/50724630573) · [Source](https://github.com/charlesmmorais/morph/tree/bda9b05479505ff885a8776f76b4fcba149be8f2)

**How much data does one field cost?** The same 10,000 rows and eight I64 fields produced three different read volumes. The [reader experiment](../examples/benchmark_lab.rs) verifies the full logical identity before timing. It counts bytes returned by an in-memory reader. Disk traffic, cache behavior and network latency remain unmeasured.

![Bytes read including metadata](../assets/density-results.svg)

## EXP-002 · First field

| Layout | Cell bytes | Metadata | Total bytes | Ubuntu µs | Windows µs | macOS µs |
|---|---:|---:|---:|---:|---:|---:|
| Row | 720000 | 156 | 720156 | 1156.4 | 1379.6 | 556.9 |
| Hybrid | 180000 | 172 | 180172 | 468.9 | 755.2 | 252.5 |
| Column | 90000 | 212 | 90212 | 350.3 | 612.2 | 203.3 |

Times are medians. The measured byte counts agree across systems. For $n$ rows, $k$ fields touched by the selected groups and $h$ bytes of metadata, $B=9nk+h$. Each cell uses a tag and eight data bytes. Column saves $1-90212/720156$ or **87.47%** relative to Row. Select fields 1 and 2 together and Hybrid reads 180172 bytes again. Column now reads 180212. Grouping fields used together saves 40 bytes here. That small difference alone cannot predict which operation will finish first.

## EXP-003 · Encoded bytes for 10000 integers

| Input | Raw | Packing | Delta + Packing | Zstd 3 |
|---|---:|---:|---:|---:|
| $2i$ | 80000 | 18751 | **2501** | 15406 |
| $i\bmod 16$ | 80000 | 5001 | 80001 | **84** |
| Wide | **80000** | 80001 | 80001 | 80012 |

The [codec experiment](../examples/codec_lab.rs) checks reconstruction for every sample. Packing costs $1+\lceil nw/8\rceil$ bytes including a width byte. For $2i$, differences fit in two bits, saving 96.87%. For the repeating sequence, the transition from 15 to 0 yields $-15$. Casting that difference to unsigned gives $2^{64}-15$, forcing 64 bits for the entire block. Zstd exploits the repeated pattern. Wide uses a fixed wrapping multiplication. All three encodings expand that sample.

**Design implication.** Keep raw bytes as a candidate and evaluate the actual block before choosing an encoding. A size objective alone omits CPU cost. This experiment measures isolated payloads, excluding container headers and any cost to try multiple candidates. A future test should include selection time and full file size at 100000 rows.

## Reproduce the analysis

[Raw CSVs and ZIP digests](../results/50724630573) · [All timings](../results/50724630573/summary.csv) · [Analyzer](../tools/analyze_density.py)

Run from the repository root with Python 3.9+.

```sh
python3 tools/analyze_density.py > /tmp/morph-summary.csv
diff -u results/50724630573/summary.csv /tmp/morph-summary.csv
```

The six CSVs preserve 720 samples across Ubuntu, Windows and macOS. Each runner recorded 15 layout/operation pairs and 9 distribution/codec pairs, ten repetitions each after two warmups. The analyzer rejects incomplete groups and duplicate repetitions. It reports 99 timing series including conversions, encoding and decoding. For sorted observations, $m=(x_5+x_6)/2$ and $p_{95}=x_{\lceil0.95N\rceil}=x_{10}$. With ten observations the nearest-rank p95 is the maximum. Runner hardware varies and codec order is fixed. Compare within a runner and treat timings as exploratory.
