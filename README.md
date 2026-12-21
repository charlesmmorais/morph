# MORPH

<p align="center"><img src="assets/logo.svg" width="140" alt="MORPH" /></p>

![MORPH](assets/banner.svg)

**English** | [Português (Brasil)](README.pt-BR.md)

**Morphological Data Format — One format. Many morphologies.**

MORPH is an experimental, self-describing binary data format designed to separate logical data identity from physical representation. Its goal is to enable workload-aware storage evolution without changing the meaning of the stored information.

> **v0.8.6 · Graph Execution** · Experimental · [CI · Ubuntu, Windows, macOS](https://github.com/charlesmmorais/morph/actions/workflows/ci.yml)

## Why MORPH?

Data access patterns change. A dataset may be ingested sequentially, queried analytically, then retrieved record by record. MORPH investigates whether a portable file can accommodate these changing requirements while retaining a verifiable logical identity.

## A universal format for diverse data

**One format. Many morphologies.**

MORPH aims to represent tables, hierarchical documents, time series, graphs, tensors, vectors, geometries, sparse matrices and binary objects within a shared extensible infrastructure. Each profile defines its logical model, equivalence rules, canonical serialization and permitted physical layouts. Identity, integrity, manifests and selective access are shared services. Table and graph profiles have experimental implementations. Other profiles remain research targets.

![Universal architecture](assets/architecture.svg)

| Profile | Applications | Candidate morphologies |
|---|---|---|
| Tables | Business and financial records | Rows, columns, groups |
| Documents | JSON and hierarchies | Trees, paths |
| Time series | IoT and telemetry | Time blocks, channels |
| Graphs | Networks and relationships | Edge list, CSR, CSC |
| Tensors | Science and machine learning | Dense and sparse tiles |
| Vectors | Embeddings and AI | Contiguous, blocked |
| Geospatial | Maps and geometries | Spatial regions |
| Sparse matrices | Scientific simulations | COO, CSR, CSC |
| Binary | Images, audio and opaque objects | Fixed or variable chunks |

## Graph Execution · v0.8.6

Run `MATCH` directly on MORPH013 files. The reader filters vertices and edges as it traverses segments, selects a starting point by estimated page cost and can reuse persistent vertex indexes.

```cypher
MATCH (a:Empresa)-[r:PARTICIPA]->(b:Empresa)
WHERE b.setor = 7 AND r.percentual > 25
RETURN ID(a), ID(b), r.percentual
```

![Graph Execution](assets/graph-execution.svg)

In a separate test on a **100-million-edge ring**, a two-hop query with two fixed IDs inspected 2,000 edges and found 1,000 trails. The Linux process peaked at 46.93 MiB of resident memory. Whole-graph PageRank and Louvain still require the memory reader.

[Graph Execution v0.8.6](spec/GRAPH-EXECUTION.md) · [EXP-014](docs/EXP-014.md) · [JSON](results/EXP-014/linux.json)

## Graph Storage · v0.8.5

MORPH013 stores graph segments with both outgoing and incoming indexes. Read a vertex, an edge or a neighborhood directly from disk. The Rust reader verifies pages on demand. A separate Python reader uses `mmap`.

![MORPH013](assets/graph-storage.svg)

In EXP-013 a Rust process limited to 256 MiB of virtual memory wrote, reopened and audited a **100 million edge** graph (4.99 GB). The sampled vertex had 1,000 incoming and 1,000 outgoing edges.

[Graph Storage v0.8.5](spec/GRAPH-STORAGE.md) · [EXP-013](docs/EXP-013.md) · [JSON](results/EXP-013/linux.json)

## Graph Performance · v0.8.4

Find companies with a common investor, reuse vertex indexes and choose up to 16 workers. The planner compares endpoint costs before traversal.

```cypher
MATCH (a:Empresa)-[r:PARTICIPA]->(b), (a)-[s:PARTICIPA]->(c)
WHERE a.nome = 'Aurora'
RETURN b.nome, c.nome, EDGES()
```

![EXP-012](assets/performance-lab.svg)

On a synthetic graph with **10 million edges in memory**, the single-worker median fell from 614.68 ms to 1.18 ms for a filter selecting 0.1% of vertices. Index construction took 3.25 ms separately. File limits remain unchanged.

[Graph Performance v0.8.4](spec/GRAPH-PERFORMANCE.md) · [EXP-012](docs/EXP-012.md) · [JSON](results/EXP-012/linux.json)

## Graph Query · v0.8.3

Query native graph files with `MATCH`, `WHERE` and `RETURN`. Explore trails up to eight steps, group rows and request PageRank or Louvain communities from the command line.

![Graph Query](assets/graph-query.svg)

```sh
cargo run --release --bin morph-query -- --demo "MATCH (a:Empresa)-[r:PARTICIPA]->(b:Empresa) WHERE r.percentual > 25 RETURN a.nome, b.nome, r.percentual"
```

Three matches · Aurora → Boreal (40%), Boreal → Cais (60%), Cais → Duna (35%).

[Graph Query v0.8.3](spec/GRAPH-QUERY.md) · [EXP-011](docs/EXP-011.md) · [JSON](results/EXP-011/graph-query.json)

## Graph Analytics · v0.8.2

[Graph Analytics v0.8.2](spec/GRAPH-ANALYTICS.md) adds PageRank, weighted paths with Dijkstra, Brandes betweenness, strong components, circular edges, Louvain communities and structural signals. The read-only view preserves MORPH012.

![Dijkstra](assets/graph-analytics.svg)

[EXP-010](docs/EXP-010.md) compares Louvain and label propagation on 60 fictional companies. Both recovered all six groups with one external link per company. As links increased, modularity and agreement with known groups diverged.

![EXP-010](assets/exp010.svg)

```sh
cargo test --test graph_analytics
cargo run --release --example graph_analytics_lab
```

## Graph Intelligence · v0.8.1

[Graph Intelligence v0.8.1](spec/GRAPH-INTELLIGENCE.md) adds BFS, DFS, minimum-hop paths, directed cycle detection, weak components, degree centrality and community estimates by label propagation.

![Graph Intelligence](assets/graph-intelligence.svg)

[EXP-009](docs/EXP-009.md) tested **2,000,000 edges and 32,768 vertices** in memory. The session can hold CSR and CSC together. It uses observed lookups to select a single layout for a compatible MORPH012 file.

![CSR + CSC](assets/graph-indexes.svg)

```sh
cargo test --test graph_intelligence
cargo run --release --example graph_intelligence_lab
```

## Dimensions · v0.8.0

[Dimensions v0.8.0](spec/DIMENSIONS.md) stores directed property multigraphs in MORPH012. Edge lists, CSR and CSC share one logical identity. CSR indexes outgoing edges and CSC indexes incoming edges.

![Dimensions](assets/dimensions.svg)

[EXP-008](docs/EXP-008.md) compares 512 vertices and 4,096 edges across three layouts. Each index added 18,436 bytes. See the construction, opening, traversal and storage measurements.

![EXP-008](assets/exp008.svg)

```sh
cargo test --test graph
cargo run --release --example graph_lab
```

## Evolution · v0.7.0

[Evolution v0.7.0](spec/EVOLUTION.md) uses observed projections to choose between the current layout, rows, columns and groups of fields read together. It returns a verified MORPH002 copy only when the estimated savings cover rewriting and a safety margin, subject to a cooldown. The source stays intact.

![Evolution](assets/evolution.svg)

[EXP-007](docs/EXP-007.md) measured **66.5% fewer bytes read** for repeated pairs and **83.1% fewer** for isolated fields. For a rare pair, keeping the original cost less. The experiment measures application reads in memory.

![EXP-007](assets/exp007.svg)

```sh
cargo test --test evolution
cargo run --release --example evolution_lab
```

## Horizon Intelligence · v0.6.1

[Horizon Intelligence v0.6.1](spec/INTELLIGENCE.md) combines nested AND/OR filters, a verified page cache, range merging and optional parallel HTTP reads. MORPH011 files remain compatible.

![Horizon Intelligence](assets/intelligence.svg)

[EXP-006](docs/EXP-006.md) returned the same 256 rows with **8 separate requests, 4 merged requests or 0 with a warm cache** after opening. Merging across gaps transferred 25% more bytes.

![EXP-006](assets/exp006.svg)

```sh
cargo test --test intelligence
cargo run --release --example intelligence_lab
```

## Ten amounts from 100,000 rows

[Horizon v0.6.0](spec/HORIZON.md) reads selected columns and row ranges from immutable MORPH011 tables. An I64 filter can skip entire groups. Local and HTTPS readers verify the directory and each requested page.

![Horizon](assets/horizon.svg)

[EXP-005](docs/EXP-005.md) read **42,964 of 75,224,964 bytes** including metadata. Ordered IDs and a large unrequested binary field favor this workload. The result measures bytes returned by a local file, not elapsed time.

```sh
cargo run --release --example horizon_lab -- exp005.morph
```

## Archiving a history

[Memory Compaction v0.5.4](spec/COMPACTION.md) writes a separate read-only MORPH010 archive. Choose exact history restoration or the last N snapshots per branch. Only full archives can restore the source.

![EXP-004](assets/compaction.svg)

[EXP-004](results/EXP-004/sizes.csv) measured 87.31% savings for eight identical writes and 438 extra bytes for eight distinct tables.

```sh
cargo run --release --example compaction_lab -- exp004-run
```

## Reconciling two scenarios

[Memory Merge v0.5.3](spec/MERGE.md) reconciles one keyed table across two branches. Independent changes combine automatically. Conflicting rows or fields require explicit choices. Use v0.5.3 or later to read merged files.

![Memory Merge](assets/merge.svg)

Run the [review example](examples/merge.rs) with a new file name.

```sh
cargo run --example merge -- review.morph
```

## Independent scenarios

[Memory Branches v0.5.2](spec/BRANCHES.md) adds named branches in MORPH009. A fork shares an existing snapshot’s table segments. MORPH008 histories remain linear.

![Memory Branches](assets/branches.svg)

Run the [example](examples/branches.rs) with a new file name.

```sh
cargo run --example branches -- cases.morph
```

## What did we know on day 12?

[Memory Temporal v0.5.1](spec/TEMPORAL.md) selects the facts valid at a given time as recorded in an exact generation. The Rust API compares complete rows by I64 key. MORPH008 bytes are unchanged.

![Memory Temporal](assets/temporal.svg)

[Interactive timeline · download and open locally](examples/temporal.html) · [Rust example](examples/temporal.rs)

```sh
cargo run --example temporal -- correction.morph
```

## Table snapshots

[Memory v0.5.0](spec/MEMORY.md) stores immutable table snapshots in MORPH008. An incremental manifest reuses unchanged tables. Each MSID binds a generation to its parent.

![Memory](assets/memory.svg)

Run the [example](examples/memory.rs) with a new path. Memory stores MORPH002 tables directly. GraphStore uses a table envelope for each native graph.

```sh
cargo run --example memory -- history.morph
```

## Native graph model

[MORPH Graph](spec/GRAPH.md) defines stable vertex and edge IDs, typed properties and canonical bytes. GraphStore checks references in graph-only linear snapshots. Mixed-profile manifests remain a proposal.

![MORPH Graph](assets/graph-native.svg)

An edge list, CSR and CSC share one logical identity when every vertex, edge and property survives the conversion.

## Core principles

- **Adaptive morphology:** reorganize segments when expected savings exceed transformation costs.
- **Logical identity:** preserve content identity across lossless physical representations.
- **Semantic encoding:** select encodings according to data types and properties.
- **Structural versioning:** share immutable segments across snapshots.
- **Selective access:** retrieve only required segments.
- **Self-description:** store explicit schemas and descriptors.
- **Interoperability:** provide a public specification and external integrations.

## Physical morphologies

![Row, column and grouped layouts](assets/morphologies.svg)

A group containing all fields favors full-record access; singleton groups enable column projection; hybrid groups combine frequently co-accessed fields. The Structure library already permits these three organizations for tables. Evolution selects a physical layout for MORPH002 tables.

## The principle of morphological identity

![Morphological identity](assets/identity.svg)

Imagine the same data stored by rows, columns or hybrid groups. Physical bytes change, but logical content remains. MLID identifies content, MPID identifies bytes and MSID identifies history. Lossless transformations preserve MLID; byte changes normally change MPID.

![Merkle tree](assets/merkle.svg)

The experimental Merkle root prepares partial verification and segment sharing; it is not yet part of MLID.

## Identity and evolution

The vision distinguishes logical identity (MLID), physical identity (MPID) and historical snapshot identity. Lossless transformation should preserve MLID even when MPID changes. Canonical serialization is profile-specific; graph equality, document ordering and numeric semantics must not be silently assumed.

The planner accounts for storage, bytes read, group accesses, decoded cells, peak group size and rewrite cost. Logical identity is checked before and after conversion.

## Architecture

Logical dataset → canonical identity → physical layout → independently encoded segments → manifest.

The initial prototype implements a bounded binary container for rectangular signed 64-bit integer datasets, row and column layouts, and deterministic layout conversion. It is deliberately not a database, SQL engine, or transaction manager.

The Structure library adds typed schemas, nullable values, grouped-field segments and seek-based projection. See [Structure specification](spec/STRUCTURE.md). The CLI still uses Genesis.

The Identity library implements SHA-256 MLID and MPID, a profile interface and an experimental Merkle root. [Identity specification](spec/IDENTITY.md). Memory implements MSID. Merkle proofs remain planned.

## Quick start

Requires stable Rust 1.89+.

```sh
cargo test
cargo run -- create example.morph
cargo run -- inspect example.morph
cargo run -- transpose example.morph column.morph
```

## Documentation

- [Density: experimental compression](spec/DENSITY.md)

- [Benchmark Lab and experiments](docs/BENCHMARK.md)

- [Validation and evidence](docs/VALIDATION.md)

- [Scientific and technological vision](docs/VISION.md)
- [Development policy](docs/DEVELOPMENT.md)
- [Logical profile contract](spec/PROFILES.md)
- [Structure](spec/STRUCTURE.md)
- [Identity](spec/IDENTITY.md)


- [Vision and architecture](docs/ARCHITECTURE.md)
- [Binary specification](spec/FORMAT.md)
- [Research and evaluation](docs/RESEARCH.md)
- [Roadmap](ROADMAP.md)
- [Changelog](CHANGELOG.md)

## Project evolution

| Version | Milestone | Status |
|---|---|---|
| 0.1 | Genesis | Experimental code |
| 0.2 | Structure | Experimental code |
| 0.3 | Identity | Experimental code |
| 0.4 | Density | Experimental code |
| 0.5 | Memory | Experimental merges, branches and bitemporal tables, graph draft |
| 0.6.1 | Horizon Intelligence | Experimental range reads |
| 0.7.0 | Evolution | Experimental layout selection |
| 0.8.0 | Dimensions | Experimental native graphs |
| 0.8.1 | Graph Intelligence | Experimental graph analytics |
| 0.8.2 | Graph Analytics | Weighted paths and communities |
| 0.8.3 | Graph Query | Read-only graph patterns |
| 0.8.4 | Graph Performance | Indexes, parallel queries and connected patterns |
| 0.8.5 | Graph Storage | Segmented files and verified page cache |
| 0.8.6 | Graph Execution | Disk queries and persistent indexes |
| 0.9 | Bridge | Planned |
| 1.0 | Morph | Future stable specification |

[Logical profile contract](spec/PROFILES.md). Tables and graphs have experimental implementations. Universal diagrams represent the target architecture.

## Contributing

Use small reviewed changes, reproducible tests, and explicit specification updates. Never advertise planned features as implemented. Security-sensitive parser changes require malformed-input tests.

License selection pending maintainer confirmation.

## Density Semantic — v0.4.1 experimental

![Semantic architecture](assets/semantic.svg)

Field segments, Raw/RLE/Zstd, selective projection and MLID preservation. [Specification and mathematical model](spec/SEMANTIC.md).

## v0.4.2 — Density Intelligence

Delta, Bit Packing and Dictionary primitives. [Mathematical models and protocol](spec/CODECS.md).

## Learning gallery and laboratory

![Codec examples](assets/codec-examples.svg)

![Benchmark Lab](assets/benchmark-lab.svg)

[Bit Packing simulator (open HTML locally)](examples/bit-packing.html) · [Documentation audit](docs/DOCUMENTATION-AUDIT.md)

## EXP-003

![Codec Lab](assets/codec-lab.svg)

[Methodology, formulae and predictions](docs/EXP-003.md)

## v0.4.3 — Density Integration

MORPH005: Packing and Delta + Packing for I64 without nulls; compatible MORPH004 reader. [Specification and mathematical models](spec/INTEGRATION.md).

![Integration](assets/integration.svg)

## v0.4.4 — Density Hybrid

MORPH006 compressed contiguous groups; MORPH007 UTF8 Dictionary. [Specification, example and mathematics](spec/HYBRID.md).

![Hybrid](assets/hybrid.svg)

## v0.4.5 — Density Validation

[Criteria, tests and evidence](docs/DENSITY-VALIDATION.md). CI passed on Ubuntu, Windows and macOS. [Measured results](docs/DENSITY-RESULTS.md).

Reading one of eight fields across 10,000 rows in memory, Column read **87.47% fewer bytes** than Row, including metadata.

![EXP-002](assets/density-results.svg)

![Density Validation](assets/density-validation.svg)
