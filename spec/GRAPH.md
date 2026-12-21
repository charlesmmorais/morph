# MORPH Graph · Dimensions v0.8.0

**English** · [Português](GRAPH.pt-BR.md) · [Profiles](PROFILES.md) · [Identity](IDENTITY.md)

[Dimensions v0.8.0](DIMENSIONS.md) stores directed property multigraphs in MORPH012. Edge lists, CSR and CSC share one logical identity. CSR indexes outgoing edges and CSC indexes incoming edges. GraphStore checks references in graph-only linear snapshots. Mixed-profile manifests remain a proposal.

## 1. Directed property multigraph

![Charles develops MORPH, knows Paty and Paty participates in MORPH. Tables and graphs are experimental. Tensors are planned.](../assets/graph-native.svg)

$$
G=(V,E,P), \qquad e=(id,src,dst,label), \quad src,dst\in V_{id}
$$

$V$ contains vertices with an ID and one label. $E$ contains directed edges with their own IDs. $P$ maps each owner (kind, ID) to typed key-value properties. Vertex and edge IDs are positive, unique within their respective namespaces and stable across layouts. Loops, parallel edges, isolated vertices and the empty graph are valid. Both endpoints must exist in this graph. The diagram is illustrative.

Equality compares IDs, labels, directions, endpoints and typed properties exactly. Input order is irrelevant. Renumbering an isomorphic graph changes its canonical bytes. A missing key differs from explicit null. Deleting a vertex requires removing or redirecting all incident edges in the same commit. Preserve a separate edge ID even when both endpoints and the label match.

## 2. One identity across physical layouts

| Representation | Intended use | Information to retain |
|---|---|---|
| Edge list | Ingestion and interchange | Vertex catalog including isolated vertices |
| Adjacency list | Neighborhood traversal | Edge IDs and direction |
| CSR | Outgoing traversals and graph algorithms | Source offsets and destination per slot |
| CSC | Incoming traversals | Destination offsets and source per slot |
| Sparse matrix | Scientific computing | Per-coordinate edge lists and vertex index |
| Property graph | Knowledge and relationships | Labels and typed properties for both owner kinds |

The property graph is the logical model. A physical realization can store a separate property block per owner kind. Every layout must recover the entire model. For a sorted catalog of $n$ vertices and $m$ edges, CSR and CSC need $n+1$ nondecreasing offsets from zero to $m$, plus $m$ slots. Each slot retains the edge ID and resolves its label and properties. Equal consecutive offsets represent an empty neighborhood. A Boolean matrix alone loses parallel edges.

$$
D_L(E_L(G))=G
$$

$$
\operatorname{MLID}(G_{CSR})=\operatorname{MLID}(G_{CSC})=\operatorname{MLID}(G_{EdgeList})
$$

Here $E_L$ encodes and $D_L$ decodes a lossless layout. Compute MLID on the reconstructed graph. Physical bytes have their own MPID. A projection or a lossy conversion cannot inherit the original identity by assumption.

## 3. Canonical bytes

Experimental profile ID **2**, canonical version **1**. Apply the existing MLID domain, including its final zero byte. The table keeps ID 1. All integers use little-endian encoding. Concatenate fields without padding.

```text
MLID = SHA-256("MORPH:MLID:v1\0" || u32(2) || u32(1) || C)
C    = u32(n) || u32(m) || vertex[n] || edge[m]
vertex = u64(id) || label || properties
edge   = u64(id) || u64(src) || u64(dst) || label || properties
text   = u32(byte_length) || UTF8
properties = u32(count) || (key || tag:u8 || value)[count]
```

Sort each record set by ascending numeric ID and each property map by ascending unsigned UTF-8 key bytes. Use strict UTF-8 without normalization. Labels and keys are nonempty text. Reject duplicates before building maps. The canonical reader must reject wrong order, invalid tags, malformed UTF-8, trailing bytes and truncation.

| Tag | Value | Payload |
|---|---|---|
| 0 | Null | Empty |
| 1 | Boolean | One byte, 0 or 1 |
| 2 | Integer | Signed i64, two’s complement |
| 3 | String | text, possibly empty |
| 4 | Object reference | Positive u64 object ID in this snapshot |

Experimental limits are 1,000,000 vertices, 4,000,000 edges, 1,024 properties per owner, 65,535 bytes per string and 64 MiB for C. Enforce all limits together. Check lengths and arithmetic before allocation. A reader may impose lower documented resource limits and report a resource error.

## 4. One file with multiple profiles

![Proposed company file linking employees, relationships, contracts and embeddings](../assets/graph-profiles.svg)

In the proposed file `empresa.morph`, an employee table points to a relationship graph, which references a contract document linked to an embedding vector. Dashed arrows cross object boundaries. Graph endpoints stay local. Other profiles must define their own reference fields before this chain can run.

