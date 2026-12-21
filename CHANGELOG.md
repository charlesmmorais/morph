# Changelog

## 0.4.0 — Density (development)

- MORPH003 envelope, bounded raw/RLE blocks, tests and bilingual specification. CI pending.

## 0.3.2 — Benchmark Lab (development)

- Deterministic benchmark, raw CSV, cross-platform CI and bilingual documentation. v0.3.1 CI 76 passed; new results pending.

**English** | [Português (Brasil)](CHANGELOG.pt-BR.md)

## Unreleased — Identity (0.3.0 development)

- SHA-256 MLID and MPID, LogicalProfile interface, experimental Merkle root and verification against trusted hashes.
- Bilingual specification and invariance tests; execution unconfirmed.
- MSID, Merkle proofs and additional profiles pending.

## Unreleased — Structure (0.2.0 development)

- Typed schemas, nullable values, grouped layouts and seek-based projection in the library.
- MORPH002 draft specification and tests; CI results not verified.

## Genesis (0.1.0 development)

- Initial experimental binary profile for rectangular signed 64-bit integer datasets.
- Row-major and column-major encoding and deterministic conversion.
- Experimental CLI and malformed-input tests.
- Cross-platform CI configuration; execution results are not asserted here.
- English and Brazilian Portuguese documentation.

No stable release or benchmark result is claimed.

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
