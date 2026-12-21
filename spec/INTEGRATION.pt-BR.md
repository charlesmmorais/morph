# Density Integration — v0.4.3 experimental

![Seleção de codecs](../assets/integration.pt-BR.svg)

MORPH005 integra Bit Packing e Delta + Bit Packing a segmentos de um campo I64 sem valores nulos. O escritor experimenta cinco candidatos e escolhe o menor payload; empate mantém o candidato anterior. Campos com nulos ou outros tipos continuam usando Raw, RLE ou Zstd. O leitor aceita MORPH004 e MORPH005.

## Especificação binária

Diretório e limites iguais a MORPH004, com magic MORPH005. IDs 0–2 mantidos; 3 = packing, 4 = delta + packing. Payload tipado: comprimento u32 LE do esquema, arquivo MORPH002 válido de um campo I64 e zero linhas, largura u8, bits empacotados LSB-first com padding zero. Contagem vem do diretório global. Esquema limitado a 2048 bytes. Valores reinterpretados como u64; delta modular reversível. Comprimento decodificado no diretório corresponde ao MORPH002 completo. Seleção de campos continua independente. Sem hashes embutidos.

## Matemática

$w=\lceil\log_2(1+\max u_i)\rceil$, zero para sequência vazia ou toda zero. $S=4+S_{schema}+1+\lceil nw/8\rceil$. Delta: $d_i=(x_i-x_{i-1})\bmod 2^{64}$, predecessor inicial zero. $c^*=\arg\min_c S(c)$. Objetivo: $MLID(decode(encode(D)))=MLID(D)$. MPID pode mudar.

## Estado

Código e testes de roundtrip e truncamento publicados, CI ainda não confirmada. Dictionary, grupos híbridos comprimidos, seleção por custo de CPU e resultados EXP-003 continuam pendentes. Não é release estável. Próxima etapa: validação e integração dos demais codecs. Auditoria visual anterior continua aberta.
