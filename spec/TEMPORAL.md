# Memory Temporal v0.5.1

**English** · [Português](TEMPORAL.pt-BR.md) · [Rust API](../src/temporal.rs) · [Tests](../tests/temporal.rs)

## A correction can change the answer for yesterday

Generation 1 records a value of 100 for key 7 in table 42 from day 1 onward. In generation 2 the producer corrects the value to 120 effective on day 10. A reader can still reconstruct the answer available before the correction.

![Day 12 was recorded as 100 in G1 and 120 in G2](../assets/temporal.svg)

| Valid day | Known at G1 | Known at G2 | Reason |
|---|---:|---:|---|
| 0 | absent | absent | Before the first fact |
| 9 | 100 | 100 | Same amount, different interval end |
| 10 | 100 | 120 | First day of the correction |
| 12 | 100 | 120 | Both answers remain reproducible |

Open the [interactive timeline](../examples/temporal.html) locally after downloading the HTML. Its slider covers days 0–18. The bilingual simulation compares amounts using the example data. The [Rust example](../examples/temporal.rs) creates a real history, reopens it and compares complete rows. Choose a fresh file name.

```sh
cargo test --test temporal
cargo run --example temporal -- correction.morph
```

## Two time axes

Transaction time is the exact, one-based generation in one verified [MORPH008 history](MEMORY.md). It orders commits without assigning calendar dates. Valid time is an application-defined signed I64 tick. All bounds and queries must use the same unit and epoch. The caller supplies field IDs and units. No clock, sidecar index or new file signature is required.

For object $o$, generation $g$ and valid tick $t$, select rows from the snapshot table $T_g(o)$.

$$
V(o,g,t)=\{r\in T_g(o)\mid r.from\le t\land(r.until=\mathrm{NULL}\lor t<r.until)\}.
$$

Use a non-nullable I64 key and two distinct additional I64 field IDs. The start must be non-nullable. A null end means open-ended. Adjacent intervals and gaps are allowed. Reject reversed or empty periods, duplicate starts and any overlap for the same key, even outside the requested tick. Grouping or ordering physical rows differently does not affect the keyed view.

The writer uses ordinary Memory commits. To correct an interval, submit the complete revised table with the old and new periods split at the boundary. Temporal rules are checked at query time. A generic table commit does not validate this convention.

## Rust operations

| Operation | Contract |
|---|---|
| `h.as_of(g)` | Resolve an exact snapshot. Read the table with `h.read(h.as_of(g)?.id, object)?`. Unknown generations return NotFound. |
| `h.valid_as_of(object, key, validity, point)` | Select a table by generation and valid time, retaining full rows ordered by key. Missing objects return NotFound. |
| `h.diff(object, key, g1, g2)` | Compare two ordinary tables. Duplicate keys are ambiguous and rejected. |
| `h.diff_at(object, key, validity, p1, p2)` | Compare two temporal views. Hold one axis fixed or vary both. |

AS OF and DIFF are Rust operations. There is no SQL parser. Point contains generation and valid_at. Validity identifies from and until by field ID, independent of column position. In the example the key is field 1 and the bounds are fields 3 and 4.

For row maps A and B with key sets $K_A$ and $K_B$, the result is sorted by ascending signed key.

$$
I=K_B\setminus K_A,\quad D=K_A\setminus K_B,\quad U=\{k\in K_A\cap K_B\mid A[k]\ne B[k]\}.
$$

Insertions have only after, deletions only before, updates both. Unchanged rows are omitted. Compare every cell including the bounds and exact floating-point bits. On day 9 the revised end alone triggers an update. A key change yields a deletion plus an insertion. Reversing the points swaps before and after.

DIFF requires identical schemas, including order, when both objects exist. A missing object on one side acts as an empty table. Absence on both sides returns NotFound. An existing empty table and an absent object therefore yield zero row changes. Inspect snapshot descriptors to distinguish object lifecycle events.

Each query decodes the full selected tables. Indexing $n$ fixed-width rows takes $O(n\log n)$ time and $O(n)$ auxiliary space, plus decoded data and output. The prototype has no persistent temporal index, wall-clock transaction lookup or graph traversal. The existing Memory limits apply.

## MORPH009

[Memory Branches v0.5.2](BRANCHES.md) adds named branches in MORPH009. A fork shares an existing snapshot’s table segments. MORPH008 histories remain linear. Use branch_as_of to resolve a branch at a global generation before selecting records.
