# Evolution · v0.7.0 · MORPH002

[English](EVOLUTION.md) · **Português** · [Rust](../src/evolution.rs) · [Testes](../tests/evolution.rs) · [EXP-007](../docs/EXP-007.pt-BR.md)

Uma tabela pode começar com leituras de registros completos e depois atender relatórios que usam apenas dois campos. O Evolution observa projeções e seleciona uma organização física quando a aplicação chama `evolve`. Uma consulta rara pode economizar bytes sem pagar a conversão. O original permanece imutável.

![Um grupo passa a três pares](../assets/evolution.pt-BR.svg)

## Observação e candidatos

Crie um `Trace` por tabela e janela de observação. `Trace::project` registra uma projeção bem-sucedida do [Structure](STRUCTURE.pt-BR.md). Outra opção é importar contagens positivas com `record`. Use IDs estáveis em qualquer ordem. A lista vazia representa todos os campos. Cada lista ordenada distinta tem um contador u32 com detecção de estouro. Aceitam-se até 1.024 listas de no máximo 256 IDs. IDs iguais a zero e duplicados são inválidos. O planejamento valida os IDs importados contra o esquema. Separe as janelas quando a carga mudar.

Para cada campo $i$, a assinatura lista as projeções observadas que o solicitam. Assinaturas iguais formam um grupo. Campos nunca solicitados compartilham a assinatura vazia. No exemplo, os pares aparecem 12, 6 e 2 vezes. A frequência afeta o custo e a participação nas projeções define a partição.

$$
S_i=\{q\mid i\in Q_q\},\qquad i\sim j\iff S_i=S_j
$$

Avalie quatro candidatos na ordem de desempate. Current preserva o diretório real, Row une todos os campos, Column separa cada campo e CoAccess agrupa assinaturas iguais na ordem da primeira ocorrência no esquema. Os layouts usam posições a partir de zero. Candidatos duplicados continuam no relatório para comparação. Essa busca limitada pode perder uma partição melhor quando campos aparecem juntos quase sempre.

## Modelo de custo

Sejam $F_0$ o tamanho da entrada e $L_0$ a partição original. Cada grupo acrescenta dois u32 para a contagem e o tamanho. A soma dos tamanhos das posições, do esquema e dos dados codificados $b_i$ permanece constante. $D_L$ inclui todos os metadados.

$$
F_L=F_0+8(|L|-|L_0|),\qquad b_g=\sum_{i\in g}b_i,\qquad D_L=F_L-\sum_i b_i
$$

Para $N$ linhas, $f_q$ conta ocorrências por janela. Uma projeção lê o diretório e decodifica todas as células dos grupos acessados. $B$, $A$, $C$ representam bytes, acessos a grupos e células decodificadas por janela. $P$ é o maior bloco acessado, uma aproximação de memória.

$$
n_g=\sum_{q:Q_q\cap g\ne\varnothing} f_q,\qquad B=D_L\sum_q f_q+\sum_g n_g b_g
$$

$$
A=\sum_g n_g,\qquad C=N\sum_g n_g |g|,\qquad P=\max_{g:n_g>0} b_g
$$

$$
W=\begin{cases}0& L=L_0\\w(F_0+F_L)& L\ne L_0\end{cases}
$$

$$
J(L)=sF_L+pP+H(rB+aA+dC)+W
$$

| Política | Padrão | Significado |
|---|---:|---|
| `windows` $H$ | 4 | Janelas futuras, 1–65535 |
| `storage_byte` $s$ | 1 | Por byte armazenado no horizonte |
| `read_byte` $r$ | 1 | Por byte lido |
| `group_access` $a$ | 256 | Por grupo acessado |
| `decode_cell` $d$ | 1 | Por célula decodificada |
| `rewrite_byte` $w$ | 2 | Por byte de origem e destino |
| `peak_byte` $p$ | 0 | Penalidade opcional de pico |
| `margin_bps` $m$ | 500 | 5% do custo atual, faixa de 0–10000 pontos-base |
| `cooldown` $k$ | 2 | Mínimo de janelas entre mudanças |

Os pesos usam uma unidade abstrata comum de custo. Os valores iniciais ilustram a política. Calibre-os no sistema de destino. Os cálculos usam u128. Para o primeiro mínimo $L_*$, a conversão exige ambas as condições quando já houve mudança.

$$
J(L_0)-J(L_*)>\left\lfloor\frac{mJ(L_0)}{10000}\right\rfloor,\qquad t-t_{last}\ge k
$$

## Adoção verificada

```rust
use morph_format::{evolution::{evolve, Outcome, Policy, Trace}, identity::Id};

fn review(bytes: &[u8], trusted_mlid: Id) -> std::io::Result<Outcome> {
    let mut trace = Trace::default();
    trace.record(&[1, 2], 12)?;
    trace.record(&[3, 4], 6)?;
    trace.record(&[5, 6], 2)?;
    evolve(bytes, trusted_mlid, &trace, Policy::default(), 4, Some(1))
}
```

1. Decodifique a origem integralmente e confira o [MLID](IDENTITY.pt-BR.md) fornecido. Rejeite histórico vazio, política inválida ou última mudança no futuro.
2. Consulte `estimates` e `selected`. NoGain, Margin e Cooldown mantêm o índice 0 e não devolvem cópia. Rewrite cria bytes separados e verifica tamanho, igualdade da tabela decodificada e MLID. O relatório inclui os dois identificadores físicos.
3. Antes de adotar, confirme que o MPID de origem continua atual. Publique a cópia pela camada de armazenamento e registre a época da mudança apenas após sucesso. Preserve a versão anterior para reversão. A biblioteca nunca sobrescreve arquivos.

O planejador em memória herda os limites do Structure (16 MiB de dados, 100.000 linhas, um milhão de células). Análise, verificação e cópias simultâneas consomem recursos adicionais fora do custo estimado. Esta versão não inclui serviço em segundo plano, publicação transacional, planejamento de compressão, transformação de grafos ou reescrita de MORPH011. As métricas do Horizon isoladamente não revelam quais campos foram solicitados juntos.
