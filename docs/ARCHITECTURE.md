# Vision and architecture

**English** | [Português (Brasil)](ARCHITECTURE.pt-BR.md)

MORPH separates logical values, physical representation and historical state. It is a file format with a reference library, not a DBMS. A writer may transform physical representations; readers never silently mutate files.

## Invariants

1. Lossless decoding reproduces the ordered typed logical dataset.
2. Layout changes preserve canonical logical identity.
3. Every segment has bounded decoded size and explicit codec/layout identifiers.
4. Unknown required features fail closed.
5. A published snapshot references only complete verified segments.

## Target architecture

A manifest maps logical row intervals and stable field identifiers to physical segments. Each segment may use row, column or grouped-field layout. A layout is a partition of fields into disjoint groups, with a defined ordering inside each group. Segments are immutable after publication. Readers project requested fields and reconstruct row order. Future codecs operate independently per segment.

Canonical identity is proposed as SHA-256 over domain-separated canonical schema and ordered canonical cell stream. Length prefixes, null tags, fixed byte order and exact floating-point semantics must be specified before implementation. Physical digests cover encoded bytes separately. Snapshot identity includes parent and manifest references, and is distinct from content identity. Merkle leaves must use logical boundaries independent of physical segmentation. Lossy transforms create a new logical identity.

## Adaptation

Estimate total cost over a horizon H: J(L)=storage_cost(L)+sum_q frequency(q)*H*read_cost(q,L)+rewrite_cost(current,L). All terms must share units (e.g. monetary cost or normalized measured time). Include bytes transferred, request overhead, decompression, CPU and peak memory. Apply only if expected savings exceed rewrite cost plus uncertainty margin; use hysteresis and cooldown to avoid oscillation. Group fields using observed co-access, with bounded candidate search; compare against fixed row and column baselines.

## Publication and recovery

Future snapshots use append-only segments and checksummed manifests. Commit records are published only after data durability; recovery selects the latest valid complete generation. Single-writer locking and reader snapshot isolation are design goals, not implemented guarantees. Remote reads require immutable object versions or conditional range requests to avoid mixing generations.

## Threat model

Treat all file bytes as hostile. Validate bounds before allocation, reject overflow and unsupported codecs, cap decompression and recursion, fuzz parsers. Hashes detect corruption but do not authenticate an untrusted publisher without a trusted root or signature. Historical snapshots can retain deleted sensitive information; explicit retention and compaction policies are required.

## Scope

Genesis is a small fixed-width integer profile. General schemas, segment manifests, cryptographic identity, compression, remote IO, and adaptation are later milestones. No SQL, ACID or universal data model claims.
