# Horizon v0.6.0 · MORPH011

[Horizon Intelligence v0.6.1](INTELLIGENCE.md) combines nested AND/OR filters, a verified page cache, range merging and optional parallel HTTP reads. MORPH011 files remain compatible.
**English** · [Português](HORIZON.pt-BR.md) · [Reader and writer](../src/horizon/mod.rs) · [Range sources](../src/horizon/source.rs) · [Tests](../tests/horizon.rs) · [EXP-005](../docs/EXP-005.md)

## Read one part of an immutable table

Horizon stores a table in row groups. Each group has one independently verifiable page per field. A directory at the end maps each page to its absolute byte range. Opening reads three ranges, the header, footer and directory. The reader keeps the parsed directory for subsequent queries. It fetches table data only when a scan needs it.

![Filter on id and return amount from the one candidate group](../assets/horizon.svg)

The [Structure](STRUCTURE.md) schema and scalar encodings carry over to this standalone format. Existing Memory logs and archives remain unchanged. A MORPH011 file contains one immutable table, without snapshot history, automatic layout selection or compression. To export a snapshot, supply its table to the writer in bounded batches. No automatic conversion takes place.

## Local API

The following complete example writes two rows, then requests the amount where id is 42. For large inputs pass an iterator yielding one group at a time. Write to a new empty stream at offset zero. Discard partial output on error. The writer flushes the stream. The caller manages durable publication and distributes the returned index ID through a trusted channel.

```rust
use morph_format::horizon::{write, Between, Reader};
use morph_format::structure::{Field, Kind, Table, Value::I64};
use std::io::{self, Cursor};

fn main() -> io::Result<()> {
    let fields = vec![
        Field { id: 1, name: "id".into(), kind: Kind::I64, nullable: false },
        Field { id: 2, name: "amount".into(), kind: Kind::I64, nullable: false },
    ];
    let batch = Table {
        fields: fields.clone(),
        rows: vec![vec![I64(41), I64(80)], vec![I64(42), I64(120)]],
    };
    let mut file = Vec::new();
    let seal = write(&mut file, &fields, [Ok(batch)])?;
    let mut reader = Reader::open(Cursor::new(file), seal.index_id)?;
    let predicate = Between { field: 1, min: 42, max: 42 };
    let report = reader.scan(0..2, &[2], Some(predicate), |batch| {
        assert_eq!(batch.rows, vec![vec![I64(120)]]);
        Ok(())
    })?;
    assert_eq!(report.rows, 1);
    Ok(())
}
```

A local File works through Read + Seek. Other backends implement RangeSource::size and read_at. A successful read must fill the destination exactly from the same immutable object. The source belongs to the reader until into_source returns it.

## Planning and evaluation

Row positions are zero-based. Query ranges are half-open. Two binary searches locate intersecting groups. An empty list of field IDs selects all columns. Other lists must contain unique known IDs. Results preserve schema order even when IDs arrive in another order.

Between accepts one I64 field and inclusive endpoints. Nulls never match. For a group beginning at $s_g$ with $n_g$ rows, non-null minimum $m_g$ and maximum $M_g$, a nonempty query window $[a,b)$ and predicate $[l,u]$ yield a candidate when

$$
s_g<b\quad\land\quad s_g+n_g>a\quad\land\quad m_g\le u\quad\land\quad M_g\ge l.
$$

An all-null predicate page has no bounds and is skipped. Bounds only exclude groups. A candidate still requires exact filtering. The reader loads the predicate first and avoids projected pages if the mask is empty. When requested in the output, the predicate page is reused. Each nonempty output batch reaches the callback after its pages pass validation. A later failure can follow an earlier successful callback. Stage results outside the reader if the consumer needs atomic publication.

## Remote access

[HTTP example](../examples/horizon_http.rs) uses HTTPS and an explicit length, strong quoted ETag and trusted 64-character hexadecimal index ID. The shell variables below must refer to the same immutable revision. ETAG includes the literal double quotes. The example requests field 2 for values of field 1 between 42010 and 42019.

```sh
cargo run --release --example horizon_http -- "$URL" "$LENGTH" "$ETAG" "$INDEX_HEX" 2 1 42010 42019
```

The adapter requests identity encoding and sends Range and If-Match. A request starting at $o$ for $n>0$ bytes ends at $o+n-1$ inclusive. Require status 206, the exact Content-Range including object size, the pinned ETag and exact body length. Reject revision changes, ignored ranges, redirects and transformed content. The request timeout is 30 seconds. Plain HTTP is restricted to IPv4 loopback with an explicit port for tests. Cloud endpoints must provide these semantics. Provider-specific authentication and retries remain open.

## Binary contract

Integers use little-endian order. Offsets are absolute. ID fields contain 32 raw bytes. The schema is a zero-row MORPH002 table. The writer uses one group in schema order. Each payload page contains consecutive Structure cells for one field, including null tags. Store pages by row group, then schema position, with no gaps or overlap.

```text
file   = "MORPH011" || pages || index || index_len:u32 || index_id:32 || "MORPH011"
index  = schema_len:u32 || schema || groups:u32 || group[groups]
group  = rows:u32 || entry[field_count]
entry  = offset:u64 || size:u32 || flag:u8 || min:i64 || max:i64 || MPID:32
MPID   = SHA-256("MORPH:MPID:v1\0" || page)
index_id = SHA-256("MORPH:HORIZON:v1\0" || index)
```

Each domain ends in one zero byte. Flag 1 denotes non-null I64 bounds. Flag 0 requires zero bounds for all-null I64 or other types. The reader checks the externally supplied index ID against both footer and directory, validates ranges, checks MPID before decoding each requested page, then recomputes its bounds. Corruption of an untouched page remains undetected until it is accessed. Scan all rows and fields to check every page. The index digest binds the physical layout. It is distinct from a whole-table MLID and cannot establish authorship. Skipping relies on statistics produced by a trusted writer.

## Limits and interoperability

| Resource | Limit |
|---|---:|
| Fields | 256 |
| Pages in file | 65,536 |
| Encoded directory | 8 MiB |
| Rows in a nonempty group | 8,192 |
| Cells per group | 1,000,000 |
| Encoded page | 4 MiB |
| Encoded group | 16 MiB |

An empty table has zero groups. The reader holds directory metadata, a row mask and one group of selected values at a time. Encoded limits are separate from total RAM. Strings, decoded values, HTTP buffers and batches retained by the consumer use extra space. No peak RAM measurement is claimed.

The [independent Python writer](../tools/horizon_vector.py) supplies a [400-byte vector in hex](../tests/horizon.hex) with negative integers, nulls, UTF-8 and an empty string. Rust compares every byte and checks a cross-group window. The integration suite also tests truncated files, invalid offsets with recomputed digests, skipped damage, limits, rejected HTTP replies and a five-request end-to-end scan on loopback.

```sh
cargo test --test horizon
python3 tools/horizon_vector.py > /tmp/horizon.hex
diff -u tests/horizon.hex /tmp/horizon.hex
```
