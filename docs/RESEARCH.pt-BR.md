# Programa de pesquisa

[English](RESEARCH.md) | **Português (Brasil)**

## Trabalhos relacionados

Layout físico adaptativo é uma área de pesquisa estabelecida, não uma alegação de ineditismo. Estudar H2O (Alagiannis, Idreos, Ailamaki, SIGMOD 2014): https://stratos.seas.harvard.edu/publications/h2o-hands-free-adaptive-store e HYRISE (Grund et al., PVLDB 2010): https://www.vldb.org/pvldb/vol4/p105-grund.pdf. Ambos investigam layouts híbridos em sistemas de banco de dados. A revisão posterior deve abranger PAX, Lance, HDF5, Zarr, Arrow, Parquet, ORC, Iceberg e armazenamento endereçado por conteúdo. Trata-se de pesquisa preliminar, não de revisão exaustiva da literatura ou de patentes.

## Hipóteses

H1: a conversão de layout físico preserva a identidade lógica canônica para todos os tipos sem perdas suportados.

H2: sob distribuições de acesso variáveis, o layout adaptativo reduz o custo total medido, incluindo a reescrita, em relação a layouts fixos.

H3: segmentos imutáveis compartilhados reduzem o armazenamento incremental de snapshots em comparação com cópias completas para alterações localizadas.

## Protocolo experimental

Utilizar dados sintéticos com sementes fixas de 10^4, 10^6 e 10^7 linhas quando os limites da implementação permitirem; variar largura, cardinalidade, nulos, assimetria, correlação e compressibilidade. Adicionar conjuntos reais públicos com somas de verificação e licenças registradas. Cargas: registros completos, projeções estreitas, grupos mistos, predicados de intervalo, ingestão sequencial, mudanças de fase e oscilações adversariais. Comparar layouts fixos por linhas e colunas, híbrido estático, adaptativo e um oráculo offline. Comparar formatos externos por operações equivalentes e divulgar versões dos leitores, configurações de codecs, cache, hardware e número de threads. Relatar execuções com cache frio e quente separadamente, ordem aleatória, pelo menos 10 repetições, mediana e p95, intervalos de incerteza, bytes lidos/escritos, CPU, memória e tempo total incluindo conversão. Publicar resultados brutos e scripts.

Aceite: reconstrução exata e invariância da identidade; meta de pelo menos 10% de redução do custo total em duas cargas variáveis pré-registradas, sem regressão superior a 10% em cargas estáveis. Esses limiares são provisórios, não resultados observados. Rejeitar ou restringir a hipótese adaptativa se os ganhos desaparecerem quando os custos de reescrita forem incluídos. Ainda não existem resultados de benchmarks.
