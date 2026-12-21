# Perfil binário Structure (rascunho 0.2)

[English](STRUCTURE.md) | **Português**

Identificador MORPH002 (8 bytes ASCII), seguido da quantidade de linhas e campos (u32 little-endian). Cada campo contém ID (u32), tipo (u8: 1 i64, 2 IEEE binary64 em bits brutos, 3 booleano, 4 UTF-8, 5 bytes), indicador de nulabilidade (u8 0/1), nome (comprimento u32 em bytes + UTF-8). IDs e nomes são únicos, não zero/não vazios.

Em seguida: quantidade de grupos (u32). Cada descritor contém quantidade de campos (u32), posições de campos iniciadas em zero (u32 cada), comprimento do payload em bytes (u32). Os grupos particionam exatamente o esquema. Os payloads seguem a ordem dos descritores, com células ordenadas por linha e depois pela ordem dos campos do grupo. Cada célula começa com marcador 0 (nulo, apenas campos anuláveis) ou 1 (presente). Números de largura fixa usam 8 bytes little-endian, booleanos um byte 0/1, textos e bytes comprimento u32 seguido do conteúdo. Bits de ponto flutuante são preservados exatamente.

Limites: 256 campos, 100.000 linhas, 1.000.000 de células, 1024 bytes por nome, 16 MiB de payload total. Sem bytes excedentes. A projeção retorna campos na ordem do esquema; seleção vazia significa todos. Grupos não selecionados são saltados por seek e seu conteúdo não é validado. A leitura completa valida todos os grupos. Ainda não há somas de verificação, compressão ou identidade criptográfica. MORPH001 permanece suportado pela API Genesis separada.
