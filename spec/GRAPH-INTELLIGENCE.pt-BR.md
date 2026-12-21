# Graph Intelligence · v0.8.1

[English](GRAPH-INTELLIGENCE.md) · **Português** · [Rust](../src/graph/intelligence.rs) · [Testes](../tests/graph_intelligence.rs) · [EXP-009](../docs/EXP-009.pt-BR.md)

Um serviço pode alcançar uma dependência em quatro saltos mesmo quando não há caminho de volta. Use alcance dirigido para responder a essa pergunta. Ignore a direção para localizar grupos desconectados. Estime comunidades para explorar conexões mais densas dentro de um componente. São três perguntas diferentes sobre o mesmo [grafo nativo](DIMENSIONS.pt-BR.md).

![Sete vértices e um caminho mínimo dirigido](../assets/graph-intelligence.pt-BR.svg)

## Reprodução do diagrama

```rust
use morph_format::graph::*;

fn example() -> std::io::Result<()> {
    let attrs = || Attributes { label: "x".into(), properties: vec![] };
    let vertices = (1..=7).map(|id| Vertex { id, attrs: attrs() }).collect();
    let pairs = [(1,3),(1,2),(2,3),(3,1),(3,6),(4,5),(4,6),(5,6),(6,4)];
    let edges = pairs.into_iter().enumerate().map(|(i,(src,dst))|
        Edge { id:i as u64+1, src, dst, attrs:attrs() }).collect();
    let graph = Graph::new(vertices,edges)?;
    let mut a = Reader::build(graph,Layout::Csr).analytics();
    assert_eq!(a.bfs(1,Direction::Out)?, [1,3,2,6,4,5]);
    assert_eq!(a.dfs(1,Direction::Out)?, [1,3,6,4,5,2]);
    let path = a.shortest_path(1,5)?.unwrap();
    assert_eq!(path.vertices, [1,3,6,4,5]);
    assert_eq!(path.edges, [1,5,9,6]);
    assert!(a.shortest_path(5,1)?.is_none());
    assert!(a.has_cycle());
    assert_eq!(a.weak_components().len(), 2);
    assert_eq!(a.degrees()[2].centrality, 0.5);
    let c = a.communities(10)?;
    assert!(c.converged);
    assert_eq!(c.groups, [vec![1,2,3],vec![4,5,6],vec![7]]);
    Ok(())
}
```

## Percursos e caminhos

`Reader::analytics` consome um leitor validado e preserva os catálogos ordenados de vértices e arestas. As buscas são iterativas. BFS enfileira vértices na descoberta. DFS marca cada vértice ao retirá-lo da pilha e empilha as arestas em ordem inversa de ID. Cada busca emite o vértice uma vez. `Direction::In` segue as arestas de trás para frente. IDs crescentes de arestas resolvem empates de forma determinística entre layouts.

$$
d(s,t)=\min_{P:s\leadsto t}|E(P)|,\qquad d(s,s)=0
$$

`shortest_path` usa BFS de saída. Retorna o primeiro caminho com o mínimo de saltos e os IDs de vértices e arestas, inclusive a aresta paralela exata. IDs desconhecidos geram erro. Destinos inalcançáveis retornam `None`. Origem igual ao destino produz caminho sem arestas. As propriedades das arestas não fornecem pesos.

## Ciclos e componentes

`has_cycle` implementa o algoritmo de Kahn. Remova vértices com grau de entrada zero e reduza o grau do destino uma vez por aresta de saída. Se sobrarem vértices, existe ciclo dirigido. Um laço é suficiente. Duas arestas paralelas apenas no mesmo sentido não formam ciclo. `weak_components` percorre os dois sentidos, incluindo vértices isolados. Os grupos são ordenados pelo menor ID e seus membros ficam em ordem crescente.

$$
\operatorname{cycle}(G)\iff n_{removed}<|V|,\qquad G_w=(V,E\cup E^{-1})
$$

## Centralidade e estimativa de comunidades

