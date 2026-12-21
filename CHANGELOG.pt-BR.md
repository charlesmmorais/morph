# Histórico de alterações

## 0.8.6 — Graph Execution · Experimental

- [Graph Execution v0.8.6](spec/GRAPH-EXECUTION.pt-BR.md) · [EXP-014](docs/EXP-014.pt-BR.md) · Execute `MATCH` diretamente em arquivos MORPH013. O leitor filtra vértices e arestas durante a travessia dos segmentos, escolhe o início pelo custo estimado de páginas e pode reutilizar índices persistentes de vértices.
- Inclui `DiskSession`, `morph-storage query` e `morph-storage index`, execução paralela por segmento e caches adaptativos. Arquivos MORPH013 mantêm a compatibilidade.

## 0.8.5 — Graph Storage · Experimental

- [Graph Storage v0.8.5](spec/GRAPH-STORAGE.pt-BR.md) · [EXP-013](docs/EXP-013.pt-BR.md) · MORPH013 armazena segmentos de grafo com índices de saída e entrada. Leia um vértice, uma aresta ou uma vizinhança diretamente do disco. O leitor Rust verifica páginas sob demanda. Um leitor independente em Python usa `mmap`.
- Inclui comandos de conversão, consulta e auditoria no `morph-storage`. Arquivos e leitores MORPH012 mantêm a compatibilidade.

## 0.8.4 — Graph Performance · Experimental

- [Graph Performance v0.8.4](spec/GRAPH-PERFORMANCE.pt-BR.md) · [EXP-012](docs/EXP-012.pt-BR.md) · Encontre empresas com um investidor comum, reutilize índices de vértices e escolha até 16 executores. O planejador compara os custos de começar por cada extremo.
- Inclui `Graph::in_memory`, `query::Session`, `--index` e `--workers`. Consultas agrupadas contabilizam chaves serializadas únicas e descartam os valores de entrada após agregá-los.

## 0.8.3 — Graph Query · Experimental

- [Graph Query v0.8.3](spec/GRAPH-QUERY.pt-BR.md) · [EXP-011](docs/EXP-011.pt-BR.md) · Consulte arquivos de grafos nativos com `MATCH`, `WHERE` e `RETURN`. Explore trilhas de até oito saltos, agrupe linhas e obtenha PageRank ou comunidades de Louvain pela linha de comando.
- Inclui `Reader::query`, `morph-query`, saída determinística e testes multiplataforma da CLI. MORPH012 permanece inalterado.

## 0.8.2 — Graph Analytics · Experimental

