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

Prior evidence: [CI v0.4.3](https://github.com/charlesmmorais/morph/actions/runs/50724123202) all three OS passed; [CI v0.4.4](https://github.com/charlesmmorais/morph/actions/runs/50724364987) Ubuntu passed, Windows/macOS running when checked. EXP-003 CSV artifacts available in v0.4.3 CI, not yet analyzed. New tests await CI. Not fuzzing, security audit or formal proof. Memory milestone gated on validation and results analysis. Previous visual inspection pending.
