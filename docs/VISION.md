# Scientific and technological vision of MORPH

**English** | [Português](VISION.pt-BR.md)

**One format. Many morphologies.**

MORPH is an experimental universal and adaptive binary format, not a database. Its central hypothesis combines adaptive physical morphology, representation-independent logical identity and structural versioning. A file does not learn by itself: a library or tool observes workloads, estimates costs and explicitly publishes transformations. Readers never silently mutate files.

![Universal architecture](../assets/architecture.svg)

## Universality

Tables, hierarchical documents, time series, graphs, tensors, vectors, geometries, sparse matrices and binary objects share container, integrity, identity, versioning and selective access services. Each profile has its own semantics. A future heterogeneous container may combine profiles; this is not yet specified. Images and audio are initially candidate opaque objects, not native multimedia codecs.

## The principle of morphological identity

![Morphological identity](../assets/identity.svg)

Imagine data written by rows, reorganized by columns or grouped into hybrid segments. Logical content remains unchanged while physical bytes change. MLID identifies logical content; MPID identifies physical bytes; MSID identifies a historical version. MLID = H(logical domain || profile || canonical version || C(D)); MPID = H(physical domain || B(D,L)). For lossless transformation MLID is invariant, while MPID normally changes when bytes change. Hash equality is cryptographic evidence subject to collision resistance, not absolute mathematical proof of equality. Lossy transformations that change values create a different logical identity.

Tabular canonical serialization preserves ordering, schema, nulls, Unicode bytes and IEEE 754 bits. Other profiles must define equality explicitly. Identity is not authentication.

![Merkle](../assets/merkle.svg)

Merkle trees provide a foundation for future partial verification, deduplication and segment sharing. The current experimental root is not part of MLID; canonical boundaries and proofs remain pending.

## Morphology and compression

![Morphologies](../assets/morphologies.svg)

Rows favor complete records; columns favor narrow projections; hybrid groups combine frequently co-accessed fields. Future morphologies include multidimensional tiles, trees, paths, time channels, adjacency and sparse coordinates. Semantic compression should evaluate delta, dictionaries, RLE, bit packing, sparsity and Zstandard. Lossy quantization requires a new identity and explicit consent.

## Decision model

J(L) = S(L) + H × sum_q f(q) R(q,L) + W(L_current,L). S is storage cost, H horizon, f frequency, R read cost and W transformation cost. All terms use comparable units. Select a morphology only if expected savings exceed uncertainty; include hysteresis, cooldown, CPU, memory, traffic and energy when measurable. Evolution selects a physical layout for MORPH002 tables.

## Evolution and access

[Memory v0.5.0](../spec/MEMORY.md) stores immutable table snapshots in MORPH008. An incremental manifest reuses unchanged tables. Each MSID binds a generation to its parent. HTTP range access must pin the object version. Integrate Rust, Python, JavaScript/WASM, Arrow, DataFusion and import/export tools; these are targets, not available integrations. A database may use MORPH as a backend without turning the format into a DBMS.

## Validation

Hypotheses: logical invariance, lower total cost under changing workloads and snapshot savings. Compare fixed layouts and external formats on equivalent operations, including reorganization cost. Publish data, scripts, versions, hardware, median, p95 and uncertainty. Novelty and superiority are unproven. See RESEARCH.md.

## Status

Genesis, Structure, Identity and Density have experimental table implementations. The typed CLI, CSV/JSON interchange and fuzzing remain open.  [Results](DENSITY-RESULTS.md).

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

[Horizon Intelligence v0.6.1](../spec/INTELLIGENCE.md) combines nested AND/OR filters, a verified page cache, range merging and optional parallel HTTP reads. MORPH011 files remain compatible. A useful access plan depends on the price of a round trip as well as the number of bytes. The same logical result lets us compare those costs without rewriting the file.

![Horizon Intelligence](../assets/intelligence.svg)

[EXP-006](EXP-006.md) returned the same 256 rows with **8 separate requests, 4 merged requests or 0 with a warm cache** after opening. Merging across gaps transferred 25% more bytes.

## Evolution · v0.7.0

[Evolution v0.7.0](../spec/EVOLUTION.md) uses observed projections to choose between the current layout, rows, columns and groups of fields read together. It returns a verified MORPH002 copy only when the estimated savings cover rewriting and a safety margin, subject to a cooldown. The source stays intact. A smaller read can be a poor investment when a workload is short-lived. Keeping the current layout is a valid outcome.

![Evolution](../assets/evolution.svg)

[EXP-007](EXP-007.md) measured **66.5% fewer bytes read** for repeated pairs and **83.1% fewer** for isolated fields. For a rare pair, keeping the original cost less. The experiment measures application reads in memory.

## Graph Intelligence · v0.8.1

[Graph Intelligence v0.8.1](../spec/GRAPH-INTELLIGENCE.md) adds BFS, DFS, minimum-hop paths, directed cycle detection, weak components, degree centrality and community estimates by label propagation. A directed path answers reachability. A weak component groups connected vertices regardless of direction. Communities are hypotheses sensitive to labels and edge multiplicity.

![Graph Intelligence](../assets/graph-intelligence.svg)

[EXP-009](EXP-009.md) tested **2,000,000 edges and 32,768 vertices** in memory. The session can hold CSR and CSC together. It uses observed lookups to select a single layout for a compatible MORPH012 file.

## Graph Analytics · v0.8.2

[Graph Analytics v0.8.2](../spec/GRAPH-ANALYTICS.md) adds PageRank, weighted paths with Dijkstra, Brandes betweenness, strong components, circular edges, Louvain communities and structural signals. The read-only view preserves MORPH012. A return path is verifiable. A community is an estimate. Neither establishes wrongdoing.

![Dijkstra](../assets/graph-analytics.svg)

[EXP-010](EXP-010.md) compares Louvain and label propagation on 60 fictional companies. Both recovered all six groups with one external link per company. As links increased, modularity and agreement with known groups diverged.

## Graph Query · v0.8.3

A user can ask the same ownership question after a change of layout. The returned edge IDs make the result auditable across representations.

[Graph Query v0.8.3](../spec/GRAPH-QUERY.md) · [EXP-011](../docs/EXP-011.md)

## Graph Performance · v0.8.4

A shared investor can be discovered by following two outgoing edges from the same vertex. The edge IDs keep each match traceable.

[Graph Performance v0.8.4](../spec/GRAPH-PERFORMANCE.md) · [EXP-012](../docs/EXP-012.md)

## Graph Storage · v0.8.5

A graph may exceed the address space assigned to a process. Segmenting the edge catalog allows a bounded reader to inspect a neighborhood while preserving the logical identity across partitions.

[Graph Storage v0.8.5](../spec/GRAPH-STORAGE.md) · [EXP-013](../docs/EXP-013.md)

## Graph Execution · v0.8.6

A question about direct stakes can start at either the investor or the investee. Query results preserve edge direction regardless of the physical access order.

[Graph Execution v0.8.6](../spec/GRAPH-EXECUTION.md) · [EXP-014](../docs/EXP-014.md)
