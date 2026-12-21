# Graph Query · v0.8.3

[English](GRAPH-QUERY.md) · Experimental · [Reproduzir o EXP-011](../docs/EXP-011.pt-BR.md)

## Quem detém mais de 25% de outra empresa?

Cada seta parte do sócio e aponta para a investida. O exemplo usa empresas fictícias e percentuais inteiros. Uma participação de exatamente 25 fica fora da comparação estrita.

![Participações diretas acima de 25%](../assets/graph-query.pt-BR.svg)

```cypher
MATCH (a:Empresa)-[r:PARTICIPA]->(b:Empresa)
WHERE r.percentual > 25
RETURN a.nome, b.nome, r.percentual
```

```sh
cargo build --release
target/release/morph-query --demo "MATCH (a:Empresa)-[r:PARTICIPA]->(b:Empresa) WHERE r.percentual > 25 RETURN a.nome, b.nome, r.percentual"
target/release/morph-query FILE MLID_HEX "MATCH (a) RETURN LABEL(a), COUNT(*)"
```

No Windows use `.\target\release\morph-query.exe`. Substitua `FILE` por um arquivo de grafo MORPH012 e `MLID_HEX` pelos 64 dígitos hexadecimais da identidade esperada, obtida de fonte confiável. Uma divergência impede a abertura. A CLI acrescenta `mlid` ao resultado JSON de `reader.query(text)?` em Rust.

## Contrato da linguagem

Este dialeto de leitura adota a notação do Cypher. Cada instrução aceita um padrão. Compatibilidade integral com Cypher e GQL, junções, alterações, `OR` e `ORDER BY` estão fora desta versão.

```text
MATCH pattern [WHERE predicate [AND predicate ...]]
RETURN item [AS name] [, item [AS name] ...] [LIMIT n]
```

- Um vértice ou até oito saltos dirigidos. Combine setas como em `(a)-[r]->(b)<-[s]-(c)`. Rótulos e nomes são opcionais. Declare cada nome uma vez. Comece com letra ou sublinhado e use dígitos nas posições seguintes. Apenas palavras reservadas e funções ignoram maiúsculas e minúsculas.
- Outra opção é repetir uma única aresta anônima, como em `(a)-[:PARTICIPA*1..3]->(b)` ou `(a)<-[*2]-(b)`. Os limites são inclusivos, de 1 a 8. O rótulo da aresta vale em cada salto. Os rótulos de vértice restringem apenas os extremos.
- Compare uma expressão a um literal com `= != <> < <= > >=`. Use inteiros, decimais finitos, booleanos ou texto entre aspas simples, duplicando aspas internas. Valores incompatíveis e nulos falham nas comparações. Use `IS NULL` ou `IS NOT NULL`. Nesta consulta, propriedades ausentes e nulas produzem o mesmo valor JSON null.
- Projete `a.nome`, `ID(a)` ou `LABEL(a)` em vértices ou arestas. `PATH()` e `EDGES()` devolvem IDs de vértices e arestas na ordem escrita. `LENGTH()` conta arestas.

## Trilhas e multiplicidade

Para um salto de saída, defina $D_i(e)=(src(e),dst(e))$. Inverta o par em um salto de entrada. Seja $P$ a conjunção de rótulos e predicados. Para cada comprimento solicitado, enumere

$$
T_k=\{t=(v_0,e_1,v_1,\ldots,e_k,v_k)\mid P(t),\ \forall i\in[1,k]\ D_i(e_i)=(v_{i-1},v_i),\ |\{e_1,\ldots,e_k\}|=k\}.
$$

Vértices podem se repetir. Cada ID de aresta só pode ocorrer uma vez por trilha. Arestas paralelas geram correspondências distintas mesmo se a projeção omitir seus IDs. Uma varredura de vértices usa $k=0$.

```cypher
MATCH (a)-[:PARTICIPA*1..3]->(b)
WHERE ID(a) = 1 AND ID(b) = 4
RETURN PATH(), EDGES(), LENGTH()
```