A Memory manifest must resolve each object once within a snapshot $s$.

$$
M_s(o)=(profile,version,MLID,segments)
$$

Each segment descriptor must identify immutable bytes, layout, range and physical digest. A reference contributes its target ID to the graph MLID. The target content belongs to its own MLID. This avoids recursive hashing of cycles. Resolve references against the pinned manifest only, with a visited set for traversal. Reject dangling references and unknown required profiles before publication. Never recycle object IDs for unrelated objects within a history.

| Snapshot | Graph 7 | Document 42 | Effect |
|---|---|---|---|
| A | Edge list, points to 42 | Revision 1 | Initial snapshot |
| B | CSR, points to 42 | Revision 1 | Same graph MLID, new physical representation |
| C | Reuse B segments | Revision 2 | Graph MLID stays fixed, document MLID changes |
| D | Remove reference to 42 | Removed | Graph MLID changes |

Deleting 42 in C while retaining the reference must fail. Write and verify new segments, make them durable, then publish a complete manifest with its parent reference. After interruption, recover the last complete valid generation. Preserve segments reachable from older snapshots. Snapshot identity (MSID) must distinguish generations even if graph MLID stays fixed. [Memory v0.5.0](MEMORY.md) defines the wire format and recovery for tables. GraphStore checks references in graph-only linear snapshots. Mixed-profile manifests remain a proposal.

## 5. Reproducible checks and acceptance

[Reference generator](../tools/graph_vectors.py) · [Canonical bytes and expected hashes](graph-vectors.json)

```sh
python3 tools/graph_vectors.py > /tmp/graph-vectors.json
diff -u spec/graph-vectors.json /tmp/graph-vectors.json
```

The empty graph has eight zero bytes in C. The second example has vertices 1, 2 and 3. Edges 10 and 11 go from 1 to 2. Edge 12 loops at 2 and references object 42. Vertex 3 is isolated. With edge IDs in ascending order within neighborhoods, CSR offsets are [0,2,3,3] and CSC offsets are [0,0,3,3]. The generator checks both reconstructions, record and key order, edge deletion, reversal, null removal, duplicate IDs, missing endpoints and ID zero. It operates only on small trusted examples. Reference resolution requires a manifest and is outside this test.

[EXP-008](../docs/EXP-008.md) compares 512 vertices and 4,096 edges across three layouts. Each index added 18,436 bytes. See the construction, opening, traversal and storage measurements. The tests simulate interrupted publication by truncation. Physical power-loss testing remains open.

## 6. Applications to evaluate

GraphRAG can connect evidence to embeddings. Knowledge graphs and social networks can preserve labeled parallel relationships. Dependency analysis can traverse incoming edges. Digital twins can link components to documents. Temporal graphs can compare snapshots. Snapshot history records publication order. Applications needing event time must store it explicitly.

## Graph Intelligence · v0.8.1

[Graph Intelligence v0.8.1](GRAPH-INTELLIGENCE.md) adds BFS, DFS, minimum-hop paths, directed cycle detection, weak components, degree centrality and community estimates by label propagation. [EXP-009](../docs/EXP-009.md) tested **2,000,000 edges and 32,768 vertices** in memory. The session can hold CSR and CSC together. It uses observed lookups to select a single layout for a compatible MORPH012 file.

## Graph Analytics · v0.8.2

[Graph Analytics v0.8.2](GRAPH-ANALYTICS.md) adds PageRank, weighted paths with Dijkstra, Brandes betweenness, strong components, circular edges, Louvain communities and structural signals. The read-only view preserves MORPH012. [EXP-010](../docs/EXP-010.md) compares Louvain and label propagation on 60 fictional companies. Both recovered all six groups with one external link per company. As links increased, modularity and agreement with known groups diverged.

## Graph Query · v0.8.3

Parallel edges preserve multiplicity. Query-time null handling leaves the stored property representation and graph identity intact.

[Graph Query v0.8.3](../spec/GRAPH-QUERY.md) · [EXP-011](../docs/EXP-011.md)

## Graph Performance · v0.8.4

Session indexes map property values to vertex positions. Neither indexes nor worker settings enter the logical identity.

[Graph Performance v0.8.4](../spec/GRAPH-PERFORMANCE.md) · [EXP-012](../docs/EXP-012.md)

## Graph Storage · v0.8.5

MORPH013 streams the canonical bytes of profile 2, version 1. Segment boundaries affect the directory root and preserve the MLID.

[Graph Storage v0.8.5](../spec/GRAPH-STORAGE.md) · [EXP-013](../docs/EXP-013.md)

## Graph Execution · v0.8.6

The MORPHIX1 vertex index binds to the graph MLID. Repartitioning allows reuse of the same index when the logical identity is preserved.

[Graph Execution v0.8.6](../spec/GRAPH-EXECUTION.md) · [EXP-014](../docs/EXP-014.md)
