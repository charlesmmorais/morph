# Dimensions · v0.8.0 · MORPH012

[English](DIMENSIONS.md) · **Português** · [Modelo de grafo](GRAPH.pt-BR.md) · [Rust](../src/graph/mod.rs) · [Testes](../tests/graph.rs) · [EXP-008](../docs/EXP-008.pt-BR.md)

Um grafo de dependências responde a duas perguntas. De quais componentes este serviço precisa? Quais serviços dependem deste componente? Grave uma aresta dirigida por dependência. CSR indexa a primeira pergunta pela origem e CSC indexa a segunda pelo destino. EdgeList percorre todas as arestas nos dois sentidos. Os três layouts preservam os mesmos registros lógicos.

![Arestas paralelas, laço e vértice isolado](../assets/dimensions.pt-BR.svg)

## Rust

```rust
use morph_format::{graph::*, identity};

fn example() -> std::io::Result<()> {
    let attrs = |name: &str| Attributes { label: name.into(), properties: vec![] };
    let graph = Graph::new(vec![
        Vertex { id: 20, attrs: attrs("component") },
        Vertex { id: 10, attrs: attrs("service") },
    ], vec![Edge { id: 7, src: 10, dst: 20, attrs: Attributes {
        label: "requires".into(),
        properties: vec![("optional".into(), Value::Bool(false))],
    }}])?;
    let mlid = identity::logical_id(&graph)?;
    let bytes = Reader::build(graph, Layout::Csr).encode()?;
    let r = Reader::open(&bytes, mlid)?;
    let ids: Vec<_> = r.incident(10, Direction::Out)?.map(|e| e.dst).collect();
    assert_eq!(ids, [20]);
    let reversed_index = Reader::build(r.graph().clone(), Layout::Csc);
    assert_eq!(reversed_index.incident(20, Direction::In)?.count(), 1);
    assert_eq!(identity::logical_id(reversed_index.graph())?, mlid);
    Ok(())
}
```

## Contrato

O perfil experimental de grafos usa ID 2 e versão canônica 1. A seção 3 de [Graph](GRAPH.pt-BR.md) define o fluxo canônico $C$ e os tipos de propriedade. Graph::new ordena a entrada por ID e as chaves pelos bytes UTF-8 sem sinal. Os leitores exigem ordem canônica no arquivo. IDs são u64 positivos, únicos por tipo de registro. Rejeitam-se chaves duplicadas, extremos desconhecidos, rótulos ou chaves vazios, referências zero e codificações não canônicas. Nulo difere de propriedade ausente. Renumerar altera a identidade.

| Ordem | Codificação | Significado |
|---|---|---|
| 1 | 8 ASCII | `MORPH012` |
| 2 | u8 | 0 EdgeList · 1 CSR · 2 CSC |
| 3 | u32 LE | Tamanho de C em bytes |
| 4 | C | Catálogos ordenados de vértices e arestas |
| 5 | u32 LE × (n+1) | Deslocamentos, apenas com índice |
| 6 | u32 LE × m | Posições das arestas, apenas com índice |
| 7 | 32 bytes | MLID do grafo |

Não há preenchimento nem dados após o último campo. O arquivo mantém um catálogo canônico de arestas mesmo com índice. Cada posição do índice aponta para um registro do catálogo, a partir de zero, e recupera extremos, ID, rótulo e propriedades sem duplicar o registro. O arquivo completo tem MPID próprio. Forneça um MLID confiável independente a `Reader::open`. O ID embutido por si só não autentica o arquivo nem fixa seu layout físico.

$$
F_{list}=45+|C|,\qquad F_{CSR}=F_{CSC}=F_{list}+4(n+1+m)
$$

## Invariantes do índice

Para $n$ vértices e $m$ arestas, sejam $v_i$ o vértice de posição $i$, $O$ os deslocamentos, $S$ as posições e $E$ o catálogo de arestas. O proprietário é a origem em CSR e o destino em CSC.

$$
0=O_0\le O_1\le\cdots\le O_n=m,\quad d_i=O_{i+1}-O_i
$$

$$
O_i\le j<O_{i+1}\implies 0\le S_j<m\ \land\ \operatorname{owner}(E_{S_j})=v_i
$$

