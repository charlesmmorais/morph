# Evolution · v0.7.0 · MORPH002

**English** · [Português](EVOLUTION.pt-BR.md) · [Rust](../src/evolution.rs) · [Tests](../tests/evolution.rs) · [EXP-007](../docs/EXP-007.md)

A table can start with full-record reads and later serve reports that need only two fields. Evolution observes projections and selects a layout when the caller invokes `evolve`. A single rare query may save bytes yet fail to repay conversion. The original stays immutable.

![One group becomes three pairs](../assets/evolution.svg)

## Observation and candidates

Create one `Trace` per table and observation window. `Trace::project` records a successful [Structure](STRUCTURE.md) projection. Alternatively, import positive counts with `record`. Use stable field IDs, in any order. An empty list means all fields. Each distinct sorted ID list has a checked u32 count. At most 1,024 lists of up to 256 IDs are accepted. Zero IDs and duplicates are invalid. Imported IDs are checked against the schema during planning. Keep windows separate when workloads change.

For each field $i$, its signature lists the observed projections that request it. Equal signatures form a group. Fields never requested share the empty signature. In the example, the pairs occur 12, 6 and 2 times. Frequency affects cost, while membership determines the partition.

$$
S_i=\{q\mid i\in Q_q\},\qquad i\sim j\iff S_i=S_j
$$

Score four candidates in tie order. Current preserves the actual directory, Row puts every field together, Column separates each field, and CoAccess groups equal signatures in first-seen schema order. Layouts contain zero-based positions. Keep duplicate candidates for comparison. This bounded search can miss a better partition when fields almost always occur together.

## Cost model

Let $F_0$ be the input length and $L_0$ the original partition. Each group contributes two u32 values for its count and length. Field positions, schema and encoded payload lengths $b_i$ have invariant total size. $D_L$ includes all metadata.

$$
F_L=F_0+8(|L|-|L_0|),\qquad b_g=\sum_{i\in g}b_i,\qquad D_L=F_L-\sum_i b_i
$$

For $N$ rows, let $f_q$ count occurrences per window. A projection reads the directory and decodes every cell in each touched group. $B$, $A$, $C$ denote bytes, group accesses and decoded cells per window. $P$ is the largest touched payload, a memory proxy.

$$
n_g=\sum_{q:Q_q\cap g\ne\varnothing} f_q,\qquad B=D_L\sum_q f_q+\sum_g n_g b_g
$$

$$
A=\sum_g n_g,\qquad C=N\sum_g n_g |g|,\qquad P=\max_{g:n_g>0} b_g
$$

$$
W=\begin{cases}0& L=L_0\\w(F_0+F_L)& L\ne L_0\end{cases}
$$

$$
J(L)=sF_L+pP+H(rB+aA+dC)+W
$$

| Policy | Default | Meaning |
|---|---:|---|
| `windows` $H$ | 4 | Future windows, 1–65535 |
| `storage_byte` $s$ | 1 | Per stored byte over the horizon |
| `read_byte` $r$ | 1 | Per byte read |
| `group_access` $a$ | 256 | Per touched group |
| `decode_cell` $d$ | 1 | Per decoded cell |
| `rewrite_byte` $w$ | 2 | Per source and destination byte |
| `peak_byte` $p$ | 0 | Optional peak penalty |
| `margin_bps` $m$ | 500 | 5% of current cost, range 0–10000 bp |
| `cooldown` $k$ | 2 | Minimum windows between changes |

Weights use a common abstract cost unit. Defaults illustrate the policy. Calibrate them on the target system. Scores use u128 arithmetic. For the first minimum $L_*$, conversion requires both inequalities when a prior change exists.

$$
J(L_0)-J(L_*)>\left\lfloor\frac{mJ(L_0)}{10000}\right\rfloor,\qquad t-t_{last}\ge k
$$

## Verified adoption

```rust
use morph_format::{evolution::{evolve, Outcome, Policy, Trace}, identity::Id};

fn review(bytes: &[u8], trusted_mlid: Id) -> std::io::Result<Outcome> {
    let mut trace = Trace::default();
    trace.record(&[1, 2], 12)?;
    trace.record(&[3, 4], 6)?;
    trace.record(&[5, 6], 2)?;
    evolve(bytes, trusted_mlid, &trace, Policy::default(), 4, Some(1))
}
```

1. Fully decode the source and verify the supplied [MLID](IDENTITY.md). Reject an empty trace, invalid policy or future last-change epoch.
2. Inspect `estimates` and `selected`. NoGain, Margin and Cooldown retain index 0 and return no replacement. Rewrite creates separate bytes and checks length, decoded table equality and MLID. The report includes both physical IDs.
3. Before adopting, ensure the source MPID is still current. Publish the replacement through your storage layer and persist the change epoch only after success. Retain the old version for rollback. The library never overwrites files.

The in-memory planner inherits Structure limits (16 MiB payload, 100,000 rows, one million cells). Profiling, verification and concurrent copies consume additional resources outside the score. No background service, transactional publication, compression planning, graph transformation or MORPH011 rewrite is included. Horizon metrics alone cannot reconstruct which fields were requested together.
