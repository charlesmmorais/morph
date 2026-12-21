# Visão e arquitetura

[English](ARCHITECTURE.md) | **Português (Brasil)**

O MORPH separa valores lógicos, representação física e estado histórico. É um formato de arquivo com biblioteca de referência, não um SGBD. Um escritor pode transformar representações físicas; leitores nunca modificam arquivos silenciosamente.

## Um formato universal para diferentes dados

**Um formato. Muitas morfologias.**

O MORPH tem como objetivo representar tabelas, documentos hierárquicos, séries temporais, grafos, tensores, vetores, geometrias, matrizes esparsas e objetos binários em uma infraestrutura extensível comum. Cada perfil define seu modelo lógico, regras de equivalência, serialização canônica e layouts físicos permitidos. Identidade, integridade, manifestos e acesso seletivo constituem serviços compartilhados. Tabelas e grafos têm implementação experimental. Os demais perfis continuam em estudo.

## Invariantes

1. A decodificação sem perdas reproduz o conjunto lógico tipado e ordenado.
2. Mudanças de layout preservam a identidade lógica canônica.
3. Cada segmento tem tamanho decodificado limitado e identificadores explícitos de codec e layout.
4. Recursos obrigatórios desconhecidos causam rejeição segura.
5. Um snapshot publicado referencia somente segmentos completos e verificados.

## Arquitetura-alvo

Um manifesto mapeia intervalos lógicos de linhas e identificadores estáveis de campos para segmentos físicos. Cada segmento pode utilizar layout por linhas, colunas ou grupos de campos. Um layout é uma partição dos campos em grupos disjuntos, com ordenação definida dentro de cada grupo. Os segmentos são imutáveis após publicação. Leitores projetam os campos solicitados e reconstituem a ordem das linhas. Os codecs futuros operam independentemente por segmento.

A visão original propôs calcular a identidade canônica como SHA-256 sobre o esquema canônico e o fluxo ordenado de células canônicas, com separação de domínios. Prefixos de comprimento, marcadores de nulos, ordem fixa de bytes e semântica exata de ponto flutuante devem ser especificados antes da implementação. Resumos físicos cobrem separadamente os bytes codificados. A identidade do snapshot inclui referências ao ancestral e ao manifesto, distinguindo-se da identidade do conteúdo. Folhas Merkle devem usar fronteiras lógicas independentes da segmentação física. Transformações com perdas criam nova identidade lógica.

## Adaptação

Estimar o custo total em um horizonte H: J(L)=custo_armazenamento(L)+sum_q frequência(q)*H*custo_leitura(q,L)+custo_reescrita(atual,L). Todos os termos devem compartilhar unidades (por exemplo, custo monetário ou tempo medido normalizado). Incluir bytes transferidos, sobrecarga de requisições, descompressão, CPU e pico de memória. Aplicar somente quando a economia esperada superar o custo da reescrita mais uma margem de incerteza; utilizar histerese e intervalo mínimo entre mudanças para evitar oscilações. Agrupar campos segundo acessos conjuntos observados, com busca limitada de candidatos; comparar com referências fixas por linhas e colunas.

## Publicação e recuperação

[Memory v0.5.0](../spec/MEMORY.pt-BR.md) armazena snapshots imutáveis de tabelas no MORPH008. Um manifesto incremental reaproveita tabelas inalteradas. Cada MSID vincula uma geração à anterior. Store mantém bloqueio exclusivo cooperativo. Duas sincronizações separam a persistência dos dados da publicação do marcador. A recuperação explícita lê o prefixo verificado. Leitores simultâneos continuam planejados. Leituras remotas devem fixar a versão do objeto.

## Modelo de ameaças

Tratar todos os bytes do arquivo como potencialmente hostis. Validar limites antes de alocar memória, rejeitar estouros aritméticos e codecs não suportados, limitar descompressão e recursão e testar leitores com fuzzing. Hashes detectam corrupção, mas não autenticam um publicador não confiável sem raiz confiável ou assinatura. Snapshots históricos podem preservar informações sensíveis excluídas; são necessárias políticas explícitas de retenção e compactação.

## Escopo e estado

De Genesis a Density, há armazenamento experimental de tabelas, compressão, projeção e identidade. Horizon acrescenta leituras remotas por intervalo. O Evolution seleciona o layout físico de tabelas MORPH002. [Identity](../spec/IDENTITY.pt-BR.md) · [Vision](VISION.pt-BR.md)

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

[Horizon Intelligence v0.6.1](../spec/INTELLIGENCE.pt-BR.md) combina filtros AND/OR aninhados, cache de páginas verificadas, união de intervalos e leituras HTTP paralelas opcionais. Os arquivos MORPH011 continuam compatíveis. O planejador descarta grupos antes de carregar filtros e adia a projeção até encontrar linhas válidas. A concorrência HTTP é opcional.

