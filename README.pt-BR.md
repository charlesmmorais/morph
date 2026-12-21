# MORPH

<p align="center"><img src="assets/logo.svg" width="140" alt="MORPH" /></p>

![MORPH](assets/banner.pt-BR.svg)

[English](README.md) | **Português (Brasil)**

**Morphological Data Format — Um formato. Muitas morfologias.**

MORPH é um formato binário experimental e autodescritivo, concebido para separar a identidade lógica dos dados de sua representação física. Seu objetivo é permitir a evolução do armazenamento conforme os padrões de utilização, preservando o significado das informações.

> **v0.8.6 · Graph Execution** · Experimental · [CI · Ubuntu, Windows, macOS](https://github.com/charlesmmorais/morph/actions/workflows/ci.yml)

## Por que MORPH?

Os padrões de acesso aos dados mudam. Um conjunto de dados pode ser gravado sequencialmente, consultado analiticamente e depois recuperado registro a registro. O MORPH investiga se um arquivo portátil pode acomodar essas mudanças preservando uma identidade lógica verificável.

## Um formato universal para diferentes dados

**Um formato. Muitas morfologias.**

O MORPH tem como objetivo representar tabelas, documentos hierárquicos, séries temporais, grafos, tensores, vetores, geometrias, matrizes esparsas e objetos binários em uma infraestrutura extensível comum. Cada perfil define seu modelo lógico, regras de equivalência, serialização canônica e layouts físicos permitidos. Identidade, integridade, manifestos e acesso seletivo constituem serviços compartilhados. Tabelas e grafos têm implementação experimental. Os demais perfis continuam em estudo.

![Arquitetura universal](assets/architecture.pt-BR.svg)

| Perfil | Aplicações | Morfologias candidatas |
|---|---|---|
| Tabelas | Registros empresariais e financeiros | Linhas, colunas, grupos |
| Documentos | JSON e hierarquias | Árvores, caminhos |
| Séries temporais | IoT e telemetria | Blocos temporais, canais |
| Grafos | Redes e relacionamentos | Lista de arestas, CSR, CSC |
| Tensores | Ciência e aprendizado de máquina | Blocos densos e esparsos |
| Vetores | Embeddings e IA | Contíguo, blocos |
| Geoespaciais | Mapas e geometrias | Regiões espaciais |
| Matrizes esparsas | Simulações científicas | COO, CSR, CSC |
| Binários | Imagens, áudio e objetos opacos | Blocos fixos ou variáveis |

## Graph Execution · v0.8.6

Execute `MATCH` diretamente em arquivos MORPH013. O leitor filtra vértices e arestas durante a travessia dos segmentos, escolhe o início pelo custo estimado de páginas e pode reutilizar índices persistentes de vértices.

```cypher
MATCH (a:Empresa)-[r:PARTICIPA]->(b:Empresa)
WHERE b.setor = 7 AND r.percentual > 25
RETURN ID(a), ID(b), r.percentual
```

![Graph Execution](assets/graph-execution.pt-BR.svg)

Em um teste separado sobre um **anel de 100 milhões de arestas**, uma consulta de dois saltos com dois IDs fixos examinou 2.000 arestas e encontrou 1.000 trilhas. O pico de memória residente do processo Linux foi de 46,93 MiB. PageRank e Louvain sobre o grafo inteiro ainda exigem o leitor em memória.

[Graph Execution v0.8.6](spec/GRAPH-EXECUTION.pt-BR.md) · [EXP-014](docs/EXP-014.pt-BR.md) · [JSON](results/EXP-014/linux.json)

## Graph Storage · v0.8.5

MORPH013 armazena segmentos de grafo com índices de saída e entrada. Leia um vértice, uma aresta ou uma vizinhança diretamente do disco. O leitor Rust verifica páginas sob demanda. Um leitor independente em Python usa `mmap`.

![MORPH013](assets/graph-storage.pt-BR.svg)

No EXP-013, um processo Rust limitado a 256 MiB de memória virtual gravou, reabriu e auditou um grafo com **100 milhões de arestas** (4,99 GB). O vértice consultado tinha 1.000 entradas e 1.000 saídas.

[Graph Storage v0.8.5](spec/GRAPH-STORAGE.pt-BR.md) · [EXP-013](docs/EXP-013.pt-BR.md) · [JSON](results/EXP-013/linux.json)

## Graph Performance · v0.8.4

Encontre empresas com um investidor comum, reutilize índices de vértices e escolha até 16 executores. O planejador compara os custos de começar por cada extremo.

```cypher
MATCH (a:Empresa)-[r:PARTICIPA]->(b), (a)-[s:PARTICIPA]->(c)
WHERE a.nome = 'Aurora'
RETURN b.nome, c.nome, EDGES()
```

![EXP-012](assets/performance-lab.pt-BR.svg)

Em um grafo sintético com **10 milhões de arestas em memória**, a mediana com um executor caiu de 614,68 ms para 1,18 ms em um filtro que selecionou 0,1% dos vértices. A construção do índice levou 3,25 ms à parte. Os limites de arquivo continuam iguais.

[Graph Performance v0.8.4](spec/GRAPH-PERFORMANCE.pt-BR.md) · [EXP-012](docs/EXP-012.pt-BR.md) · [JSON](results/EXP-012/linux.json)

## Graph Query · v0.8.3

Consulte arquivos de grafos nativos com `MATCH`, `WHERE` e `RETURN`. Explore trilhas de até oito saltos, agrupe linhas e obtenha PageRank ou comunidades de Louvain pela linha de comando.

![Graph Query](assets/graph-query.pt-BR.svg)

```sh
cargo run --release --bin morph-query -- --demo "MATCH (a:Empresa)-[r:PARTICIPA]->(b:Empresa) WHERE r.percentual > 25 RETURN a.nome, b.nome, r.percentual"
```

Três resultados · Aurora → Boreal (40%), Boreal → Cais (60%), Cais → Duna (35%).

[Graph Query v0.8.3](spec/GRAPH-QUERY.pt-BR.md) · [EXP-011](docs/EXP-011.pt-BR.md) · [JSON](results/EXP-011/graph-query.json)

## Graph Analytics · v0.8.2

[Graph Analytics v0.8.2](spec/GRAPH-ANALYTICS.pt-BR.md) inclui PageRank, caminhos ponderados com Dijkstra, intermediação de Brandes, componentes fortes, arestas em ciclos, comunidades por Louvain e sinais estruturais. A visão de leitura preserva o MORPH012.

![Dijkstra](assets/graph-analytics.pt-BR.svg)

[EXP-010](docs/EXP-010.pt-BR.md) compara Louvain e propagação de rótulos em 60 empresas fictícias. Ambos recuperaram os seis grupos com uma ligação externa por empresa. Com mais ligações, modularidade e concordância com os grupos conhecidos divergiram.

![EXP-010](assets/exp010.pt-BR.svg)

```sh
cargo test --test graph_analytics
cargo run --release --example graph_analytics_lab
```

## Graph Intelligence · v0.8.1

[Graph Intelligence v0.8.1](spec/GRAPH-INTELLIGENCE.pt-BR.md) inclui BFS, DFS, caminhos com o mínimo de saltos, detecção de ciclos dirigidos, componentes fracos, centralidade de grau e estimativas de comunidades por propagação de rótulos.

![Graph Intelligence](assets/graph-intelligence.pt-BR.svg)

[EXP-009](docs/EXP-009.pt-BR.md) testou **2.000.000 de arestas e 32.768 vértices** em memória. A sessão pode manter CSR e CSC juntos. As consultas observadas orientam a seleção de um único layout para um arquivo MORPH012 compatível.

![CSR + CSC](assets/graph-indexes.pt-BR.svg)

```sh
cargo test --test graph_intelligence
cargo run --release --example graph_intelligence_lab
```

## Dimensions · v0.8.0

[Dimensions v0.8.0](spec/DIMENSIONS.pt-BR.md) armazena multigrafos dirigidos com propriedades no MORPH012. Lista de arestas, CSR e CSC compartilham a mesma identidade lógica. CSR indexa saídas e CSC indexa entradas.

![Dimensions](assets/dimensions.pt-BR.svg)

[EXP-008](docs/EXP-008.pt-BR.md) compara três layouts com 512 vértices e 4.096 arestas. Cada índice acrescentou 18.436 bytes. Consulte as medidas de construção, abertura, percurso e armazenamento.

![EXP-008](assets/exp008.pt-BR.svg)

```sh
cargo test --test graph
cargo run --release --example graph_lab
```

## Evolution · v0.7.0

[Evolution v0.7.0](spec/EVOLUTION.pt-BR.md) usa as projeções observadas para escolher entre o layout atual, linhas, colunas e grupos de campos lidos juntos. Só devolve uma cópia MORPH002 verificada quando a economia estimada cobre a reescrita e uma margem de segurança, respeitado o intervalo entre mudanças. A origem permanece intacta.

![Evolution](assets/evolution.pt-BR.svg)

[EXP-007](docs/EXP-007.pt-BR.md) mediu **66,5% menos bytes lidos** para pares frequentes e **83,1% menos** para campos isolados. Para um par raro, manter o original custou menos. O ensaio mede leituras da aplicação em memória.

![EXP-007](assets/exp007.pt-BR.svg)

```sh
cargo test --test evolution
cargo run --release --example evolution_lab
```

## Horizon Intelligence · v0.6.1

[Horizon Intelligence v0.6.1](spec/INTELLIGENCE.pt-BR.md) combina filtros AND/OR aninhados, cache de páginas verificadas, união de intervalos e leituras HTTP paralelas opcionais. Os arquivos MORPH011 continuam compatíveis.

![Horizon Intelligence](assets/intelligence.pt-BR.svg)

[EXP-006](docs/EXP-006.pt-BR.md) retornou as mesmas 256 linhas com **8 requisições separadas, 4 agrupadas ou 0 com o cache quente** após a abertura. A união com lacunas transferiu 25% mais bytes.

![EXP-006](assets/exp006.pt-BR.svg)

```sh
cargo test --test intelligence
cargo run --release --example intelligence_lab
```

## Dez valores em 100.000 linhas

[Horizon v0.6.0](spec/HORIZON.pt-BR.md) lê colunas e intervalos de linhas de tabelas imutáveis MORPH011. Um filtro I64 pode eliminar grupos inteiros. Os leitores local e HTTPS verificam o diretório e cada página solicitada.

![Horizon](assets/horizon.pt-BR.svg)

[EXP-005](docs/EXP-005.pt-BR.md) leu **42.964 de 75.224.964 bytes**, incluindo metadados. IDs ordenados e um campo binário grande fora da consulta favorecem esse cenário. A medição registra bytes devolvidos por um arquivo local. A latência precisa de um ensaio separado.

```sh
cargo run --release --example horizon_lab -- exp005.morph
```

## Arquivamento de um histórico

[Memory Compaction v0.5.4](spec/COMPACTION.pt-BR.md) cria um arquivo MORPH010 separado, somente para leitura. Escolha entre preservar o histórico completo ou manter os últimos N snapshots por ramo. Apenas o modo integral permite restaurar a origem.

![EXP-004](assets/compaction.pt-BR.svg)

O [EXP-004](results/EXP-004/sizes.csv) mediu economia de 87,31% para oito gravações idênticas e acréscimo de 438 bytes para oito tabelas distintas.

```sh
cargo run --release --example compaction_lab -- exp004-run
```

## Reconciliação de dois cenários

[Memory Merge v0.5.3](spec/MERGE.pt-BR.md) reconcilia uma tabela com chave entre dois ramos. Alterações independentes são combinadas automaticamente. Conflitos de registro ou campo exigem decisões explícitas. Use a v0.5.3 ou posterior para ler arquivos mesclados.

![Memory Merge](assets/merge.pt-BR.svg)

Execute o [exemplo de revisão](examples/merge.rs) com um nome de arquivo novo.

```sh
cargo run --example merge -- review.morph
```

## Cenários independentes

[Memory Branches v0.5.2](spec/BRANCHES.pt-BR.md) introduz ramos nomeados no MORPH009. Cada ramo começa compartilhando os segmentos de tabela de um snapshot existente. Históricos MORPH008 continuam lineares.

![Memory Branches](assets/branches.pt-BR.svg)

Execute o [exemplo](examples/branches.rs) com um nome de arquivo novo.

```sh
cargo run --example branches -- cases.morph
```

## O que sabíamos sobre o dia 12?

[Memory Temporal v0.5.1](spec/TEMPORAL.pt-BR.md) seleciona os fatos válidos em um instante conforme registrados em uma geração exata. A API Rust compara registros completos por chave I64. Os bytes do MORPH008 permanecem compatíveis.

![Memory Temporal](assets/temporal.pt-BR.svg)

[Linha do tempo interativa · baixe e abra localmente](examples/temporal.html) · [Exemplo Rust](examples/temporal.rs)

```sh
cargo run --example temporal -- correction.morph
```

## Snapshots de tabelas

[Memory v0.5.0](spec/MEMORY.pt-BR.md) armazena snapshots imutáveis de tabelas no MORPH008. Um manifesto incremental reaproveita tabelas inalteradas. Cada MSID vincula uma geração à anterior.

![Memory](assets/memory.pt-BR.svg)

Execute o [exemplo](examples/memory.rs) com um caminho novo. Memory armazena tabelas MORPH002 diretamente. GraphStore usa um invólucro tabular para cada grafo nativo.

```sh
cargo run --example memory -- history.morph
```

## Modelo de grafo nativo

[MORPH Graph](spec/GRAPH.pt-BR.md) define IDs estáveis de vértices e arestas, propriedades tipadas e bytes canônicos. GraphStore valida referências em snapshots lineares exclusivos de grafos. Manifestos com perfis mistos continuam em estudo.

![MORPH Graph](assets/graph-native.pt-BR.svg)

Lista de arestas, CSR e CSC compartilham uma identidade lógica quando a conversão preserva todos os vértices, arestas e propriedades.

## Princípios fundamentais

- **Morfologia adaptativa:** reorganizar segmentos quando a economia esperada superar o custo de transformação.
- **Identidade lógica:** preservar a identidade do conteúdo entre representações físicas sem perdas.
- **Codificação semântica:** selecionar codificações conforme tipos e propriedades dos dados.
- **Versionamento estrutural:** compartilhar segmentos imutáveis entre snapshots.
- **Acesso seletivo:** recuperar apenas os segmentos necessários.
- **Autodescrição:** armazenar esquema e descritores explícitos.
- **Interoperabilidade:** oferecer especificação pública e integrações externas.

## Morfologias físicas

![Layouts por linhas, colunas e grupos](assets/morphologies.pt-BR.svg)

Um grupo com todos os campos favorece acesso a registros completos; grupos unitários permitem projeção colunar; grupos híbridos reúnem campos frequentemente consultados juntos. A biblioteca Structure já permite definir essas três organizações para tabelas. O Evolution seleciona o layout físico de tabelas MORPH002.

## O princípio da identidade morfológica

![Identidade morfológica](assets/identity.pt-BR.svg)

Imagine os mesmos dados armazenados por linhas, colunas ou grupos híbridos. Os bytes físicos mudam, mas o conteúdo lógico permanece. MLID identifica conteúdo, MPID identifica bytes e MSID identifica o histórico. Transformações sem perdas preservam MLID; alterações nos bytes normalmente mudam MPID.

![Árvore de Merkle](assets/merkle.pt-BR.svg)

A raiz Merkle experimental prepara a verificação parcial e o compartilhamento de segmentos; ainda não integra MLID.

## Identidade e evolução

A visão distingue identidade lógica (MLID), identidade física (MPID) e identidade histórica de snapshots. Uma transformação sem perdas deve preservar MLID mesmo quando MPID muda. A serialização canônica será específica de cada perfil; igualdade de grafos, ordem de documentos e semântica numérica não serão presumidas.

O planejador considera armazenamento, bytes lidos, acessos a grupos, células decodificadas, tamanho do maior grupo acessado e custo de reescrita. A identidade lógica é verificada antes e depois da conversão.

## Arquitetura

Conjunto de dados lógico → identidade canônica → layout físico → segmentos codificados independentemente → manifesto.

O protótipo inicial implementa um contêiner binário limitado para conjuntos retangulares de inteiros de 64 bits com sinal, layouts por linhas e colunas e conversão determinística entre layouts. Não é um banco de dados, motor SQL ou gerenciador de transações.

A biblioteca Structure acrescenta esquemas tipados, valores nulos, segmentos por grupos de campos e projeção por seek. Consulte a [especificação Structure](spec/STRUCTURE.pt-BR.md). A CLI ainda utiliza Genesis.

A biblioteca Identity implementa MLID e MPID com SHA-256, interface de perfis e raiz Merkle experimental. [Especificação Identity](spec/IDENTITY.pt-BR.md). Memory implementa o MSID. Provas Merkle permanecem planejadas.

## Início rápido

Requer Rust estável 1.89+.

```sh
cargo test
cargo run -- create example.morph
cargo run -- inspect example.morph
cargo run -- transpose example.morph column.morph
```

## Documentação

- [Density: compressão experimental](spec/DENSITY.pt-BR.md)

- [Benchmark Lab e experimentos](docs/BENCHMARK.pt-BR.md)

- [Validação e evidências](docs/VALIDATION.pt-BR.md)

- [Visão científica e tecnológica](docs/VISION.pt-BR.md)
- [Política de desenvolvimento](docs/DEVELOPMENT.pt-BR.md)
- [Contrato de perfis](spec/PROFILES.pt-BR.md)
- [Structure](spec/STRUCTURE.pt-BR.md)
- [Identity](spec/IDENTITY.pt-BR.md)


- [Visão e arquitetura](docs/ARCHITECTURE.pt-BR.md)
- [Especificação binária](spec/FORMAT.pt-BR.md)
- [Pesquisa e avaliação](docs/RESEARCH.pt-BR.md)
- [Roadmap](ROADMAP.pt-BR.md)

- [Histórico de alterações](CHANGELOG.pt-BR.md)

Todos os documentos acima possuem versões em inglês e português.

## Evolução do projeto

| Versão | Marco | Estado |
|---|---|---|
| 0.1 | Genesis | Código experimental |
| 0.2 | Structure | Código experimental |
| 0.3 | Identity | Código experimental |
| 0.4 | Density | Código experimental |
| 0.5 | Memory | Mesclagens, ramos e tabelas bitemporais experimentais, proposta de grafos |
| 0.6.1 | Horizon Intelligence | Leituras experimentais por intervalo |
| 0.7.0 | Evolution | Seleção experimental de layout |
| 0.8.0 | Dimensions | Grafos nativos experimentais |
| 0.8.1 | Graph Intelligence | Análise experimental de grafos |
| 0.8.2 | Graph Analytics | Caminhos ponderados e comunidades |
| 0.8.3 | Graph Query | Consulta de padrões em grafos |
| 0.8.4 | Graph Performance | Índices, consultas paralelas e padrões conectados |
| 0.8.5 | Graph Storage | Arquivos segmentados e cache de páginas verificadas |
| 0.8.6 | Graph Execution | Consultas em disco e índices persistentes |
| 0.9 | Bridge | Planejado |
| 1.0 | Morph | Especificação estável futura |

[Contrato de perfis](spec/PROFILES.pt-BR.md). Tabelas e grafos têm implementação experimental. Os diagramas universais representam a arquitetura-alvo.

## Contribuições

Adote mudanças pequenas e revisadas, testes reproduzíveis e atualizações explícitas da especificação. Nunca anuncie funcionalidades planejadas como implementadas. Alterações sensíveis à segurança do leitor exigem testes com entradas malformadas.

A escolha da licença aguarda confirmação do mantenedor.

## Density Semantic — v0.4.1 experimental

![Arquitetura semântica](assets/semantic.pt-BR.svg)

Segmentos por campo, Raw/RLE/Zstd, projeção seletiva e preservação de MLID. [Especificação e modelo matemático](spec/SEMANTIC.pt-BR.md).

## v0.4.2 — Density Intelligence

Primitivas Delta, Bit Packing e Dictionary. [Modelos matemáticos e protocolo](spec/CODECS.pt-BR.md).

## Galeria didática e laboratório

![Codec examples](assets/codec-examples.pt-BR.svg)

![Benchmark Lab](assets/benchmark-lab.pt-BR.svg)

[Simulador Bit Packing (abrir HTML localmente)](examples/bit-packing.html) · [Auditoria documental](docs/DOCUMENTATION-AUDIT.pt-BR.md)

## EXP-003

![Codec Lab](assets/codec-lab.pt-BR.svg)

[Metodologia, fórmulas e previsões](docs/EXP-003.pt-BR.md)

## v0.4.3 — Density Integration

MORPH005: Packing e Delta + Packing para I64 sem nulos; leitor MORPH004 compatível. [Especificação e modelos matemáticos](spec/INTEGRATION.pt-BR.md).

![Integration](assets/integration.pt-BR.svg)

## v0.4.4 — Density Hybrid

MORPH006 grupos contíguos comprimidos; MORPH007 Dictionary UTF8. [Especificação, exemplo e matemática](spec/HYBRID.pt-BR.md).

![Hybrid](assets/hybrid.pt-BR.svg)

## v0.4.5 — Density Validation

[Critérios, testes e evidências](docs/DENSITY-VALIDATION.pt-BR.md). CI aprovada em Ubuntu, Windows e macOS. [Resultados medidos](docs/DENSITY-RESULTS.pt-BR.md).

Ao ler um dos oito campos de 10.000 linhas em memória, Column leu **87,47% menos bytes** que Row, incluindo metadados.

![EXP-002](assets/density-results.svg)

![Density Validation](assets/density-validation.pt-BR.svg)
