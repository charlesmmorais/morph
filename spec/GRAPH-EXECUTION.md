# Graph Execution · v0.8.6

[Português](GRAPH-EXECUTION.pt-BR.md) · [EXP-014](../docs/EXP-014.md) · [Rust](../src/graph/query/disk.rs)

## Who holds more than 25% of a company in sector 7?

```cypher
MATCH (a:Empresa)-[r:PARTICIPA]->(b:Empresa)
WHERE b.setor = 7 AND r.percentual > 25
RETURN ID(a), ID(b), r.percentual
```

![Reverse traversal](../assets/graph-execution.svg)

In the synthetic network, 200 of 20,000 companies are in sector 7. Starting at these firms allows the reader to follow incoming CSC rows and test 800 stakes. Exactly 400 pass. Traversal direction changes the access order while preserving the meaning of each relationship.

## Reproduce the example

Run Bash from the repository root with new output names. The lab generates a fictional network and prints a JSON receipt. It creates its own index. The next commands demonstrate independent index construction and use.

```bash
set -euo pipefail
cargo build --release --bin morph-storage --example execution_lab
target/release/examples/execution_lab firms.morph > firms.json
cli=target/release/morph-storage
digest=$("$cli" index firms.morph firms.json setor sector.idx)
query="MATCH (a:Empresa)-[r:PARTICIPA]->(b:Empresa) WHERE b.setor = 7 AND r.percentual > 25 RETURN ID(a), ID(b), r.percentual"
"$cli" query firms.morph firms.json "$query" 1 sector.idx "$digest"
"$cli" query firms.morph firms.json "MATCH (a)-[]->(b)-[]->(c) WHERE c.setor=7 RETURN COUNT(*)" 4 sector.idx "$digest"
```

Each CLI invocation opens a new session. Reuse a Rust `DiskSession` to retain verified pages. Keep the graph and index immutable and obtain the receipt and index digest from a trusted source.

```rust
use morph_format::graph::{query::DiskSession, storage::Receipt};

fn lookup(path: &str, receipt: Receipt) -> std::io::Result<()> {
    let mut session = DiskSession::open(path, receipt, 1)?;
    for id in [7, 107] {
        let q = format!("MATCH (a)-[r]->(b) WHERE ID(b)={id} RETURN ID(a), ID(r)");
        let report = session.query(&q)?;
        println!("{} {:?}", report.output.plan, report.output.rows);
    }
    Ok(())
}
```

## Semantics and execution

The disk executor shares the [query parser](GRAPH-QUERY.md), comparisons, grouping, aggregate arithmetic and final sorting with the memory reader. It accepts directed paths, [connected patterns](GRAPH-PERFORMANCE.md), one repeated anonymous edge, predicates, aliases, projections and limits. `PAGERANK` and `LOUVAIN` return an explicit error on disk. These scores require the in-memory engine.

Each worker opens its own [MORPH013](GRAPH-STORAGE.md) cursor. At the first hop, worker $w$ visits segments $j$ satisfying $j\bmod W=w$ with zero-based positions. Later hops can read any segment. Vertex-only queries partition starting positions. Forks follow declaration order. Filters run as each object is bound. Vertices may recur, edge IDs cannot repeat within a match. Workers share a locked result accumulator. Final sorting by alternating IDs restores written pattern order before `LIMIT`.

## Choosing the starting endpoint

Prefer an explicit vertex ID, then the shortest equality list, then a catalog scan. For reversible paths, sample up to eight evenly spaced candidate positions on each side. Let $s$ count candidates, $A$ be the sample and $J_i$ the segments whose owner range covers vertex $i$. Let $p_{ij}$ count the slot pages spanned by the first-hop row and $d_{ij}$ count its edges.

$$
\widehat C=\left\lceil \frac{s}{|A|}\sum_{i\in A}
\left(1+\sum_{j\in J_i}(1+p_{ij}+d_{ij})\right)\right\rceil .
$$

Empty sets cost zero. The smaller score wins. Ties follow written order. `estimated` lists forward and backward scores. The model charges one record lookup per edge. Page reuse, later hops and degree skew can change the actual cost. An interior vertex predicate is checked during traversal.

## Persistent equality index

The optional `MORPHIX1` file indexes one vertex property. Its header contains eight ASCII bytes, 32 graph MLID bytes, a little-endian u16 key length and the UTF-8 key. Each sorted 40-byte record contains the SHA-256 of the scalar serialized by Rust `serde_json`, followed by the vertex ID as big-endian u64. This order supports binary search. The trusted digest covers the entire file.

Text, signed integers and booleans support indexed equality. All candidates are rechecked. A session loads and verifies up to four complete indexes in memory. The CLI accepts one per invocation. One million postings occupy 40 MB before allocator overhead. Index construction reads all vertices. Repartitioning preserves index usability if the MLID is unchanged.

## Cache and limits

Each worker starts with capacity for 64 verified pages of 64 KiB. A table of 2,048 entries remembers the last evicted page number for each remainder modulo 2,048. A miss on that exact page doubles capacity up to 1,024 pages. Collisions can hide reuse. Capacity grows only and expires with the session. LRU lookup scans resident pages.

$$
C_{t+1}=\min(2C_t,1024),\qquad B_{\max}=W\cdot1024\cdot65536.
$$

Growth applies on a recognized revisit. The byte ceiling covers cached payloads for $W$ opened workers. Directories, indexes, paths and results require additional space. One to eight workers are allowed. Limits are eight steps, five million edge inspections, 100,000 matches, 10,000 groups and 16 MiB of serialized rows or unique group keys. Exceeding a budget aborts the query.

`page_reads`, `page_hits` and `bytes_read` cover planning and traversal after opening. `cache_pages` reports capacity per opened worker. `workers` reports the number assigned. `inspected` counts visited adjacency entries and `matched` precedes aggregation. A cache miss may be satisfied by the operating system.
