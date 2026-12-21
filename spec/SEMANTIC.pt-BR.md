# Density Semantic v0.4.1

![Arquitetura](../assets/semantic.pt-BR.svg)

O perfil lógico, a morfologia e o codec são independentes. Nesta implementação cada campo é um segmento autônomo. O escritor experimenta Raw, envelope RLE MORPH003 e Zstandard nível 3, escolhendo menor payload (Raw em empate com Raw, RLE em empate com Zstd). O leitor consulta o diretório e pula segmentos não solicitados. Não é ainda seleção por tipo nem agrupamento híbrido comprimido.

## Modelo matemático

Para segmento i, c_i = argmin_c S_i(c), onde S é comprimento codificado. Futuro: J_i(c)=S_i(c)+H f_i D_i(c)+E_i(c), com custos em unidades comparáveis, incluindo metadados. MLID(decode(encode(D)))=MLID(D) para transformação sem perdas. MPID normalmente muda.

## Formato MORPH004

Magic 8 bytes, quantidade de campos u32 LE, linhas u32 LE. Diretório em ordem do esquema: id u32 LE, codec u8 (0 MORPH002 raw, 1 MORPH003, 2 Zstd), comprimento MORPH002 decodificado u32 LE, comprimento payload u32 LE. Payloads contíguos em ordem. Cada segmento representa tabela de um campo e todas as linhas. IDs únicos não nulos, 1..256 campos, até 100000 linhas e 1 milhão de células; somas de tamanhos codificados e decodificados limitadas a 17 MiB cada. Projeção em ordem do esquema; IDs desconhecidos ou repetidos rejeitados. Segmentos ignorados não são validados. Sem autenticação ou hashes embutidos. Rejeita comprimentos inválidos e truncamento.

## Catálogo de codecs

Raw: incompressíveis; RLE: repetições; Zstd: geral (implementados). Delta: sequências numéricas; dicionário: textos repetidos; bit packing: inteiros de baixa amplitude; sparse: esparsidade; XOR: ponto flutuante (planejados). Quantização com perdas exige nova identidade.

## Validação e limites

CI 96 da v0.4.0 aprovada: https://github.com/charlesmmorais/morph/actions/runs/50722063437 . Novos testes verificam roundtrip, projeção, MLID e truncamento; execução pendente. Zstd usa dependência Rust zstd 0.13. Diretório não contém esquema completo; nomes duplicados em campos ignorados não são detectados. Limites de memória e conformidade independente ainda exigem testes. EXP-003 deverá medir tamanho, latência, bytes lidos e custo de codificação em distribuições repetitivas, aleatórias e temporais. Sem resultados medidos. Próximo: codecs tipados e grupos híbridos, antes de Memory.

## Comparação interna

| Recurso | MORPH002 | MORPH003 | MORPH004 |
|---|---|---|---|
| Compressão | — | RLE | Raw/RLE/Zstd |
| Projeção seletiva | ✓ | — | ✓ |
| Grupos híbridos | ✓ | ✓ | Futuro |
| MLID | ✓ | ✓ | ✓ |

[CI 109](https://github.com/charlesmmorais/morph/actions/runs/50722372016) aprovada.
