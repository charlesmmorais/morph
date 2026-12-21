# Changelog

## 0.8.6 — Graph Execution · Experimental

- [Graph Execution v0.8.6](spec/GRAPH-EXECUTION.md) · [EXP-014](docs/EXP-014.md) · Run `MATCH` directly on MORPH013 files. The reader filters vertices and edges as it traverses segments, selects a starting point by estimated page cost and can reuse persistent vertex indexes.
- Added `DiskSession`, `morph-storage query` and `morph-storage index`, segment workers and adaptive page caches. MORPH013 files remain compatible.

## 0.8.5 — Graph Storage · Experimental

- [Graph Storage v0.8.5](spec/GRAPH-STORAGE.md) · [EXP-013](docs/EXP-013.md) · MORPH013 stores graph segments with both outgoing and incoming indexes. Read a vertex, an edge or a neighborhood directly from disk. The Rust reader verifies pages on demand. A separate Python reader uses `mmap`.
- Added `morph-storage` conversion, lookup and audit commands. Existing MORPH012 readers and files remain compatible.

## 0.8.4 — Graph Performance · Experimental

- [Graph Performance v0.8.4](spec/GRAPH-PERFORMANCE.md) · [EXP-012](docs/EXP-012.md) · Find companies with a common investor, reuse vertex indexes and choose up to 16 workers. The planner compares endpoint costs before traversal.
- Added `Graph::in_memory`, `query::Session`, `--index` and `--workers`. Grouped queries account for unique serialized keys without retaining aggregate inputs.

## 0.8.3 — Graph Query · Experimental

- [Graph Query v0.8.3](spec/GRAPH-QUERY.md) · [EXP-011](docs/EXP-011.md) · Query native graph files with `MATCH`, `WHERE` and `RETURN`. Explore trails up to eight steps, group rows and request PageRank or Louvain communities from the command line.
- Added `Reader::query`, `morph-query`, deterministic output and cross-platform CLI checks. MORPH012 stays unchanged.

## 0.8.2 — Graph Analytics · Experimental

