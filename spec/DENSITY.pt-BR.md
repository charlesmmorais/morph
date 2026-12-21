# Density v0.4 — especificação experimental

Perfil lógico, morfologia física e codec são dimensões independentes. Transformações sem perdas preservam MLID; MPID identifica os bytes efetivos. O objetivo futuro é escolher codecs por segmento semântico. Esta primeira implementação usa blocos de bytes, não seleção semântica por campo.

## MORPH003

Magic ASCII MORPH003 (8 bytes), comprimento total decodificado u32 LE (1..17 MiB), seguido de blocos até completar esse comprimento. Cada bloco decodifica exatamente min(65536, bytes restantes). Cabeçalho: codec u8, comprimento codificado u32 LE, payload. Codec 0: raw, comprimento igual ao decodificado. Codec 1: RLE, pares (contagem u8 1..255, byte u8). Comprimento codificado positivo e no máximo o decodificado. Escritor escolhe menor payload, raw em empate. Rejeitar codec desconhecido, expansão além do limite, contagem zero, truncamento e bytes extras. Conteúdo interno deve ser MORPH002 válido. Sem alteração da serialização canônica ou do MLID.

## Modelo de custo

Minimizar J(c)=custo de armazenamento + frequência × horizonte × custo de decodificação + custo de codificação, em unidades comparáveis. Hoje apenas tamanho de payload é considerado. Delta, dicionário, bit packing e Zstandard são candidatos futuros; seleção por tipo e projeção sem descompressão integral também. Quantização com perdas não pertence ao caminho de preservação de MLID.

## Validação

Testes de roundtrip, invariância e RLE inválido publicados; CI desta versão ainda não confirmada. A leitura descomprime integralmente o envelope, portanto perde a vantagem de projeção seletiva até implementação de diretório de segmentos. Não há hashes embutidos. CI 87 da v0.3.2 retornou sucesso: https://github.com/charlesmmorais/morph/actions/runs/50721720235 . Resultados de benchmark não foram recuperados.

## Complemento EXP-002

Para 10000 registros e oito campos i64 com tag de presença, payload de projeção do primeiro campo: row 720000 bytes, hybrid 180000, column 90000. Reduções teóricas de 75% e 87,5%, excluindo metadados; não são latências medidas. Fluxo: dados determinísticos → três layouts → leitura/projeção/conversão → latência, bytes lidos, tamanho → CSV reproduzível.
