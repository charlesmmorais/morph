# Contrato de perfis lógicos (rascunho)

[English](PROFILES.md) | **Português**

Um perfil MORPH define um modelo lógico independentemente de seus layouts físicos. Cada perfil deve especificar identificador estável e versão, gramática do esquema, semântica dos valores, ordenação, igualdade, fluxo canônico de bytes, transformações físicas permitidas, limites de validação e vetores de conformidade.

| Perfil candidato | Modelo lógico | Layouts candidatos |
|---|---|---|
| Tabela | Registros tipados ordenados | Linhas, colunas, grupos |
| Documento | Árvores tipadas | Árvore, caminhos |
| Série temporal | Amostras temporais ordenadas | Blocos temporais, canais |
| [MORPH Graph](GRAPH.pt-BR.md) | Vértices e arestas com IDs explícitos | Lista de arestas, CSR, CSC |
| Tensor | Dimensões, tipo e valores indexados | Blocos densos, coordenadas esparsas |
| Vetor | Componentes numéricos ordenados | Contíguo, blocos |
| Geoespacial | Geometria e sistema de referência | Blocos geométricos, regiões espaciais |
| Matriz esparsa | Dimensões e valores não nulos indexados | COO, CSR, CSC |
| Binário | Bytes opacos ordenados | Blocos fixos ou variáveis |

Tabelas e grafos têm implementação experimental. Os demais perfis continuam em estudo. A igualdade específica de cada perfil deve ser explícita: isomorfismo de grafos, conversão de coordenadas, ordenação de chaves e normalização de ponto flutuante não podem ser presumidos silenciosamente.

Os serviços compartilhados deverão incluir descoberta de perfis, decodificação limitada de segmentos, integridade física, identidade lógica canônica, manifestos de snapshots e E/S seletiva. Perfis obrigatórios desconhecidos devem ser rejeitados.

Aceite: cada perfil exige especificação normativa, vetores de referência, testes independentes de decodificação e demonstração de conversão sem perdas antes de ser anunciado como suportado.

## Dimensions · v0.8.0

[Dimensions v0.8.0](DIMENSIONS.pt-BR.md) armazena multigrafos dirigidos com propriedades no MORPH012. Lista de arestas, CSR e CSC compartilham a mesma identidade lógica. CSR indexa saídas e CSC indexa entradas. GraphStore valida referências em snapshots lineares exclusivos de grafos. Manifestos com perfis mistos continuam em estudo.

O perfil de grafos 2, versão 1, é experimental. A igualdade preserva IDs explícitos de vértices e arestas.
