# Memory Compaction v0.5.4 · MORPH010

[English](COMPACTION.md) · **Português** · [Rust](../src/compaction.rs) · [Testes](../tests/compaction.rs) · [EXP-004](../examples/compaction_lab.rs)

## Escolha o que deve ser preservado

Memory já compartilha segmentos inalterados herdados por [snapshots](MEMORY.pt-BR.md) e [ramos](BRANCHES.pt-BR.md). Gravações explícitas repetidas ainda podem serializar tabelas idênticas. O MORPH010 é um arquivo separado, somente para leitura, gerado a partir de históricos MORPH008 e MORPH009 verificados. Os históricos ativos mantêm seu formato. A criação preserva o original e exige espaço adicional em disco.

| Política | Dados preservados | O que pode ser verificado |
|---|---|---|
| Retention::All | Todas as gerações, inclusive exclusões, ramificações e [decisões de mesclagem](MERGE.pt-BR.md) | Bytes originais exatos, MSIDs originais e reexecução do histórico |
| Retention::LastPerBranch(n) | Últimos n snapshots publicados em cada ramo, inclusive a criação de ramos | MLIDs das tabelas mantidas e soma de verificação do arquivo. Os MSIDs originais servem apenas como referências |

Use All quando o próprio histórico for importante. Com n = 1, um ramo que deixou de mudar há meses ainda contribui com seu último snapshot. Uma ramificação conta como geração mesmo sem gravar tabelas. A seleção considera o ramo de cada registro físico, sem percorrer seus ancestrais. Uma tabela mantida pode usar bytes gravados muito antes. Tabelas ausentes de todos os snapshots selecionados ficam de fora. Arquivos seletivos não comprovam ancestralidade histórica, recuperam versões omitidas ou permitem retomar gravações. Ambas as políticas preservam a origem.

## API e recuperação

Execute este exemplo em um diretório com um histórico verificado e dois nomes de destino livres.

```rust
use morph_format::compaction::{Archive, Retention};
use morph_format::memory::Store;

fn main() -> std::io::Result<()> {
    let store = Store::open("history.morph")?;
    let h = store.history();
    h.compact_to("full.archive", Retention::All)?;
    let full = Archive::open("full.archive")?;
    assert_eq!(full.source_head(), h.head());
    full.restore_to("restored.morph")?;
    Ok(())
}
```

Use um terceiro destino livre para a exportação seletiva. A API devolve os pontos de controle em ordem crescente de geração global.

```rust
h.compact_to("recent.archive", Retention::LastPerBranch(2))?;
let recent = Archive::open("recent.archive")?;
for point in recent.checkpoints() {
    for object in point.objects() {
        let table = recent.read(point.source_id, object)?;
        println!("{} G{} {} {}", point.branch, point.generation, object, table.rows.len());
    }
}
```

O gravador cria um arquivo temporário no diretório de destino, sincroniza, relê, compara os bytes e decodifica. No modo integral, também compara o histórico reconstruído com a origem verificada. Um link físico publica o arquivo completo sem substituir um nome existente. Em Unix, o diretório também é sincronizado. A remoção do link temporário pode falhar. A restauração usa o mesmo protocolo.

Use um diretório local confiável com suporte a links físicos. Antes da publicação, uma interrupção pode deixar um arquivo .part. Depois da publicação, uma falha pode deixar um arquivo final válido mesmo que a operação retorne erro. Reabra e valide o destino antes de tentar novamente. Mantenha o original e um resumo externo confiável. Uma soma de verificação sem chave não comprova autoria nem impede substituições maliciosas. A persistência do diretório varia conforme a plataforma. Os testes abrangem falha de verificação, destinos existentes, truncamento e corrupção. Não simulam perda física de energia. Nunca descarte silenciosamente um trecho inválido usando a recuperação de prefixo antes de compactar.

## Contrato binário

Todos os inteiros são sem sinal em ordem little-endian. Um bloco contém o tamanho em bytes como u32 seguido dos bytes correspondentes. IDs ocupam 32 bytes. Um histórico vazio usa zero como identificador final. A seleção 0 representa All. Valores de 1 a 256 representam LastPerBranch(n).

