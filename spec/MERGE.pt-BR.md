# Memory Merge v0.5.3 · MORPH009

[English](MERGE.md) · **Português** · [Algoritmo](../src/merge.rs) · [Armazenamento](../src/memory.rs) · [Testes](../tests/merge.rs)

## Consolidação de duas investigações

O [exemplo executável](../examples/merge.rs) começa com uma tabela, o objeto 42. A chave do registro é 7. Os dois investigadores revisam o valor. Apenas o segundo revisa a pontuação. Um ramo de revisão separado herda case-A e recebe a mesclagem de case-B, mantendo os cenários originais disponíveis para consulta.

![A revisão mantém o valor de A e recebe automaticamente a pontuação de B](../assets/merge.pt-BR.svg)

| Campo | Base G1 | Destino G6 | Origem G5 | Revisão G7 |
|---|---:|---:|---:|---|
| Valor · ID 2 | 100 | 120 | 80 | 120 por escolha explícita |
| Pontuação · ID 3 | 5 | 5 | 8 | 8 automaticamente |

A escolha de 120 demonstra uma chamada da API. O motor não prefere valores maiores nem determina qual hipótese é verdadeira. Os ramos são criados em G2 e G3. Os investigadores publicam suas hipóteses em G4 e G5. O revisor cria o ramo review a partir de G4 em G6 e publica o resultado em G7. Use um caminho novo e Rust 1.89 ou posterior.

```sh
cargo test --test merge
cargo run --example merge -- review.morph
python3 tools/merge_vector.py > /tmp/merge.hex
diff -u tests/merge.hex /tmp/merge.hex
```

## Regra de três vias

Sejam $b$ a base, $t$ o destino e $s$ a origem. A igualdade compara valores tipados de forma exata, inclusive nulos e bits de ponto flutuante.

$$
M(b,t,s)=
\begin{cases}
t & t=s \text{ ou } s=b \\
s & t=b \\
\bot & \text{nos demais casos}
\end{cases}
$$

Aplique a regra primeiro aos registros completos, distinguindo a ausência do registro de uma célula nula. Quando os dois lados divergem e os três registros existem, aplique a regra separadamente a cada campo. Cada $\bot$ restante exige uma decisão explícita.

| Situação | Ação |
|---|---|
| Um lado insere um registro ou exclui um registro inalterado | Aceitar a mudança |
| Ambos fazem a mesma alteração | Manter uma cópia |
| Campos diferentes mudam | Combinar alterações independentes |
| O mesmo campo muda de formas diferentes | Escolher destino ou origem para aquele campo |
| Inserções diferentes na mesma chave ou exclusão contra edição | Escolher um registro inteiro, inclusive a possibilidade de ausência |

Preserve a ordem dos registros mantidos no destino. Acrescente as chaves aceitas ausentes no destino conforme a ordem da origem. A troca de chave equivale a exclusão e inserção. Uma reordenação isolada na origem mantém a ordem do destino. A identificação exige um campo I64 obrigatório com valores únicos. A tabela precisa existir com esquema idêntico nos três pontos. Chaves repetidas são rejeitadas, inclusive vários períodos de vigência para a mesma chave. A aplicação deve validar as regras de negócio na prévia antes de publicar.

## Ancestralidade e operação

1. Chame `h.plan_merge("review", "case-B", 42, 1)`. O último argumento é o ID do campo-chave. O plano fixa as duas versões. Consulte os IDs da base e da origem em `plan.record()` e o destino em `plan.target()`. Use `h.read` para examinar cada versão.
2. Consulte `plan.conflicts()`. Cada item contém a chave inteira com sinal e um ID de campo opcional. Chame `plan.resolve(conflict, Side::Target)` ou escolha Side::Source. Conflitos desconhecidos geram erro. Uma decisão pendente bloqueia a prévia e a publicação.
3. Confira `h.preview_merge(&plan)` e chame `store.commit_merge(&plan)`. O gravador confere novamente as versões dos dois ramos. Se alguma mudou, recrie e revise o plano. Apenas o destino avança. Os outros objetos herdam os descritores do destino.
4. Após reabrir, consulte `snapshot.merge` para recuperar origem, base, objeto, chave e decisões ordenadas. Use [Temporal](TEMPORAL.pt-BR.md) para comparar o resultado com cada entrada.

Para o objeto $o$, percorra cada ancestral lógico e apenas os vínculos de origem de mesclagens do próprio $o$. Inclua o snapshot inicial em sua ancestralidade. O registro anterior do arquivo é um vínculo de integridade física e não implica herança.

$$
C_o=A_o(t)\cap A_o(s),\qquad b\in C_o,\quad C_o\subseteq A_o(b)
$$

A base deve descender de todos os ancestrais comuns. O motor rejeita bases incomparáveis, ramos idênticos e uma origem já incorporada ao destino. Assim, mesclar o objeto 42 preserva a independência do objeto 43. Uma nova alteração na origem pode usar como base o último snapshot da origem já incorporado.

## Extensão binária e verificação

A estrutura de [Branches](BRANCHES.pt-BR.md) e o MSID v2 permanecem iguais. O registro de mesclagem em um ramo existente contém uma única alteração, com marcador 2. Todos os inteiros abaixo usam ordem little-endian. O sufixo da tabela corresponde ao de uma gravação comum a partir do ID do perfil.

```text
merge = object:u64 || 2:u8 || source:32 || base:32 || key:u32 ||
        count:u32 || decision[count] || table_suffix
decision = row:i64 || field:u32 || side:u8
table_suffix = profile:u32 || version:u32 || MLID:32 || MPID:32 ||
               size:u32 || MORPH002[size]
```

Campo zero indica uma decisão sobre o registro inteiro. O lado zero seleciona o destino e o lado um seleciona a origem. As decisões seguem ordem estritamente crescente por chave com sinal e depois por ID de campo. O custo adicional sobre uma gravação comum é de $72+13c$ bytes para $c$ escolhas. O gravador armazena a tabela consolidada completa em um grupo. As tabelas de entrada e os snapshots anteriores permanecem intactos.

Ao reabrir, o leitor valida o resumo físico, reconstrói a base comum, recalcula os conflitos e o resultado e confere a identidade lógica com a tabela armazenada. O MLID representa os dados efetivos em sua ordem final. Uma tabela ordenada idêntica mantém o MLID. O novo registro histórico recebe MSID próprio. Os hashes isoladamente não autenticam a pessoa que tomou a decisão.

O [gerador independente](../tools/merge_vector.py) produz um [vetor separado de 1.350 bytes](../tests/merge.hex) que escolhe o valor 80 da origem. Os testes cobrem mesclagens sucessivas, versões desatualizadas, isolamento entre objetos, decisões ausentes, ancestralidade ambígua, cada truncamento do registro de mesclagem e alterações com o resumo externo recalculado.

**Compatibilidade.** Use a v0.5.3 ou posterior para arquivos mesclados. Leitores antigos rejeitam o marcador 2 e suas rotinas de recuperação podem devolver apenas o prefixo anterior à mesclagem. Nunca sobrescreva o original com esse prefixo. O MORPH008 continua linear. Esta implementação experimental carrega tabelas completas e refaz as mesclagens na abertura. Aplicam-se os limites de Memory. Ficam fora do escopo a mesclagem integral de arquivos, a reconciliação de esquemas, valores personalizados e a validação de regras de negócio.