![Horizon Intelligence](../assets/intelligence.pt-BR.svg)

[EXP-006](EXP-006.pt-BR.md) retornou as mesmas 256 linhas com **8 requisições separadas, 4 agrupadas ou 0 com o cache quente** após a abertura. A união com lacunas transferiu 25% mais bytes.

## Evolution · v0.7.0

[Evolution v0.7.0](../spec/EVOLUTION.pt-BR.md) usa as projeções observadas para escolher entre o layout atual, linhas, colunas e grupos de campos lidos juntos. Só devolve uma cópia MORPH002 verificada quando a economia estimada cobre a reescrita e uma margem de segurança, respeitado o intervalo entre mudanças. A origem permanece intacta. A aplicação controla a janela de observação, o MLID confiável, a época da última adoção e a publicação. A reescrita muda a identidade física e preserva a tabela tipada e ordenada.

![Evolution](../assets/evolution.pt-BR.svg)

[EXP-007](EXP-007.pt-BR.md) mediu **66,5% menos bytes lidos** para pares frequentes e **83,1% menos** para campos isolados. Para um par raro, manter o original custou menos. O ensaio mede leituras da aplicação em memória.

## Graph Intelligence · v0.8.1

[Graph Intelligence v0.8.1](../spec/GRAPH-INTELLIGENCE.pt-BR.md) inclui BFS, DFS, caminhos com o mínimo de saltos, detecção de ciclos dirigidos, componentes fracos, centralidade de grau e estimativas de comunidades por propagação de rótulos. A direção mais consultada dá uma pista sobre leituras futuras. A aplicação decide se codifica e publica o layout recomendado.

![Graph Intelligence](../assets/graph-intelligence.pt-BR.svg)

[EXP-009](EXP-009.pt-BR.md) testou **2.000.000 de arestas e 32.768 vértices** em memória. A sessão pode manter CSR e CSC juntos. As consultas observadas orientam a seleção de um único layout para um arquivo MORPH012 compatível.

## Graph Analytics · v0.8.2

[Graph Analytics v0.8.2](../spec/GRAPH-ANALYTICS.pt-BR.md) inclui PageRank, caminhos ponderados com Dijkstra, intermediação de Brandes, componentes fortes, arestas em ciclos, comunidades por Louvain e sinais estruturais. A visão de leitura preserva o MORPH012. A visão usa os registros imutáveis e constrói listas de adjacência reutilizáveis nos dois sentidos. Dijkstra valida o peso escolhido em cada aresta.

![Dijkstra](../assets/graph-analytics.pt-BR.svg)

[EXP-010](EXP-010.pt-BR.md) compara Louvain e propagação de rótulos em 60 empresas fictícias. Ambos recuperaram os seis grupos com uma ligação externa por empresa. Com mais ligações, modularidade e concordância com os grupos conhecidos divergiram.

## Graph Query · v0.8.3

`Reader::query` resolve nomes, escolhe um extremo inicial, prepara índices de adjacência ausentes e percorre trilhas. Restaura a ordem do padrão antes de filtrar, agrupar e limitar linhas.

[Graph Query v0.8.3](../spec/GRAPH-QUERY.pt-BR.md) · [EXP-011](../docs/EXP-011.pt-BR.md)

## Graph Performance · v0.8.4

A sessão mantém listas tipadas de posições de vértices para um leitor imutável. O planejador compara sentidos de travessia. Os executores compartilham limites e registram as correspondências em um acumulador comum.

[Graph Performance v0.8.4](../spec/GRAPH-PERFORMANCE.pt-BR.md) · [EXP-012](../docs/EXP-012.pt-BR.md)

## Graph Storage · v0.8.5

O gravador processa arestas ordenadas, calcula a identidade dos registros, grava ambos os índices de adjacência e gera a raiz do diretório de páginas. Rust verifica as páginas antes do cache. Python mapeia o arquivo somente para leitura e verifica as páginas de forma independente.

[Graph Storage v0.8.5](../spec/GRAPH-STORAGE.pt-BR.md) · [EXP-013](../docs/EXP-013.pt-BR.md)

## Graph Execution · v0.8.6

O executor em disco compartilha o analisador e a lógica de agregação com o leitor em memória. Cursores independentes dividem segmentos no primeiro salto. Todos os saltos posteriores podem acessar qualquer segmento.

[Graph Execution v0.8.6](../spec/GRAPH-EXECUTION.pt-BR.md) · [EXP-014](../docs/EXP-014.pt-BR.md)
