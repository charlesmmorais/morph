# Vision and architecture

**English** | [Português (Brasil)](ARCHITECTURE.pt-BR.md)

MORPH separates logical values, physical representation and historical state. It is a file format with a reference library, not a DBMS. A writer may transform physical representations; readers never silently mutate files.

## A universal format for diverse data

**One format. Many morphologies.**

MORPH aims to represent tables, hierarchical documents, time series, graphs, tensors, vectors, geometries, sparse matrices and binary objects within a shared extensible infrastructure. Each profile defines its logical model, equivalence rules, canonical serialization and permitted physical layouts. Identity, integrity, manifests and selective access are shared services. Table and graph profiles have experimental implementations. Other profiles remain research targets.

## Invariants

1. Lossless decoding reproduces the ordered typed logical dataset.
2. Layout changes preserve canonical logical identity.
3. Every segment has bounded decoded size and explicit codec/layout identifiers.
4. Unknown required features fail closed.
5. A published snapshot references only complete verified segments.

## Target architecture

A manifest maps logical row intervals and stable field identifiers to physical segments. Each segment may use row, column or grouped-field layout. A layout is a partition of fields into disjoint groups, with a defined ordering inside each group. Segments are immutable after publication. Readers project requested fields and reconstruct row order. Future codecs operate independently per segment.

The original vision proposed canonical identity as SHA-256 over domain-separated canonical schema and ordered canonical cell stream. Length prefixes, null tags, fixed byte order and exact floating-point semantics must be specified before implementation. Physical digests cover encoded bytes separately. Snapshot identity includes parent and manifest references, and is distinct from content identity. Merkle leaves must use logical boundaries independent of physical segmentation. Lossy transforms create a new logical identity.

## Adaptation

Estimate total cost over a horizon H: J(L)=storage_cost(L)+sum_q frequency(q)*H*read_cost(q,L)+rewrite_cost(current,L). All terms must share units (e.g. monetary cost or normalized measured time). Include bytes transferred, request overhead, decompression, CPU and peak memory. Apply only if expected savings exceed rewrite cost plus uncertainty margin; use hysteresis and cooldown to avoid oscillation. Group fields using observed co-access, with bounded candidate search; compare against fixed row and column baselines.

## Publication and recovery

[Memory v0.5.0](../spec/MEMORY.md) stores immutable table snapshots in MORPH008. An incremental manifest reuses unchanged tables. Each MSID binds a generation to its parent. Store takes an exclusive cooperative lock. Two file syncs separate data persistence from the commit marker. Explicit recovery reads the verified prefix. Concurrent readers remain future work. Remote reads must pin object versions.

## Threat model

Treat all file bytes as hostile. Validate bounds before allocation, reject overflow and unsupported codecs, cap decompression and recursion, fuzz parsers. Hashes detect corruption but do not authenticate an untrusted publisher without a trusted root or signature. Historical snapshots can retain deleted sensitive information; explicit retention and compaction policies are required.

## Scope and status

Genesis through Density provide experimental table storage, compression, projection and identity. Horizon adds remote range reads. Evolution selects a physical layout for MORPH002 tables. [Identity](../spec/IDENTITY.md) · [Vision](VISION.md)

## Memory Temporal · v0.5.1

[Memory Temporal v0.5.1](../spec/TEMPORAL.md) selects the facts valid at a given time as recorded in an exact generation. The Rust API compares complete rows by I64 key. MORPH008 bytes are unchanged. Commit order supplies transaction time. Application columns supply half-open validity intervals. Calendar commit timestamps and temporal indexes remain open.

## Memory Branches · v0.5.2

[Memory Branches v0.5.2](../spec/BRANCHES.md) adds named branches in MORPH009. A fork shares an existing snapshot’s table segments. MORPH008 histories remain linear. Logical ancestry selects the inherited objects. The physical chain verifies global append order.

## Memory Merge · v0.5.3

[Memory Merge v0.5.3](../spec/MERGE.md) reconciles one keyed table across two branches. Independent changes combine automatically. Conflicting rows or fields require explicit choices. Use v0.5.3 or later to read merged files. The reader replays the decisions against both parents and verifies the resulting MLID. Source ancestry applies only to the selected table.

## Memory Compaction · v0.5.4

[Memory Compaction v0.5.4](../spec/COMPACTION.md) writes a separate read-only MORPH010 archive. Choose exact history restoration or the last N snapshots per branch. Only full archives can restore the source. An MPID match is confirmed byte for byte. Different layouts remain separate even when their MLIDs match.

## Horizon · v0.6.0

[Horizon v0.6.0](../spec/HORIZON.md) reads selected columns and row ranges from immutable MORPH011 tables. An I64 filter can skip entire groups. Local and HTTPS readers verify the directory and each requested page. [EXP-005](EXP-005.md) measures bytes with a separate open per query. The index ID must arrive through a trusted channel. HTTPS requests pin one object revision by strong ETag.

