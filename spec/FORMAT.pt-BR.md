# Formato binário MORPH Genesis (rascunho 0.1)

[English](FORMAT.md) | **Português (Brasil)**

Todos os inteiros utilizam little-endian. O arquivo possui exatamente 24 + linhas * colunas * 8 bytes. Não são permitidos bytes excedentes ao final.

| Deslocamento | Comprimento | Significado |
|---|---|---|
| 0 | 8 | ASCII MORPH001 |
| 8 | 1 | Layout: 0 por linhas, 1 por colunas |
| 9 | 3 | Reservado, todos os bytes zero |
| 12 | 8 | Quantidade de linhas (u64) |
| 20 | 4 | Quantidade de colunas (u32) |
| 24 | variável | Células i64 com sinal |

A quantidade de colunas deve ser diferente de zero. Conjuntos vazios são permitidos. A implementação de referência limita o total a 1.000.000 de células e 65.536 colunas. Leitores rejeitam layouts desconhecidos, bytes reservados diferentes de zero, estouros aritméticos, truncamento e bytes excedentes. A ordenação lógica é por linha e depois por coluna. A célula (r,c) está no índice r*C+c no layout por linhas e c*R+r no layout por colunas.

Este é um perfil experimental de inteiros retangulares, não o contêiner definitivo. Ainda não são codificadas somas de verificação, identidade criptográfica, compressão, evolução de esquema ou snapshots. Um perfil futuro incompatível deve utilizar novo identificador/versão. Nunca inferir identidade lógica a partir da igualdade bruta de arquivos.
