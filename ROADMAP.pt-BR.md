# Roteiro de desenvolvimento

[English](ROADMAP.md) | **Português (Brasil)**

- M00 Genesis: formato limitado de inteiros, conversão por linhas/colunas, testes de entradas malformadas e CI.
- M01 Structure: esquema tipado, identificadores de campos, segmentos independentes e projeção.
- M02 Identity: serialização canônica, hashes criptográficos e vetores de referência.
- M03 Density: codecs com limites e seleção baseada em medições.
- M04 Memory: manifestos imutáveis, snapshots e testes de injeção de falhas.
- M05 Horizon: leituras por intervalos e verificações de consistência.
- M06 Evolution: registros de cargas, modelo de custo, adaptação e benchmarks comparativos.
- M07 Dimensions: avaliar perfis aninhados e multidimensionais.
- M08 Bridge: interoperabilidade Arrow e leitor independente.
- v1.0: especificação estável somente após atender aos critérios de conformidade, fuzzing, recuperação e interoperabilidade.

Cada marco exige testes, alterações na especificação, limitações documentadas e evidências reproduzíveis. Não há compromisso de datas ou garantias de desempenho.

A universalidade é transversal: definir contratos de perfis desde M02; validar documentos, séries temporais, grafos, tensores, vetores, geometrias, matrizes esparsas e objetos binários progressivamente, com critérios próprios de conformidade. M07 não implica suporte universal completo.

## Pendências antes de Density

Confirmar CI e testes Genesis/Structure/Identity; adicionar vetores independentes, fuzzing, CLI tipada, importação/exportação CSV/JSON e benchmarks iniciais. A publicação de código não encerra o marco. [Visão consolidada](docs/VISION.pt-BR.md).

## Density Semantic — v0.4.1 experimental

![Arquitetura semântica](assets/semantic.pt-BR.svg)

Segmentos por campo, Raw/RLE/Zstd, projeção seletiva e preservação de MLID. [Especificação e modelo matemático](spec/SEMANTIC.pt-BR.md). CI pendente; Delta, dicionário, bit packing e grupos híbridos planejados.

## v0.4.2 — Density Intelligence

Primitivas Delta, Bit Packing e Dictionary; integração ao contêiner e EXP-003 pendentes. [Modelos matemáticos e protocolo](spec/CODECS.pt-BR.md). CI 109 da v0.4.1 aprovada; novos testes não confirmados.

## v0.4.3 — Density Integration

MORPH005: Packing e Delta + Packing para I64 sem nulos; leitor MORPH004 compatível. [Especificação e modelos matemáticos](spec/INTEGRATION.pt-BR.md). CI, Dictionary e grupos híbridos pendentes.

## v0.4.4 — Density Hybrid

MORPH006 grupos contíguos comprimidos; MORPH007 Dictionary UTF8. [Especificação, exemplo e matemática](spec/HYBRID.pt-BR.md). CI pendente. Próximo: v0.4.5 Density Validation; v0.5 Memory; v0.6 Horizon; v0.7 Evolution; v0.8 Dimensions; v0.9 Bridge; v1.0 Morph.

## v0.4.5 — Density Validation

[Critérios, testes e evidências](docs/DENSITY-VALIDATION.pt-BR.md). CI pendente; Memory condicionado à validação.
