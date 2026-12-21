# Graph Analytics · v0.8.2

[English](GRAPH-ANALYTICS.md) · **Português** · [Rust](../src/graph/analytics.rs) · [Testes](../tests/graph_analytics.rs) · [EXP-010](../docs/EXP-010.pt-BR.md)

Chame `graph.network()` ou `reader.graph().network()` uma vez para construir listas reutilizáveis de entrada e saída sobre o catálogo imutável. Cada aresta mantém sua identidade. A visão toma o grafo emprestado e aloca listas próprias, independentes de [CSR e CSC](DIMENSIONS.pt-BR.md). Preserva os bytes MORPH012 e o MLID do grafo. Os algoritmos consideram todos os rótulos de aresta. Apenas Dijkstra interpreta uma propriedade como peso.

![Mínimo de saltos e menor custo](../assets/graph-analytics.pt-BR.svg)

## Dijkstra

```rust
use morph_format::graph::*;
fn example() -> std::io::Result<()> {
    let vertices = (1..=4).map(|id| Vertex { id, attrs: Attributes {
        label: "company".into(), properties: vec![],
    }}).collect();
    let arcs = [(1,2,9),(1,3,2),(3,2,0),(2,4,3)];
    let edges = arcs.into_iter().enumerate().map(|(i,(src,dst,w))| Edge {
        id:i as u64+1, src, dst, attrs: Attributes {
            label:"supply".into(), properties:vec![("cost".into(),Value::Integer(w))],
        },
    }).collect();
    let g = Graph::new(vertices,edges)?;
    let net = g.network();
    let p = net.dijkstra(1,4,"cost")?.unwrap();
    assert_eq!(p.cost,5);
    assert_eq!(p.path.vertices,[1,3,2,4]);
    assert!(net.pagerank(0.85,1e-10,200)?.converged);
    assert!(net.circular_edges().is_empty());
    assert_eq!(net.strong_components().len(),4);
    Ok(())
}
```

$$
d_w(s,t)=\min_{P:s\leadsto t}\sum_{e\in P}w_e
$$

O caminho da [BFS](GRAPH-INTELLIGENCE.pt-BR.md) custa 9 + 3 = 12. Dijkstra encontra 2 + 0 + 3 = 5 em três saltos. Toda aresta deve ter um i64 não negativo na chave solicitada e não vazia, mesmo fora da região alcançável. Ausência, valor negativo e tipo incorreto geram erros. A soma usa u128. A fila desempata por ID de vértice, as arestas seguem o ID e custos iguais mantêm o primeiro predecessor. Vértices desconhecidos geram erro. Destinos inalcançáveis retornam None.

## PageRank

$$
r'_v=\frac{1-\alpha+\alpha\sum_{u:d_u^+=0}r_u}{n}
+\alpha\sum_{u\to v}\frac{r_u}{d_u^+}
$$

Comece com distribuição uniforme. Cada saída recebe uma parcela igual, inclusive laços e arestas paralelas. Redistribua a massa de vértices sem saída uniformemente. Informe $0\le\alpha<1$, tolerância positiva finita e 1 a 10.000 iterações. Confira `converged` e o resíduo $\sum_v|r'_v-r_v|$. As pontuações seguem a ordem de ID. Entrada vazia não gera pontuações. Em uma cadeia com dois vértices e amortecimento 0,85, os valores são 1/2,85 e 1,85/2,85.

## Brandes

$$
B(v)=\sum_{s\ne v}\sum_{t\notin\{s,v\},\ \sigma_{st}>0}\frac{\sigma_{st}(v)}{\sigma_{st}}
$$

`betweenness()` devolve valores dirigidos sem normalização para pares ordenados. Conte os caminhos mínimos em saltos, excluindo os extremos. Arestas paralelas distinguem caminhos. Com duas arestas de 1 para 2 e uma de 1 para 3, seguidas de uma aresta de cada um para 4, as contribuições para 2 e 3 são 2/3 e 1/3. Contagens logarítmicas evitam estouro. As razões usam ponto flutuante. Executar a partir de todas as origens pode ser caro em redes grandes.

## Relações circulares

$$
(u,v)\in E_{cycle}\iff v\leadsto u\iff SCC(u)=SCC(v)
$$

`strong_components()` executa as duas passagens iterativas de Kosaraju no grafo e na transposta. Os membros se alcançam nos dois sentidos. `circular_edges()` retorna os IDs ordenados das arestas internas a um componente forte. Um caminho de volta fecha o ciclo, inclusive o retorno de zero saltos em laços. Isso identifica arestas participantes sem enumerar todos os ciclos.

## Louvain

Projete cada aresta sem laço em uma aresta não dirigida de peso unitário. Arestas paralelas e recíprocas se acumulam. Sejam $A$ a matriz simétrica de pesos, $k_i$ a soma da linha, $M=\sum_i k_i$ o dobro do peso não dirigido e $K_c$ o volume da comunidade $c$. A resolução é 1.

$$
Q=\sum_c\left(\frac{\sum_{i,j\in c}A_{ij}}{M}-\left(\frac{K_c}{M}\right)^2\right)
$$

$$
S(i,c)=M\sum_{j\in c, j\ne i} A_{ij}-k_iK_c
$$

Comece cada nível com grupos unitários. No primeiro nível, visite os vértices em ordem de ID. Subtraia temporariamente o grau do vértice de sua comunidade. Compare o grupo original e os vizinhos pela pontuação inteira $S$. Mova apenas com melhora estrita. Mantenha o grupo original em empate ou prefira o primeiro vencedor em ordem de rótulo. Contraia grupos estáveis na ordem do primeiro membro e preserve o peso interno na diagonal. Repita até não haver contração. O limite de 1 a 1.024 passagens vale para todos os níveis juntos. Um resultado limitado pode ser provisório. Sem arestas elegíveis, retorne grupos unitários e modularidade zero. A heurística pode unir grupos pequenos relevantes.

## Sinais estruturais

`patterns()` informa IDs de laços, pares ordenados repetidos com contagem, pares recíprocos uma única vez e vértices acima de um limite de grau. Some entradas e saídas com multiplicidade, contando laços duas vezes. Para graus ordenados a partir de zero, use $Q_p=d_{\lfloor p(n-1)\rfloor}$. Dados vazios têm limite zero.

$$
d_v>Q_{0.75}+1.5(Q_{0.75}-Q_{0.25})
$$

Uma estrela com oito folhas tem limite 1. O centro tem grau 8. Um fornecedor legítimo pode ter essa estrutura. Nem uma pontuação alta nem uma relação circular demonstram irregularidade.

## Escala

A visão requer espaço $O(n+m)$ e buscas binárias pelos extremos na construção. Cada passagem do PageRank e a busca de componentes fortes custam $O(n+m)$. Ordenar os IDs de arestas circulares acrescenta $O(m\log(m+1))$. Brandes custa $O(n(n+m))$. Dijkstra usa fila de prioridade binária com entradas obsoletas e custa $O((n+m)\log(m+2))$ após validar pesos. Louvain usa mapas ordenados e seu tempo depende de níveis e passagens. Nenhum dado é gravado.
