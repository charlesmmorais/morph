# Graph Intelligence · v0.8.1

**English** · [Português](GRAPH-INTELLIGENCE.pt-BR.md) · [Rust](../src/graph/intelligence.rs) · [Tests](../tests/graph_intelligence.rs) · [EXP-009](../docs/EXP-009.md)

A service can reach a dependency in four hops even when the dependency has no path back. Use directed reachability to answer that question. Ignore direction to find disconnected groups. Estimate communities to explore denser connections inside a component. These are three different questions about the same [native graph](DIMENSIONS.md).

![Seven vertices and a shortest directed path](../assets/graph-intelligence.svg)

## Reproduce the diagram

```rust
use morph_format::graph::*;

fn example() -> std::io::Result<()> {
    let attrs = || Attributes { label: "x".into(), properties: vec![] };
    let vertices = (1..=7).map(|id| Vertex { id, attrs: attrs() }).collect();
    let pairs = [(1,3),(1,2),(2,3),(3,1),(3,6),(4,5),(4,6),(5,6),(6,4)];
    let edges = pairs.into_iter().enumerate().map(|(i,(src,dst))|
        Edge { id:i as u64+1, src, dst, attrs:attrs() }).collect();
    let graph = Graph::new(vertices,edges)?;
    let mut a = Reader::build(graph,Layout::Csr).analytics();
    assert_eq!(a.bfs(1,Direction::Out)?, [1,3,2,6,4,5]);
    assert_eq!(a.dfs(1,Direction::Out)?, [1,3,6,4,5,2]);
    let path = a.shortest_path(1,5)?.unwrap();
    assert_eq!(path.vertices, [1,3,6,4,5]);
    assert_eq!(path.edges, [1,5,9,6]);
    assert!(a.shortest_path(5,1)?.is_none());
    assert!(a.has_cycle());
    assert_eq!(a.weak_components().len(), 2);
    assert_eq!(a.degrees()[2].centrality, 0.5);
    let c = a.communities(10)?;
    assert!(c.converged);
    assert_eq!(c.groups, [vec![1,2,3],vec![4,5,6],vec![7]]);
    Ok(())
}
```

## Traversal and paths

`Reader::analytics` consumes a verified reader, preserving its sorted vertex and edge catalogs. Both searches are iterative. BFS queues vertices at discovery. DFS marks them when popped and pushes edges in reverse ID order. Each emits a vertex once. `Direction::In` follows edges backwards. Ascending edge IDs break ties and preserve deterministic results across layouts.

$$
d(s,t)=\min_{P:s\leadsto t}|E(P)|,\qquad d(s,s)=0
$$

`shortest_path` uses outgoing BFS. It returns the first minimum-hop path with vertex and edge IDs, including the exact parallel edge. Unknown IDs return an error. Unreachable targets return `None`. The start equals the target for a zero-edge path. Edge properties never supply weights.

## Cycles and components

`has_cycle` implements Kahn’s algorithm. Remove vertices with zero incoming degree, decrementing the target degree once per outgoing edge. A nonempty remainder implies a directed cycle. A loop suffices. Two parallel edges in the same direction alone do not create a cycle. `weak_components` traverses both directions, including isolated vertices. It returns groups ordered by smallest ID, with members sorted.

$$
\operatorname{cycle}(G)\iff n_{removed}<|V|,\qquad G_w=(V,E\cup E^{-1})
$$

## Centrality and community estimates

`degrees` returns raw incoming and outgoing counts in vertex order. A loop contributes one to each and parallel edges count individually. Normalized degree centrality uses distinct neighbors in either direction, excluding the vertex itself. For vertex 3 the neighbors are 1, 2 and 6, yielding 3/6. Empty graphs have no records and singletons score zero.

$$
C_D(v)=\frac{|(N^+(v)\cup N^-(v))\setminus\{v\}|}{\max(1,|V|-1)}
$$

`communities(limit)` starts each vertex with its own ID as label. Visit vertices in ascending ID order, updating immediately. Each non-loop incident edge votes for the other endpoint’s current label. Here $m_{ij}$ counts edges from $i$ to $j$.

$$
V_i(\ell)=\sum_{j\ne i}(m_{ij}+m_{ji})\,\mathbf{1}[L_j=\ell]
$$

Retain the current label on a tie for first. Otherwise choose the smallest winning label. Isolates keep their labels. Every change strictly increases the number of agreeing non-loop edges. Stop on a pass with no changes or after the requested 1–1,024 passes. Inspect `converged` before interpreting a capped run. Groups are ordered by final label. Results depend on IDs, parallel edges and update order. They can collapse into a single group and cannot establish intent or wrongdoing.

## Two directions, one portable file

![Memory indexes and output layout](../assets/graph-indexes.svg)

The session moves existing offsets and slots without copying. It builds a missing index on first access, or explicitly with `prepare`. Count edges per endpoint, prefix-sum the counts, then fill slots in edge ID order. Each direction uses $4(n+1+m)$ payload bytes. `index_bytes` excludes the graph, allocator overhead and temporary buffers. Once built, indexes remain until the session ends.

Each neighborhood lookup counts once, including empty neighborhoods and internal algorithm calls. Preparing an index does not count. Let $o,i$ be the saturating u64 outgoing and incoming counters and $h$ a margin in lookups.

$$
L'=\begin{cases}
\mathrm{CSR}&o>i+h\\
\mathrm{CSC}&i>o+h\\
L&\text{otherwise}
\end{cases}
$$

`reset_workload` starts a new window without dropping indexes. `into_adapted(h)` returns a standard MORPH012 reader, keeping the current layout at the boundary or on ties. Call `encode` to obtain bytes. The application decides whether to publish. This frequency rule assumes similar lookup costs. It ignores degree skew, future demand and conversion cost. Both directions coexist only in memory. The logical graph and MLID stay fixed.

## Cost and scope

Sparse u64 IDs use binary search in the catalog. Building an index or making a full traversal costs $O(n+m\log(n+1))$ for nonempty graphs. Component sorting adds up to $O(n\log(n+1))$. Each label pass also uses ordered vote maps with at most $n$ labels. Working space is $O(n+m)$ including the two indexes and the iterative DFS stack. The original v0.8.1 API excludes weighted paths, strong components, a query language and out-of-core execution.

## Graph Analytics · v0.8.2

[Graph Analytics v0.8.2](GRAPH-ANALYTICS.md) adds PageRank, weighted paths with Dijkstra, Brandes betweenness, strong components, circular edges, Louvain communities and structural signals. The read-only view preserves MORPH012. [EXP-010](../docs/EXP-010.md) compares Louvain and label propagation on 60 fictional companies. Both recovered all six groups with one external link per company. As links increased, modularity and agreement with known groups diverged.
