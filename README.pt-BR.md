# MORPH

[English](README.md) | **Português (Brasil)**

**Morphological Data Format — Os dados evoluem. Seu formato também deveria evoluir.**

MORPH é um formato binário experimental e autodescritivo, concebido para separar a identidade lógica dos dados de sua representação física. Seu objetivo é permitir a evolução do armazenamento conforme os padrões de utilização, preservando o significado das informações.

> Estado: Structure (0.2.0 em desenvolvimento). Não recomendado para produção. Não há alegação de superioridade de desempenho ou originalidade científica comprovada.

## Por que MORPH?

Os padrões de acesso aos dados mudam. Um conjunto de dados pode ser gravado sequencialmente, consultado analiticamente e depois recuperado registro a registro. O MORPH investiga se um arquivo portátil pode acomodar essas mudanças preservando uma identidade lógica verificável.

## Comparação

| Capacidade | CSV | JSON | Parquet | Arrow IPC | MORPH (meta) |
|---|---|---|---|---|---|
| Esquema tipado autodescritivo | Não | Parcial | Sim | Sim | Sim |
| Projeção de colunas | Varredura | Varredura | Sim | Sim | Sim |
| Layout físico por linhas | Sim | Comum | Não | Não | Sim |
| Múltiplos layouts físicos por conjunto | Não | Não | Limitado | Limitado | Sim |
| Evolução orientada pela carga de trabalho | Externa | Externa | Externa | Externa | Planejada |
| Identidade lógica independente do layout | Externa | Externa | Externa | Externa | Planejada |
| Snapshots estruturais | Externos | Externos | Externos | Externos | Planejados |
| Leitura remota seletiva | Limitada | Limitada | Sim | Possível | Planejada |

A comparação considera as capacidades nativas dos formatos, não dos sistemas de banco de dados ou lakehouse associados. As metas do MORPH não representam resultados de benchmarks.

## Arquitetura

Conjunto de dados lógico → identidade canônica → layout físico → segmentos codificados independentemente → manifesto.

O protótipo inicial implementa um contêiner binário limitado para conjuntos retangulares de inteiros de 64 bits com sinal, layouts por linhas e colunas e conversão determinística entre layouts. Não é um banco de dados, motor SQL ou gerenciador de transações.

A biblioteca Structure acrescenta esquemas tipados, valores nulos, segmentos por grupos de campos e projeção por seek. Consulte a [especificação Structure](spec/STRUCTURE.pt-BR.md). A CLI ainda utiliza Genesis.

## Início rápido

Requer Rust estável.

```sh
cargo test
cargo run -- create example.morph
cargo run -- inspect example.morph
cargo run -- transpose example.morph column.morph
```

## Documentação

- [Visão e arquitetura](docs/ARCHITECTURE.pt-BR.md)
- [Especificação binária](spec/FORMAT.pt-BR.md)
- [Pesquisa e avaliação](docs/RESEARCH.pt-BR.md)
- [Roadmap](ROADMAP.pt-BR.md)

- [Histórico de alterações](CHANGELOG.pt-BR.md)

Todos os documentos acima possuem versões em inglês e português.

## Contribuições

Adote mudanças pequenas e revisadas, testes reproduzíveis e atualizações explícitas da especificação. Nunca anuncie funcionalidades planejadas como implementadas. Alterações sensíveis à segurança do leitor exigem testes com entradas malformadas.

A escolha da licença aguarda confirmação do mantenedor.
