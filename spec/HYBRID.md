# Density Hybrid — v0.4.4 experimental

![Hybrid architecture](../assets/hybrid.svg)

Frequently co-accessed fields can share a compressed segment while others remain independent. Grouping is explicitly chosen by the caller, not learned. Logical identity should remain invariant.

## MORPH006

8-byte magic, rows u32 LE, group count u32 LE. Each entry: field count u32 LE, field IDs u32 LE in schema order, codec u8 (0 raw MORPH002, 1 Zstd level 3, 2 semantic MORPH007 container), raw length u32 LE, payload length u32 LE. Contiguous payloads. Groups partition fields in contiguous schema order. Up to 256 fields/groups, 100000 rows, 1 million cells, raw and payload sums each up to 17 MiB. Smallest payload wins, ties retain earlier candidate. Projection skips unrequested groups but fully decodes selected groups. Skipped groups are not validated.

## MORPH007 — Dictionary

MORPH005 extension with MORPH007 magic and codec 5 for UTF8 without null values. Payload: u32 LE length of one-field zero-row MORPH002 schema, schema, cardinality k u32 LE, k strings (u32 LE length + UTF8), u8 width, LSB-first packed indices. First-occurrence dictionary order, exact UTF8 equality. Semantic reader accepts MORPH004/005/007. Out-of-range indices, duplicate strings, invalid padding and truncation rejected. Nulls use generic codecs.

## Mathematical models

$w=\lceil\log_2 k\rceil$ for k>=1; zero for empty dictionary. $S=4+S_{schema}+4+\sum_{j=1}^k(4+|s_j|)+1+\lceil nw/8\rceil$. Example: Brasil, Japão, Brasil, França, Brasil, Japão → 0,1,0,2,0,1; k=3, w=2, indices occupy 2 bytes excluding metadata.

For projection Q and partition G, $B(Q,G)=\sum_{g\in G:g\cap Q\ne\varnothing}S_g$. Future objective minimizes storage + expected read cost + reorganization cost. Currently only smallest payload per group. $MLID(decode(encode(D)))=MLID(D)$.

## Validation

Roundtrip, projection, MLID and truncation tests published; CI unconfirmed, including v0.4.3 (run 50724123202 queued when checked). No measured EXP-003 results. No authentication, noncontiguous groups, automatic grouping or typed null support. Next: Density Validation, compatibility tests and benchmarks. Visual audit remains open.
