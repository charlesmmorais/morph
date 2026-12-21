# Graph Analytics · v0.8.2

**English** · [Português](GRAPH-ANALYTICS.pt-BR.md) · [Rust](../src/graph/analytics.rs) · [Tests](../tests/graph_analytics.rs) · [EXP-010](../docs/EXP-010.md)

Call `graph.network()` or `reader.graph().network()` once to build reusable incoming and outgoing adjacency lists over the immutable catalog. Every arc retains its identity. The view borrows the graph and allocates its own adjacency lists independently of [CSR and CSC](DIMENSIONS.md). It changes neither MORPH012 bytes nor the graph MLID. All algorithms use every edge label. Only Dijkstra interprets a property as a weight.

![Minimum hops and minimum cost](../assets/graph-analytics.svg)

## Dijkstra

```rust
use morph_format::graph::*;
fn example() -> std::io::Result<()> {
    let vertices = (1..=4).map(|id| Vertex { id, attrs: Attributes {
        label: "company".into(), properties: vec![],
    }}).collect();
    let arcs = [(1,2,9),(1,3,2),(3,2,0),(2,4,3)];
    let edges = arcs.into_iter().enumerate().map(|(i,(src,dst,w))| Edge {
        id:i as u64+1, src, dst, attrs: Attributes {
            label:"supply".into(), properties:vec![("cost".into(),Value::Integer(w))],
        },
    }).collect();
    let g = Graph::new(vertices,edges)?;
    let net = g.network();
    let p = net.dijkstra(1,4,"cost")?.unwrap();
    assert_eq!(p.cost,5);
    assert_eq!(p.path.vertices,[1,3,2,4]);
    assert!(net.pagerank(0.85,1e-10,200)?.converged);
    assert!(net.circular_edges().is_empty());
    assert_eq!(net.strong_components().len(),4);
    Ok(())
}
```

$$
d_w(s,t)=\min_{P:s\leadsto t}\sum_{e\in P}w_e
$$

The [BFS](GRAPH-INTELLIGENCE.md) path costs 9 + 3 = 12. Dijkstra finds 2 + 0 + 3 = 5 in three hops. Every arc must carry a nonnegative i64 under the requested nonempty key, even outside the reachable region. Missing, negative and mistyped values return errors. The sum uses u128. The heap breaks ties by vertex ID, arcs follow edge ID and equal costs retain the first predecessor. Unknown vertices are errors. Unreachable targets yield None.

## PageRank

$$
r'_v=\frac{1-\alpha+\alpha\sum_{u:d_u^+=0}r_u}{n}
+\alpha\sum_{u\to v}\frac{r_u}{d_u^+}
$$

Start uniformly. Each outgoing arc gets an equal share, including loops and parallel edges. Redistribute sink mass uniformly. Supply $0\le\alpha<1$, positive finite tolerance and 1–10,000 iterations. Check `converged` and the residual $\sum_v|r'_v-r_v|$. Scores follow vertex ID order. Empty input returns no scores. On a two-node chain with damping 0.85 the scores are 1/2.85 and 1.85/2.85.

## Brandes

$$
B(v)=\sum_{s\ne v}\sum_{t\notin\{s,v\},\ \sigma_{st}>0}\frac{\sigma_{st}(v)}{\sigma_{st}}
$$

`betweenness()` returns raw directed scores over ordered pairs. Count unweighted shortest paths, excluding endpoints. Parallel edges distinguish paths. With two arcs from 1 to 2 and one from 1 to 3, followed by one arc from each to 4, the contributions to 2 and 3 are 2/3 and 1/3. Logarithmic counts avoid overflowing path counts. Ratios use floating point. This all-source algorithm may be expensive on large networks.

## Circular relationships

$$
(u,v)\in E_{cycle}\iff v\leadsto u\iff SCC(u)=SCC(v)
$$

`strong_components()` uses iterative Kosaraju passes on the graph and its transpose. Members reach each other in both directions. `circular_edges()` returns sorted IDs of all arcs internal to one strong component. A return path closes a cycle, including a zero-hop return for loops. This identifies participating edges without enumerating every cycle.

## Louvain

Project each non-loop arc onto an undirected edge of unit weight. Parallel and reciprocal arcs accumulate. Let $A$ be the symmetric weight matrix, $k_i$ its row sum, $M=\sum_i k_i$ twice the undirected weight and $K_c$ the volume of community $c$. Resolution is 1.

$$
Q=\sum_c\left(\frac{\sum_{i,j\in c}A_{ij}}{M}-\left(\frac{K_c}{M}\right)^2\right)
$$

$$
S(i,c)=M\sum_{j\in c, j\ne i} A_{ij}-k_iK_c
$$

Start each level with singleton groups. Visit vertices in ID order at the first level. Temporarily subtract the vertex degree from its community. Compare its original community and neighboring groups by integer score $S$. Move only on strict improvement. Keep ties with the original group, otherwise prefer the first best group in sorted label order. Contract stable groups in first-member order and retain internal weight on the diagonal. Repeat until no contraction occurs. The 1–1,024 pass budget spans all levels. A capped result may be provisional. With no eligible arcs, return singletons and zero modularity. This heuristic can merge meaningful small groups.

## Structural signals

`patterns()` reports self-loop IDs, repeated ordered pairs with counts, reciprocal pairs once and vertices above a degree threshold. Use incoming plus outgoing multiplicity, counting loops twice. For sorted degrees indexed from zero, use $Q_p=d_{\lfloor p(n-1)\rfloor}$. Empty data has threshold zero.

$$
d_v>Q_{0.75}+1.5(Q_{0.75}-Q_{0.25})
$$

A star with eight leaves has threshold 1. Its center has degree 8. A legitimate supplier can have this structure. Neither a high score nor a circular relationship establishes wrongdoing.

## Scale

The view requires $O(n+m)$ space and binary searches for endpoints at construction. Each PageRank pass and the SCC search take $O(n+m)$. Sorting circular edge IDs adds $O(m\log(m+1))$. Brandes takes $O(n(n+m))$. Dijkstra uses a binary heap with stale entries and costs $O((n+m)\log(m+2))$ after checking weights. Louvain uses ordered maps, and its runtime depends on levels and passes. No data is written.
