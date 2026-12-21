# Density Validation v0.4.5

![Flow](../assets/density-validation.svg)

Goal: reversibility, logical identity, binary compatibility and rejection of malformed files. No new format. For each encoding C require $decode_C(encode_C(D))=D$ and $MLID(decode_C(encode_C(D)))=MLID(D)$. Projection preserves schema order and values: $project_C(D,Q)=project(D,Q)$.

| Test | Coverage |
|---|---|
| Cross-format roundtrip | MORPH002/003/006/007 |
| Compatibility | raw MORPH004/005/007 fixtures constructed in test, not independent historical files |
| Edge values | i64 min/max, NULL, UTF8 Olá, negative zero and payload NaN |
| Projection | reordered, duplicate and unknown IDs |
| Malformed files | every truncated prefix of two samples and trailing byte |
[CI v0.4.4](https://github.com/charlesmmorais/morph/actions/runs/50724364987) · [CI v0.4.5](https://github.com/charlesmmorais/morph/actions/runs/50724630573)

Both passed on Ubuntu, Windows and macOS. Fuzzing and a security audit remain open.

[Measured results](DENSITY-RESULTS.md) · EXP-002 / EXP-003
