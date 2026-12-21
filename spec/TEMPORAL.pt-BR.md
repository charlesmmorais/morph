# Memory Temporal v0.5.1

[English](TEMPORAL.md) · **Português** · [API Rust](../src/temporal.rs) · [Testes](../tests/temporal.rs)

## Uma correção pode mudar a resposta sobre ontem

A geração 1 registra o valor 100 para a chave 7 da tabela 42 a partir do dia 1. Na geração 2, o produtor corrige o valor para 120 com vigência a partir do dia 10. O leitor ainda consegue reconstruir a resposta disponível antes da correção.

![Para o dia 12, G1 registrou 100 e G2 registrou 120](../assets/temporal.pt-BR.svg)

| Dia de vigência | Conhecido em G1 | Conhecido em G2 | Motivo |
|---|---:|---:|---|
| 0 | ausente | ausente | Antes do primeiro fato |
| 9 | 100 | 100 | Mesmo valor, fim do intervalo diferente |
| 10 | 100 | 120 | Primeiro dia da correção |
| 12 | 100 | 120 | As duas respostas continuam reproduzíveis |

Baixe o HTML da [linha do tempo interativa](../examples/temporal.html) e abra localmente. O controle percorre os dias 0 a 18. A simulação bilíngue compara valores com os dados do exemplo. O [exemplo Rust](../examples/temporal.rs) cria um histórico real, reabre o arquivo e compara registros completos. Escolha um nome de arquivo novo.

```sh
cargo test --test temporal
cargo run --example temporal -- correction.morph
```

## Dois eixos de tempo

O tempo de transação é a geração exata, contada a partir de 1, em um [histórico MORPH008](MEMORY.pt-BR.md) verificado. Ele ordena gravações sem atribuir datas de calendário. O tempo de vigência é um inteiro I64 com sinal definido pela aplicação. Os limites e as consultas devem usar a mesma unidade e origem temporal. A aplicação informa os IDs de campos e determina as unidades. A consulta dispensa relógio, índice auxiliar em disco e nova assinatura de arquivo.

Para objeto $o$, geração $g$ e instante de vigência $t$, selecione as linhas da tabela $T_g(o)$ do snapshot.

$$
V(o,g,t)=\{r\in T_g(o)\mid r.from\le t\land(r.until=\mathrm{NULL}\lor t<r.until)\}.
$$

Use uma chave I64 que não aceite nulos e outros dois campos I64 com IDs distintos. O início deve ser obrigatório. Fim nulo significa vigência em aberto. São permitidos intervalos adjacentes e lacunas. Rejeite períodos invertidos ou vazios, inícios duplicados e qualquer sobreposição para a mesma chave, mesmo fora do instante consultado. Reagrupar ou reordenar fisicamente as linhas preserva a visão por chave.

O gravador usa as operações normais de Memory. Para corrigir um intervalo, envie a tabela revisada inteira com os períodos separados no ponto da mudança. A consulta valida as regras temporais. Uma gravação genérica de tabela pode aceitar dados que violem essa convenção.

## Operações Rust

| Operação | Contrato |
|---|---|
| `h.as_of(g)` | Localiza o snapshot exato. Leia a tabela com `h.read(h.as_of(g)?.id, object)?`. Uma geração desconhecida retorna NotFound. |
| `h.valid_as_of(object, key, validity, point)` | Seleciona uma tabela por geração e vigência, mantendo registros completos ordenados por chave. Objeto ausente retorna NotFound. |
| `h.diff(object, key, g1, g2)` | Compara duas tabelas comuns. Chaves duplicadas são ambíguas e rejeitadas. |
| `h.diff_at(object, key, validity, p1, p2)` | Compara duas visões temporais. Permite fixar um eixo ou variar os dois. |

AS OF e DIFF são operações Rust. A versão não interpreta SQL. Point contém generation e valid_at. Validity identifica from e until pelo ID do campo, independentemente da posição da coluna. No exemplo, a chave é o campo 1 e os limites são os campos 3 e 4.

Para mapas de registros A e B com conjuntos de chaves $K_A$ e $K_B$, o resultado segue a ordem crescente das chaves com sinal.

$$
I=K_B\setminus K_A,\quad D=K_A\setminus K_B,\quad U=\{k\in K_A\cap K_B\mid A[k]\ne B[k]\}.
$$

Inserções têm apenas after, exclusões apenas before e atualizações ambos. Registros idênticos são omitidos. A comparação inclui todas as células, os limites de vigência e os bits exatos de ponto flutuante. No dia 9, apenas a revisão do fim do intervalo já gera uma atualização. Trocar a chave produz uma exclusão e uma inserção. Inverter os pontos troca before e after.

DIFF exige esquemas idênticos, inclusive a ordem, quando os dois objetos existem. Um objeto ausente de um lado equivale a uma tabela vazia. A ausência nos dois lados retorna NotFound. Portanto, comparar uma tabela vazia com um objeto ausente produz zero alterações de registros. Consulte os descritores dos snapshots para distinguir criação e exclusão do objeto.

Cada consulta decodifica integralmente as tabelas selecionadas. Indexar $n$ linhas de largura fixa custa $O(n\log n)$ em tempo e $O(n)$ em espaço auxiliar, além dos dados decodificados e da saída. O protótipo ainda não possui índice temporal persistente, busca de transação por data de calendário ou percursos em grafos. Aplicam-se os limites de Memory.

## MORPH009

[Memory Branches v0.5.2](BRANCHES.pt-BR.md) introduz ramos nomeados no MORPH009. Cada ramo começa compartilhando os segmentos de tabela de um snapshot existente. Históricos MORPH008 continuam lineares. Use branch_as_of para localizar o snapshot de um ramo em determinada geração global antes de selecionar os registros.
