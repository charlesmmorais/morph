# Structure wire profile (draft 0.2)

**English** | [Português](STRUCTURE.pt-BR.md)

Magic MORPH002 (8 ASCII bytes), followed by row count and field count (u32 little-endian). Each field contains ID (u32), type (u8: 1 i64, 2 IEEE binary64 raw bits, 3 bool, 4 UTF-8, 5 bytes), nullable flag (u8 0/1), name (u32 byte length + UTF-8). IDs and names are unique, nonzero/nonempty.

Next: group count (u32). Each group descriptor contains field count (u32), zero-based field positions (u32 each), payload byte length (u32). Groups partition the schema exactly. Payloads follow in descriptor order, with cells ordered by row then group field order. Each cell begins with tag 0 (null, only nullable fields) or 1 (present). Present fixed-width numbers use 8 little-endian bytes, bool one byte 0/1, strings and bytes u32 length plus content. Floating-point bits are preserved exactly.

Limits: 256 fields, 100,000 rows, 1,000,000 cells, 1024 bytes per name, 16 MiB total payload. No trailing bytes. Projection returns fields in schema order; empty selection means all fields. Unselected groups are skipped by seek and their contents are not validated. Full read validates all groups. No checksums, compression or cryptographic identity yet. MORPH001 remains supported by the separate Genesis API.
