# Validation v0.3.1

A execução [CI 66](https://github.com/charlesmmorais/morph/actions/runs/50721289959) confirmou testes e build release em Windows, Linux e macOS para o commit 3f6f22d1bbc20946a47f245096eedd0b68ce3b4f (v0.3.0).

## Conformidade independente

O gerador Python tools/golden.py usa struct e hashlib, sem chamar Rust. Produz dois arquivos MORPH002 em hexadecimal (linhas e colunas), MLID comum e dois MPIDs. A referência tests/golden.txt foi calculada independentemente em Python. O teste Rust verifica os hashes, decodificação e rejeição de todos os prefixos truncados. CI regenera a referência e compara com o arquivo versionado.

```sh
python tools/golden.py golden.txt
cargo test
cargo build --release
```

MLID esperado: `0eddcd3afd8e62cdeed968c9a306d8e4c588b0a5ecfb16e675e7a8cfc5ef9487`.

A aprovação da v0.3.0 não comprova a aprovação dos novos testes v0.3.1. Benchmarks, fuzzing, CLI tipada e importação/exportação permanecem pendentes. Nenhuma superioridade de desempenho demonstrada. Próximo experimento: medir leitura integral e projeção em layouts fixos com dados determinísticos, tamanhos dentro dos limites Structure, repetições e registro de hardware.
