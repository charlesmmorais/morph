# Memory Branches v0.5.2 · MORPH009

[English](BRANCHES.md) · **Português** · [Rust](../src/memory.rs) · [Exemplo](../examples/branches.rs) · [Testes](../tests/branches.rs)

Dois investigadores podem partir das mesmas evidências históricas e testar hipóteses diferentes. No exemplo, o objeto 42 contém um registro de chave 7. O valor passa de 90 para 100 e depois para 110 no ramo principal. As duas investigações começam em G2, quando o valor era 100. Ambas recuperam esse valor mesmo depois de main avançar para G3.

![Dois ramos partem de G2 e compartilham sua tabela até a gravação de cada hipótese](../assets/branches.pt-BR.svg)

| Geração global | Ação | main | case-A | case-B |
|---|---|---:|---:|---:|
| G1 | Snapshot original | 90 | — | — |
| G2 | Versão 2 | 100 | — | — |
| G3 | Versão 3 | 110 | — | — |
| G4 | Investigação A a partir de G2 | 110 | 100 | — |
| G5 | Investigação B a partir de G2 | 110 | 100 | 100 |
| G6 | Hipótese 1 | 110 | 120 | 100 |
| G7 | Hipótese 2 | 110 | 120 | 80 |
| G8 | Versão 4 em main | 115 | 120 | 80 |

Use Rust 1.89 ou posterior e um caminho novo. O executável reabre o arquivo, verifica os três valores e compara G6 com G7. A diferença de −40 representa hipóteses alternativas. Interpretá-la como uma mudança cronológica no mesmo ramo seria incorreto.

```sh
cargo test --test branches
cargo run --example branches -- cases.morph
python3 tools/branch_vector.py > /tmp/branches.hex
diff -u tests/branches.hex /tmp/branches.hex
```

## Ramos e tempo

Use Store::create_branched para criar um arquivo MORPH009. Store::create continua gravando o histórico linear [MORPH008](MEMORY.pt-BR.md). Store::open reabre ambos. O formato de arquivos existentes permanece intacto. Abrir um arquivo antigo na biblioteca nova mantém o histórico linear.

| Chamada | Comportamento |
|---|---|
| `s.commit(None, edits)` | Cria o primeiro snapshot em main. As gravações seguintes nesse ramo exigem seu MSID atual. |
| `s.fork("case-A", base)` | Cria um ramo a partir de qualquer MSID verificado do arquivo, inclusive de outro ramo. Retorna o novo MSID da ramificação. |
| `s.commit_on(name, Some(tip), edits)` | Avança um único ramo se o último MSID dele ainda corresponder ao esperado. |
| `h.head()` | Último registro global do arquivo. Use esse MSID para controles externos. |
| `h.branch_head(name)` | Último MSID do ramo informado. Use esse identificador para gravar. |
| `h.branch_as_of(name, g)` | Último snapshot daquele ramo até a geração global g. Rejeita gerações inexistentes, nomes desconhecidos e consultas anteriores à criação do ramo. |
| `h.as_of(g)` | Registro global exato, independentemente do ramo. |

Para um ramo $b$ e um limite $g$, a geração selecionada é

$$
q(b,g)=\max\{i\mid 1\le i\le g,\ b_i=b\}.
$$

Um conjunto vazio retorna NotFound. Por exemplo, em G7 o ramo main ainda aponta para G3. Passe a geração selecionada ao [Temporal](TEMPORAL.pt-BR.md) para consultar a vigência ou comparar registros. A vigência continua sendo um eixo separado, definido pela aplicação.

## Contrato binário e custo

A assinatura de oito bytes MORPH009 identifica a estrutura a seguir. Os inteiros são sem sinal, em ordem little-endian. Os resumos ocupam 32 bytes. A codificação de alterações e as verificações de tabelas seguem o MORPH008.

```text
frame = body_len:u32 || body || MSID
body  = generation:u64 || parent:32 || previous:32 ||
        name_len:u8 || name || count:u32 || edit[count]
MSID  = SHA-256("MORPH:MSID:v2\0" || body)
```

O domínio termina com um byte zero. A geração começa em 1 e avança em todo o arquivo. O primeiro registro deve gravar em main com os dois vínculos zerados. O campo previous vincula o registro imediatamente anterior do arquivo. O campo parent seleciona a base lógica. Assim, G5 herda os dados de G2 enquanto previous aponta para G4. O resumo cobre os dois vínculos. Intercalar gravações de outro ramo pode alterar o MSID mesmo quando o MLID da tabela permanece igual.

Os nomes diferenciam maiúsculas de minúsculas e admitem de 1 a 63 caracteres ASCII entre letras, dígitos, sublinhados e hífens. Uma ramificação exige nome novo, ancestral existente e zero alterações. Uma gravação comum exige de 1 a 1.024 alterações distintas e seu ancestral deve ser o último snapshot daquele ramo. Objetos omitidos herdam os intervalos de bytes do ancestral. Toda gravação explícita de tabela serializa a tabela inteira. Uma exclusão oculta o objeto apenas naquela linhagem. Um objeto novo sem relação com os anteriores deve usar um ID nunca alocado em qualquer ramo do arquivo.

Para um nome de tamanho $n$, $p$ gravações de tabelas com tamanhos $b_j$ e $d$ exclusões, o acréscimo exato em bytes é

$$
\Delta S=113+n+85p+9d+\sum_{j=1}^{p}b_j.
$$

Cada nome de seis bytes do diagrama custa 119 bytes ao criar o ramo, independentemente do tamanho da tabela. A operação reaproveita os dados da tabela e copia o mapa de descritores em memória. O trabalho cresce com o número de objetos ativos e o custo de busca no histórico. A biblioteca percorre até 256 snapshots. Permanecem os limites de 64 MiB por arquivo e 1.024 objetos ativos por snapshot. Cada ramificação consome uma geração.

## Verificação e limites

O [codificador Python independente](../tools/branch_vector.py) cria um [vetor de 903 bytes](../tests/branches.hex) com quatro registros, separado do exemplo visual. O Rust lê o vetor e reproduz seus bytes. Os testes cobrem uma base antiga, ramos aninhados, compartilhamento de intervalos, exclusão isolada, gravações desatualizadas, validação de nomes, reserva global de IDs, cada truncamento da criação de um ramo e vínculos inválidos com os resumos externos recalculados.

A recuperação segue a ordem física e para no primeiro registro inválido, mesmo que os posteriores pertençam a outros ramos. Compare o prefixo verificado e o MSID global com evidências externas confiáveis. Os ramos separam alterações dentro de um arquivo. A versão não oferece controle de acesso entre ramos, isolamento contra falhas no arquivo, escritores simultâneos, exclusão de ramos ou garantia de preservação arquivística.

## MORPH009 · Tag 2

[Memory Merge v0.5.3](MERGE.pt-BR.md) reconcilia uma tabela com chave entre dois ramos. Alterações independentes são combinadas automaticamente. Conflitos de registro ou campo exigem decisões explícitas. Use a v0.5.3 ou posterior para ler arquivos mesclados.