As posições crescem estritamente em cada vizinhança. Uma repetição na mesma vizinhança viola a ordem. Uma repetição em vizinhanças diferentes viola a unicidade do proprietário. Assim, $m$ posições válidas cobrem cada aresta exatamente uma vez. Deslocamentos iguais identificam vizinhança vazia. Vértice desconhecido gera erro. Laços aparecem uma vez por direção. Arestas paralelas preservam IDs distintos.

$$
T_{indexed}=O(\log(n+1)+d_i),\quad T_{scan}=O(\log(n+1)+m)
$$

Esses limites valem após a abertura. A construção ordena as posições por proprietário e posição da aresta em tempo $O(m\log(m+1)+n)$. A abertura valida registros e índice por inteiro, inclusive com buscas binárias dos extremos. A direção inversa percorre o catálogo. O leitor trabalha em memória. Valem simultaneamente os limites de 64 MiB para C, um milhão de vértices, quatro milhões de arestas, 1.024 propriedades por registro e 65.535 bytes por texto. Objetos decodificados e buffers de validação podem consumir muito mais memória.

## Histórico e referências

![Publicação e referência sem destino](../assets/graph-history.pt-BR.svg)

[GraphStore](../src/graph/history.rs) gerencia históricos lineares de [Memory](MEMORY.pt-BR.md) exclusivos de grafos. Cada objeto MORPH008 contém um invólucro MORPH002 de uma linha com dois campos Bytes não nulos no mesmo grupo, 1 `graph_mlid` e 2 `MORPH012`. O segundo contém o arquivo nativo completo. O MLID da tabela externa identifica o invólucro. Obtenha o ID lógico interno com `identity::logical_id(reader.graph())`. Mudar o layout altera o invólucro e o snapshot e preserva a identidade do grafo. O limite do conteúdo do invólucro é 16 MiB incluindo marcadores, comprimentos e ID de 32 bytes. O histórico tem limite de 64 MiB.

$$
\forall o\in M_s,\quad \operatorname{refs}(G_o)\subseteq\operatorname{dom}(M_s)
$$

Referências em arquivos avulsos são IDs positivos sem resolução implícita. GraphStore verifica o conjunto completo de IDs proposto, inclusive grafos inalterados, antes de gravar. Ciclos são válidos porque as referências guardam IDs. Ao segui-las, registre os objetos visitados. Uma versão inicial desatualizada, o reaproveitamento de ID excluído ou uma referência sem destino causam erro. Leia por MSID exato com `read_at`. A reabertura estrita verifica cada snapshot. Após interrupção use `History::recover` em uma cópia, confira o prefixo e a versão esperados e valide os grafos recuperados antes de adotá-los.

O leitor v0.8.0 oferece iteradores de um salto. Manifestos mistos, ramos para grafos e armazenamento de tensores permanecem fora deste perfil.

## Graph Intelligence · v0.8.1

[Graph Intelligence v0.8.1](GRAPH-INTELLIGENCE.pt-BR.md) inclui BFS, DFS, caminhos com o mínimo de saltos, detecção de ciclos dirigidos, componentes fracos, centralidade de grau e estimativas de comunidades por propagação de rótulos. [EXP-009](../docs/EXP-009.pt-BR.md) testou **2.000.000 de arestas e 32.768 vértices** em memória. A sessão pode manter CSR e CSC juntos. As consultas observadas orientam a seleção de um único layout para um arquivo MORPH012 compatível.

## Graph Query · v0.8.3

O leitor v0.8.3 acrescenta travessia declarativa sobre arquivos MORPH012 existentes. Índices temporários existem apenas durante a execução.

[Graph Query v0.8.3](../spec/GRAPH-QUERY.pt-BR.md) · [EXP-011](../docs/EXP-011.pt-BR.md)

## Graph Performance · v0.8.4

O construtor separado para uso em memória valida até dez milhões de arestas. A serialização canônica mantém o limite de 64 MiB.

[Graph Performance v0.8.4](../spec/GRAPH-PERFORMANCE.pt-BR.md) · [EXP-012](../docs/EXP-012.pt-BR.md)

## Graph Storage · v0.8.5

MORPH012 mantém seus limites. `morph-storage convert` abre um arquivo existente com MLID confiável e gera outro arquivo MORPH013 com comprovante separado.

[Graph Storage v0.8.5](../spec/GRAPH-STORAGE.pt-BR.md) · [EXP-013](../docs/EXP-013.pt-BR.md)
