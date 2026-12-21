# Roteiro de desenvolvimento

[English](ROADMAP.md) | **Português (Brasil)**

- M00 Genesis: formato limitado de inteiros, conversão por linhas/colunas, testes de entradas malformadas e CI.
- M01 Structure: esquema tipado, identificadores de campos, segmentos independentes e projeção.
- M02 Identity: serialização canônica, hashes criptográficos e vetores de referência.
- M03 Density: codecs com limites e seleção baseada em medições.
- M04 [Memory v0.5.0](spec/MEMORY.pt-BR.md) armazena snapshots imutáveis de tabelas no MORPH008. Um manifesto incremental reaproveita tabelas inalteradas. Cada MSID vincula uma geração à anterior. A seguir, validar perda física de energia. [MORPH Graph](spec/GRAPH.pt-BR.md) com especificação do perfil e invariantes dos snapshots.
- [Memory Temporal v0.5.1](spec/TEMPORAL.pt-BR.md) seleciona os fatos válidos em um instante conforme registrados em uma geração exata. A API Rust compara registros completos por chave I64. Os bytes do MORPH008 permanecem compatíveis.
- [Memory Branches v0.5.2](spec/BRANCHES.pt-BR.md) introduz ramos nomeados no MORPH009. Cada ramo começa compartilhando os segmentos de tabela de um snapshot existente. Históricos MORPH008 continuam lineares.
- [Memory Merge v0.5.3](spec/MERGE.pt-BR.md) reconcilia uma tabela com chave entre dois ramos. Alterações independentes são combinadas automaticamente. Conflitos de registro ou campo exigem decisões explícitas. Use a v0.5.3 ou posterior para ler arquivos mesclados.
- [Memory Compaction v0.5.4](spec/COMPACTION.pt-BR.md) cria um arquivo MORPH010 separado, somente para leitura. Escolha entre preservar o histórico completo ou manter os últimos N snapshots por ramo. Apenas o modo integral permite restaurar a origem.
- M05 [Horizon v0.6.0](spec/HORIZON.pt-BR.md) lê colunas e intervalos de linhas de tabelas imutáveis MORPH011. Um filtro I64 pode eliminar grupos inteiros. Os leitores local e HTTPS verificam o diretório e cada página solicitada. [EXP-005](docs/EXP-005.pt-BR.md) mede bytes locais.
- [Horizon Intelligence v0.6.1](spec/INTELLIGENCE.pt-BR.md) combina filtros AND/OR aninhados, cache de páginas verificadas, união de intervalos e leituras HTTP paralelas opcionais. Os arquivos MORPH011 continuam compatíveis. [EXP-006](docs/EXP-006.pt-BR.md) retornou as mesmas 256 linhas com **8 requisições separadas, 4 agrupadas ou 0 com o cache quente** após a abertura. A união com lacunas transferiu 25% mais bytes. A seguir, variar serviços e medir latências extremas.
- M06 [Evolution v0.7.0](spec/EVOLUTION.pt-BR.md) usa as projeções observadas para escolher entre o layout atual, linhas, colunas e grupos de campos lidos juntos. Só devolve uma cópia MORPH002 verificada quando a economia estimada cobre a reescrita e uma margem de segurança, respeitado o intervalo entre mudanças. A origem permanece intacta. [EXP-007](docs/EXP-007.pt-BR.md) mediu **66,5% menos bytes lidos** para pares frequentes e **83,1% menos** para campos isolados. Para um par raro, manter o original custou menos. O ensaio mede leituras da aplicação em memória. A seguir, calibrar custos e testar mudanças de carga.
- M07 [Dimensions v0.8.0](spec/DIMENSIONS.pt-BR.md) armazena multigrafos dirigidos com propriedades no MORPH012. Lista de arestas, CSR e CSC compartilham a mesma identidade lógica. CSR indexa saídas e CSC indexa entradas. A seguir, avaliar perfis aninhados, tensores e manifestos mistos.
- [Graph Intelligence v0.8.1](spec/GRAPH-INTELLIGENCE.pt-BR.md) inclui BFS, DFS, caminhos com o mínimo de saltos, detecção de ciclos dirigidos, componentes fracos, centralidade de grau e estimativas de comunidades por propagação de rótulos. [EXP-009](docs/EXP-009.pt-BR.md) testou **2.000.000 de arestas e 32.768 vértices** em memória. A sessão pode manter CSR e CSC juntos. As consultas observadas orientam a seleção de um único layout para um arquivo MORPH012 compatível.
- [Graph Analytics v0.8.2](spec/GRAPH-ANALYTICS.pt-BR.md) inclui PageRank, caminhos ponderados com Dijkstra, intermediação de Brandes, componentes fortes, arestas em ciclos, comunidades por Louvain e sinais estruturais. A visão de leitura preserva o MORPH012. [EXP-010](docs/EXP-010.pt-BR.md) compara Louvain e propagação de rótulos em 60 empresas fictícias. Ambos recuperaram os seis grupos com uma ligação externa por empresa. Com mais ligações, modularidade e concordância com os grupos conhecidos divergiram. A seguir, variar tamanhos de grupos e resolução.
- [Graph Query v0.8.3](spec/GRAPH-QUERY.pt-BR.md) · [EXP-011](docs/EXP-011.pt-BR.md) · Consulte arquivos de grafos nativos com `MATCH`, `WHERE` e `RETURN`. Explore trilhas de até oito saltos, agrupe linhas e obtenha PageRank ou comunidades de Louvain pela linha de comando.
- [Graph Performance v0.8.4](spec/GRAPH-PERFORMANCE.pt-BR.md) · [EXP-012](docs/EXP-012.pt-BR.md) · Encontre empresas com um investidor comum, reutilize índices de vértices e escolha até 16 executores. O planejador compara os custos de começar por cada extremo.
- [Graph Storage v0.8.5](spec/GRAPH-STORAGE.pt-BR.md) · [EXP-013](docs/EXP-013.pt-BR.md) · MORPH013 armazena segmentos de grafo com índices de saída e entrada. Leia um vértice, uma aresta ou uma vizinhança diretamente do disco. O leitor Rust verifica páginas sob demanda. Um leitor independente em Python usa `mmap`.
- [Graph Execution v0.8.6](spec/GRAPH-EXECUTION.pt-BR.md) · [EXP-014](docs/EXP-014.pt-BR.md) · Execute `MATCH` diretamente em arquivos MORPH013. O leitor filtra vértices e arestas durante a travessia dos segmentos, escolhe o início pelo custo estimado de páginas e pode reutilizar índices persistentes de vértices.
- M08 Bridge: interoperabilidade Arrow e leitor independente.
- v1.0: especificação estável somente após atender aos critérios de conformidade, fuzzing, recuperação e interoperabilidade.

