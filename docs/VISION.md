# Scientific and technological vision of MORPH

**English** | [Português](VISION.pt-BR.md)

**One format. Many morphologies.**

MORPH is an experimental universal and adaptive binary format, not a database. Its central hypothesis combines adaptive physical morphology, representation-independent logical identity and structural versioning. A file does not learn by itself: a library or tool observes workloads, estimates costs and explicitly publishes transformations. Readers never silently mutate files.

![Universal architecture](../assets/architecture.svg)

## Universality

Tables, hierarchical documents, time series, graphs, tensors, vectors, geometries, sparse matrices and binary objects share container, integrity, identity, versioning and selective access services. Each profile has its own semantics. A future heterogeneous container may combine profiles; this is not yet specified. Images and audio are initially candidate opaque objects, not native multimedia codecs.

## The principle of morphological identity

![Morphological identity](../assets/identity.svg)

Imagine data written by rows, reorganized by columns or grouped into hybrid segments. Logical content remains unchanged while physical bytes change. MLID identifies logical content; MPID identifies physical bytes; MSID will identify a historical version. MLID = H(logical domain || profile || canonical version || C(D)); MPID = H(physical domain || B(D,L)). For lossless transformation MLID is invariant, while MPID normally changes when bytes change. Hash equality is cryptographic evidence subject to collision resistance, not absolute mathematical proof of equality. Lossy transformations that change values create a different logical identity.

Tabular canonical serialization preserves ordering, schema, nulls, Unicode bytes and IEEE 754 bits. Other profiles must define equality explicitly. Identity is not authentication.

![Merkle](../assets/merkle.svg)

Merkle trees provide a foundation for future partial verification, deduplication and segment sharing. The current experimental root is not part of MLID; canonical boundaries, proofs and snapshots remain pending.

## Morphology and compression

![Morphologies](../assets/morphologies.svg)

Rows favor complete records; columns favor narrow projections; hybrid groups combine frequently co-accessed fields. Future morphologies include multidimensional tiles, trees, paths, time channels, adjacency and sparse coordinates. Semantic compression should evaluate delta, dictionaries, RLE, bit packing, sparsity and Zstandard. Lossy quantization requires a new identity and explicit consent.

## Decision model

J(L) = S(L) + H × sum_q f(q) R(q,L) + W(L_current,L). S is storage cost, H horizon, f frequency, R read cost and W transformation cost. All terms use comparable units. Select a morphology only if expected savings exceed uncertainty; include hysteresis, cooldown, CPU, memory, traffic and energy when measurable. Automatic adaptation is not implemented.

## Evolution and access

Future snapshots share immutable segments and verifiable manifests. HTTP range access must pin the object version. Integrate Rust, Python, JavaScript/WASM, Arrow, DataFusion and import/export tools; these are targets, not available integrations. A database may use MORPH as a backend without turning the format into a DBMS.

## Validation

Hypotheses: logical invariance, lower total cost under changing workloads and snapshot savings. Compare fixed layouts and external formats on equivalent operations, including reorganization cost. Publish data, scripts, versions, hardware, median, p95 and uncertainty. Novelty and superiority are unproven. See RESEARCH.md.

## Status

Genesis, Structure and Identity have experimental code. Only tables are implemented. CLI remains Genesis; compilation, benchmarks, CSV/JSON import/export, independent conformance vectors and fuzzing are unconfirmed or pending. Density, Memory, Horizon, Evolution, Dimensions and Bridge are future milestones.
