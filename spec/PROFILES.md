# Logical profile contract (draft)

**English** | [Português](PROFILES.pt-BR.md)

A MORPH profile defines a logical model independently of its physical layouts. Every profile must specify a stable identifier and version, schema grammar, value semantics, ordering, equality, canonical byte stream, allowed physical transformations, validation limits and conformance vectors.

| Candidate profile | Logical model | Candidate layouts |
|---|---|---|
| Table | Ordered typed records | Row, column, grouped fields |
| Document | Typed trees | Tree, path-oriented |
| Time series | Ordered timestamped samples | Time blocks, channels |
| [MORPH Graph](GRAPH.md) | Vertices and edges with explicit IDs | Edge list, CSR, CSC |
| Tensor | Shape, element type and indexed values | Dense tiles, sparse coordinates |
| Vector | Ordered numeric components | Contiguous, blocked |
| Geospatial | Geometry and coordinate reference system | Geometry blocks, spatial tiles |
| Sparse matrix | Shape and indexed nonzero values | COO, CSR, CSC |
| Binary | Ordered opaque bytes | Fixed or variable chunks |

Table and graph profiles have experimental implementations. Other profiles remain research targets. Profile-specific equality must be explicit: graph isomorphism, coordinate conversion, document key ordering and floating-point normalization must not be silently assumed.

Shared container services must eventually include profile discovery, bounded segment decoding, physical integrity, canonical logical identity, snapshot manifests and selective IO. Unknown required profiles must be rejected rather than misinterpreted.

Acceptance: each profile requires a normative specification, golden vectors, independent decoding tests and proof of lossless layout conversion before being advertised as supported.

## Dimensions · v0.8.0

[Dimensions v0.8.0](DIMENSIONS.md) stores directed property multigraphs in MORPH012. Edge lists, CSR and CSC share one logical identity. CSR indexes outgoing edges and CSC indexes incoming edges. GraphStore checks references in graph-only linear snapshots. Mixed-profile manifests remain a proposal.

Graph profile 2, version 1 is experimental. Equality preserves explicit vertex and edge IDs.
