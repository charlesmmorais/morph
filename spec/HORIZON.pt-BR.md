# Horizon v0.6.0 · MORPH011

[Horizon Intelligence v0.6.1](INTELLIGENCE.pt-BR.md) combina filtros AND/OR aninhados, cache de páginas verificadas, união de intervalos e leituras HTTP paralelas opcionais. Os arquivos MORPH011 continuam compatíveis.
[English](HORIZON.md) · **Português** · [Leitor e gravador](../src/horizon/mod.rs) · [Fontes por intervalo](../src/horizon/source.rs) · [Testes](../tests/horizon.rs) · [EXP-005](../docs/EXP-005.pt-BR.md)

## Como ler parte de uma tabela imutável

O Horizon divide uma tabela em grupos de linhas. Cada grupo tem uma página verificável por campo. Um diretório no fim do arquivo associa cada página ao seu intervalo absoluto de bytes. A abertura consulta três intervalos que contêm o cabeçalho, o rodapé e o diretório. O leitor conserva o índice interpretado para novas consultas e busca os dados da tabela sob demanda.

![O filtro por id permite ler amount em apenas um grupo candidato](../assets/horizon.pt-BR.svg)

O formato independente reutiliza o esquema e a codificação de valores de [Structure](STRUCTURE.pt-BR.md). Os históricos e arquivos de Memory permanecem intactos. Um arquivo MORPH011 contém uma tabela imutável, sem histórico de snapshots, escolha automática de layout ou compressão. Para exportar um snapshot, forneça sua tabela ao gravador em lotes limitados. A conversão é explícita.

## API local

Este exemplo completo grava duas linhas e consulta o valor de amount para id igual a 42. Para entradas grandes, use um iterador que forneça um grupo por vez. Grave em um fluxo novo e vazio, na posição zero. Descarte a saída parcial em caso de falha. O gravador descarrega os buffers. A aplicação cuida da persistência e publicação e distribui o identificador do índice por um canal confiável.

```rust
use morph_format::horizon::{write, Between, Reader};
use morph_format::structure::{Field, Kind, Table, Value::I64};
use std::io::{self, Cursor};

fn main() -> io::Result<()> {
    let fields = vec![
        Field { id: 1, name: "id".into(), kind: Kind::I64, nullable: false },
        Field { id: 2, name: "amount".into(), kind: Kind::I64, nullable: false },
    ];
    let batch = Table {
        fields: fields.clone(),
        rows: vec![vec![I64(41), I64(80)], vec![I64(42), I64(120)]],
    };
    let mut file = Vec::new();
    let seal = write(&mut file, &fields, [Ok(batch)])?;
    let mut reader = Reader::open(Cursor::new(file), seal.index_id)?;
    let predicate = Between { field: 1, min: 42, max: 42 };
    let report = reader.scan(0..2, &[2], Some(predicate), |batch| {
        assert_eq!(batch.rows, vec![vec![I64(120)]]);
        Ok(())
    })?;
    assert_eq!(report.rows, 1);
    Ok(())
}
```

Um File local funciona por meio de Read + Seek. Outras fontes implementam RangeSource::size e read_at. Cada leitura bem-sucedida deve preencher todo o destino com bytes da mesma versão imutável. O leitor mantém a fonte até devolvê-la com into_source.

## Planejamento e execução

A primeira posição é zero. O intervalo inclui o início e exclui o fim. Duas buscas binárias localizam os grupos que intersectam a janela. Uma lista vazia de IDs seleciona todas as colunas. As demais listas exigem IDs conhecidos e sem repetição. O resultado mantém a ordem do esquema mesmo quando os IDs chegam em outra ordem.

Between aceita um campo I64 e limites inclusivos. Valores nulos nunca satisfazem o filtro. Para um grupo que começa em $s_g$ com $n_g$ linhas, mínimo $m_g$ e máximo $M_g$ dos valores não nulos, uma janela não vazia $[a,b)$ e o filtro $[l,u]$ selecionam o grupo como candidato quando

$$
s_g<b\quad\land\quad s_g+n_g>a\quad\land\quad m_g\le u\quad\land\quad M_g\ge l.
$$

Uma página de filtro inteiramente nula fica sem limites e é descartada. Os limites apenas eliminam grupos. O leitor ainda precisa aplicar o filtro exato nos candidatos. Ele carrega a coluna de filtro primeiro e evita ler as páginas projetadas quando nenhuma linha atende ao critério. Se a consulta também solicitar essa coluna como saída, o leitor reutiliza a página. Cada lote não vazio chega à função de retorno após a validação de suas páginas. Uma falha posterior pode ocorrer após a entrega de lotes válidos. Para publicação atômica, a aplicação deve guardar os resultados provisórios até o fim da operação.

