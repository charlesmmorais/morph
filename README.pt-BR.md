# MORPH

[English](README.md) | **Português (Brasil)**

**Morphological Data Format — Um formato. Muitas morfologias.**

MORPH é um formato binário experimental e autodescritivo, concebido para separar a identidade lógica dos dados de sua representação física. Seu objetivo é permitir a evolução do armazenamento conforme os padrões de utilização, preservando o significado das informações.

> Estado: Structure (0.2.0 em desenvolvimento). Não recomendado para produção. Não há alegação de superioridade de desempenho ou originalidade científica comprovada.

## Por que MORPH?

Os padrões de acesso aos dados mudam. Um conjunto de dados pode ser gravado sequencialmente, consultado analiticamente e depois recuperado registro a registro. O MORPH investiga se um arquivo portátil pode acomodar essas mudanças preservando uma identidade lógica verificável.

## Um formato universal para diferentes dados

**Um formato. Muitas morfologias.**

O MORPH tem como objetivo representar tabelas, documentos hierárquicos, séries temporais, grafos, tensores, vetores, geometrias, matrizes esparsas e objetos binários em uma infraestrutura extensível comum. Cada perfil define seu modelo lógico, regras de equivalência, serialização canônica e layouts físicos permitidos. Identidade, integridade, manifestos e acesso seletivo constituem serviços compartilhados. A implementação atual suporta somente o perfil tabular; os demais são objetivos de pesquisa e desenvolvimento.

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
