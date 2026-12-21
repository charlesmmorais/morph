# Roadmap

**English** | [Português (Brasil)](ROADMAP.pt-BR.md)

- M00 Genesis: bounded integer format, row/column conversion, malformed input tests, CI.
- M01 Structure: typed schema, field IDs, independent segments and projection.
- M02 Identity: canonical serialization, cryptographic hashes, golden vectors.
- M03 Density: bounded codecs and measured selection.
- M04 [Memory v0.5.0](spec/MEMORY.md) stores immutable table snapshots in MORPH008. An incremental manifest reuses unchanged tables. Each MSID binds a generation to its parent. Next, validate physical power loss. [MORPH Graph](spec/GRAPH.md) profile specification and snapshot invariants.
- [Memory Temporal v0.5.1](spec/TEMPORAL.md) selects the facts valid at a given time as recorded in an exact generation. The Rust API compares complete rows by I64 key. MORPH008 bytes are unchanged.
- [Memory Branches v0.5.2](spec/BRANCHES.md) adds named branches in MORPH009. A fork shares an existing snapshot’s table segments. MORPH008 histories remain linear.
- [Memory Merge v0.5.3](spec/MERGE.md) reconciles one keyed table across two branches. Independent changes combine automatically. Conflicting rows or fields require explicit choices. Use v0.5.3 or later to read merged files.
- [Memory Compaction v0.5.4](spec/COMPACTION.md) writes a separate read-only MORPH010 archive. Choose exact history restoration or the last N snapshots per branch. Only full archives can restore the source.
- M05 [Horizon v0.6.0](spec/HORIZON.md) reads selected columns and row ranges from immutable MORPH011 tables. An I64 filter can skip entire groups. Local and HTTPS readers verify the directory and each requested page. [EXP-005](docs/EXP-005.md) covers local byte counts.
- [Horizon Intelligence v0.6.1](spec/INTELLIGENCE.md) combines nested AND/OR filters, a verified page cache, range merging and optional parallel HTTP reads. MORPH011 files remain compatible. [EXP-006](docs/EXP-006.md) returned the same 256 rows with **8 separate requests, 4 merged requests or 0 with a warm cache** after opening. Merging across gaps transferred 25% more bytes. Next, vary endpoints and measure tail latency.
- M06 [Evolution v0.7.0](spec/EVOLUTION.md) uses observed projections to choose between the current layout, rows, columns and groups of fields read together. It returns a verified MORPH002 copy only when the estimated savings cover rewriting and a safety margin, subject to a cooldown. The source stays intact. [EXP-007](docs/EXP-007.md) measured **66.5% fewer bytes read** for repeated pairs and **83.1% fewer** for isolated fields. For a rare pair, keeping the original cost less. The experiment measures application reads in memory. Next, calibrate costs and test changing workloads.
- M07 [Dimensions v0.8.0](spec/DIMENSIONS.md) stores directed property multigraphs in MORPH012. Edge lists, CSR and CSC share one logical identity. CSR indexes outgoing edges and CSC indexes incoming edges. Next, evaluate nested profiles, tensors and mixed manifests.
- [Graph Intelligence v0.8.1](spec/GRAPH-INTELLIGENCE.md) adds BFS, DFS, minimum-hop paths, directed cycle detection, weak components, degree centrality and community estimates by label propagation. [EXP-009](docs/EXP-009.md) tested **2,000,000 edges and 32,768 vertices** in memory. The session can hold CSR and CSC together. It uses observed lookups to select a single layout for a compatible MORPH012 file.
- [Graph Analytics v0.8.2](spec/GRAPH-ANALYTICS.md) adds PageRank, weighted paths with Dijkstra, Brandes betweenness, strong components, circular edges, Louvain communities and structural signals. The read-only view preserves MORPH012. [EXP-010](docs/EXP-010.md) compares Louvain and label propagation on 60 fictional companies. Both recovered all six groups with one external link per company. As links increased, modularity and agreement with known groups diverged. Next, vary group sizes and resolution.
- [Graph Query v0.8.3](spec/GRAPH-QUERY.md) · [EXP-011](docs/EXP-011.md) · Query native graph files with `MATCH`, `WHERE` and `RETURN`. Explore trails up to eight steps, group rows and request PageRank or Louvain communities from the command line.
- [Graph Performance v0.8.4](spec/GRAPH-PERFORMANCE.md) · [EXP-012](docs/EXP-012.md) · Find companies with a common investor, reuse vertex indexes and choose up to 16 workers. The planner compares endpoint costs before traversal.
- [Graph Storage v0.8.5](spec/GRAPH-STORAGE.md) · [EXP-013](docs/EXP-013.md) · MORPH013 stores graph segments with both outgoing and incoming indexes. Read a vertex, an edge or a neighborhood directly from disk. The Rust reader verifies pages on demand. A separate Python reader uses `mmap`.
- [Graph Execution v0.8.6](spec/GRAPH-EXECUTION.md) · [EXP-014](docs/EXP-014.md) · Run `MATCH` directly on MORPH013 files. The reader filters vertices and edges as it traverses segments, selects a starting point by estimated page cost and can reuse persistent vertex indexes.
- M08 Bridge: Arrow interoperability and independent reader.
- v1.0: stable specification only after conformance, fuzzing, recovery and interoperability gates.

Every milestone requires tests, specification changes, documented limitations and reproducible evidence. No dates or performance guarantees are implied.

Universality is cross-cutting: define profile contracts from M02; progressively validate documents, time series, graphs, tensors, vectors, geometries, sparse matrices and binary objects with profile-specific conformance criteria. M07 does not imply complete universal support.

## Open work

Expand independent vectors, fuzz inputs, develop a typed CLI and CSV/JSON import and export. Measure codec selection on complete files. [Consolidated vision](docs/VISION.md).

## Density Semantic — v0.4.1 experimental

![Semantic architecture](assets/semantic.svg)

Field segments, Raw/RLE/Zstd, selective projection and MLID preservation. [Specification and mathematical model](spec/SEMANTIC.md).

## v0.4.2 — Density Intelligence

Delta, Bit Packing and Dictionary primitives. [Mathematical models and protocol](spec/CODECS.md).

## v0.4.3 — Density Integration

MORPH005: Packing and Delta + Packing for I64 without nulls; compatible MORPH004 reader. [Specification and mathematical models](spec/INTEGRATION.md).

## v0.4.4 — Density Hybrid

MORPH006 compressed contiguous groups; MORPH007 UTF8 Dictionary. [Specification, example and mathematics](spec/HYBRID.md).

## v0.4.5 — Density Validation

[Criteria, tests and evidence](docs/DENSITY-VALIDATION.md). CI passed on Ubuntu, Windows and macOS. [Measured results](docs/DENSITY-RESULTS.md).
