# MORPH Genesis wire format (draft 0.1)

**English** | [Português (Brasil)](FORMAT.pt-BR.md)

All integers are little-endian. The file is exactly 24 + rows * columns * 8 bytes. No trailing bytes are permitted.

| Offset | Length | Meaning |
|---|---|---|
| 0 | 8 | ASCII MORPH001 |
| 8 | 1 | Layout: 0 row-major, 1 column-major |
| 9 | 3 | Reserved, all zero |
| 12 | 8 | Row count (u64) |
| 20 | 4 | Column count (u32) |
| 24 | variable | Signed i64 cells |

Columns must be nonzero. Empty datasets are allowed. Reference implementation limits cells to 1,000,000 and columns to 65,536. Readers reject unknown layouts, nonzero reserved bytes, overflow, truncation and trailing bytes. Logical ordering is row then column. Cell (r,c) is at index r*C+c in row layout and c*R+r in column layout.

This is an experimental rectangular integer profile, not the final container. No checksums, cryptographic identity, compression, schema evolution, or snapshots are encoded yet. A future incompatible profile must use a new magic/version. Never infer logical identity from raw file equality.
