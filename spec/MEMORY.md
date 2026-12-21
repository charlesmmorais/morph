# Memory v0.5.0 · MORPH008

**English** · [Português](MEMORY.pt-BR.md) · [Rust](../src/memory.rs) · [Tests](../tests/memory.rs)

Memory stores a linear history of immutable table snapshots in one append-only file. Each commit is an incremental manifest. Replaying it builds a complete object map for that generation. Readers address a table by snapshot digest and object ID. A historical read sees the original bytes even after a later update or deletion.

![Snapshots A and B share object 7](../assets/memory.svg)

## Reproduce the example

Use Rust 1.89 or later for standard library file locks. Choose a new file name for each run. Creation refuses to overwrite a file.

```sh
cargo test --test memory
cargo run --example memory -- history.morph
python3 tools/memory_vector.py > /tmp/memory.hex
diff -u tests/memory.hex /tmp/memory.hex
```

The [example](../examples/memory.rs) writes two tables, closes the file, reopens it and checks both revisions. The [Python generator](../tools/memory_vector.py) independently encodes the [same bytes](../tests/memory.hex). The Rust integration test compares every byte.

| Generation | Object 7 | Object 42 | Bytes appended |
|---|---|---|---:|
| A | count = 10 | count = 10 | 362 |
| B | inherited from A | count = 11 | 221 |

Each table uses 56 bytes. A put adds 85 bytes of metadata. A delete costs 9 bytes. For $p_i$ puts and $d_i$ deletes in generation $i$ with table sizes $b_{ij}$, the exact file length is

$$
S_k=8+\sum_{i=1}^{k}\left(80+85p_i+9d_i+\sum_{j=1}^{p_i} b_{ij}\right).
$$

The example totals $8+362+221=591$ bytes. An unchanged object costs zero additional file bytes when omitted. Every explicit put writes a complete table, even when the content matches another object. Memory copies the descriptor map in RAM for each snapshot. There is no block-level deduplication.

## Binary contract

All integers are unsigned little-endian. Digests are 32 raw bytes. The file starts with eight ASCII bytes MORPH008. An empty history ends there. Append frames without padding.

```text
frame  = body_len:u32 || body || MSID
body   = generation:u64 || parent:32 || count:u32 || edit[count]
delete = object:u64 || 0:u8
put    = object:u64 || 1:u8 || profile:u32 || version:u32 ||
         MLID:32 || MPID:32 || size:u32 || MORPH002[size]
MSID   = SHA-256("MORPH:MSID:v1\0" || body)
```

The domain ends with one zero byte. Generation starts at 1 and increments by one. The first parent is 32 zero bytes. Each later parent equals the preceding MSID. Sort edits by strictly increasing positive object ID. Deletes require a live object. Deleted IDs cannot return. An object absent from the edits inherits its previous descriptor, including its absolute byte range. Publication applies all edits together.

Only table profile 1, canonical version 1 and [MORPH002](STRUCTURE.md) are accepted. Validate MPID over the exact table bytes and MLID over the reconstructed logical table using [Identity](IDENTITY.md). A regrouping can preserve MLID while changing MPID and MSID. Two identical histories produce identical MSIDs. MSID includes physical content and ancestry, with no clock or random nonce. Unsupported profiles fail closed. [Graph](GRAPH.md) remains a draft.

Limits are 64 MiB per file including framing, 256 generations, 1–1024 edits per commit and up to 1024 live objects. Structure limits also apply. Opening reads and verifies the entire history. In-memory allocations can exceed file size. This prototype targets small local files.

## Publication and recovery

1. Store::create and Store::open take an exclusive cooperative file lock until drop. Use a local filesystem with reliable locks and stable paths. External writers bypassing the lock are unsupported.
2. Store::commit checks the expected head (None at genesis) and file length. Construct and verify a candidate before writing. Reject stale heads, duplicate edits and invalid tables.
3. Append length and body, call sync_all, append the MSID marker and call sync_all again. Only then install the new map. An I/O error disables further commits on this handle. Reopen and verify the outcome before retrying. File sync alone cannot guarantee parent directory durability.
4. Store::open and History::decode reject any invalid suffix. History::recover returns the longest contiguous verified prefix of a bounded input with valid magic. It stops at the first failure, including unsupported versions. It never changes the original or searches beyond the failure.

Compare History::valid_len() with input length. A valid header alone can yield zero snapshots. Check the recovered head against a trusted external checkpoint. A shorter valid history may indicate rollback, corruption or interruption. Keep the original, investigate the suffix and only copy an accepted prefix to a new file. The hash chain alone cannot authenticate authorship or detect removal of a complete suffix.

Tests exercise every truncation boundary of a two-frame fixture, one bit flip at each byte of its final frame, malformed edits with recomputed outer digests, locking, stale writes, deletion, segment reuse and historical reads. These simulate byte-level failures. Power loss, filesystem faults, concurrent readers, commit timestamps and cross-profile references require further work.

[Memory Temporal v0.5.1](TEMPORAL.md) selects the facts valid at a given time as recorded in an exact generation. The Rust API compares complete rows by I64 key. MORPH008 bytes are unchanged.

## MORPH009

[Memory Branches v0.5.2](BRANCHES.md) adds named branches in MORPH009. A fork shares an existing snapshot’s table segments. MORPH008 histories remain linear. Use branch_as_of to resolve a branch at a global generation before selecting records.

## MORPH010

[Memory Compaction v0.5.4](COMPACTION.md) writes a separate read-only MORPH010 archive. Choose exact history restoration or the last N snapshots per branch. Only full archives can restore the source.
