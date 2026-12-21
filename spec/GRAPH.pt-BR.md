# MORPH Graph · Dimensions v0.8.0

[English](GRAPH.md) · **Português** · [Perfis](PROFILES.pt-BR.md) · [Identidade](IDENTITY.pt-BR.md)

[Dimensions v0.8.0](DIMENSIONS.pt-BR.md) armazena multigrafos dirigidos com propriedades no MORPH012. Lista de arestas, CSR e CSC compartilham a mesma identidade lógica. CSR indexa saídas e CSC indexa entradas. GraphStore valida referências em snapshots lineares exclusivos de grafos. Manifestos com perfis mistos continuam em estudo.

## 1. Multigrafo dirigido com propriedades

![Charles desenvolve o MORPH, conhece Paty e Paty participa do MORPH. Tabelas e grafos são experimentais. Tensores estão previstos.](../assets/graph-native.pt-BR.svg)

$$
G=(V,E,P), \qquad e=(id,src,dst,label), \quad src,dst\in V_{id}
$$

$V$ contém vértices com identificador e um rótulo. $E$ contém arestas dirigidas com identificadores próprios. $P$ associa a cada elemento (tipo, ID) um mapa de propriedades tipadas. Os IDs são positivos, únicos dentro de cada categoria e estáveis entre representações. São válidos laços, arestas paralelas, vértices isolados e o grafo vazio. Os dois extremos devem existir no próprio grafo. O diagrama é ilustrativo.

A igualdade exige os mesmos IDs, rótulos, direções, extremos e propriedades tipadas. A ordem de entrada é irrelevante. Renumerar um grafo isomorfo altera seus bytes canônicos. Uma chave ausente difere de um nulo explícito. Ao excluir um vértice, é preciso remover ou redirecionar todas as arestas incidentes na mesma operação de publicação. Preserve um ID por aresta mesmo quando os extremos e o rótulo coincidirem.

## 2. Uma identidade em diferentes representações físicas

| Representação | Aplicação | Informação a preservar |
|---|---|---|
| Lista de arestas | Inserções e intercâmbio | Catálogo de vértices, inclusive os isolados |
| Lista de adjacência | Navegação entre vizinhos | IDs e direção das arestas |
| CSR | Percursos de saída e algoritmos de grafos | Deslocamentos por origem e destino em cada posição |
| CSC | Relacionamentos inversos | Deslocamentos por destino e origem em cada posição |
| Matriz esparsa | Computação científica | Listas de arestas por coordenada e índice de vértices |
| Grafo de propriedades | Conhecimento e relacionamentos | Rótulos e propriedades tipadas de vértices e arestas |

O grafo de propriedades é o modelo lógico. Uma representação física pode separar as propriedades de vértices e arestas em blocos próprios. Todo layout deve recuperar o modelo completo. Para um catálogo ordenado de $n$ vértices e $m$ arestas, CSR e CSC exigem $n+1$ deslocamentos não decrescentes de zero a $m$ e mais $m$ posições. Cada posição preserva o ID da aresta e permite recuperar seu rótulo e suas propriedades. Deslocamentos consecutivos iguais indicam vizinhança vazia. Uma matriz booleana isolada perde as arestas paralelas.

$$
D_L(E_L(G))=G
$$

$$
\operatorname{MLID}(G_{CSR})=\operatorname{MLID}(G_{CSC})=\operatorname{MLID}(G_{EdgeList})
$$

Aqui $E_L$ codifica e $D_L$ decodifica uma representação sem perdas. Calcule o MLID sobre o grafo reconstruído. Os bytes físicos têm seu próprio MPID. Uma projeção ou conversão com perdas exige nova avaliação da identidade.

## 3. Bytes canônicos

ID de perfil experimental **2**, versão canônica **1**. Aplique o domínio de MLID existente, incluindo o byte zero final. A tabela mantém o ID 1. Todos os inteiros usam a ordem little-endian. Concatene os campos sem preenchimento.

