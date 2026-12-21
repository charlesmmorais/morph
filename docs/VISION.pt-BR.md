# Visão científica e tecnológica do MORPH

[English](VISION.md) | **Português**

**Um formato. Muitas morfologias.**

MORPH é um formato binário experimental universal e adaptativo, não um banco de dados. A hipótese central combina morfologia física adaptativa, identidade lógica independente da representação e versionamento estrutural. O arquivo não aprende sozinho: uma biblioteca ou ferramenta observa cargas de trabalho, estima custos e publica transformações explícitas. Leitores não modificam arquivos silenciosamente.

![Arquitetura universal](../assets/architecture.pt-BR.svg)

## Universalidade

Tabelas, documentos hierárquicos, séries temporais, grafos, tensores, vetores, geometrias, matrizes esparsas e objetos binários compartilham serviços de contêiner, integridade, identidade, versionamento e acesso seletivo. Cada perfil possui semântica própria. Um futuro contêiner heterogêneo poderá reunir diferentes perfis; isso ainda não está especificado. Imagens e áudio inicialmente são candidatos a objetos opacos, não codecs multimídia nativos.

## Princípio da identidade morfológica

![Identidade morfológica](../assets/identity.pt-BR.svg)

Imagine dados gravados por linhas, reorganizados por colunas ou agrupados em segmentos híbridos. O conteúdo lógico permanece igual, mas os bytes físicos mudam. MLID identifica conteúdo lógico; MPID identifica bytes físicos; MSID identifica uma versão histórica. MLID = H(domínio lógico || perfil || versão canônica || C(D)); MPID = H(domínio físico || B(D,L)). Para uma transformação sem perdas, MLID é invariante, enquanto MPID normalmente muda se os bytes mudarem. Igualdade de hash não é prova matemática absoluta de igualdade, mas evidência criptográfica sujeita à resistência a colisões. Transformações com perdas que alteram valores criam outra identidade lógica.

A serialização canônica tabular preserva ordem, esquema, nulos, Unicode em bytes e bits IEEE 754. Outros perfis precisam definir igualdade explicitamente. Não confundir identidade com autenticação.

![Merkle](../assets/merkle.pt-BR.svg)

Árvores Merkle fornecem uma fundação para futura verificação parcial, deduplicação e compartilhamento de segmentos. A raiz experimental atual não integra MLID; fronteiras canônicas e provas estão pendentes.

## Morfologia e compressão

![Morfologias](../assets/morphologies.pt-BR.svg)

Linhas favorecem registros completos; colunas favorecem projeções estreitas; grupos híbridos reúnem campos frequentemente acessados juntos. Futuras morfologias incluem blocos multidimensionais, árvores, caminhos, canais temporais, adjacências e coordenadas esparsas. A compressão semântica deverá avaliar delta, dicionários, RLE, bit packing, esparsidade e Zstandard. Quantização com perdas exige nova identidade e consentimento explícito.

## Modelo de decisão

J(L) = S(L) + H × soma_q f(q) R(q,L) + W(L_atual,L). S é custo de armazenamento, H horizonte, f frequência, R custo de leitura e W custo de transformação. Todos em unidades comparáveis. Escolher uma morfologia somente se a economia esperada superar a incerteza; incluir histerese, cooldown, CPU, memória, tráfego e energia quando mensurável. O Evolution seleciona o layout físico de tabelas MORPH002.

## Evolução e acesso

[Memory v0.5.0](../spec/MEMORY.pt-BR.md) armazena snapshots imutáveis de tabelas no MORPH008. Um manifesto incremental reaproveita tabelas inalteradas. Cada MSID vincula uma geração à anterior. Acesso remoto por intervalos HTTP deverá fixar a versão do objeto. Integrar Rust, Python, JavaScript/WASM, Arrow, DataFusion e ferramentas de importação/exportação; são metas, não integrações disponíveis. Um banco de dados poderá usar MORPH como backend sem tornar o formato um SGBD.

## Validação

Hipóteses: invariância lógica, redução de custo total sob cargas variáveis e economia de snapshots. Comparar com layouts fixos e formatos externos em operações equivalentes, incluindo custo de reorganização. Publicar dados, scripts, versões, hardware, mediana, p95 e incerteza. Originalidade e superioridade não comprovadas. Consulte RESEARCH.pt-BR.md.

