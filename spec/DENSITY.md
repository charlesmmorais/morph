# Density v0.4 — experimental specification

Logical profile, physical morphology and codec are independent dimensions. Lossless transformations preserve MLID; MPID identifies actual bytes. Future goal: select codecs per semantic segment. This first implementation uses byte blocks, not semantic field-level selection.

## MORPH003

ASCII magic MORPH003 (8 bytes), total decoded length u32 LE (1..17 MiB), followed by blocks until that length is reached. Each block decodes exactly min(65536, remaining bytes). Header: codec u8, encoded length u32 LE, payload. Codec 0: raw, length equals decoded length. Codec 1: RLE, pairs (count u8 1..255, byte u8). Encoded length positive and at most decoded length. Writer chooses smaller payload, raw on ties. Reject unknown codecs, excess expansion, zero count, truncation and trailing bytes. Inner content must be valid MORPH002. Canonical serialization and MLID are unchanged.

## Cost model

Minimize J(c)=storage cost + frequency × horizon × decoding cost + encoding cost, in comparable units. Currently only payload size is considered. Delta, dictionary, bit packing and Zstandard are future candidates; type-aware selection and projection without full decompression are also future work. Lossy quantization is outside the MLID-preserving path.

## Validation

Roundtrip, invariance and malformed RLE tests published; CI for this version unconfirmed. Reading decompresses the entire envelope, losing selective projection benefits until a segment directory is implemented. No embedded hashes. v0.3.2 CI 87 returned success: https://github.com/charlesmmorais/morph/actions/runs/50721720235 . Benchmark results have not been retrieved.

## EXP-002 supplement

For 10000 records and eight i64 fields with presence tags, first-field projection payload: row 720000 bytes, hybrid 180000, column 90000. Theoretical reductions of 75% and 87.5%, excluding metadata; not measured latency. Flow: deterministic data → three layouts → read/project/convert → latency, bytes read, size → reproducible CSV.
