# Roadmap

**English** | [Português (Brasil)](ROADMAP.pt-BR.md)

- M00 Genesis: bounded integer format, row/column conversion, malformed input tests, CI.
- M01 Structure: typed schema, field IDs, independent segments and projection.
- M02 Identity: canonical serialization, cryptographic hashes, golden vectors.
- M03 Density: bounded codecs and measured selection.
- M04 Memory: immutable manifests, snapshots, crash-injection tests.
- M05 Horizon: range reads and consistency checks.
- M06 Evolution: workload traces, cost model, adaptation and comparative benchmarks.
- M07 Dimensions: evaluate nested and multidimensional profiles.
- M08 Bridge: Arrow interoperability and independent reader.
- v1.0: stable specification only after conformance, fuzzing, recovery and interoperability gates.

Every milestone requires tests, specification changes, documented limitations and reproducible evidence. No dates or performance guarantees are implied.

Universality is cross-cutting: define profile contracts from M02; progressively validate documents, time series, graphs, tensors, vectors, geometries, sparse matrices and binary objects with profile-specific conformance criteria. M07 does not imply complete universal support.

## Outstanding work before Density

Confirm Genesis/Structure/Identity CI and tests; add independent vectors, fuzzing, typed CLI, CSV/JSON import/export and initial benchmarks. Code publication does not close a milestone. [Consolidated vision](docs/VISION.md).

## Density Semantic — v0.4.1 experimental

![Semantic architecture](assets/semantic.svg)

Field segments, Raw/RLE/Zstd, selective projection and MLID preservation. [Specification and mathematical model](spec/SEMANTIC.md). CI pending; Delta, dictionary, bit packing and hybrid groups planned.

## v0.4.2 — Density Intelligence

Delta, Bit Packing and Dictionary primitives; container integration and EXP-003 pending. [Mathematical models and protocol](spec/CODECS.md). v0.4.1 CI 109 passed; new tests unconfirmed.

## v0.4.3 — Density Integration

MORPH005: Packing and Delta + Packing for I64 without nulls; compatible MORPH004 reader. [Specification and mathematical models](spec/INTEGRATION.md). CI, Dictionary and hybrid groups pending.

## v0.4.4 — Density Hybrid

MORPH006 compressed contiguous groups; MORPH007 UTF8 Dictionary. [Specification, example and mathematics](spec/HYBRID.md). CI pending. Next: v0.4.5 Density Validation; v0.5 Memory; v0.6 Horizon; v0.7 Evolution; v0.8 Dimensions; v0.9 Bridge; v1.0 Morph.

## v0.4.5 — Density Validation

[Criteria, tests and evidence](docs/DENSITY-VALIDATION.md). CI pending; Memory gated on validation.
