# Graph Storage · v0.8.5 · MORPH013

[English](GRAPH-STORAGE.md) · [Experimento](../docs/EXP-013.pt-BR.md) · [Rust](../src/graph/storage.rs) · [Python mmap](../tools/storage_mmap.py)

Um grafo pode ultrapassar a memória disponível para o leitor. MORPH013 armazena multigrafos dirigidos imutáveis com propriedades em um arquivo. Para localizar um vértice bastam uma tabela ordenada e um registro. Para obter seus vizinhos, o leitor segue uma linha em cada segmento relevante. A conversão preserva arestas paralelas, laços, vértices isolados, IDs esparsos e tipos de propriedades.

![Organização do segmento](../assets/graph-storage.pt-BR.svg)

## Como usar

Execute na raiz do repositório com Rust e Python 3. Os comandos usam Bash e novos caminhos de saída. O gerador envia o comprovante de identidade para a saída padrão. Guarde o original em local confiável.

```sh
cargo build --release --bin morph-storage --example storage_lab
target/release/examples/storage_lab sample.morph 100000 > sample.json
target/release/morph-storage vertex sample.morph sample.json 50001
target/release/morph-storage edge sample.morph sample.json 50001
target/release/morph-storage out sample.morph sample.json 50001
target/release/morph-storage in sample.morph sample.json 50001
python tools/storage_mmap.py sample.morph sample.json --vertex 50001 --incoming
target/release/morph-storage audit sample.morph sample.json
```

Com grau um, a aresta 50001 vai de 50001 para 50002. A entrada corresponde à aresta 50000. Rust retorna atributos e IDs. Python transmite apenas as triplas de IDs a partir de um mapeamento somente para leitura. Ambos emitem um objeto JSON por aresta incidente. Confira o código de saída antes de aceitar o resultado, pois a validação de uma página posterior pode falhar.

Para converter um arquivo [MORPH012](DIMENSIONS.pt-BR.md), informe o MLID de fonte confiável. O último argumento define o máximo de arestas por segmento. O leitor anterior valida a origem em memória. O segundo comando testa a interoperabilidade nos três layouts históricos.

```sh
target/release/morph-storage convert input.morph "$MLID" output.morph 1000000 > receipt.json
python tools/storage_check.py
```

Para entradas maiores, chame `storage::create` com a fatia ordenada de vértices, o total exato de arestas, um iterador de arestas em ordem crescente de ID e o tamanho do segmento. IDs devem ser positivos e únicos em cada catálogo. Ordene as chaves de propriedades antes da escrita. Chaves repetidas e extremos desconhecidos causam erro. Use um caminho novo, aguarde o sucesso e guarde o `Receipt` retornado. Uma interrupção pode deixar um arquivo incompleto. Não há transação ou retomada automática.

```rust
use morph_format::graph::{Direction, storage::{Receipt, Store}};

fn outgoing(path: &str, receipt: Receipt, id: u64) -> std::io::Result<u64> {
    let mut graph = Store::open(path, receipt, 64)?;
    graph.visit(id, Direction::Out, |edge| {
        println!("{} -> {}", edge.src, edge.dst);
        true
    })
}
```

## Contrato binário

Inteiros usam little-endian sem sinal, salvo indicação do tipo da propriedade. As posições são deslocamentos absolutos em bytes a partir de zero. A posição ordinal de um vértice segue a ordem crescente de ID a partir de zero. Cada posição de aresta é local ao segmento e começa em zero.

