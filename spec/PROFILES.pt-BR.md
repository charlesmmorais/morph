# Contrato de perfis lógicos (rascunho)

[English](PROFILES.md) | **Português**

Um perfil MORPH define um modelo lógico independentemente de seus layouts físicos. Cada perfil deve especificar identificador estável e versão, gramática do esquema, semântica dos valores, ordenação, igualdade, fluxo canônico de bytes, transformações físicas permitidas, limites de validação e vetores de conformidade.

| Perfil candidato | Modelo lógico | Layouts candidatos |
|---|---|---|
| Tabela | Registros tipados ordenados | Linhas, colunas, grupos |
| Documento | Árvores tipadas | Árvore, caminhos |
| Série temporal | Amostras temporais ordenadas | Blocos temporais, canais |
| [MORPH Graph](GRAPH.pt-BR.md) | Vértices e arestas com IDs explícitos | Listas de arestas, adjacência |
| Tensor | Dimensões, tipo e valores indexados | Blocos densos, coordenadas esparsas |
| Vetor | Componentes numéricos ordenados | Contíguo, blocos |
| Geoespacial | Geometria e sistema de referência | Blocos geométricos, regiões espaciais |
| Matriz esparsa | Dimensões e valores não nulos indexados | COO, CSR, CSC |
| Binário | Bytes opacos ordenados | Blocos fixos ou variáveis |

Somente o perfil tabular possui implementação experimental. Os demais são candidatos, não formatos binários suportados. A igualdade específica de cada perfil deve ser explícita: isomorfismo de grafos, conversão de coordenadas, ordenação de chaves e normalização de ponto flutuante não podem ser presumidos silenciosamente.

Os serviços compartilhados deverão incluir descoberta de perfis, decodificação limitada de segmentos, integridade física, identidade lógica canônica, manifestos de snapshots e E/S seletiva. Perfis obrigatórios desconhecidos devem ser rejeitados.

Aceite: cada perfil exige especificação normativa, vetores de referência, testes independentes de decodificação e demonstração de conversão sem perdas antes de ser anunciado como suportado.

## Memory · v0.5

[MORPH Graph](GRAPH.pt-BR.md) define um multigrafo dirigido com propriedades, IDs estáveis, bytes canônicos e referências entre objetos do mesmo snapshot para a v0.5 Memory. O armazenamento e os percursos em Rust estão previstos para a v0.8 Dimensions. O ID de perfil 2 e a versão canônica 1 são provisórios. A igualdade preserva os IDs explícitos dos vértices e das arestas.
