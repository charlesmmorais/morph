# Graph Execution · v0.8.6

[English](GRAPH-EXECUTION.md) · [EXP-014](../docs/EXP-014.pt-BR.md) · [Rust](../src/graph/query/disk.rs)

## Quem detém mais de 25% de uma empresa do setor 7?

```cypher
MATCH (a:Empresa)-[r:PARTICIPA]->(b:Empresa)
WHERE b.setor = 7 AND r.percentual > 25
RETURN ID(a), ID(b), r.percentual
```

![Travessia inversa](../assets/graph-execution.pt-BR.svg)

Na rede sintética, 200 das 20.000 empresas pertencem ao setor 7. Começar por elas permite seguir as linhas de entrada do CSC e testar 800 participações. Exatamente 400 passam. O sentido da travessia muda a ordem de acesso e preserva o significado de cada relação.

## Como reproduzir o exemplo

Execute no Bash a partir da raiz do repositório com novos nomes de saída. O experimento gera uma rede fictícia, emite um comprovante JSON e cria seu próprio índice. Os comandos seguintes demonstram a criação e o uso independente de outro índice.

```bash
set -euo pipefail
cargo build --release --bin morph-storage --example execution_lab
target/release/examples/execution_lab firms.morph > firms.json
cli=target/release/morph-storage
digest=$("$cli" index firms.morph firms.json setor sector.idx)
query="MATCH (a:Empresa)-[r:PARTICIPA]->(b:Empresa) WHERE b.setor = 7 AND r.percentual > 25 RETURN ID(a), ID(b), r.percentual"
"$cli" query firms.morph firms.json "$query" 1 sector.idx "$digest"
"$cli" query firms.morph firms.json "MATCH (a)-[]->(b)-[]->(c) WHERE c.setor=7 RETURN COUNT(*)" 4 sector.idx "$digest"
```

Cada execução da CLI abre uma sessão. Reutilize uma `DiskSession` em Rust para conservar páginas verificadas. Mantenha grafo e índice imutáveis e obtenha o comprovante e o resumo do índice de uma fonte confiável.

```rust
use morph_format::graph::{query::DiskSession, storage::Receipt};

fn lookup(path: &str, receipt: Receipt) -> std::io::Result<()> {
    let mut session = DiskSession::open(path, receipt, 1)?;
    for id in [7, 107] {
        let q = format!("MATCH (a)-[r]->(b) WHERE ID(b)={id} RETURN ID(a), ID(r)");
        let report = session.query(&q)?;
        println!("{} {:?}", report.output.plan, report.output.rows);
    }
    Ok(())
}
```

## Semântica e execução

O executor em disco compartilha o [analisador de consultas](GRAPH-QUERY.pt-BR.md), as comparações, o agrupamento, a aritmética das agregações e a ordenação final com o leitor em memória. Aceita caminhos dirigidos, [padrões conectados](GRAPH-PERFORMANCE.pt-BR.md), uma aresta anônima repetida, predicados, nomes, projeções e limites. `PAGERANK` e `LOUVAIN` devolvem erro explícito em disco. Essas métricas exigem o motor em memória.

Cada executor abre seu próprio cursor [MORPH013](GRAPH-STORAGE.pt-BR.md). No primeiro salto, o executor $w$ visita segmentos $j$ que satisfazem $j\bmod W=w$, com posições iniciadas em zero. Saltos seguintes podem ler qualquer segmento. Consultas apenas de vértices dividem as posições iniciais. Bifurcações seguem a ordem de declaração. Cada filtro é aplicado ao vincular o objeto. Vértices podem se repetir, mas cada ID de aresta só aparece uma vez em cada correspondência. Os executores compartilham um acumulador com exclusão mútua. A ordenação final por IDs intercalados restaura a ordem escrita antes de `LIMIT`.

## Escolha do extremo inicial

Prefira um ID de vértice explícito, depois a menor lista de igualdade e por fim a varredura do catálogo. Para caminhos reversíveis, amostre até oito posições espaçadas uniformemente em cada extremo. Seja $s$ a quantidade de candidatos, $A$ a amostra e $J_i$ os segmentos cujo intervalo de posições inclui o vértice $i$. Seja $p_{ij}$ o total de páginas de posições cobertas pela linha do primeiro salto e $d_{ij}$ a quantidade de arestas dessa linha.

$$
\widehat C=\left\lceil \frac{s}{|A|}\sum_{i\in A}
\left(1+\sum_{j\in J_i}(1+p_{ij}+d_{ij})\right)\right\rceil .
$$

Conjuntos vazios têm custo zero. Vence a menor estimativa. Empates seguem a ordem escrita. `estimated` informa os custos direto e inverso. O modelo contabiliza uma busca de registro por aresta. Reutilização de páginas, saltos seguintes e assimetria de graus podem alterar o custo real. O predicado de um vértice interno é conferido durante a travessia.

## Índice persistente de igualdade

O arquivo opcional `MORPHIX1` indexa uma propriedade de vértice. O cabeçalho contém oito bytes ASCII, 32 bytes de MLID do grafo, o comprimento da chave em u16 little-endian e a chave UTF-8. Cada registro ordenado de 40 bytes contém o SHA-256 do escalar serializado pelo `serde_json` do Rust e o ID do vértice em u64 big-endian. Essa ordem permite busca binária. O resumo confiável cobre o arquivo inteiro.

Textos, inteiros com sinal e booleanos admitem igualdade indexada. Todos os candidatos são reconferidos. A sessão verifica e carrega até quatro índices completos em memória. A CLI aceita um por execução. Um milhão de registros ocupa 40 MB antes das despesas do alocador. A construção lê todos os vértices. O índice continua válido após reparticionamento se o MLID permanecer igual.

## Cache e limites

Cada executor começa com capacidade para 64 páginas verificadas de 64 KiB. Uma tabela de 2.048 entradas memoriza o número da última página descartada para cada resto da divisão por 2.048. Se essa página exata voltar a ser solicitada e estiver ausente, a capacidade dobra até 1.024 páginas. Colisões podem ocultar reutilização. A capacidade só aumenta e expira com a sessão. A busca LRU percorre as páginas residentes.

$$
C_{t+1}=\min(2C_t,1024),\qquad B_{\max}=W\cdot1024\cdot65536.
$$

O crescimento vale quando há reutilização reconhecida. O teto em bytes cobre dados em cache para $W$ executores abertos. Diretórios, índices, caminhos e resultados exigem espaço adicional. São permitidos de um a oito executores. Os limites são oito saltos, cinco milhões de inspeções de arestas, 100.000 correspondências, 10.000 grupos e 16 MiB de linhas serializadas ou chaves de grupo únicas. Exceder um orçamento interrompe a consulta.

`page_reads`, `page_hits` e `bytes_read` cobrem planejamento e travessia após a abertura. `cache_pages` informa a capacidade de cada executor aberto. `workers` informa a quantidade designada. `inspected` conta entradas de adjacência visitadas e `matched` antecede a agregação. O sistema operacional pode atender a uma falta no cache.
