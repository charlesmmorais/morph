# Dimensions · v0.8.0 · MORPH012

**English** · [Português](DIMENSIONS.pt-BR.md) · [Graph model](GRAPH.md) · [Rust](../src/graph/mod.rs) · [Tests](../tests/graph.rs) · [EXP-008](../docs/EXP-008.md)

A dependency graph answers two different questions. Which components does this service need? Which services depend on this component? Store one directed edge per dependency. CSR indexes the first question by source and CSC indexes the second by destination. EdgeList scans every edge in either direction. All three formats preserve the same logical records.

![Parallel edges, a loop and an isolated vertex](../assets/dimensions.svg)

## Rust

```rust
use morph_format::{graph::*, identity};

fn example() -> std::io::Result<()> {
    let attrs = |name: &str| Attributes { label: name.into(), properties: vec![] };
    let graph = Graph::new(vec![
        Vertex { id: 20, attrs: attrs("component") },
        Vertex { id: 10, attrs: attrs("service") },
    ], vec![Edge { id: 7, src: 10, dst: 20, attrs: Attributes {
        label: "requires".into(),
        properties: vec![("optional".into(), Value::Bool(false))],
    }}])?;
    let mlid = identity::logical_id(&graph)?;
    let bytes = Reader::build(graph, Layout::Csr).encode()?;
    let r = Reader::open(&bytes, mlid)?;
    let ids: Vec<_> = r.incident(10, Direction::Out)?.map(|e| e.dst).collect();
    assert_eq!(ids, [20]);
    let reversed_index = Reader::build(r.graph().clone(), Layout::Csc);
    assert_eq!(reversed_index.incident(20, Direction::In)?.count(), 1);
    assert_eq!(identity::logical_id(reversed_index.graph())?, mlid);
    Ok(())
}
```

## Contract

The experimental graph profile uses ID 2 and canonical version 1. [Section 3 of Graph](GRAPH.md#3-canonical-bytes) defines the canonical stream $C$ and all property tags. Graph::new sorts input by ID and property keys by unsigned UTF-8 bytes. Decoders require canonical order on disk. IDs are positive u64, unique within each record kind. Reject duplicate keys, unknown endpoints, empty labels or keys, zero references and noncanonical encodings. Null differs from a missing property. Renumbering changes identity.

| Order | Encoding | Meaning |
|---|---|---|
| 1 | 8 ASCII | `MORPH012` |
| 2 | u8 | 0 EdgeList · 1 CSR · 2 CSC |
| 3 | u32 LE | Length of C in bytes |
| 4 | C | Sorted vertex and edge catalogs |
| 5 | u32 LE × (n+1) | Offsets, indexed layouts only |
| 6 | u32 LE × m | Edge positions, indexed layouts only |
| 7 | 32 bytes | Graph MLID |

No padding or trailing data. The file keeps one canonical edge catalog even when indexed. A slot addresses a zero-based catalog position, resolving both endpoints, ID, label and properties without duplicating the record. The full file has its own MPID. Pass an independently trusted MLID to `Reader::open`. The embedded ID alone cannot authenticate a file or pin its physical layout.

$$
F_{list}=45+|C|,\qquad F_{CSR}=F_{CSC}=F_{list}+4(n+1+m)
$$

## Index invariants

For $n$ vertices and $m$ edges let $v_i$ be the vertex of rank $i$, $O$ the offsets, $S$ the slots and $E$ the edge catalog. Owner means source in CSR and destination in CSC.

$$
0=O_0\le O_1\le\cdots\le O_n=m,\quad d_i=O_{i+1}-O_i
$$

$$
O_i\le j<O_{i+1}\implies 0\le S_j<m\ \land\ \operatorname{owner}(E_{S_j})=v_i
$$

Slots strictly increase within each neighborhood. A repeated position within one neighborhood violates order. Repetition across neighborhoods violates unique ownership. Thus $m$ valid slots cover every edge exactly once. Equal offsets identify an empty neighborhood. An unknown vertex is an error. Loops appear once per direction. Parallel edges keep separate IDs.

$$
T_{indexed}=O(\log(n+1)+d_i),\quad T_{scan}=O(\log(n+1)+m)
$$

These bounds apply after opening. Index construction sorts slots by owner and edge position in $O(m\log(m+1)+n)$ time. Opening validates every record and index, including binary searches for endpoints. The opposite direction scans the catalog. This is an in-memory reader. Limits are 64 MiB for C, one million vertices, four million edges, 1,024 properties per record and 65,535 bytes per string, applied together. Decoded objects and validation buffers can use substantially more RAM.

## History and references

![Publication and a dangling reference](../assets/graph-history.svg)

[GraphStore](../src/graph/history.rs) manages graph-only linear [Memory](MEMORY.md) histories. Each MORPH008 object holds a one-row MORPH002 envelope with two non-null Bytes fields in one group, 1 `graph_mlid` and 2 `MORPH012`. The second field is a full native graph file. The outer table MLID identifies the envelope. Read the inner logical ID with `identity::logical_id(reader.graph())`. Changing layout changes the envelope and snapshot while preserving graph identity. The envelope payload is limited to 16 MiB including both field tags, lengths and the 32-byte ID. History is limited to 64 MiB.

$$
\forall o\in M_s,\quad \operatorname{refs}(G_o)\subseteq\operatorname{dom}(M_s)
$$

Standalone references are positive IDs with no implied resolution. GraphStore checks the complete proposed ID set, including unchanged graphs, before committing. Cycles are valid because references store IDs. Use a visited set when following them. A stale head, reused deleted ID or dangling target must fail. Read by exact MSID with `read_at`. Strict reopen checks every snapshot. After interruption use `History::recover` on a copy, verify the expected prefix and head, then validate recovered graphs before adoption.

The v0.8.0 reader offers one-hop iterators. Mixed manifests, graph branches, and tensor storage remain outside this profile.

## Graph Intelligence · v0.8.1

[Graph Intelligence v0.8.1](GRAPH-INTELLIGENCE.md) adds BFS, DFS, minimum-hop paths, directed cycle detection, weak components, degree centrality and community estimates by label propagation. [EXP-009](../docs/EXP-009.md) tested **2,000,000 edges and 32,768 vertices** in memory. The session can hold CSR and CSC together. It uses observed lookups to select a single layout for a compatible MORPH012 file.

## Graph Query · v0.8.3

The v0.8.3 reader adds declarative traversal over existing MORPH012 files. Temporary indexes exist only during execution.

[Graph Query v0.8.3](../spec/GRAPH-QUERY.md) · [EXP-011](../docs/EXP-011.md)

## Graph Performance · v0.8.4

The separate in-memory constructor validates up to ten million edges. Canonical serialization still enforces the 64 MiB cap.

[Graph Performance v0.8.4](../spec/GRAPH-PERFORMANCE.md) · [EXP-012](../docs/EXP-012.md)

## Graph Storage · v0.8.5

MORPH012 retains its limits. `morph-storage convert` opens an existing file with a trusted MLID and emits a new MORPH013 file with a separate receipt.

[Graph Storage v0.8.5](../spec/GRAPH-STORAGE.md) · [EXP-013](../docs/EXP-013.md)