```text
MLID = SHA-256("MORPH:MLID:v1\0" || u32(2) || u32(1) || C)
C    = u32(n) || u32(m) || vertex[n] || edge[m]
vertex = u64(id) || label || properties
edge   = u64(id) || u64(src) || u64(dst) || label || properties
text   = u32(byte_length) || UTF8
properties = u32(count) || (key || tag:u8 || value)[count]
```

Ordene cada conjunto de registros por ID numérico crescente e cada mapa de propriedades pelos bytes UTF-8 das chaves em ordem crescente, tratados como valores sem sinal. Use UTF-8 estrito sem normalização. Rótulos e chaves são textos não vazios. Rejeite duplicatas antes de montar os mapas. O leitor canônico deve rejeitar ordem incorreta, marcadores inválidos, UTF-8 malformado, bytes excedentes e truncamentos.

| Marcador | Valor | Conteúdo |
|---|---|---|
| 0 | Nulo | Vazio |
| 1 | Booleano | Um byte, 0 ou 1 |
| 2 | Inteiro | i64 com sinal em complemento de dois |
| 3 | Texto | text, inclusive vazio |
| 4 | Referência a objeto | ID u64 positivo no mesmo snapshot |

Os limites experimentais são 1.000.000 de vértices, 4.000.000 de arestas, 1.024 propriedades por elemento, 65.535 bytes por texto e 64 MiB para C. Aplique todos os limites simultaneamente. Confira comprimentos e operações aritméticas antes de alocar memória. O leitor pode impor limites locais menores, documentá-los e sinalizar insuficiência de recursos.

## 4. Um arquivo com vários perfis

![Arquivo empresarial proposto, conectando funcionários, relacionamentos, contratos e embeddings](../assets/graph-profiles.pt-BR.svg)

No arquivo proposto `empresa.morph`, uma tabela de funcionários aponta para um grafo de relacionamentos, que referencia um contrato vinculado a um vetor de embedding. As setas tracejadas atravessam as fronteiras dos objetos. Os extremos das arestas permanecem locais. Para executar essa cadeia, os demais perfis ainda precisam definir seus campos de referência.

O manifesto de Memory deve resolver cada objeto uma única vez dentro do snapshot $s$.

$$
M_s(o)=(profile,version,MLID,segments)
$$

Cada descritor de segmento deve identificar bytes imutáveis, layout, intervalo e resumo físico. A referência contribui com o ID do destino para o MLID do grafo. O conteúdo do destino participa do MLID do próprio destino. Isso evita dependências circulares no cálculo dos hashes. Resolva referências apenas pelo manifesto fixado para a leitura e mantenha um conjunto de objetos visitados durante o percurso. Rejeite referências sem destino e perfis obrigatórios desconhecidos antes de publicar. Nunca reutilize IDs para objetos sem relação no mesmo histórico.

| Snapshot | Grafo 7 | Documento 42 | Efeito |
|---|---|---|---|
| A | Lista de arestas, aponta para 42 | Revisão 1 | Snapshot inicial |
| B | CSR, aponta para 42 | Revisão 1 | Mesmo MLID do grafo, nova representação física |
| C | Reutiliza os segmentos de B | Revisão 2 | MLID do grafo preservado, MLID do documento alterado |
| D | Remove a referência a 42 | Excluído | MLID do grafo alterado |

Excluir 42 em C mantendo a referência deve falhar. Grave e verifique os novos segmentos, garanta sua persistência e só então publique o manifesto completo com a referência ao ancestral. Após uma interrupção, recupere a última geração válida e completa. Preserve segmentos alcançáveis por snapshots anteriores. A identidade do snapshot (MSID) deve distinguir gerações mesmo quando o MLID do grafo permanece igual. [Memory v0.5.0](MEMORY.pt-BR.md) define o formato binário e a recuperação para tabelas. GraphStore valida referências em snapshots lineares exclusivos de grafos. Manifestos com perfis mistos continuam em estudo.

## 5. Verificações reproduzíveis e critérios de aceitação

[Gerador de referência](../tools/graph_vectors.py) · [Bytes canônicos e hashes esperados](graph-vectors.json)

```sh
python3 tools/graph_vectors.py > /tmp/graph-vectors.json
diff -u spec/graph-vectors.json /tmp/graph-vectors.json
```

