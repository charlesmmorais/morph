# Identity v0.3 — experimental specification

**English** | [Português](IDENTITY.pt-BR.md)

MLID = SHA-256("MORPH:MLID:v1\0" || profile_id:u32 LE || canonical_version:u32 LE || canonical_bytes).
MPID = SHA-256("MORPH:MPID:v1\0" || physical_bytes).

Domain strings end in a zero byte. Table profile ID is 1 and canonical version is 1. Its canonical representation is a valid MORPH002 file with exactly one group containing all fields in schema order. Names, IDs, types, nullability, row and field order, UTF-8 bytes and IEEE 754 bits are significant. No Unicode or NaN/signed-zero normalization occurs. Layout changes preserve MLID; value or schema changes may change it.

LogicalProfile requires an identifier, version and validated canonical serialization. Other profiles are not implemented. Identities are computed externally; MORPH002 is unchanged.

## Merkle

Leaf = SHA-256("MORPH:LEAF:v1\0" || chunk). Node = SHA-256("MORPH:NODE:v1\0" || left || right). Odd nodes are promoted unchanged. Root = SHA-256("MORPH:ROOT:v1\0" || leaf_count:u64 LE || final_node); omit final_node for zero leaves. Canonical chunk boundaries remain profile-specific future work; this root is not part of MLID v1.

## Security and validation

Verify MLID and MPID against trusted expected values; the source must remain immutable during reading. Hashes do not authenticate authorship. [Memory v0.5.0](MEMORY.md) stores immutable table snapshots in MORPH008. An incremental manifest reuses unchanged tables. Each MSID binds a generation to its parent. Merkle proofs remain planned. Invariance, content mutation and Merkle ordering tests are included; execution is not confirmed. Table profile retains Structure limits.

## Visual explanation

![Identity](../assets/identity.svg)

![Merkle](../assets/merkle.svg)

[Consolidated vision](../docs/VISION.md).