Cada marco exige testes, alterações na especificação, limitações documentadas e evidências reproduzíveis. Não há compromisso de datas ou garantias de desempenho.

A universalidade é transversal: definir contratos de perfis desde M02; validar documentos, séries temporais, grafos, tensores, vetores, geometrias, matrizes esparsas e objetos binários progressivamente, com critérios próprios de conformidade. M07 não implica suporte universal completo.

## Trabalho em aberto

Ampliar vetores independentes, testar entradas aleatórias, desenvolver CLI tipada e importação/exportação CSV e JSON. Medir a seleção de codecs no arquivo completo. [Visão consolidada](docs/VISION.pt-BR.md).

## Density Semantic — v0.4.1 experimental

![Arquitetura semântica](assets/semantic.pt-BR.svg)

Segmentos por campo, Raw/RLE/Zstd, projeção seletiva e preservação de MLID. [Especificação e modelo matemático](spec/SEMANTIC.pt-BR.md).

## v0.4.2 — Density Intelligence

Primitivas Delta, Bit Packing e Dictionary. [Modelos matemáticos e protocolo](spec/CODECS.pt-BR.md).

## v0.4.3 — Density Integration

MORPH005: Packing e Delta + Packing para I64 sem nulos; leitor MORPH004 compatível. [Especificação e modelos matemáticos](spec/INTEGRATION.pt-BR.md).

## v0.4.4 — Density Hybrid

MORPH006 grupos contíguos comprimidos; MORPH007 Dictionary UTF8. [Especificação, exemplo e matemática](spec/HYBRID.pt-BR.md).

## v0.4.5 — Density Validation

[Critérios, testes e evidências](docs/DENSITY-VALIDATION.pt-BR.md). CI aprovada em Ubuntu, Windows e macOS. [Resultados medidos](docs/DENSITY-RESULTS.pt-BR.md).