O grafo vazio tem oito bytes zero em C. O segundo exemplo contém os vértices 1, 2 e 3. As arestas 10 e 11 vão de 1 para 2. A aresta 12 forma um laço em 2 e referencia o objeto 42. O vértice 3 está isolado. Ordenando os IDs de arestas dentro de cada vizinhança, os deslocamentos CSR são [0,2,3,3] e os CSC são [0,0,3,3]. O gerador verifica as duas reconstruções, a ordem de registros e chaves, a exclusão de aresta, a inversão de direção, a remoção de nulo, IDs duplicados, extremos ausentes e ID zero. Opera apenas sobre exemplos pequenos e confiáveis. A resolução de referências depende do manifesto e fica fora deste teste.

[EXP-008](../docs/EXP-008.pt-BR.md) compara três layouts com 512 vértices e 4.096 arestas. Cada índice acrescentou 18.436 bytes. Consulte as medidas de construção, abertura, percurso e armazenamento. Os testes simulam publicação interrompida por truncamento. A validação de perda física de energia permanece pendente.

## 6. Aplicações a avaliar

GraphRAG pode conectar evidências a embeddings. Grafos de conhecimento e redes sociais podem preservar relações paralelas rotuladas. A análise de dependências pode percorrer arestas de entrada. Gêmeos digitais podem conectar componentes a documentos. Grafos temporais podem comparar snapshots. O histórico de snapshots registra a ordem de publicação. Aplicações que necessitam do instante do evento devem armazená-lo explicitamente.

## Graph Intelligence · v0.8.1

[Graph Intelligence v0.8.1](GRAPH-INTELLIGENCE.pt-BR.md) inclui BFS, DFS, caminhos com o mínimo de saltos, detecção de ciclos dirigidos, componentes fracos, centralidade de grau e estimativas de comunidades por propagação de rótulos. [EXP-009](../docs/EXP-009.pt-BR.md) testou **2.000.000 de arestas e 32.768 vértices** em memória. A sessão pode manter CSR e CSC juntos. As consultas observadas orientam a seleção de um único layout para um arquivo MORPH012 compatível.

## Graph Analytics · v0.8.2

[Graph Analytics v0.8.2](GRAPH-ANALYTICS.pt-BR.md) inclui PageRank, caminhos ponderados com Dijkstra, intermediação de Brandes, componentes fortes, arestas em ciclos, comunidades por Louvain e sinais estruturais. A visão de leitura preserva o MORPH012. [EXP-010](../docs/EXP-010.pt-BR.md) compara Louvain e propagação de rótulos em 60 empresas fictícias. Ambos recuperaram os seis grupos com uma ligação externa por empresa. Com mais ligações, modularidade e concordância com os grupos conhecidos divergiram.

## Graph Query · v0.8.3

Arestas paralelas preservam a multiplicidade. O tratamento de nulos na consulta preserva a representação das propriedades e a identidade do grafo.

[Graph Query v0.8.3](../spec/GRAPH-QUERY.pt-BR.md) · [EXP-011](../docs/EXP-011.pt-BR.md)

## Graph Performance · v0.8.4

Índices de sessão associam valores de propriedades a posições de vértices. Índices e número de executores ficam fora da identidade lógica.

[Graph Performance v0.8.4](../spec/GRAPH-PERFORMANCE.pt-BR.md) · [EXP-012](../docs/EXP-012.pt-BR.md)

## Graph Storage · v0.8.5

MORPH013 processa em fluxo os bytes canônicos do perfil 2, versão 1. As fronteiras dos segmentos afetam a raiz do diretório e preservam o MLID.

[Graph Storage v0.8.5](../spec/GRAPH-STORAGE.pt-BR.md) · [EXP-013](../docs/EXP-013.pt-BR.md)

## Graph Execution · v0.8.6

O índice de vértices MORPHIX1 se vincula ao MLID do grafo. O reparticionamento permite reutilizar o índice quando a identidade lógica é preservada.

[Graph Execution v0.8.6](../spec/GRAPH-EXECUTION.pt-BR.md) · [EXP-014](../docs/EXP-014.pt-BR.md)
