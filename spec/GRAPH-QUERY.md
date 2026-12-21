# Graph Query · v0.8.3

[Português](GRAPH-QUERY.pt-BR.md) · Experimental · [Reproduce EXP-011](../docs/EXP-011.md)

## Who owns more than 25% of another company?

Each arrow runs from shareholder to investee. The example uses fictional companies and whole percentage points. A stake of exactly 25 fails the strict comparison.

![Direct ownership above 25%](../assets/graph-query.svg)

```cypher
MATCH (a:Empresa)-[r:PARTICIPA]->(b:Empresa)
WHERE r.percentual > 25
RETURN a.nome, b.nome, r.percentual
```

```sh
cargo build --release
target/release/morph-query --demo "MATCH (a:Empresa)-[r:PARTICIPA]->(b:Empresa) WHERE r.percentual > 25 RETURN a.nome, b.nome, r.percentual"
target/release/morph-query FILE MLID_HEX "MATCH (a) RETURN LABEL(a), COUNT(*)"
```

On Windows use `.\target\release\morph-query.exe`. Replace `FILE` with a standalone MORPH012 graph and `MLID_HEX` with its expected 64 hexadecimal digits from a trusted source. A mismatched ID fails at open. The CLI adds `mlid` to the JSON result of Rust's `reader.query(text)?`.

## Language contract

This read-only dialect borrows Cypher notation. It supports a single pattern per statement. Full Cypher and GQL compatibility, joins, updates, `OR` and `ORDER BY` are outside this version.

```text
MATCH pattern [WHERE predicate [AND predicate ...]]
RETURN item [AS name] [, item [AS name] ...] [LIMIT n]
```

- A single vertex or up to eight directed steps. Mix arrows as in `(a)-[r]->(b)<-[s]-(c)`. Labels and aliases are optional. Bind each alias once. Names start with a letter or underscore and may then include digits. Only keywords and functions ignore case.
- Alternatively use one anonymous repeated edge, e.g. `(a)-[:PARTICIPA*1..3]->(b)` or `(a)<-[*2]-(b)`. Bounds are inclusive, from 1 to 8. The edge label applies at every step. Vertex labels constrain only the endpoints.
- Compare an expression to a literal with `= != <> < <= > >=`. Use integers, finite decimals, booleans or text in single quotes, doubling internal quotes. Incompatible values and nulls fail comparisons. Use `IS NULL` or `IS NOT NULL`. Missing and explicit null properties both yield JSON null in this view.
- Project `a.nome`, `ID(a)` or `LABEL(a)` on vertices or edges. `PATH()` and `EDGES()` return vertex and edge IDs in written order. `LENGTH()` counts edges.

## Trails and multiplicity

For an outgoing step let $D_i(e)=(src(e),dst(e))$. Swap the pair for an incoming step. Let $P$ combine all labels and predicates. For each requested length, enumerate

$$
T_k=\{t=(v_0,e_1,v_1,\ldots,e_k,v_k)\mid P(t),\ \forall i\in[1,k]\ D_i(e_i)=(v_{i-1},v_i),\ |\{e_1,\ldots,e_k\}|=k\}.
$$

Vertices can recur. An edge ID can occur only once per trail. Parallel edges give separate matches even when projection hides their IDs. A vertex scan uses $k=0$.

```cypher
MATCH (a)-[:PARTICIPA*1..3]->(b)
WHERE ID(a) = 1 AND ID(b) = 4
RETURN PATH(), EDGES(), LENGTH()
```

The demo returns `[1,2,3,4]` before `[1,3,4]`. Rows sort lexicographically by alternating vertex and edge IDs in pattern order. `LIMIT 1` therefore gives no shortest-path guarantee.

## Groups and whole-graph scores

```cypher
MATCH (a)-[r]->(b)
RETURN a.nome, COUNT(*) AS n, SUM(r.percentual), AVG(r.percentual)

MATCH (a:Empresa) WHERE PAGERANK(a) > 0.1
RETURN a.nome, PAGERANK(a) AS score, LOUVAIN(a) AS community
```

Run each statement separately. All nonaggregate columns form the group key, sorted by its serialized JSON array. For group $g$, let $X_g$ be the multiset of non-null values of expression $x$.

$$
\mathrm{COUNT}(*)=|g|,\quad \mathrm{COUNT}(x)=|X_g|,\quad
\mathrm{AVG}(x)=\frac{\sum_{y\in X_g}y}{|X_g|}\quad (|X_g|>0).
$$

`MIN MAX SUM AVG` require signed 64-bit integer inputs after skipping nulls. The sum uses 128 bits internally and `SUM` fails on 64-bit overflow. The mean uses floating point. Empty global input gives zero counts and null numeric aggregates. Empty grouped input yields no rows.

[Graph Analytics](GRAPH-ANALYTICS.md) runs each requested vertex algorithm once on the full graph before filtering. PageRank uses damping 0.85, tolerance $10^{-10}$ and 200 iterations at most. Louvain uses a limit of 100 and identifies each community by its smallest vertex ID. Failure to converge aborts the query.

## Execution and limits

An equality `ID(a) = 1` on a single endpoint selects that starting vertex by binary search. Otherwise choose the direction that aligns more arrows with the stored index. Ties and EdgeList follow written order. With both endpoints fixed, look up the chosen start. Build missing adjacency directions in memory and restore pattern order before evaluating predicates.

Each requested depth repeats the search. For prefixes $p$ expanded at depth target $k$, the inspection count sums the degree in the next traversal direction.

$$
I=\sum_{k=L}^{U}\sum_{p\in A_k}\deg_{d(p)}(\mathrm{last}(p)).
$$

`inspected` counts adjacency entries before edge filtering. It excludes index construction, vertex scans, analytics and sorting. `matched` counts trails after filtering and before grouping. `columns` names the positional values in `rows`. `plan` describes traversal. `truncated` marks rows removed by the final limit.

Queries allow 16,384 UTF-8 bytes, 32 predicates and 32 columns. Execution fails above 5,000,000 inspections, 100,000 matches, 10,000 groups or 16 MiB of accounted serialized data (rows or group keys plus first values). Total RAM may exceed this budget. `LIMIT` accepts 0 through 10,000 and defaults to 10,000. It applies after sorting and cannot prevent a budget error.

## Graph Performance · v0.8.4

The single-pattern restriction above describes v0.8.3. From v0.8.4 a comma can introduce a fixed path rooted at a previously named vertex. Grouped queries now charge unique serialized keys against the byte budget.

[Graph Performance v0.8.4](../spec/GRAPH-PERFORMANCE.md) · [EXP-012](../docs/EXP-012.md)

## Graph Execution · v0.8.6

The disk executor accepts the bounded pattern language and aggregates. Global PageRank and Louvain scores require the memory reader.

[Graph Execution v0.8.6](../spec/GRAPH-EXECUTION.md) · [EXP-014](../docs/EXP-014.md)