`degrees` retorna os graus brutos de entrada e saída na ordem dos vértices. Um laço soma um em cada sentido e as arestas paralelas contam individualmente. A centralidade de grau normalizada usa vizinhos distintos em qualquer direção, excluindo o próprio vértice. Para o vértice 3, os vizinhos são 1, 2 e 6, o que resulta em 3/6. Grafos vazios não geram registros e vértices únicos têm valor zero.

$$
C_D(v)=\frac{|(N^+(v)\cup N^-(v))\setminus\{v\}|}{\max(1,|V|-1)}
$$

`communities(limit)` começa com o ID de cada vértice como rótulo. Visite os vértices em ordem crescente de ID e atualize imediatamente. Cada aresta incidente que não seja laço vota no rótulo atual da outra ponta. Aqui $m_{ij}$ conta arestas de $i$ para $j$.

$$
V_i(\ell)=\sum_{j\ne i}(m_{ij}+m_{ji})\,\mathbf{1}[L_j=\ell]
$$

Mantenha o rótulo atual se empatar na liderança. Caso contrário, escolha o menor rótulo vencedor. Isolados mantêm seus rótulos. Cada alteração aumenta estritamente o número de arestas sem laço com rótulos iguais nas pontas. Pare após uma rodada sem alterações ou ao atingir o limite solicitado de 1 a 1.024 rodadas. Confira `converged` antes de interpretar uma execução limitada. A ordem dos grupos segue o rótulo final. O resultado depende dos IDs, das arestas paralelas e da ordem de atualização. Pode haver um único grupo. O agrupamento não comprova intenção nem irregularidade.

## Duas direções, um arquivo portátil

![Índices em memória e layout de saída](../assets/graph-indexes.pt-BR.svg)

A sessão transfere deslocamentos e posições existentes sem cópia. Constrói um índice ausente no primeiro acesso ou explicitamente com `prepare`. Conte as arestas por extremo, some cumulativamente as contagens e preencha as posições em ordem de ID das arestas. Cada direção usa $4(n+1+m)$ bytes de dados. `index_bytes` exclui o grafo, a sobrecarga do alocador e os buffers temporários. Os índices permanecem até o fim da sessão.

Cada consulta de vizinhança conta uma vez, inclusive vizinhanças vazias e chamadas internas dos algoritmos. Preparar um índice não conta. Sejam $o,i$ contadores u64 com saturação de saídas e entradas e $h$ a margem em consultas.

$$
L'=\begin{cases}
\mathrm{CSR}&o>i+h\\
\mathrm{CSC}&i>o+h\\
L&\text{otherwise}
\end{cases}
$$

`reset_workload` inicia uma nova janela sem descartar índices. `into_adapted(h)` retorna um leitor MORPH012 convencional e conserva o layout original no limite da margem ou em empate. Use `encode` para obter os bytes. A aplicação decide se publica. Essa regra de frequência assume custos semelhantes por consulta. Ela ignora a desigualdade dos graus, a demanda futura e o custo de conversão. As duas direções coexistem apenas em memória. O grafo lógico e o MLID permanecem iguais.

## Custo e escopo

IDs u64 esparsos usam busca binária no catálogo. Construir um índice ou percorrer todo o grafo custa $O(n+m\log(n+1))$ em grafos não vazios. Ordenar componentes acrescenta até $O(n\log(n+1))$. Cada rodada de rótulos também usa mapas ordenados de votos com até $n$ rótulos. O espaço de trabalho é $O(n+m)$ incluindo os dois índices e a pilha iterativa de DFS. A API original da v0.8.1 não inclui caminhos ponderados, componentes fortemente conexos, linguagem de consulta ou execução sobre dados maiores que a memória.

## Graph Analytics · v0.8.2

[Graph Analytics v0.8.2](GRAPH-ANALYTICS.pt-BR.md) inclui PageRank, caminhos ponderados com Dijkstra, intermediação de Brandes, componentes fortes, arestas em ciclos, comunidades por Louvain e sinais estruturais. A visão de leitura preserva o MORPH012. [EXP-010](../docs/EXP-010.pt-BR.md) compara Louvain e propagação de rótulos em 60 empresas fictícias. Ambos recuperaram os seis grupos com uma ligação externa por empresa. Com mais ligações, modularidade e concordância com os grupos conhecidos divergiram.
