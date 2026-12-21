# Memory Branches v0.5.2 · MORPH009

**English** · [Português](BRANCHES.pt-BR.md) · [Rust](../src/memory.rs) · [Example](../examples/branches.rs) · [Tests](../tests/branches.rs)

Two investigators can start from the same historical evidence and test different assumptions. In the example, object 42 contains a row with key 7. The amount changes from 90 to 100 and then 110 on main. Both investigations start at G2, when the amount was 100. They retain that value even though main has already reached G3.

![Two branches from G2 share its table until each writes a hypothesis](../assets/branches.svg)

| Global generation | Action | main | case-A | case-B |
|---|---|---:|---:|---:|
| G1 | Original snapshot | 90 | — | — |
| G2 | Version 2 | 100 | — | — |
| G3 | Version 3 | 110 | — | — |
| G4 | Investigation A from G2 | 110 | 100 | — |
| G5 | Investigation B from G2 | 110 | 100 | 100 |
| G6 | Hypothesis 1 | 110 | 120 | 100 |
| G7 | Hypothesis 2 | 110 | 120 | 80 |
| G8 | Version 4 on main | 115 | 120 | 80 |

Run with Rust 1.89+ and a new path. The executable reopens the file, checks all three values and compares G6 with G7. The difference of −40 describes alternative assumptions. It is not a chronological change within one branch.

```sh
cargo test --test branches
cargo run --example branches -- cases.morph
python3 tools/branch_vector.py > /tmp/branches.hex
diff -u tests/branches.hex /tmp/branches.hex
```

## Branch and time semantics

Use Store::create_branched for a new MORPH009 file. Store::create still writes linear [MORPH008](MEMORY.md). Both reopen with Store::open. Existing files are never upgraded implicitly. Opening an old file with the new library does not enable forks.

| Call | Behavior |
|---|---|
| `s.commit(None, edits)` | Create the first snapshot on main. Later main commits require its current MSID. |
| `s.fork("case-A", base)` | Create a new branch from any verified MSID in this file, including another branch. Return the new fork MSID. |
| `s.commit_on(name, Some(tip), edits)` | Advance exactly one branch if its tip still matches. |
| `h.head()` | Last file record anywhere. Use this MSID for external checkpoints. |
| `h.branch_head(name)` | Latest MSID on the named branch. Use this for writes. |
| `h.branch_as_of(name, g)` | Latest snapshot on that branch through global generation g. Reject unknown generations, unknown names and cutoffs before creation. |
| `h.as_of(g)` | Exact global record regardless of branch. |

For a branch $b$ and cutoff $g$, the selected generation is

$$
q(b,g)=\max\{i\mid 1\le i\le g,\ b_i=b\}.
$$

An empty set returns NotFound. For example, at G7 the main branch still resolves to G3. Pass the selected generation to [Temporal](TEMPORAL.md) for a validity query or a row comparison. Validity remains a separate application axis.

## Binary contract and cost

The eight-byte magic MORPH009 selects the following framing. Integers are unsigned little-endian. Digest fields occupy 32 bytes. Edit encoding and table checks follow MORPH008.

```text
frame = body_len:u32 || body || MSID
body  = generation:u64 || parent:32 || previous:32 ||
        name_len:u8 || name || count:u32 || edit[count]
MSID  = SHA-256("MORPH:MSID:v2\0" || body)
```

The domain ends with a zero byte. Generation starts at 1 and increments across the whole file. The first record must write main with both links zero. The previous link binds the immediately preceding file record. The parent link selects the logical base. Thus G5 inherits G2 while its previous link points to G4. The digest commits to both links. Interleaving changes on another branch can change MSID even when table MLID is unchanged.

Names are case-sensitive, 1–63 ASCII letters, digits, underscores or hyphens. A fork has a fresh name, a prior parent and zero edits. A regular commit has 1–1024 distinct edits and its parent must be the current tip for its name. Missing edits inherit segment ranges from that parent. An explicit put serializes the entire table. A deletion hides the object only in that lineage. A new unrelated object must use an ID never allocated anywhere in the file.

For name length $n$, $p$ puts with payload lengths $b_j$ and $d$ deletes, the exact append cost in bytes is

$$
\Delta S=113+n+85p+9d+\sum_{j=1}^{p}b_j.
$$

Each six-byte name in the diagram costs 119 bytes to fork, independent of table size. No table payload is copied. The in-memory descriptor map is cloned, so a fork still requires work proportional to the number of live objects plus history lookup. The library scans up to 256 snapshots. The 64 MiB file limit and 1024 live objects per snapshot still apply. Forks consume generation slots.

## Verification and limits

The [independent Python encoder](../tools/branch_vector.py) creates a separate [903-byte fixture](../tests/branches.hex) with four records. Rust reads it and reproduces its bytes. Tests cover an older base, nested forks, shared ranges, isolated deletion, stale writes, name validation, global ID reservation, every truncated prefix of a fork and malformed links with recomputed outer digests.

Recovery follows the physical log and stops at the first invalid record, even if later records belong to other branches. Compare the verified prefix and global tip with trusted external evidence. A branch separates changes inside one file. It provides no access control, independent failure domain, concurrent writers, deletion of branch names or archival guarantee.

## MORPH009 · Tag 2

[Memory Merge v0.5.3](MERGE.md) reconciles one keyed table across two branches. Independent changes combine automatically. Conflicting rows or fields require explicit choices. Use v0.5.3 or later to read merged files.
