# Density Semantic v0.4.1

![Architecture](../assets/semantic.svg)

Logical profile, morphology and codec are independent. Each field is an autonomous segment in this implementation. The writer tries Raw, MORPH003 RLE envelope and Zstandard level 3, choosing smallest payload (Raw wins ties with Raw, RLE wins ties with Zstd). The reader consults the directory and skips unrequested segments. Type-aware selection and compressed hybrid groups are not implemented.

## Mathematical model

For segment i, c_i = argmin_c S_i(c), where S is encoded length. Future: J_i(c)=S_i(c)+H f_i D_i(c)+E_i(c), with comparable cost units including metadata. MLID(decode(encode(D)))=MLID(D) for lossless transformation. MPID normally changes.

## MORPH004 format

8-byte magic, field count u32 LE, row count u32 LE. Directory in schema order: id u32 LE, codec u8 (0 raw MORPH002, 1 MORPH003, 2 Zstd), decoded MORPH002 length u32 LE, payload length u32 LE. Contiguous payloads in order. Each segment represents a one-field table with all rows. Unique nonzero IDs, 1..256 fields, up to 100000 rows and 1 million cells; encoded and decoded size sums each limited to 17 MiB. Projection in schema order; unknown or repeated IDs rejected. Skipped segments are not validated. No authentication or embedded hashes. Invalid lengths and truncation rejected.

## Codec catalog

Raw: incompressible; RLE: repetitions; Zstd: general (implemented). Delta: numeric sequences; dictionary: repeated text; bit packing: narrow integers; sparse: sparse data; XOR: floating point (planned). Lossy quantization requires a new identity.

## Validation and limitations

v0.4.0 CI 96 passed: https://github.com/charlesmmorais/morph/actions/runs/50722063437 . New tests cover roundtrip, projection, MLID and truncation; execution pending. Zstd uses Rust zstd 0.13 dependency. Directory lacks full schema; duplicate names in skipped fields are not detected. Memory bounds and independent conformance need further testing. EXP-003 should measure size, latency, bytes read and encoding cost for repetitive, random and temporal distributions. No measured results. Next: typed codecs and hybrid groups before Memory.

## Internal comparison

| Feature | MORPH002 | MORPH003 | MORPH004 |
|---|---|---|---|
| Compression | — | RLE | Raw/RLE/Zstd |
| Selective projection | ✓ | — | ✓ |
| Hybrid groups | ✓ | ✓ | Future |
| MLID | ✓ | ✓ | ✓ |

[CI 109](https://github.com/charlesmmorais/morph/actions/runs/50722372016) passed.