```text
archive = "MORPH010" || selection:u16 || source_tip:32 ||
          unique:u32 || table[unique] || count:u32 || payload || checksum:32
table   = MLID:32 || block(MORPH002)
all     = (block(gap) || index:u32)[count] || block(final_gap)
recent  = checkpoint[count]
checkpoint = generation:u64 || source_id:32 || block(branch) ||
             objects:u32 || (object_id:u64 || index:u32)[objects]
checksum = SHA-256("MORPH:ARCHIVE:v1\0" || archive_without_checksum)
```

O dicionário segue a primeira posição física mantida. Agrupe por MPID e confirme a igualdade exata dos bytes antes de compartilhar um índice iniciado em zero. Dois layouts diferentes com o mesmo MLID permanecem distintos. O modo integral substitui cada tabela gravada fisicamente uma vez, independentemente de quantas referências herdadas existam. Os intervalos intermediários preservam todos os bytes externos às tabelas. Na decodificação, as posições restauradas precisam coincidir com as identificadas pelo leitor de histórico. O modo seletivo guarda mapas completos de objetos em ordem de ID positivo. O leitor rejeita entradas sem uso, conteúdo duplicado, referências inválidas e bytes excedentes.

O limite do arquivo é 96 MiB. O histórico original e o total dos dados únicos das tabelas têm limite individual de 64 MiB. Aplicam-se os limites de Memory de 256 gerações e 1.024 objetos ativos por snapshot. A decodificação materializa tabelas e, no modo integral, todo o histórico restaurado. O pico de RAM pode exceder o tamanho de ambos os arquivos.

## EXP-004 · Custo de armazenamento

![Tamanho dos arquivos integrais em quatro cenários](../assets/compaction.pt-BR.svg)

Cada execução grava explicitamente oito tabelas de uma coluna com 10.000 linhas I64. A linha i contém i mais o resto da divisão do número da gravação pelo período. Os períodos 1, 2 e 8 produzem versões repetidas, alternadas e distintas. A quarta execução usa período 2 e cria o ramo case a partir de G2 após quatro gravações em main. Os dois ramos terminam com conteúdo idêntico. Cada cenário compara as tabelas mantidas com a origem. O teste de integração lê os tamanhos reais dos arquivos e exige correspondência exata com o [CSV](../results/EXP-004/sizes.csv).

| Cenário | Origem B | Integral B | Economia integral | Última por ramo B |
|---|---:|---:|---:|---:|
| Repetidas | 721704 | 91561 | 87,31% | 90229 |
| Alternadas | 721704 | 181644 | 74,83% | 90229 |
| Todas distintas | 721704 | 722142 | −0,06% | 90229 |
| Dois ramos | 722117 | 182057 | 74,79% | 90293 |

Para tamanho original $S$, $m$ ocorrências físicas de tabelas, $u$ conteúdos únicos e $D$ bytes duplicados removidos, o tamanho integral e a fração economizada são

$$
A=S-D+86+8m+36u,\qquad R=1-A/S.
$$

Para oito tabelas idênticas de 90.047 bytes, $D=7\times90047$ e o arquivo ocupa 91.561 bytes. Com oito tabelas distintas, $D=0$ e o acréscimo é de 438 bytes. Prefira o formato original quando a deduplicação exata não gerar economia. A última coluna também omite parte do histórico e deve ser avaliada separadamente.

No modo seletivo, $B$ é o tamanho total dos conteúdos únicos, $l_i$ o comprimento do nome do ramo e $k_i$ a quantidade de objetos ativos em cada ponto mantido.

$$
A_n=82+B+36u+\sum_i(48+l_i+12k_i).
$$

As medições registram quantidades determinísticas de bytes. Tempo e vazão ficam fora do ensaio. Para reproduzir, use Rust 1.89 ou superior e um diretório novo. O [gerador Python](../tools/compaction_vector.py) produz [vetores independentes de 717 e 342 bytes](../tests/compaction.hex) a partir do exemplo pequeno de Memory.

```sh
cargo test --test compaction
cargo run --release --example compaction_lab -- exp004-run > sizes.csv
diff -u results/EXP-004/sizes.csv sizes.csv
python3 tools/compaction_vector.py > /tmp/compaction.hex
diff -u tests/compaction.hex /tmp/compaction.hex
```