| Região na ordem do arquivo | Conteúdo |
|---|---|
| Início do corpo | 8 bytes ASCII `MORPH013` seguidos dos registros canônicos de vértices |
| Tabela de vértices | $n$ pares de ID u64 e posição u64. O último registro termina no início da tabela |
| Cada segmento | $k$ registros canônicos de arestas, depois $k+1$ posições u64 incluindo o fim, depois CSR e CSC |
| Cada índice | $n+1$ posições u32 de linhas seguidas de $k$ posições u32 de arestas. Cada linha segue a ordem crescente de ID de aresta |
| Início do diretório | Total de vértices u32, total de arestas u32, 32 bytes de MLID, posição da tabela de vértices u64, total de segmentos u32 |
| Descritor de segmento | $k$ u32, posição u64 da tabela de posições das arestas, quatro ordinais u32 com mínimo e máximo de origem e de destino |
| Vetor de resumos | Um SHA-256 por página do corpo em ordem, última página sem preenchimento |
| Rodapé | Tamanho u64 do diretório seguido de `MORPH013` |

Os registros canônicos de vértices e arestas usam a [codificação Dimensions](DIMENSIONS.pt-BR.md). Seja $B$ o número de bytes antes do diretório, $s$ a quantidade de segmentos e $D$ o diretório. O tamanho total é

$$
|F|=B+52+28s+32\left\lceil B/65536\right\rceil+16.
$$

Para um vértice de ordinal $i$, CSR agrupa arestas pela origem e CSC pelo destino. Selecione o intervalo semiaberto abaixo. Cada posição $j$ localiza o registro por dois deslocamentos consecutivos. Os extremos mínimo e máximo permitem pular segmentos inteiros. Um intervalo amplo pode incluir linhas vazias.

$$
J_i=[R_i,R_{i+1}),\qquad e_j=F[O_j:O_{j+1}],\quad j\in\{S_p:p\in J_i\}.
$$

## Identidade, integridade e confiança

Sejam $V$ e $E$ as concatenações dos registros canônicos de vértices e arestas. Seja $u$ a codificação u32 e $w$ a codificação u64. Os dois identificadores de domínio abaixo terminam com um byte zero. O perfil de grafo e a versão permanecem 2 e 1.

```text
L = b"MORPH:MLID:v1\0"
A = b"MORPH013:DIR\0"
```

$$
\mathrm{MLID}=\mathrm{SHA256}(L\Vert u(2)\Vert u(1)\Vert u(n)\Vert u(m)\Vert V\Vert E)
$$

$$
\mathrm{root}=\mathrm{SHA256}(A\Vert w(B)\Vert D).
$$

O reparticionamento preserva o MLID. Alterar as fronteiras físicas muda o compromisso do diretório. A abertura confere a raiz e o MLID confiáveis, valida o diretório e lê a primeira página. Cada página ausente tem seu resumo conferido antes de entrar no cache. `audit` limpa o cache, verifica todas as páginas do corpo e recalcula o MLID. A auditoria não reconstrói os índices de adjacência nem certifica o gravador. Proteja o comprovante separadamente. Mantenha o arquivo imutável enquanto estiver aberto, sobretudo com `mmap`.

## Limites de recursos

Um milhão de vértices, 100 milhões de arestas, 4.096 segmentos, um milhão de arestas por segmento, 1 MiB por registro e 32 GiB de corpo. Os limites se aplicam em conjunto. O gravador mantém metadados de vértices, posições de um segmento e resumos de páginas. Cada segmento usa $8(n+1)+8k$ bytes nos dois índices de adjacência. Segmentos pequenos podem encarecer a repetição das tabelas de linhas.

Rust aceita de 1 a 4.096 páginas de 64 KiB e remove a menos usada recentemente. A busca no cache percorre a lista residente. Python mapeia o arquivo em memória virtual e guarda 64 cópias de páginas verificadas. Diretório, registros, alocador e caches do sistema exigem espaço adicional. As novas interfaces permitem leituras por ID e de arestas incidentes. `morph-query` usa o leitor em memória.

## Graph Execution · v0.8.6

Use `morph-storage query` para executar padrões conectados sobre MORPH013. O índice opcional de igualdade reside em arquivo separado.

[Graph Execution v0.8.6](../spec/GRAPH-EXECUTION.pt-BR.md) · [EXP-014](../docs/EXP-014.pt-BR.md)