A demonstração devolve `[1,2,3,4]` antes de `[1,3,4]`. A ordenação lexicográfica intercala IDs de vértices e arestas na ordem do padrão. Portanto, `LIMIT 1` não garante o caminho mais curto.

## Grupos e métricas do grafo inteiro

```cypher
MATCH (a)-[r]->(b)
RETURN a.nome, COUNT(*) AS n, SUM(r.percentual), AVG(r.percentual)

MATCH (a:Empresa) WHERE PAGERANK(a) > 0.1
RETURN a.nome, PAGERANK(a) AS score, LOUVAIN(a) AS community
```

Execute as instruções separadamente. Todas as colunas sem agregação formam a chave do grupo, ordenada pela serialização do vetor JSON. Para um grupo $g$, seja $X_g$ o multiconjunto de valores não nulos da expressão $x$.

$$
\mathrm{COUNT}(*)=|g|,\quad \mathrm{COUNT}(x)=|X_g|,\quad
\mathrm{AVG}(x)=\frac{\sum_{y\in X_g}y}{|X_g|}\quad (|X_g|>0).
$$

`MIN MAX SUM AVG` exigem inteiros de 64 bits com sinal após descartar nulos. A soma interna usa 128 bits e `SUM` falha se exceder 64 bits com sinal. A média usa ponto flutuante. Sem entradas, a agregação global produz contagens zero e demais resultados nulos. Com agrupamento, não há linhas.

[Graph Analytics](GRAPH-ANALYTICS.pt-BR.md) executa cada algoritmo solicitado uma vez sobre o grafo inteiro antes do filtro. PageRank usa amortecimento de 0,85, tolerância de $10^{-10}$ e até 200 iterações. Louvain usa limite de 100 e identifica cada comunidade pelo menor ID de vértice. Falha de convergência interrompe a consulta.

## Execução e limites

Uma igualdade `ID(a) = 1` em um único extremo seleciona o vértice inicial por busca binária. Nos demais casos, escolha o sentido que alinha mais setas ao índice armazenado. Em empate ou EdgeList, siga a ordem escrita. Com os dois extremos fixos, localize o início escolhido. Construa as adjacências ausentes em memória e restaure a ordem do padrão antes de avaliar predicados.

Cada comprimento solicitado repete a busca. Para os prefixos $p$ expandidos com comprimento alvo $k$, a contagem soma o grau no próximo sentido de travessia.

$$
I=\sum_{k=L}^{U}\sum_{p\in A_k}\deg_{d(p)}(\mathrm{last}(p)).
$$

`inspected` conta entradas de adjacência antes do filtro de arestas. Exclui construção de índices, varredura de vértices, métricas e ordenação. `matched` conta trilhas após o filtro e antes do agrupamento. `columns` nomeia os valores posicionais de `rows`. `plan` descreve a travessia. `truncated` indica linhas removidas pelo limite final.

A consulta admite 16.384 bytes UTF-8, 32 predicados e 32 colunas. A execução falha acima de 5.000.000 de inspeções, 100.000 correspondências, 10.000 grupos ou 16 MiB de dados serializados contabilizados (linhas ou chaves de grupo e primeiros valores). O consumo total de RAM pode exceder esse orçamento. `LIMIT` aceita de 0 a 10.000 e assume 10.000 por padrão. Aplica-se após a ordenação e não evita erros de orçamento.

## Graph Performance · v0.8.4

A restrição a um padrão acima descreve a v0.8.3. Desde a v0.8.4, uma vírgula pode iniciar um caminho fixo em um vértice já nomeado. Consultas agrupadas agora contabilizam chaves únicas serializadas no limite de bytes.

[Graph Performance v0.8.4](../spec/GRAPH-PERFORMANCE.pt-BR.md) · [EXP-012](../docs/EXP-012.pt-BR.md)

## Graph Execution · v0.8.6

O executor em disco aceita padrões de comprimento limitado e agregações. As métricas globais de PageRank e Louvain exigem o leitor em memória.

[Graph Execution v0.8.6](../spec/GRAPH-EXECUTION.pt-BR.md) · [EXP-014](../docs/EXP-014.pt-BR.md)