## Estado

Genesis, Structure, Identity e Density possuem código experimental para tabelas. A CLI tipada, o intercâmbio CSV/JSON e o fuzzing seguem em aberto.  [Resultados](DENSITY-RESULTS.pt-BR.md).

## Memory Temporal · v0.5.1

[Memory Temporal v0.5.1](../spec/TEMPORAL.pt-BR.md) seleciona os fatos válidos em um instante conforme registrados em uma geração exata. A API Rust compara registros completos por chave I64. Os bytes do MORPH008 permanecem compatíveis. A ordem de gravação define o tempo de transação. Colunas da aplicação definem intervalos de vigência com início inclusivo e fim exclusivo. Datas de gravação e índices temporais seguem em aberto.

## Memory Branches · v0.5.2

[Memory Branches v0.5.2](../spec/BRANCHES.pt-BR.md) introduz ramos nomeados no MORPH009. Cada ramo começa compartilhando os segmentos de tabela de um snapshot existente. Históricos MORPH008 continuam lineares. A ancestralidade lógica determina os objetos herdados. A cadeia física verifica a ordem global de gravação.

## Memory Merge · v0.5.3

[Memory Merge v0.5.3](../spec/MERGE.pt-BR.md) reconcilia uma tabela com chave entre dois ramos. Alterações independentes são combinadas automaticamente. Conflitos de registro ou campo exigem decisões explícitas. Use a v0.5.3 ou posterior para ler arquivos mesclados. O leitor reaplica as decisões sobre os dois ancestrais e confere o MLID resultante. A ancestralidade da origem vale apenas para a tabela selecionada.

## Memory Compaction · v0.5.4

[Memory Compaction v0.5.4](../spec/COMPACTION.pt-BR.md) cria um arquivo MORPH010 separado, somente para leitura. Escolha entre preservar o histórico completo ou manter os últimos N snapshots por ramo. Apenas o modo integral permite restaurar a origem. Uma coincidência de MPID é confirmada byte a byte. Layouts diferentes continuam separados mesmo quando seus MLIDs coincidem.

## Horizon · v0.6.0

[Horizon v0.6.0](../spec/HORIZON.pt-BR.md) lê colunas e intervalos de linhas de tabelas imutáveis MORPH011. Um filtro I64 pode eliminar grupos inteiros. Os leitores local e HTTPS verificam o diretório e cada página solicitada. [EXP-005](EXP-005.pt-BR.md) mede os bytes com uma abertura por consulta. O ID do índice deve chegar por um canal confiável. As requisições HTTPS fixam a versão do objeto por ETag forte.

![Horizon](../assets/horizon.pt-BR.svg)

## Dimensions · v0.8.0

[Dimensions v0.8.0](../spec/DIMENSIONS.pt-BR.md) armazena multigrafos dirigidos com propriedades no MORPH012. Lista de arestas, CSR e CSC compartilham a mesma identidade lógica. CSR indexa saídas e CSC indexa entradas. GraphStore valida referências em snapshots lineares exclusivos de grafos. Manifestos com perfis mistos continuam em estudo.

![Dimensions](../assets/dimensions.pt-BR.svg)

[EXP-008](EXP-008.pt-BR.md) compara três layouts com 512 vértices e 4.096 arestas. Cada índice acrescentou 18.436 bytes. Consulte as medidas de construção, abertura, percurso e armazenamento.

Proposta de perfis mistos

![empresa.morph](../assets/graph-profiles.pt-BR.svg)

O grafo armazena um ID de objeto estável. O snapshot determina qual revisão desse objeto está visível.

## Horizon Intelligence · v0.6.1

[Horizon Intelligence v0.6.1](../spec/INTELLIGENCE.pt-BR.md) combina filtros AND/OR aninhados, cache de páginas verificadas, união de intervalos e leituras HTTP paralelas opcionais. Os arquivos MORPH011 continuam compatíveis. Um plano de leitura depende tanto do custo de uma ida e volta à rede quanto do volume em bytes. O mesmo resultado lógico permite comparar esses custos sem reescrever o arquivo.

![Horizon Intelligence](../assets/intelligence.pt-BR.svg)

