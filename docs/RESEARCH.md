# Research program

**English** | [Português (Brasil)](RESEARCH.pt-BR.md)

## Related work

Adaptive physical layout is established research, not a novelty claim. Study H2O (Alagiannis, Idreos, Ailamaki, SIGMOD 2014): https://stratos.seas.harvard.edu/publications/h2o-hands-free-adaptive-store and HYRISE (Grund et al., PVLDB 2010): https://www.vldb.org/pvldb/vol4/p105-grund.pdf . Both investigate hybrid layouts in database systems. Further review must cover PAX, Lance, HDF5, Zarr, Arrow, Parquet, ORC, Iceberg and content-addressed storage. This is preliminary, not an exhaustive literature or patent search.

## Hypotheses

H1: physical layout conversion preserves canonical logical identity for every supported lossless type.
H2: under changing access distributions, adaptive layout reduces total measured cost including rewrite overhead relative to fixed layouts.
H3: immutable shared segments reduce incremental snapshot storage versus complete copies for localized changes.

## Experimental protocol

Use seeded synthetic data at 10^4, 10^6 and 10^7 rows after implementation limits permit; vary width, cardinality, nulls, skew, correlation and compressibility. Add public real datasets with pinned checksums and licenses. Workloads: full records, narrow projections, mixed groups, range predicates, sequential ingestion, phase changes, adversarial oscillation. Compare fixed row, fixed column, static hybrid, adaptive and an offline oracle. Compare external formats through equivalent operations and disclose reader versions, codec settings, caching, hardware, and thread counts. Report cold/warm runs separately, randomized order, at least 10 repetitions, median and p95, uncertainty intervals, bytes read/written, CPU, memory and total elapsed time including conversion. Publish raw results and scripts.

Acceptance: exact round-trip and identity invariance; target at least 10% lower total cost in two preregistered changing workloads without more than 10% regression in stable workloads. These thresholds are provisional, not observed results. Reject or narrow the adaptive hypothesis if gains disappear when rewrite costs are included. No benchmark results exist yet.
