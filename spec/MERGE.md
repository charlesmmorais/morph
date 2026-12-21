# Memory Merge v0.5.3 · MORPH009

**English** · [Português](MERGE.pt-BR.md) · [Algorithm](../src/merge.rs) · [Storage](../src/memory.rs) · [Tests](../tests/merge.rs)

## Consolidating two investigations

The [executable example](../examples/merge.rs) starts with one table, object 42. Its row key is 7. Both investigators revise the amount. Only the second revises the score. A separate review branch inherits case-A and receives the merge from case-B, keeping the original scenarios available for inspection.

![The reviewer keeps the amount from A and automatically receives the score from B](../assets/merge.svg)

| Field | Base G1 | Target G6 | Source G5 | Review G7 |
|---|---:|---:|---:|---|
| Amount · ID 2 | 100 | 120 | 80 | 120 by explicit choice |
| Score · ID 3 | 5 | 5 | 8 | 8 automatically |

The choice of 120 demonstrates an API call. The engine has no rule that prefers higher amounts or determines which claim is factually correct. The two branches are created at G2 and G3. They publish their hypotheses at G4 and G5. The reviewer forks G4 at G6 and publishes the result at G7. Use a new path and Rust 1.89 or later.

```sh
cargo test --test merge
cargo run --example merge -- review.morph
python3 tools/merge_vector.py > /tmp/merge.hex
diff -u tests/merge.hex /tmp/merge.hex
```

## Three-way rule

Let $b$ be the base, $t$ the target and $s$ the source. Equality compares typed values exactly, including nulls and floating-point bits.

$$
M(b,t,s)=
\begin{cases}
t & t=s \text{ or } s=b \\
s & t=b \\
\bot & \text{otherwise}
\end{cases}
$$

Apply the rule to whole rows first, treating absence as distinct from a null cell. If both sides disagree and all three rows exist, apply it independently to every field. A remaining $\bot$ requires an explicit decision.

| Situation | Action |
|---|---|
| One side inserts a row or deletes an unchanged row | Accept the change |
| Both sides make the same change | Keep one copy |
| Different fields change | Combine independent edits |
| Same field changes differently | Choose target or source for that field |
| Different inserts under one key, or deletion versus update | Choose one whole row, including possible absence |

Preserve surviving target row order. Append accepted keys absent from the target in source order. A key change is a deletion and an insertion. Reordering alone on the source does not reorder the target. Rows are matched by a unique non-nullable I64 field ID. The table must exist with identical schema at all three points. Repeated keys, including multiple validity periods for the same key, are rejected. Applications must check domain invariants on the preview before publication.

## Ancestry and workflow

1. Call `h.plan_merge("review", "case-B", 42, 1)`. The last argument is the key field ID. The plan pins both branch tips. Inspect the base and source IDs in `plan.record()` and the target via `plan.target()`. Use `h.read` to inspect each version.
2. Inspect `plan.conflicts()`. Each item gives a signed row key and an optional field ID. Call `plan.resolve(conflict, Side::Target)` or choose Side::Source. Unknown conflicts fail. A pending choice blocks both preview and publication.
3. Inspect `h.preview_merge(&plan)` and call `store.commit_merge(&plan)`. The writer checks both tips again. If either moved, rebuild and review the plan. Only the target advances. Other objects inherit their target descriptors.
4. After reopening, inspect `snapshot.merge` for the source, base, object, key and ordered decisions. Use [Temporal](TEMPORAL.md) to compare the result with either input.

For object $o$, follow each logical parent and only those source links that merged $o$. Include the starting snapshot in its ancestry. The previous file record is a physical integrity link and does not imply inheritance.

$$
C_o=A_o(t)\cap A_o(s),\qquad b\in C_o,\quad C_o\subseteq A_o(b)
$$

The base must descend from every common ancestor. Reject incomparable best bases, identical branches and a source already integrated into the target. This prevents a merge of object 42 from marking object 43 as integrated. A later source change can use the previous source tip as its base.

## Binary extension and verification

[Branches](BRANCHES.md) framing and MSID v2 remain unchanged. A merge frame on an existing branch has exactly one edit, tag 2. All integers below use little-endian order. The table suffix is the ordinary put payload starting at profile ID.

```text
merge = object:u64 || 2:u8 || source:32 || base:32 || key:u32 ||
        count:u32 || decision[count] || table_suffix
decision = row:i64 || field:u32 || side:u8
table_suffix = profile:u32 || version:u32 || MLID:32 || MPID:32 ||
               size:u32 || MORPH002[size]
```

Field zero denotes a row decision. Side zero selects target and one selects source. Decisions are strictly ordered by signed row key then field ID. The cost over an ordinary put is $72+13c$ bytes for $c$ choices. The writer stores the complete merged table in one group. Existing input tables and snapshots stay intact.

On replay the reader validates the physical digest, reconstructs the common ancestor, recomputes the conflict set and result, and checks the logical identity against the stored table. The resulting MLID describes the actual ordered data. An equal ordered table retains its MLID. The new history record gets its own MSID. Hashes alone cannot authenticate the person making a choice.

The [independent generator](../tools/merge_vector.py) emits a separate [1,350-byte fixture](../tests/merge.hex) choosing the source amount 80. Tests cover repeated merges, stale tips, isolation between objects, missing decisions, ambiguous ancestry, every truncation of a merge frame and mutations with the outer checksum recomputed.

**Compatibility.** Use v0.5.3 or later for merged files. Older readers reject tag 2 and their recovery routines may return only the prefix before the merge. Never overwrite the original with such a prefix. MORPH008 remains linear. This experimental implementation loads complete tables and replays merges on open. It inherits the Memory limits. It does not merge entire files, reconcile schema changes, infer custom values or enforce business constraints.
