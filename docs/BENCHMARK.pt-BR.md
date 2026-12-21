# Benchmark Lab — EXP-002

Objetivo: medir efeitos da morfologia sobre leitura integral, projeção de um campo, projeção de dois campos e transformação entre layouts. Hipótese: projeções estreitas leem menos bytes em grupos menores, mas custo de CPU e metadados pode alterar a vantagem. Não é comparação com formatos externos.

## Protocolo

O exemplo Rust gera oito campos i64 não nulos, com valor (linha × 31 + coluna × 17) mod 1009. Executar com 10000 e 100000 linhas, respeitando limites Structure. Layouts: grupo único, oito grupos unitários, grupos híbridos 2/3/3. Valida MLID de cada arquivo antes de medir. Duas rodadas de aquecimento e dez medidas; ordem dos layouts rotacionada. Mede tempo de decodificação em memória, bytes efetivamente lidos pelo leitor instrumentado, tamanho de arquivo e tempo de conversão (decodificar e recodificar). Não mede disco, rede, energia nem pico de memória. Não inclui verificação criptográfica no tempo medido. Não extrapolar para produção.

```sh
cargo run --release --example benchmark_lab -- 10000 > benchmark.csv
```

CI publica CSV por sistema. Registrar CPU, RAM, SO, versão Rust e commit ao executar localmente. Calcular mediana e p95 por operação/layout, mantendo amostras brutas. Resultados ainda não confirmados.

## EXP-001 — correção e evidência

[CI 76](https://github.com/charlesmmorais/morph/actions/runs/50721479194) retornou sucesso para v0.3.1. O vetor independente contém linhas (1, Olá) e (2, NULL). Tamanhos recalculados: 90 e 98 bytes (corrige 86/94 informados anteriormente). MLID comum: 0eddcd3afd8e62cdeed968c9a306d8e4c588b0a5ecfb16e675e7a8cfc5ef9487. Python gera bytes e hashes a partir da especificação; Rust decodifica e compara identidades e rejeita prefixos truncados. Isso valida o caso de referência, não todos os dados possíveis.

![Fluxo de conformidade](../assets/conformance.pt-BR.svg)

## Próximos passos

Confirmar CI v0.3.2, coletar resultados, ampliar distribuições e tipos, medir memória e disco, adicionar fuzzing e CLI tipada. Density deverá medir compressão e custo de decodificação sem alterar MLID.

## Arquitetura e previsão analítica

![Laboratório](../assets/benchmark-lab.pt-BR.svg)

Para 10.000 registros, oito campos e nove bytes por célula, a projeção do primeiro campo lê teoricamente 720 kB em Row, 180 kB em Hybrid e 90 kB em Column, excluindo metadados. Economia: 75% e 87,5%. $B=nkg$, com n registros, k campos no grupo e g bytes por célula. Menor volume não garante menor latência. CI 87 aprovada; CSV medido não recuperado.
