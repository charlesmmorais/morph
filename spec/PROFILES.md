# Logical profile contract (draft)

**English** | [Português](PROFILES.pt-BR.md)

A MORPH profile defines a logical model independently of its physical layouts. Every profile must specify a stable identifier and version, schema grammar, value semantics, ordering, equality, canonical byte stream, allowed physical transformations, validation limits and conformance vectors.

| Candidate profile | Logical model | Candidate layouts |
|---|---|---|
| Table | Ordered typed records | Row, column, grouped fields |
| Document | Typed trees | Tree, path-oriented |
| Time series | Ordered timestamped samples | Time blocks, channels |
| [MORPH Graph](GRAPH.md) | Vertices and edges with explicit IDs | Edge lists, adjacency |
| Tensor | Shape, element type and indexed values | Dense tiles, sparse coordinates |
| Vector | Ordered numeric components | Contiguous, blocked |
| Geospatial | Geometry and coordinate reference system | Geometry blocks, spatial tiles |
| Sparse matrix | Shape and indexed nonzero values | COO, CSR, CSC |
| Binary | Ordered opaque bytes | Fixed or variable chunks |

Only the table profile has an experimental implementation. The others are candidates, not supported wire formats. Profile-specific equality must be explicit: graph isomorphism, coordinate conversion, document key ordering and floating-point normalization must not be silently assumed.

Shared container services must eventually include profile discovery, bounded segment decoding, physical integrity, canonical logical identity, snapshot manifests and selective IO. Unknown required profiles must be rejected rather than misinterpreted.

Acceptance: each profile requires a normative specification, golden vectors, independent decoding tests and proof of lossless layout conversion before being advertised as supported.

## Memory · v0.5

[MORPH Graph](GRAPH.md) defines a directed property multigraph, stable IDs, canonical bytes and snapshot references for v0.5 Memory. Rust storage and traversal are targeted for v0.8 Dimensions. Profile ID 2 and canonical version 1 are provisional. Equality preserves explicit vertex and edge IDs.
