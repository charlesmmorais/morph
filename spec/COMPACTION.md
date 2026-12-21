# Memory Compaction v0.5.4 · MORPH010

**English** · [Português](COMPACTION.pt-BR.md) · [Rust](../src/compaction.rs) · [Tests](../tests/compaction.rs) · [EXP-004](../examples/compaction_lab.rs)

## Choose what must survive

Memory already shares unchanged segments inherited by [snapshots](MEMORY.md) and [branches](BRANCHES.md). Repeated explicit writes can still serialize identical tables. MORPH010 is a separate read-only archive for verified MORPH008 and MORPH009 inputs. Active histories keep their existing format. Creating an archive leaves the original in place and temporarily requires additional disk space.

| Policy | Retained data | What can be verified |
|---|---|---|
| Retention::All | Every generation, including deletions, forks and [merge decisions](MERGE.md) | Exact original bytes, original MSIDs and normal history replay |
| Retention::LastPerBranch(n) | Last n snapshots published on each named branch, including forks | Retained table MLIDs and archive checksum. Original MSIDs serve as references only |

Use All when the history itself matters. With n = 1, a branch that stopped changing months ago still contributes its latest snapshot. A fork counts as a generation even if it writes no table. Selection uses the branch of each physical record, without traversing its ancestors. A retained table may reference bytes first written much earlier. Tables absent from all retained snapshots are excluded. Selective archives cannot prove historical ancestry, recover omitted states or resume writes. Neither policy erases the source.

## API and recovery

Run this example in a directory with an existing verified history and two unused destination names.

```rust
use morph_format::compaction::{Archive, Retention};
use morph_format::memory::Store;

fn main() -> std::io::Result<()> {
    let store = Store::open("history.morph")?;
    let h = store.history();
    h.compact_to("full.archive", Retention::All)?;
    let full = Archive::open("full.archive")?;
    assert_eq!(full.source_head(), h.head());
    full.restore_to("restored.morph")?;
    Ok(())
}
```

Use a third unused destination for selective export. The API returns checkpoints in increasing global generation order.

```rust
h.compact_to("recent.archive", Retention::LastPerBranch(2))?;
let recent = Archive::open("recent.archive")?;
for point in recent.checkpoints() {
    for object in point.objects() {
        let table = recent.read(point.source_id, object)?;
        println!("{} G{} {} {}", point.branch, point.generation, object, table.rows.len());
    }
}
```

The writer stages a new file in the destination directory, syncs it, reads it back, compares bytes and decodes it. Full mode additionally compares the reconstructed input with the verified source. A hard link publishes the completed file without replacing an existing name. Unix also syncs the directory. Cleanup of the staging link is best effort. Restoration uses the same protocol.

Use a trusted local directory with hard-link support. Before publication a crash can leave a .part file. After publication a failure can leave a valid final file even when the caller receives an error. Reopen and validate that destination before retrying. Keep the original and an external trusted digest. An unkeyed checksum cannot establish authorship or prevent malicious replacement. Directory durability varies by platform. The tests cover failed verification, preexisting destinations, truncation and corruption. They do not simulate physical power loss. Never use prefix recovery to silently discard an invalid suffix before archiving.

## Binary contract

All integers are unsigned little-endian. A block is a u32 byte length followed by that many bytes. IDs are 32 bytes. The source tip is zero for empty histories. Selection 0 means All. Values 1 through 256 mean LastPerBranch(n).

```text
archive = "MORPH010" || selection:u16 || source_tip:32 ||
          unique:u32 || table[unique] || count:u32 || payload || checksum:32
table   = MLID:32 || block(MORPH002)
all     = (block(gap) || index:u32)[count] || block(final_gap)
recent  = checkpoint[count]
checkpoint = generation:u64 || source_id:32 || block(branch) ||
             objects:u32 || (object_id:u64 || index:u32)[objects]
checksum = SHA-256("MORPH:ARCHIVE:v1\0" || archive_without_checksum)
```

The dictionary follows first retained physical offset. Group by MPID and confirm exact byte equality before sharing a zero-based index. Two different layouts with the same MLID remain distinct. Full mode replaces each physically written table once, not once per inherited reference. Gaps preserve all non-table bytes. On decode, the restored table ranges must exactly match those found by the history reader. Selective mode stores complete object maps sorted by positive ID. Readers reject unused entries, duplicate payloads, invalid references and trailing bytes.

The archive limit is 96 MiB. The original history and unique table bytes are each bounded by 64 MiB. Memory limits of 256 generations and 1,024 live objects per snapshot apply. Decoding materializes tables and, in full mode, the complete restored log. Peak RAM can exceed both file sizes.

## EXP-004 · Storage costs

![Size of full archives for four workloads](../assets/compaction.svg)

Each run explicitly writes eight one-column tables with 10,000 I64 rows. Row i stores i plus the write number modulo the period. Periods 1, 2 and 8 give repeated, alternating and distinct versions. The fourth run uses period 2 and forks case from G2 after four main writes. Both tips have the same payload. Every case checks the retained tables against the original. The integration test reads actual file lengths and requires exact agreement with the [CSV](../results/EXP-004/sizes.csv).

| Workload | Source B | All B | All savings | Last per branch B |
|---|---:|---:|---:|---:|
| Repeated | 721704 | 91561 | 87.31% | 90229 |
| Alternating | 721704 | 181644 | 74.83% | 90229 |
| All distinct | 721704 | 722142 | −0.06% | 90229 |
| Two branches | 722117 | 182057 | 74.79% | 90293 |

For source length $S$, $m$ physical table occurrences, $u$ unique payloads and $D$ duplicate payload bytes removed, the full archive length and saving fraction are

$$
A=S-D+86+8m+36u,\qquad R=1-A/S.
$$

For eight identical 90047-byte tables, $D=7\times90047$ and the archive costs 91561 bytes. With eight distinct tables, $D=0$ and overhead is 438 bytes. Retain the original format when exact deduplication offers no savings. The last column also omits history and must be evaluated separately.

For selective mode let $B$ be total unique payload bytes, $l_i$ the branch name length and $k_i$ the live object count at each retained checkpoint.

$$
A_n=82+B+36u+\sum_i(48+l_i+12k_i).
$$

These are deterministic byte counts, not timing or throughput measurements. Reproduce with Rust 1.89+ and a fresh directory. The [Python generator](../tools/compaction_vector.py) produces independent [717-byte and 342-byte vectors](../tests/compaction.hex) from the small Memory example.

```sh
cargo test --test compaction
cargo run --release --example compaction_lab -- exp004-run > sizes.csv
diff -u results/EXP-004/sizes.csv sizes.csv
python3 tools/compaction_vector.py > /tmp/compaction.hex
diff -u tests/compaction.hex /tmp/compaction.hex
```