[EXP-006](EXP-006.pt-BR.md) retornou as mesmas 256 linhas com **8 requisições separadas, 4 agrupadas ou 0 com o cache quente** após a abertura. A união com lacunas transferiu 25% mais bytes.

## Evolution · v0.7.0

[Evolution v0.7.0](../spec/EVOLUTION.pt-BR.md) usa as projeções observadas para escolher entre o layout atual, linhas, colunas e grupos de campos lidos juntos. Só devolve uma cópia MORPH002 verificada quando a economia estimada cobre a reescrita e uma margem de segurança, respeitado o intervalo entre mudanças. A origem permanece intacta. Uma leitura menor pode ser um investimento ruim quando a carga dura pouco. Manter o layout atual é uma decisão válida.

![Evolution](../assets/evolution.pt-BR.svg)

[EXP-007](EXP-007.pt-BR.md) mediu **66,5% menos bytes lidos** para pares frequentes e **83,1% menos** para campos isolados. Para um par raro, manter o original custou menos. O ensaio mede leituras da aplicação em memória.

## Graph Intelligence · v0.8.1

[Graph Intelligence v0.8.1](../spec/GRAPH-INTELLIGENCE.pt-BR.md) inclui BFS, DFS, caminhos com o mínimo de saltos, detecção de ciclos dirigidos, componentes fracos, centralidade de grau e estimativas de comunidades por propagação de rótulos. Um caminho dirigido indica alcance. Um componente fraco reúne vértices conectados em qualquer direção. Comunidades são hipóteses sensíveis a rótulos e à multiplicidade de arestas.

![Graph Intelligence](../assets/graph-intelligence.pt-BR.svg)

[EXP-009](EXP-009.pt-BR.md) testou **2.000.000 de arestas e 32.768 vértices** em memória. A sessão pode manter CSR e CSC juntos. As consultas observadas orientam a seleção de um único layout para um arquivo MORPH012 compatível.

## Graph Analytics · v0.8.2

[Graph Analytics v0.8.2](../spec/GRAPH-ANALYTICS.pt-BR.md) inclui PageRank, caminhos ponderados com Dijkstra, intermediação de Brandes, componentes fortes, arestas em ciclos, comunidades por Louvain e sinais estruturais. A visão de leitura preserva o MORPH012. Um caminho de volta é verificável. Uma comunidade é uma estimativa. Nenhum dos dois demonstra irregularidade.

![Dijkstra](../assets/graph-analytics.pt-BR.svg)

[EXP-010](EXP-010.pt-BR.md) compara Louvain e propagação de rótulos em 60 empresas fictícias. Ambos recuperaram os seis grupos com uma ligação externa por empresa. Com mais ligações, modularidade e concordância com os grupos conhecidos divergiram.

## Graph Query · v0.8.3

O usuário pode repetir a mesma pergunta sobre participações após mudar o layout. Os IDs de arestas permitem conferir a resposta entre representações.

[Graph Query v0.8.3](../spec/GRAPH-QUERY.pt-BR.md) · [EXP-011](../docs/EXP-011.pt-BR.md)

## Graph Performance · v0.8.4

A busca por um investidor comum percorre duas arestas de saída do mesmo vértice. Os IDs das arestas tornam cada resultado rastreável.

[Graph Performance v0.8.4](../spec/GRAPH-PERFORMANCE.pt-BR.md) · [EXP-012](../docs/EXP-012.pt-BR.md)

## Graph Storage · v0.8.5

Um grafo pode exceder o espaço de endereçamento atribuído a um processo. A segmentação do catálogo de arestas permite consultar uma vizinhança com memória limitada e preservar a identidade lógica entre partições.

[Graph Storage v0.8.5](../spec/GRAPH-STORAGE.pt-BR.md) · [EXP-013](../docs/EXP-013.pt-BR.md)

## Graph Execution · v0.8.6

Uma pergunta sobre participações diretas pode partir do investidor ou da investida. Os resultados preservam o sentido das arestas independentemente da ordem de acesso físico.

[Graph Execution v0.8.6](../spec/GRAPH-EXECUTION.pt-BR.md) · [EXP-014](../docs/EXP-014.pt-BR.md)
