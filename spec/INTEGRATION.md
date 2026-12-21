# Density Integration — v0.4.3 experimental

![Codec selection](../assets/integration.svg)

MORPH005 integrates Bit Packing and Delta + Bit Packing into single-field I64 segments without null values. Writer tries five candidates and chooses smallest payload; ties retain the earlier candidate. Null-containing fields and other types retain Raw, RLE or Zstd. Reader accepts MORPH004 and MORPH005.

## Binary specification

Directory and limits as MORPH004, with MORPH005 magic. IDs 0–2 unchanged; 3 = packing, 4 = delta + packing. Typed payload: u32 LE schema length, valid one-field zero-row I64 MORPH002 file, u8 width, LSB-first packed bits with zero padding. Count from global directory. Schema limited to 2048 bytes. Values reinterpreted as u64; reversible modular delta. Directory decoded length refers to complete MORPH002. Independent field projection retained. No embedded hashes.

## Mathematics

$w=\lceil\log_2(1+\max u_i)\rceil$, zero for empty or all-zero sequences. $S=4+S_{schema}+1+\lceil nw/8\rceil$. Delta: $d_i=(x_i-x_{i-1})\bmod 2^{64}$, initial predecessor zero. $c^*=\arg\min_c S(c)$. Goal: $MLID(decode(encode(D)))=MLID(D)$. MPID may change.

## Status

Code and roundtrip/truncation tests published; CI unconfirmed. Dictionary, compressed hybrid groups, CPU-aware selection and EXP-003 results remain pending. Not a stable release. Next: validation and remaining codec integration. Previous visual audit remains open.