- [Graph Analytics v0.8.2](spec/GRAPH-ANALYTICS.md) adds PageRank, weighted paths with Dijkstra, Brandes betweenness, strong components, circular edges, Louvain communities and structural signals. The read-only view preserves MORPH012.
- [EXP-010](docs/EXP-010.md) compares Louvain and label propagation on 60 fictional companies. Both recovered all six groups with one external link per company. As links increased, modularity and agreement with known groups diverged. [CI](https://github.com/charlesmmorais/morph/actions/runs/50841841553)

## 0.8.1 — Graph Intelligence · Experimental

- [Graph Intelligence v0.8.1](spec/GRAPH-INTELLIGENCE.md) adds BFS, DFS, minimum-hop paths, directed cycle detection, weak components, degree centrality and community estimates by label propagation.
- [EXP-009](docs/EXP-009.md) tested **2,000,000 edges and 32,768 vertices** in memory. The session can hold CSR and CSC together. It uses observed lookups to select a single layout for a compatible MORPH012 file. [CI](https://github.com/charlesmmorais/morph/actions/runs/50837531340)

## 0.8.0 — Dimensions · Experimental

- [Dimensions v0.8.0](spec/DIMENSIONS.md) stores directed property multigraphs in MORPH012. Edge lists, CSR and CSC share one logical identity. CSR indexes outgoing edges and CSC indexes incoming edges.
- GraphStore checks references in graph-only linear snapshots. Mixed-profile manifests remain a proposal.
- [EXP-008](docs/EXP-008.md) compares 512 vertices and 4,096 edges across three layouts. Each index added 18,436 bytes. See the construction, opening, traversal and storage measurements. [CI](https://github.com/charlesmmorais/morph/actions/runs/50812616141)

## 0.7.0 — Evolution · Experimental

- [Evolution v0.7.0](spec/EVOLUTION.md) uses observed projections to choose between the current layout, rows, columns and groups of fields read together. It returns a verified MORPH002 copy only when the estimated savings cover rewriting and a safety margin, subject to a cooldown. The source stays intact.
- [EXP-007](docs/EXP-007.md) measured **66.5% fewer bytes read** for repeated pairs and **83.1% fewer** for isolated fields. For a rare pair, keeping the original cost less. The experiment measures application reads in memory.
- 56 tests passed on Ubuntu, Windows and macOS. All three reproduced the same 16 CSV rows. [CI](https://github.com/charlesmmorais/morph/actions/runs/50805601291)

## 0.6.1 — Horizon Intelligence · Experimental

- [Horizon Intelligence v0.6.1](spec/INTELLIGENCE.md) combines nested AND/OR filters, a verified page cache, range merging and optional parallel HTTP reads. MORPH011 files remain compatible.
- [EXP-006](docs/EXP-006.md) returned the same 256 rows with **8 separate requests, 4 merged requests or 0 with a warm cache** after opening. Merging across gaps transferred 25% more bytes.

## 0.6.0 — Horizon · Experimental

- [Horizon v0.6.0](spec/HORIZON.md) reads selected columns and row ranges from immutable MORPH011 tables. An I64 filter can skip entire groups. Local and HTTPS readers verify the directory and each requested page.
- Added bounded batches, a streaming writer, pinned ETags, independent Python bytes and [EXP-005](docs/EXP-005.md). [CI](https://github.com/charlesmmorais/morph/actions/runs/50793558659)

## 0.5.4 — Memory Compaction · Experimental

- [Memory Compaction v0.5.4](spec/COMPACTION.md) writes a separate read-only MORPH010 archive. Choose exact history restoration or the last N snapshots per branch. Only full archives can restore the source.
- Exact table deduplication, verified publication and EXP-004 file sizes. [CI](https://github.com/charlesmmorais/morph/actions/runs/50791075296)

## 0.5.3 — Memory Merge · Experimental

- [Memory Merge v0.5.3](spec/MERGE.md) reconciles one keyed table across two branches. Independent changes combine automatically. Conflicting rows or fields require explicit choices. Use v0.5.3 or later to read merged files.
- Per-object ancestry, stale-plan rejection, verified replay and an independent binary fixture. [CI](https://github.com/charlesmmorais/morph/actions/runs/50786992894)

## 0.5.2 — Memory Branches · Experimental

- [Memory Branches v0.5.2](spec/BRANCHES.md) adds named branches in MORPH009. A fork shares an existing snapshot’s table segments. MORPH008 histories remain linear.
- Branch-local writes, historical lookup, recovery tests and an independent binary fixture. [CI](https://github.com/charlesmmorais/morph/actions/runs/50780574625)

## 0.5.1 — Memory Temporal · Experimental

- [Memory Temporal v0.5.1](spec/TEMPORAL.md) selects the facts valid at a given time as recorded in an exact generation. The Rust API compares complete rows by I64 key. MORPH008 bytes are unchanged.
- Added generation lookup, validity checks, insert/update/delete diffs and a bilingual timeline. [CI](https://github.com/charlesmmorais/morph/actions/runs/50727817930)

## 0.5.0 — Memory · Experimental

- [Memory v0.5.0](spec/MEMORY.md) stores immutable table snapshots in MORPH008. An incremental manifest reuses unchanged tables. Each MSID binds a generation to its parent.
- Exclusive writer, strict reopen, explicit prefix recovery and an independent wire fixture. [CI · Ubuntu, Windows, macOS](https://github.com/charlesmmorais/morph/actions/runs/50727031897)

## 0.5 Memory · Design only, unreleased

- [MORPH Graph](spec/GRAPH.md) defines a directed property multigraph, stable IDs, canonical bytes and snapshot references for v0.5 Memory. Rust storage and traversal are targeted for v0.8 Dimensions.
- Added diagrams and executable identity examples. The table format is unchanged.

## 0.4.0 — Density (development)

- MORPH003 envelope, bounded raw/RLE blocks, tests and bilingual specification. CI pending.

## 0.3.2 — Benchmark Lab (development)

- Deterministic benchmark, raw CSV, cross-platform CI and bilingual documentation. v0.3.1 CI 76 passed; new results pending.

**English** | [Português (Brasil)](CHANGELOG.pt-BR.md)

## Unreleased — Identity (0.3.0 development)

- SHA-256 MLID and MPID, LogicalProfile interface, experimental Merkle root and verification against trusted hashes.
- Bilingual specification and invariance tests; execution unconfirmed.
- MSID, Merkle proofs and additional profiles pending.

## Unreleased — Structure (0.2.0 development)

- Typed schemas, nullable values, grouped layouts and seek-based projection in the library.
- MORPH002 draft specification and tests; CI results not verified.

## Genesis (0.1.0 development)

- Initial experimental binary profile for rectangular signed 64-bit integer datasets.
- Row-major and column-major encoding and deterministic conversion.
- Experimental CLI and malformed-input tests.
- Cross-platform CI configuration; execution results are not asserted here.
- English and Brazilian Portuguese documentation.

No stable release or benchmark result is claimed.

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