![Horizon](../assets/horizon.svg)

## Dimensions · v0.8.0

[Dimensions v0.8.0](../spec/DIMENSIONS.md) stores directed property multigraphs in MORPH012. Edge lists, CSR and CSC share one logical identity. CSR indexes outgoing edges and CSC indexes incoming edges. GraphStore checks references in graph-only linear snapshots. Mixed-profile manifests remain a proposal.

![Dimensions](../assets/dimensions.svg)

[EXP-008](EXP-008.md) compares 512 vertices and 4,096 edges across three layouts. Each index added 18,436 bytes. See the construction, opening, traversal and storage measurements.

Mixed-profile proposal

![empresa.morph](../assets/graph-profiles.svg)

The graph stores a stable object ID. The snapshot determines which revision of that object is visible.

## Horizon Intelligence · v0.6.1

[Horizon Intelligence v0.6.1](../spec/INTELLIGENCE.md) combines nested AND/OR filters, a verified page cache, range merging and optional parallel HTTP reads. MORPH011 files remain compatible. The planner prunes groups before loading filters and delays projection until rows match. HTTP concurrency is opt-in.

![Horizon Intelligence](../assets/intelligence.svg)

[EXP-006](EXP-006.md) returned the same 256 rows with **8 separate requests, 4 merged requests or 0 with a warm cache** after opening. Merging across gaps transferred 25% more bytes.

## Evolution · v0.7.0

[Evolution v0.7.0](../spec/EVOLUTION.md) uses observed projections to choose between the current layout, rows, columns and groups of fields read together. It returns a verified MORPH002 copy only when the estimated savings cover rewriting and a safety margin, subject to a cooldown. The source stays intact. The application owns the observation window, trusted MLID, last adoption epoch and publication step. A rewrite changes physical identity while preserving the ordered typed table.

![Evolution](../assets/evolution.svg)

[EXP-007](EXP-007.md) measured **66.5% fewer bytes read** for repeated pairs and **83.1% fewer** for isolated fields. For a rare pair, keeping the original cost less. The experiment measures application reads in memory.

## Graph Intelligence · v0.8.1

[Graph Intelligence v0.8.1](../spec/GRAPH-INTELLIGENCE.md) adds BFS, DFS, minimum-hop paths, directed cycle detection, weak components, degree centrality and community estimates by label propagation. A frequent direction is a useful hint for future reads. The caller decides whether to encode and publish the recommended layout.

![Graph Intelligence](../assets/graph-intelligence.svg)

[EXP-009](EXP-009.md) tested **2,000,000 edges and 32,768 vertices** in memory. The session can hold CSR and CSC together. It uses observed lookups to select a single layout for a compatible MORPH012 file.

## Graph Analytics · v0.8.2

[Graph Analytics v0.8.2](../spec/GRAPH-ANALYTICS.md) adds PageRank, weighted paths with Dijkstra, Brandes betweenness, strong components, circular edges, Louvain communities and structural signals. The read-only view preserves MORPH012. The view borrows immutable records and builds reusable adjacency lists for both directions. Dijkstra checks the selected weight on every edge.

![Dijkstra](../assets/graph-analytics.svg)

[EXP-010](EXP-010.md) compares Louvain and label propagation on 60 fictional companies. Both recovered all six groups with one external link per company. As links increased, modularity and agreement with known groups diverged.

## Graph Query · v0.8.3

`Reader::query` resolves aliases, selects a starting endpoint, prepares missing adjacency indexes and traverses trails. It restores pattern order before filtering, grouping and limiting rows.

[Graph Query v0.8.3](../spec/GRAPH-QUERY.md) · [EXP-011](../docs/EXP-011.md)

## Graph Performance · v0.8.4

A session owns typed vertex postings for an immutable reader. The planner compares traversal directions. Workers share query budgets and merge matches into a single accumulator.

[Graph Performance v0.8.4](../spec/GRAPH-PERFORMANCE.md) · [EXP-012](../docs/EXP-012.md)

## Graph Storage · v0.8.5

The writer streams ordered edges, hashes the logical record sequence, emits both adjacency indexes and commits the page directory. The Rust reader checks pages before caching them. Python maps the file read-only and checks pages independently.

[Graph Storage v0.8.5](../spec/GRAPH-STORAGE.md) · [EXP-013](../docs/EXP-013.md)

## Graph Execution · v0.8.6

The disk executor shares the parser and aggregation logic with the memory reader. Independent file cursors partition first-hop segments. All subsequent steps can access every segment.

[Graph Execution v0.8.6](../spec/GRAPH-EXECUTION.md) · [EXP-014](../docs/EXP-014.md)
