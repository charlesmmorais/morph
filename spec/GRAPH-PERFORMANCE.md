# Graph Performance · v0.8.4

[Português](GRAPH-PERFORMANCE.pt-BR.md) · [EXP-012](../docs/EXP-012.md) · [Rust](../src/graph/query/performance.rs)

## Which companies share an investor?

```cypher
MATCH (a:Empresa)-[r:PARTICIPA]->(b),
      (a)-[s:PARTICIPA]->(c)
WHERE a.nome = 'Aurora'
RETURN b.nome, c.nome, EDGES()
```

![Shared vertex](../assets/shared-investor.svg)

```sh
cargo run --release --bin morph-query -- --index nome --workers 4 --demo "MATCH (a:Empresa)-[r:PARTICIPA]->(b), (a)-[s:PARTICIPA]->(c) WHERE a.nome = 'Aurora' RETURN b.nome, c.nome, EDGES()"
```

The first path introduces aliases. Each comma starts a fixed path from an existing vertex alias in parentheses. Every new edge and endpoint needs a fresh alias if named. The eight-edge ceiling and the prohibition on reusing an edge ID apply across the statement. Vertices may repeat. Disconnected products, arbitrary joins and variable-length joins are unsupported.

The two ordered rows are `["Boreal","Cais",[10,11]]` and `["Cais","Boreal",[11,10]]`. `EDGES()` follows declaration order and `LENGTH()` counts all bound edges. `PATH()` is rejected for comma-separated patterns because a fork has no single walk. Parallel stakes can yield the same investee twice. For a fork with two identical outgoing patterns and no additional filters the number of ordered pairs is

$$
N=\sum_{v\in V} d^+(v)\bigl(d^+(v)-1\bigr).
$$

## Reusing work

```rust
use morph_format::graph::{Reader, query::Session};

fn count(reader: &Reader) -> std::io::Result<()> {
    let mut session = Session::new(reader);
    session.index_vertex("bucket")?;
    session.workers(4)?;
    for group in [7, 42] {
        let q = format!("MATCH (a)-[]->(b) WHERE a.bucket = {group} RETURN COUNT(*)");
        let out = session.query(&q)?;
        println!("{} {} {:?}", out.plan, out.inspected, out.rows);
    }
    Ok(())
}
```

A session borrows one immutable reader. Up to 16 property names map typed values to ordered lists of vertex positions. Equality on text, booleans and signed integers can use a list. Missing keys yield zero candidates. Nulls, references, decimal literals, ranges and edge properties use ordinary evaluation. The executor rechecks every predicate. CLI indexes last one invocation. Use the Rust session to amortize construction across queries.

## How the planner chooses a starting point

For each endpoint, prefer an explicit ID, then the shortest applicable posting list, then the whole vertex set. A fork follows declaration order. A single fixed ID takes precedence on reversible paths. For indexed alternatives, let $s$ be the seed count, $h$ the number of declared steps, $t$ the number of missing adjacency directions, $n=|V|$ and $m=|E|$.

$$
\widehat C=s\left(1+h\left\lceil\frac{m}{\max(1,n)}\right\rceil\right)+t(n+m).
$$

The plan reports forward/backward scores. Lower wins, with ties resolved by alignment with the stored direction. Without applicable property indexes the [v0.8.3 rule](GRAPH-QUERY.md) remains. This estimate uses mean degree and treats repetition as one declared step. Hubs, correlations and branching can make the estimate inaccurate. It does not predict elapsed time.

## Parallel work and budgets

The default is one worker. Up to 16 scoped threads split contiguous ranges of starting positions. A single candidate uses one worker even when four are requested. Workers share immutable indexes, an atomic inspection counter and a locked result accumulator. Filtering precedes the lock. High match rates can cause contention. Final sorting restores deterministic order.

The default inspection budget is five million. `session.inspection_budget(10_000_000)?` opts into the maximum. The 100,000-match and 10,000-group limits remain global. The 16 MiB accounting now covers serialized raw rows or unique group keys, excluding aggregate state. Memory use can exceed this amount.

`Graph::in_memory` validates up to one million vertices and ten million edges with a reusable record buffer. The [MORPH012](DIMENSIONS.md) file limits remain in force, including the 64 MiB canonical payload. Oversized graphs cannot be encoded or assigned a canonical MLID by this profile. Query indexes never enter the file.

## Graph Storage · v0.8.5

Large ordered streams can use `storage::create` for persistence. The segmented reader exposes point and adjacency lookups. Query sessions remain bound to `Reader`.

[Graph Storage v0.8.5](../spec/GRAPH-STORAGE.md) · [EXP-013](../docs/EXP-013.md)
