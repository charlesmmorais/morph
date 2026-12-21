# Documentation audit — v0.4.2

Retrospective review of concepts discussed since Genesis. The repository is the permanent source; this is not a verbatim chat transcript.

| Milestone | Documentation evidence |
|---|---|
| Genesis and universal vision | [Vision](VISION.md), [format](../spec/FORMAT.md) |
| Structure | [Specification](../spec/STRUCTURE.md), [morphologies](../assets/morphologies.svg) |
| Identity | [Specification](../spec/IDENTITY.md), [identity](../assets/identity.svg), [Merkle](../assets/merkle.svg) |
| Validation | [EXP-001](VALIDATION.md), [conformance](../assets/conformance.svg) |
| Benchmark Lab | [EXP-002](BENCHMARK.md), [diagram](../assets/benchmark-lab.svg) |
| Density | [Specification](../spec/DENSITY.md) |
| Semantic | [Specification and comparison](../spec/SEMANTIC.md), [diagram](../assets/semantic.svg) |
| Intelligence | [Formulae and examples](../spec/CODECS.md), [simulator](../examples/bit-packing.html) |

Corrections: outdated README, lab diagram, projection estimates, internal format comparison and EXP-001 example. Fixture sizes checked from hexadecimal length: 90 and 98 bytes. Rust code and version unchanged.

## v0.4.5

All 26 README SVGs were rendered through librsvg and reviewed as thumbnails. Simulator JavaScript passed 18 cases in Node with a mock DOM. Browser inspection and full editorial review remain open. [Development](DEVELOPMENT.md).

[Measured results](DENSITY-RESULTS.md) · EXP-002 / EXP-003
