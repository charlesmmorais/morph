# Horizon Intelligence · v0.6.1

**English** · [Português](INTELLIGENCE.pt-BR.md) · [Implementation](../src/horizon/intelligence.rs) · [Tests](../tests/intelligence.rs) · [EXP-006](../docs/EXP-006.md)

A remote query pays for both transferred bytes and round trips. A second query may need exactly the same pages. This opt-in planner changes which ranges the reader requests while preserving [MORPH011](HORIZON.md), the writer, the index ID and the original `Reader::scan`. Decisions use bounds and explicit limits. There is no trained model or automatic tuning.

![Filter and projection by group](../assets/intelligence.svg)

## Query contract

Given an open reader for the [example](../examples/intelligence_lab.rs), repeat the query on the same session to reuse pages.

```rust
use morph_format::horizon::{Between, Filter, Options, RangeSource, Reader};
fn query<S: RangeSource>(reader: Reader<S>) -> std::io::Result<()> {
    let mut q = reader.intelligence(Options {
        cache_bytes: 1 << 20, max_gap: Some(2304), parallelism: 4
    })?;
    let test = |field, min, max| Filter::Between(Between { field, min, max });
    let filter = Filter::And(vec![
        test(1, 256, 767),
        Filter::Or(vec![test(3, 0, 0), test(3, 3, 3)])
    ]);
    for expected in [4, 0] {
        let m = q.scan(0..1024, &[4, 5], Some(&filter), |batch| {
            assert_eq!(batch.rows.len(), 128);
            Ok(())
        })?;
        assert_eq!(m.requests, expected);
        assert_eq!(m.selectivity(), Some(0.25));
    }
    Ok(())
}
```

Row windows are half-open. Empty projections select all fields. Otherwise supply unique field IDs in any order. Output follows schema order and original row order. Each matching group emits one nonempty batch. Errors stop the scan. Previously emitted batches and previously verified cache entries may survive a later failure. Consumers needing atomic results must stage their output.

## Safe pruning

A leaf tests a closed I64 interval. Null evaluates to false. Reject unknown fields, reversed intervals, empty operators, trees deeper than 16 levels (root at 1) or larger than 128 nodes. For group $g$ and field $j$, $D$ indicates at least one non-null value.

$$
P_g(j,[a,b])=D_{gj}\land (\min_{gj}\le b)\land(\max_{gj}\ge a)
$$

$$
P_g(\mathrm{AND})=\bigwedge_i P_g(i)\qquad P_g(\mathrm{OR})=\bigvee_i P_g(i)
$$

A true row implies a possible group by induction over the tree. The converse can fail when two columns match on different rows. Drop impossible branches, fetch the remaining predicate fields once, evaluate rows exactly, then fetch missing output fields only if a row survives. This assumes a trusted index with truthful bounds. Skipped pages are outside this integrity check.

## Planning and limits

- Each session owns its encoded LRU, keyed by page offset within one immutable index. Default 8 MiB, maximum 64 MiB and 4,096 pages. Zero disables it. Oversized pages bypass it. Verify and decode before insertion and again on hits. `clear_cache()` drops entries and `into_reader()` ends the session. A fully cached scan does not probe for a new ETag. Reopen with new trusted metadata to change revisions.
- In each group and phase, visit misses in physical order. Merge if the next gap fits `max_gap` and the resulting range is at most 8 MiB. `None` disables merging, `Some(0)` joins neighbors by default. A positive limit up to 8 MiB applies per gap. Discard gap bytes without caching or interpreting them.
- Dispatch 1–8 ranges per wave, default 1. [HTTP](../src/horizon/source.rs) runs independent requests concurrently with the same strong ETag. Seekable files execute sequentially. Groups and phases remain ordered. Wave payload is bounded by $8p$ MiB for width $p$. Decoded columns, results, cache bookkeeping and TLS buffers are separate.

## Metrics

$$
s=\frac{N_{out}}{N_{window}},\quad h=\frac{H}{H+M},\quad B=\sum_{i\in M_{pages}} b_i+\sum_k g_k
$$

Selectivity uses the entire requested window, including pruned groups. An empty window gives `None`. Hit ratio uses cache hits and misses and is undefined without lookups. Reuse within a group does not count as another lookup. Read bytes include missed pages and gaps, excluding opening metadata and transport overhead. `peak_wave_bytes` is the largest sum of range lengths in one wave. `cache_bytes` counts retained payload at scan end.