- [Graph Analytics v0.8.2](spec/GRAPH-ANALYTICS.pt-BR.md) inclui PageRank, caminhos ponderados com Dijkstra, intermediação de Brandes, componentes fortes, arestas em ciclos, comunidades por Louvain e sinais estruturais. A visão de leitura preserva o MORPH012.
- [EXP-010](docs/EXP-010.pt-BR.md) compara Louvain e propagação de rótulos em 60 empresas fictícias. Ambos recuperaram os seis grupos com uma ligação externa por empresa. Com mais ligações, modularidade e concordância com os grupos conhecidos divergiram. [CI](https://github.com/charlesmmorais/morph/actions/runs/50841841553)

## 0.8.1 — Graph Intelligence · Experimental

- [Graph Intelligence v0.8.1](spec/GRAPH-INTELLIGENCE.pt-BR.md) inclui BFS, DFS, caminhos com o mínimo de saltos, detecção de ciclos dirigidos, componentes fracos, centralidade de grau e estimativas de comunidades por propagação de rótulos.
- [EXP-009](docs/EXP-009.pt-BR.md) testou **2.000.000 de arestas e 32.768 vértices** em memória. A sessão pode manter CSR e CSC juntos. As consultas observadas orientam a seleção de um único layout para um arquivo MORPH012 compatível. [CI](https://github.com/charlesmmorais/morph/actions/runs/50837531340)

## 0.8.0 — Dimensions · Experimental

- [Dimensions v0.8.0](spec/DIMENSIONS.pt-BR.md) armazena multigrafos dirigidos com propriedades no MORPH012. Lista de arestas, CSR e CSC compartilham a mesma identidade lógica. CSR indexa saídas e CSC indexa entradas.
- GraphStore valida referências em snapshots lineares exclusivos de grafos. Manifestos com perfis mistos continuam em estudo.
- [EXP-008](docs/EXP-008.pt-BR.md) compara três layouts com 512 vértices e 4.096 arestas. Cada índice acrescentou 18.436 bytes. Consulte as medidas de construção, abertura, percurso e armazenamento. [CI](https://github.com/charlesmmorais/morph/actions/runs/50812616141)

## 0.7.0 — Evolution · Experimental

- [Evolution v0.7.0](spec/EVOLUTION.pt-BR.md) usa as projeções observadas para escolher entre o layout atual, linhas, colunas e grupos de campos lidos juntos. Só devolve uma cópia MORPH002 verificada quando a economia estimada cobre a reescrita e uma margem de segurança, respeitado o intervalo entre mudanças. A origem permanece intacta.
- [EXP-007](docs/EXP-007.pt-BR.md) mediu **66,5% menos bytes lidos** para pares frequentes e **83,1% menos** para campos isolados. Para um par raro, manter o original custou menos. O ensaio mede leituras da aplicação em memória.
- Os 56 testes passaram no Ubuntu, Windows e macOS. Os três reproduziram as mesmas 16 linhas do CSV. [CI](https://github.com/charlesmmorais/morph/actions/runs/50805601291)

## 0.6.1 — Horizon Intelligence · Experimental

- [Horizon Intelligence v0.6.1](spec/INTELLIGENCE.pt-BR.md) combina filtros AND/OR aninhados, cache de páginas verificadas, união de intervalos e leituras HTTP paralelas opcionais. Os arquivos MORPH011 continuam compatíveis.
- [EXP-006](docs/EXP-006.pt-BR.md) retornou as mesmas 256 linhas com **8 requisições separadas, 4 agrupadas ou 0 com o cache quente** após a abertura. A união com lacunas transferiu 25% mais bytes.

## 0.6.0 — Horizon · Experimental

- [Horizon v0.6.0](spec/HORIZON.pt-BR.md) lê colunas e intervalos de linhas de tabelas imutáveis MORPH011. Um filtro I64 pode eliminar grupos inteiros. Os leitores local e HTTPS verificam o diretório e cada página solicitada.
- Inclui lotes limitados, gravação incremental, ETags fixados, vetor Python independente e [EXP-005](docs/EXP-005.pt-BR.md). [CI](https://github.com/charlesmmorais/morph/actions/runs/50793558659)

## 0.5.4 — Memory Compaction · Experimental

- [Memory Compaction v0.5.4](spec/COMPACTION.pt-BR.md) cria um arquivo MORPH010 separado, somente para leitura. Escolha entre preservar o histórico completo ou manter os últimos N snapshots por ramo. Apenas o modo integral permite restaurar a origem.
- Deduplicação exata de tabelas, publicação verificada e tamanhos medidos no EXP-004. [CI](https://github.com/charlesmmorais/morph/actions/runs/50791075296)

## 0.5.3 — Memory Merge · Experimental

- [Memory Merge v0.5.3](spec/MERGE.pt-BR.md) reconcilia uma tabela com chave entre dois ramos. Alterações independentes são combinadas automaticamente. Conflitos de registro ou campo exigem decisões explícitas. Use a v0.5.3 ou posterior para ler arquivos mesclados.
- Ancestralidade por objeto, rejeição de planos desatualizados, reexecução verificada e vetor binário independente. [CI](https://github.com/charlesmmorais/morph/actions/runs/50786992894)

## 0.5.2 — Memory Branches · Experimental

- [Memory Branches v0.5.2](spec/BRANCHES.pt-BR.md) introduz ramos nomeados no MORPH009. Cada ramo começa compartilhando os segmentos de tabela de um snapshot existente. Históricos MORPH008 continuam lineares.
- Gravações por ramo, consultas históricas, testes de recuperação e vetor binário independente. [CI](https://github.com/charlesmmorais/morph/actions/runs/50780574625)

## 0.5.1 — Memory Temporal · Experimental

- [Memory Temporal v0.5.1](spec/TEMPORAL.pt-BR.md) seleciona os fatos válidos em um instante conforme registrados em uma geração exata. A API Rust compara registros completos por chave I64. Os bytes do MORPH008 permanecem compatíveis.
- Inclui busca por geração, validação de vigência, comparação de inserções, alterações e exclusões e linha do tempo bilíngue. [CI](https://github.com/charlesmmorais/morph/actions/runs/50727817930)

## 0.5.0 — Memory · Experimental

- [Memory v0.5.0](spec/MEMORY.pt-BR.md) armazena snapshots imutáveis de tabelas no MORPH008. Um manifesto incremental reaproveita tabelas inalteradas. Cada MSID vincula uma geração à anterior.
- Escritor exclusivo, abertura estrita, recuperação explícita do prefixo e vetor binário independente. [CI · Ubuntu, Windows, macOS](https://github.com/charlesmmorais/morph/actions/runs/50727031897)

## 0.5 Memory · Projeto preliminar, sem lançamento

- [MORPH Graph](spec/GRAPH.pt-BR.md) define um multigrafo dirigido com propriedades, IDs estáveis, bytes canônicos e referências entre objetos do mesmo snapshot para a v0.5 Memory. O armazenamento e os percursos em Rust estão previstos para a v0.8 Dimensions.
- Incluídos diagramas e exemplos executáveis de identidade. O formato tabular permanece inalterado.

## 0.4.0 — Density (desenvolvimento)

- Envelope MORPH003, blocos raw/RLE limitados, testes e especificação bilíngue. CI pendente.

## 0.3.2 — Benchmark Lab (desenvolvimento)

- Benchmark determinístico, CSV bruto, CI multiplataforma e documentação bilíngue. CI 76 da v0.3.1 aprovada; novos resultados pendentes.

[English](CHANGELOG.md) | **Português (Brasil)**

## Não lançado — Identity (0.3.0 em desenvolvimento)

- MLID e MPID com SHA-256, interface LogicalProfile, raiz Merkle experimental e verificação contra hashes confiáveis.
- Especificação bilíngue e testes de invariância; execução não confirmada.
- MSID, provas Merkle e demais perfis pendentes.

## Não lançado — Structure (0.2.0 em desenvolvimento)

- Esquemas tipados, valores nulos, layouts agrupados e projeção por seek na biblioteca.
- Especificação MORPH002 e testes; CI não verificada.

## Genesis (0.1.0 em desenvolvimento)

- Perfil binário experimental inicial para conjuntos retangulares de inteiros de 64 bits com sinal.
- Codificação por linhas e colunas e conversão determinística.
- CLI experimental e testes de entradas malformadas.
- Configuração de CI multiplataforma; resultados de execução não são afirmados aqui.
- Documentação em inglês e português brasileiro.

Não há alegação de release estável ou resultado de benchmark.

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
