# MORPH

**English** | [Português (Brasil)](README.pt-BR.md)

**Morphological Data Format — Data evolves. So should its format.**

MORPH is an experimental, self-describing binary data format designed to separate logical data identity from physical representation. Its goal is to enable workload-aware storage evolution without changing the meaning of the stored information.

> Status: Structure (0.2.0 development). Not production-ready. No performance superiority or scientific novelty is claimed.

## Why MORPH?

Data access patterns change. A dataset may be ingested sequentially, queried analytically, then retrieved record by record. MORPH investigates whether a portable file can accommodate these changing requirements while retaining a verifiable logical identity.

## Comparison

| Capability | CSV | JSON | Parquet | Arrow IPC | MORPH target |
|---|---|---|---|---|---|
| Self-describing typed schema | No | Partial | Yes | Yes | Yes |
| Column projection | Scan | Scan | Yes | Yes | Yes |
| Row-oriented physical layout | Yes | Common | No | No | Yes |
| Multiple physical layouts per dataset | No | No | Limited | Limited | Yes |
| Workload-driven layout evolution | External | External | External | External | Planned |
| Layout-independent logical identity | External | External | External | External | Planned |
| Structural snapshots | External | External | External | External | Planned |
| Remote selective reads | Limited | Limited | Yes | Possible | Planned |

Comparison concerns native format capabilities, not surrounding database or lakehouse systems. MORPH targets are not benchmark results.

## Architecture

Logical dataset → canonical identity → physical layout → independently encoded segments → manifest.

The initial prototype implements a bounded binary container for rectangular signed 64-bit integer datasets, row and column layouts, and deterministic layout conversion. It is deliberately not a database, SQL engine, or transaction manager.

The Structure library adds typed schemas, nullable values, grouped-field segments and seek-based projection. See [Structure specification](spec/STRUCTURE.md). The CLI still uses Genesis.

## Quick start

Requires stable Rust.

```sh
cargo test
cargo run -- create example.morph
cargo run -- inspect example.morph
cargo run -- transpose example.morph column.morph
```

## Documentation

- [Vision and architecture](docs/ARCHITECTURE.md)
- [Binary specification](spec/FORMAT.md)
- [Research and evaluation](docs/RESEARCH.md)
- [Roadmap](ROADMAP.md)
- [Changelog](CHANGELOG.md)

## Contributing

Use small reviewed changes, reproducible tests, and explicit specification updates. Never advertise planned features as implemented. Security-sensitive parser changes require malformed-input tests.

License selection pending maintainer confirmation.