## Acesso remoto

O [exemplo HTTP](../examples/horizon_http.rs) usa HTTPS, o tamanho explícito do objeto, um ETag forte entre aspas e o identificador confiável do índice com 64 caracteres hexadecimais. As variáveis abaixo devem corresponder à mesma versão imutável. ETAG inclui as aspas duplas literais. O exemplo solicita o campo 2 quando o campo 1 está entre 42010 e 42019.

```sh
cargo run --release --example horizon_http -- "$URL" "$LENGTH" "$ETAG" "$INDEX_HEX" 2 1 42010 42019
```

O adaptador solicita a codificação identity e envia Range e If-Match. Uma leitura iniciada em $o$ com $n>0$ bytes termina em $o+n-1$, inclusive. Exige resposta 206, Content-Range exato com o tamanho total, o ETag fixado e o comprimento correto do corpo. Rejeita mudanças de versão, intervalos ignorados, redirecionamentos e conteúdo transformado. O tempo limite por requisição é de 30 segundos. Para testes, HTTP sem TLS fica restrito ao endereço IPv4 local 127.0.0.1 com porta explícita. Serviços em nuvem precisam oferecer essas garantias. Autenticação específica de provedores e novas tentativas ficam para etapas futuras.

## Contrato binário

Os inteiros usam ordem little-endian. Os deslocamentos são absolutos. Os identificadores de resumo ocupam 32 bytes brutos. O esquema é uma tabela MORPH002 sem linhas. O gravador usa um único grupo na ordem do esquema. Cada página contém células consecutivas de Structure para um campo, inclusive marcadores de nulo. As páginas seguem a ordem dos grupos de linhas e depois a posição dos campos, sem lacunas ou sobreposições.

```text
file   = "MORPH011" || pages || index || index_len:u32 || index_id:32 || "MORPH011"
index  = schema_len:u32 || schema || groups:u32 || group[groups]
group  = rows:u32 || entry[field_count]
entry  = offset:u64 || size:u32 || flag:u8 || min:i64 || max:i64 || MPID:32
MPID   = SHA-256("MORPH:MPID:v1\0" || page)
index_id = SHA-256("MORPH:HORIZON:v1\0" || index)
```

Cada domínio termina com um byte zero. O marcador 1 indica limites de valores I64 não nulos. O marcador 0 exige limites zerados para I64 inteiramente nulo ou outros tipos. O leitor confere o identificador recebido externamente com o rodapé e o diretório, valida os intervalos, verifica o MPID antes de decodificar cada página solicitada e recalcula seus limites. A corrupção de uma página ignorada só será detectada quando ela for acessada. Para conferir todas as páginas, leia todas as linhas e campos. O resumo do índice identifica a representação física. Ele difere do MLID da tabela completa e não comprova autoria. O descarte de páginas depende das estatísticas produzidas por um gravador confiável.

## Limites e interoperabilidade

| Recurso | Limite |
|---|---:|
| Campos | 256 |
| Páginas por arquivo | 65.536 |
| Diretório codificado | 8 MiB |
| Linhas por grupo não vazio | 8.192 |
| Células por grupo | 1.000.000 |
| Página codificada | 4 MiB |
| Grupo codificado | 16 MiB |

Uma tabela vazia tem zero grupos. O leitor mantém os metadados do diretório, uma máscara de linhas e um grupo de valores selecionados por vez. Os limites de dados codificados diferem da RAM total. Textos, valores decodificados, buffers HTTP e lotes retidos pelo consumidor ocupam espaço adicional. O pico de RAM ainda precisa ser medido.

O [gravador independente em Python](../tools/horizon_vector.py) fornece um [vetor de 400 bytes em hexadecimal](../tests/horizon.hex) com inteiros negativos, nulos, UTF-8 e texto vazio. O Rust compara cada byte e testa uma janela entre grupos. A suíte também cobre truncamentos, posições inválidas com resumos recalculados, corrupção de páginas ignoradas, limites, respostas HTTP rejeitadas e uma consulta completa de cinco requisições ao servidor local.

```sh
cargo test --test horizon
python3 tools/horizon_vector.py > /tmp/horizon.hex
diff -u tests/horizon.hex /tmp/horizon.hex
```
