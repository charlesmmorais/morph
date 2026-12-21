# Density Hybrid — v0.4.4 experimental

![Arquitetura híbrida](../assets/hybrid.pt-BR.svg)

Campos frequentemente acessados juntos podem compartilhar um segmento comprimido; outros permanecem independentes. O agrupamento é escolhido explicitamente pelo chamador, não aprendido. A identidade lógica deve permanecer invariável.

## MORPH006

Magic 8 bytes, linhas u32 LE, número de grupos u32 LE. Cada entrada: número de campos u32 LE, IDs u32 LE em ordem do esquema, codec u8 (0 MORPH002 raw, 1 Zstd nível 3, 2 contêiner semantic MORPH007), comprimento raw u32 LE, comprimento payload u32 LE. Payloads contíguos. Grupos particionam campos em ordem contígua. Até 256 campos/grupos, 100000 linhas, 1 milhão de células, somas raw e payload até 17 MiB. Seleciona menor payload, empate mantém candidato anterior. Projeção ignora grupos não solicitados, mas decodifica integralmente grupos selecionados. Grupos ignorados não são validados.

## MORPH007 — Dictionary

Extensão do MORPH005 com magic MORPH007 e codec 5 para UTF8 sem valores nulos. Payload: comprimento u32 LE de esquema MORPH002 de um campo e zero linhas, esquema, cardinalidade k u32 LE, k strings (comprimento u32 LE + UTF8), largura u8, índices empacotados LSB-first. Dicionário em ordem de primeira ocorrência, igualdade UTF8 exata. Leitor semantic aceita MORPH004/005/007. IDs fora do dicionário, strings duplicadas, padding inválido e truncamento são rejeitados. Nulos usam codecs genéricos.

## Modelos matemáticos

$w=\lceil\log_2 k\rceil$ para k>=1; zero para dicionário vazio. $S=4+S_{schema}+4+\sum_{j=1}^k(4+|s_j|)+1+\lceil nw/8\rceil$. Exemplo: Brasil, Japão, Brasil, França, Brasil, Japão → 0,1,0,2,0,1; k=3, w=2, índices ocupam 2 bytes, sem metadados.

Para projeção Q e partição G, $B(Q,G)=\sum_{g\in G:g\cap Q\ne\varnothing}S_g$. O objetivo futuro é minimizar armazenamento + custo esperado de leitura + custo de reorganização. Hoje apenas menor payload por grupo. $MLID(decode(encode(D)))=MLID(D)$.

## Validação

Testes de roundtrip, projeção, MLID e truncamento publicados; CI ainda não confirmada, inclusive v0.4.3 (execução 50724123202 na fila na consulta). Sem resultados medidos EXP-003. Sem autenticação, grupos não contíguos, seleção automática ou suporte tipado a nulos. Próximo: Density Validation, testes de compatibilidade e benchmarks. Auditoria visual permanece aberta.
