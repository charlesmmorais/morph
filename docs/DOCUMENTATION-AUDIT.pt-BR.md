# Auditoria documental — v0.4.2

Revisão retrospectiva dos conceitos discutidos desde Genesis. A fonte permanente é o repositório; não se trata de transcrição literal do chat.

| Marco | Evidência documental |
|---|---|
| Genesis e visão universal | [Visão](VISION.pt-BR.md), [formato](../spec/FORMAT.pt-BR.md) |
| Structure | [Especificação](../spec/STRUCTURE.pt-BR.md), [morfologias](../assets/morphologies.pt-BR.svg) |
| Identity | [Especificação](../spec/IDENTITY.pt-BR.md), [identidade](../assets/identity.pt-BR.svg), [Merkle](../assets/merkle.pt-BR.svg) |
| Validation | [EXP-001](VALIDATION.pt-BR.md), [conformidade](../assets/conformance.pt-BR.svg) |
| Benchmark Lab | [EXP-002](BENCHMARK.pt-BR.md), [diagrama](../assets/benchmark-lab.pt-BR.svg) |
| Density | [Especificação](../spec/DENSITY.pt-BR.md) |
| Semantic | [Especificação e comparação](../spec/SEMANTIC.pt-BR.md), [diagrama](../assets/semantic.pt-BR.svg) |
| Intelligence | [Fórmulas e exemplos](../spec/CODECS.pt-BR.md), [simulador](../examples/bit-packing.html) |

Correções: README desatualizado, diagrama do laboratório, estimativas de projeção, tabela interna de formatos e exemplo EXP-001. Vetores conferidos por comprimento hexadecimal: 90 e 98 bytes. Não foram alterados código Rust ou versão.

## v0.4.5

Os 26 SVGs dos dois READMEs foram renderizados com librsvg e conferidos em miniatura. O JavaScript do simulador passou em 18 casos no Node com DOM simulado. A inspeção em navegador e a revisão integral continuam abertas. [Development](DEVELOPMENT.pt-BR.md).

[Resultados medidos](DENSITY-RESULTS.pt-BR.md) · EXP-002 / EXP-003
