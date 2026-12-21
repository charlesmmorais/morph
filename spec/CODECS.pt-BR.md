# Density Intelligence v0.4.2

![Marca MORPH](../assets/logo.svg)

A marca escolhida é uma matriz 5×5 de células arredondadas azuis, verdes e claras, representando diversidade e reorganização. SVG reconstruído a partir da referência visual, não cópia pixel a pixel.

## Codecs tipados

Delta: d_i = (x_i - x_{i-1}) mod 2^64, x_-1=0; inversa por soma modular. Não comprime sozinho; pode anteceder bit packing ou Zstd. Bit packing: largura w entre 0 e 64, tamanho ceil(n*w/8), bits menos significativos primeiro, padding zero. Dicionário: atribuir índices por primeira ocorrência de strings UTF-8 exatas; reconstruir por lookup. Custo estimado: soma dos bytes das strings únicas + metadados + ceil(n*w/8), w=ceil(log2(k)) para k>=1 valores únicos. Nulos exigirão bitmap separado na integração futura.

## EXP-003 — protocolo

Comparar raw, RLE, Zstd, delta combinado, bit packing e dicionário em sequências monotônicas, aleatórias, repetitivas e textos de cardinalidade variável. Medir tamanho total, latência de encode/decode, bytes lidos, memória e MLID. Dez repetições após aquecimento; publicar CSV, hardware e commit. Hipótese: codecs tipados reduzem custo em distribuições adequadas, não universalmente. Ainda não executado.

## Estado

CI 109 da v0.4.1 aprovada: https://github.com/charlesmmorais/morph/actions/runs/50722372016 . Primitivas Rust e testes publicados; ainda não integrados ao MORPH004. Grupos híbridos, seleção automática tipada e benchmark EXP-003 pendentes. Não há novo perfil binário nesta etapa. Limites de alocação do encoder de dicionário e delta precisam de reforço antes de aceitar entrada hostil.

## Exemplos didáticos completos

![Delta e Dictionary](../assets/codec-examples.pt-BR.svg)

Delta representa 1000, 1002, 1004, 1006, 1008 como 1000, 2, 2, 2, 2. A soma modular reconstrói exatamente os valores, inclusive extremos de 64 bits. Delta sozinho não comprime necessariamente.

Bit Packing utiliza somente a largura necessária. $S(n,w)=\lceil nw/8\rceil$. Para 100000 valores de quatro bits: 50000 bytes contra 800000 bytes em i64, economia de 93,75%, excluindo metadados. [Simulador interativo](../examples/bit-packing.html) (abrir localmente no navegador).

Dictionary substitui Brasil, Japão, Brasil, França, Brasil, Japão pelos índices 0,1,0,2,0,1. Dicionário: 0 Brasil; 1 Japão; 2 França.

| Distribuição | Codec candidato |
|---|---|
| Séries monotônicas | Delta |
| Inteiros de baixa amplitude | Bit Packing |
| Textos repetitivos | Dictionary |
| Repetições | RLE |
| Dados heterogêneos | Zstandard |
| Pouco compressíveis | Raw |

Próxima etapa: integração dos codecs, grupos híbridos e EXP-003. Primitivas ainda não integradas ao contêiner.
