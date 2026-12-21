# Validation v0.3.1

[CI run 66](https://github.com/charlesmmorais/morph/actions/runs/50721289959) confirmed tests and release builds on Windows, Linux and macOS for commit 3f6f22d1bbc20946a47f245096eedd0b68ce3b4f (v0.3.0).

## Independent conformance

The Python generator tools/golden.py uses struct and hashlib without calling Rust. It produces two hexadecimal MORPH002 files (row and column), a shared MLID and two MPIDs. The pinned tests/golden.txt reference was independently calculated in Python. The Rust test verifies hashes, decoding and rejection of every truncated prefix. CI regenerates the reference and compares it with the versioned fixture.

```sh
python tools/golden.py golden.txt
cargo test
cargo build --release
```

Expected MLID: `0eddcd3afd8e62cdeed968c9a306d8e4c588b0a5ecfb16e675e7a8cfc5ef9487`.

Passing v0.3.0 does not establish that new v0.3.1 tests pass. Benchmarks, fuzzing, typed CLI and import/export remain pending. No performance superiority demonstrated. Next experiment: measure full reads and projection across fixed layouts using deterministic data within Structure limits, repetitions and hardware metadata.

## EXP-001

![Conformance](../assets/conformance.svg)

| ID | Name |
|---|---|
| 1 | Olá |
| 2 | NULL |

Sizes checked directly from the committed hexadecimal fixture: 90 / 98 bytes. [CI 76](https://github.com/charlesmmorais/morph/actions/runs/50721479194).
