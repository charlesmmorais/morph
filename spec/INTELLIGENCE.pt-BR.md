# Horizon Intelligence · v0.6.1

[English](INTELLIGENCE.md) · **Português** · [Implementação](../src/horizon/intelligence.rs) · [Testes](../tests/intelligence.rs) · [EXP-006](../docs/EXP-006.pt-BR.md)

Uma consulta remota paga pelos bytes transferidos e pelas idas e voltas à rede. A segunda consulta pode precisar das mesmas páginas. O planejador opcional muda os intervalos solicitados e preserva o [MORPH011](HORIZON.pt-BR.md), o gravador, o identificador do índice e a API original `Reader::scan`. As decisões usam limites explícitos e estatísticas do índice. Não há modelo treinado nem ajuste automático.

![Filtro e projeção por grupo](../assets/intelligence.pt-BR.svg)

## Contrato de consulta

Com o leitor aberto para o [exemplo](../examples/intelligence_lab.rs), repita a consulta na mesma sessão para reutilizar as páginas.

```rust
use morph_format::horizon::{Between, Filter, Options, RangeSource, Reader};
fn query<S: RangeSource>(reader: Reader<S>) -> std::io::Result<()> {
    let mut q = reader.intelligence(Options {
        cache_bytes: 1 << 20, max_gap: Some(2304), parallelism: 4
    })?;
    let test = |field, min, max| Filter::Between(Between { field, min, max });
    let filter = Filter::And(vec![
        test(1, 256, 767),
        Filter::Or(vec![test(3, 0, 0), test(3, 3, 3)])
    ]);
    for expected in [4, 0] {
        let m = q.scan(0..1024, &[4, 5], Some(&filter), |batch| {
            assert_eq!(batch.rows.len(), 128);
            Ok(())
        })?;
        assert_eq!(m.requests, expected);
        assert_eq!(m.selectivity(), Some(0.25));
    }
    Ok(())
}
```

A janela inclui o início e exclui o fim. A projeção vazia seleciona todos os campos. Nos demais casos, informe IDs únicos em qualquer ordem. A saída segue a ordem do esquema e das linhas originais. Cada grupo com resultados emite um lote não vazio. Um erro interrompe a consulta. Lotes já entregues e páginas já verificadas podem permanecer após uma falha. Para obter resultados atômicos, acumule a saída até o sucesso.

## Descarte seguro

Uma folha testa um intervalo fechado de I64. Nulo resulta em falso. São rejeitados campos desconhecidos, intervalos invertidos, operadores vazios, árvores com mais de 16 níveis (raiz no nível 1) ou mais de 128 nós. Para o grupo $g$ e o campo $j$, $D$ indica pelo menos um valor não nulo.

$$
P_g(j,[a,b])=D_{gj}\land (\min_{gj}\le b)\land(\max_{gj}\ge a)
$$

$$
P_g(\mathrm{AND})=\bigwedge_i P_g(i)\qquad P_g(\mathrm{OR})=\bigvee_i P_g(i)
$$

Por indução na árvore, uma linha que satisfaz a expressão implica um grupo possível. A recíproca pode falhar quando duas colunas satisfazem condições em linhas diferentes. O leitor elimina ramos impossíveis, busca uma vez cada campo restante do filtro, testa as linhas e só então busca os campos de saída que faltam se alguma linha passar. Isso pressupõe um índice confiável com limites corretos. Páginas ignoradas ficam fora da verificação.

## Planejamento e limites

- Cada sessão possui um cache LRU de páginas codificadas, identificado pela posição no mesmo índice imutável. O padrão é 8 MiB, com teto de 64 MiB e 4.096 páginas. Zero desativa o cache. Páginas maiores que o orçamento não entram. O leitor verifica e decodifica antes de inserir e a cada reutilização. `clear_cache()` descarta as entradas e `into_reader()` encerra a sessão. Uma consulta totalmente em cache não verifica se o ETag mudou. Para mudar de versão, reabra com novos metadados confiáveis.
- Em cada grupo e fase, o leitor percorre as páginas ausentes em ordem física. Une intervalos se a lacuna couber em `max_gap` e o total não ultrapassar 8 MiB. `None` desativa a união e o padrão `Some(0)` une páginas contíguas. Um limite positivo de até 8 MiB vale por lacuna. Os bytes intermediários são descartados sem interpretação ou armazenamento no cache.
- O leitor envia de 1 a 8 intervalos por rodada, com padrão 1. O [HTTP](../src/horizon/source.rs) executa requisições independentes em paralelo com o mesmo ETag forte. Arquivos locais com acesso por posição executam em série. Grupos e fases mantêm a ordem. Para largura $p$, os dados da rodada têm limite de $8p$ MiB. Colunas decodificadas, resultados, controle do cache e buffers TLS consomem memória adicional.

## Métricas

$$
s=\frac{N_{out}}{N_{window}},\quad h=\frac{H}{H+M},\quad B=\sum_{i\in M_{pages}} b_i+\sum_k g_k
$$

A seletividade considera toda a janela solicitada, inclusive grupos descartados. Uma janela vazia produz `None`. A taxa de acerto usa acertos e faltas do cache e fica indefinida sem consultas ao cache. Reutilizar uma coluna no mesmo grupo não gera outro acesso. Os bytes lidos incluem páginas ausentes e lacunas, excluindo abertura e transporte. `peak_wave_bytes` é a maior soma de tamanhos dos intervalos de uma rodada. `cache_bytes` mede os dados retidos no final da consulta.
