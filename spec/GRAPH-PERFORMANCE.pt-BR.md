# Graph Performance · v0.8.4

[English](GRAPH-PERFORMANCE.md) · [EXP-012](../docs/EXP-012.pt-BR.md) · [Rust](../src/graph/query/performance.rs)

## Quais empresas têm um investidor em comum?

```cypher
MATCH (a:Empresa)-[r:PARTICIPA]->(b),
      (a)-[s:PARTICIPA]->(c)
WHERE a.nome = 'Aurora'
RETURN b.nome, c.nome, EDGES()
```

![Vértice compartilhado](../assets/shared-investor.pt-BR.svg)

```sh
cargo run --release --bin morph-query -- --index nome --workers 4 --demo "MATCH (a:Empresa)-[r:PARTICIPA]->(b), (a)-[s:PARTICIPA]->(c) WHERE a.nome = 'Aurora' RETURN b.nome, c.nome, EDGES()"
```

O primeiro caminho declara nomes. Cada vírgula inicia um caminho fixo a partir de um vértice já nomeado entre parênteses. Novas arestas e destinos exigem nomes inéditos quando nomeados. A instrução inteira admite até oito arestas e proíbe reutilizar um ID de aresta. Vértices podem se repetir. Produtos desconectados, junções arbitrárias e junções de comprimento variável ficam fora desta versão.

As duas linhas ordenadas são `["Boreal","Cais",[10,11]]` e `["Cais","Boreal",[11,10]]`. `EDGES()` segue a ordem de declaração e `LENGTH()` conta todas as arestas vinculadas. A consulta com vírgula rejeita `PATH()` porque uma bifurcação não define uma caminhada única. Participações paralelas podem levar à mesma investida duas vezes. Para uma bifurcação com dois padrões de saída idênticos e sem filtros adicionais, o número de pares ordenados é

$$
N=\sum_{v\in V} d^+(v)\bigl(d^+(v)-1\bigr).
$$

## Reutilização de índices

```rust
use morph_format::graph::{Reader, query::Session};

fn count(reader: &Reader) -> std::io::Result<()> {
    let mut session = Session::new(reader);
    session.index_vertex("bucket")?;
    session.workers(4)?;
    for group in [7, 42] {
        let q = format!("MATCH (a)-[]->(b) WHERE a.bucket = {group} RETURN COUNT(*)");
        let out = session.query(&q)?;
        println!("{} {} {:?}", out.plan, out.inspected, out.rows);
    }
    Ok(())
}
```

A sessão toma emprestado um leitor imutável. Até 16 nomes de propriedades associam valores tipados a listas ordenadas de posições de vértices. Igualdade de textos, booleanos e inteiros com sinal pode usar uma lista. Uma chave ausente produz zero candidatos. Nulos, referências, literais decimais, intervalos e propriedades de aresta seguem a avaliação comum. O executor reconfere cada predicado. Na CLI os índices duram uma execução. A sessão Rust permite diluir o custo de construção entre consultas.

## Como o planejador escolhe o início

Em cada extremo, prefira um ID explícito, depois a menor lista aplicável e por fim todos os vértices. Uma bifurcação segue a ordem de declaração. Um único ID fixo tem prioridade em caminhos reversíveis. Para alternativas indexadas, sejam $s$ o número de candidatos iniciais, $h$ o número de saltos declarados, $t$ o número de sentidos de adjacência ausentes, $n=|V|$ e $m=|E|$.

$$
\widehat C=s\left(1+h\left\lceil\frac{m}{\max(1,n)}\right\rceil\right)+t(n+m).
$$

O plano informa os custos estimados na ordem direta/inversa. Vence o menor, com desempate pelo alinhamento ao índice físico. Sem índices de propriedade aplicáveis, vale a [regra da v0.8.3](GRAPH-QUERY.pt-BR.md). A estimativa usa grau médio e trata a repetição como um salto declarado. Vértices de grau alto, correlações e ramificações podem distorcer o cálculo. A fórmula não prevê tempo em segundos.

## Paralelismo e limites

O padrão é um executor. Até 16 threads dividem intervalos contíguos de posições iniciais. Um único candidato usa um executor mesmo com quatro solicitados. As threads compartilham índices imutáveis, um contador atômico de inspeções e um acumulador protegido por exclusão mútua. O filtro antecede o bloqueio. Muitas correspondências podem gerar contenção. A ordenação final restaura a ordem determinística.

O limite padrão é de cinco milhões de inspeções. `session.inspection_budget(10_000_000)?` habilita o máximo. Os limites de 100.000 correspondências e 10.000 grupos continuam globais. A contabilização de 16 MiB agora considera linhas brutas serializadas ou chaves únicas de grupo, excluindo o estado das agregações. A memória total pode superar esse valor.

`Graph::in_memory` valida até um milhão de vértices e dez milhões de arestas com um buffer de registro reutilizável. Os limites de arquivo do [MORPH012](DIMENSIONS.pt-BR.md) continuam em vigor, inclusive os 64 MiB de conteúdo canônico. Grafos acima desse limite não podem ser codificados nem receber MLID canônico neste perfil. Os índices da consulta nunca entram no arquivo.

## Graph Storage · v0.8.5

Grandes fluxos ordenados podem usar `storage::create` para persistência. O leitor segmentado oferece buscas pontuais e de adjacência. Sessões de consulta continuam vinculadas a `Reader`.

[Graph Storage v0.8.5](../spec/GRAPH-STORAGE.pt-BR.md) · [EXP-013](../docs/EXP-013.pt-BR.md)
