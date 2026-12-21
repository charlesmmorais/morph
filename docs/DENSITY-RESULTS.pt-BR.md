# Density v0.4.5 · Resultados medidos

[English](DENSITY-RESULTS.md) · [Execução da CI](https://github.com/charlesmmorais/morph/actions/runs/50724630573) · [Código](https://github.com/charlesmmorais/morph/tree/bda9b05479505ff885a8776f76b4fcba149be8f2)

**Quanto custa ler um campo?** As mesmas 10.000 linhas com oito campos I64 produziram três volumes de leitura. O [experimento de leitura](../examples/benchmark_lab.rs) verifica a identidade lógica completa antes de cronometrar. Ele conta os bytes devolvidos por um leitor em memória. Tráfego de disco, comportamento do cache e latência de rede ainda precisam ser medidos.

![Bytes lidos com metadados](../assets/density-results.svg)

## EXP-002 · Primeiro campo

| Layout | Bytes das células | Metadados | Total em bytes | Ubuntu µs | Windows µs | macOS µs |
|---|---:|---:|---:|---:|---:|---:|
| Row | 720000 | 156 | 720156 | 1156,4 | 1379,6 | 556,9 |
| Hybrid | 180000 | 172 | 180172 | 468,9 | 755,2 | 252,5 |
| Column | 90000 | 212 | 90212 | 350,3 | 612,2 | 203,3 |

Os tempos são medianas. As contagens de bytes coincidiram nos três sistemas. Para $n$ linhas, $k$ campos nos grupos acessados e $h$ bytes de metadados, $B=9nk+h$. Cada célula usa um marcador e oito bytes de dados. Column economiza $1-90212/720156$, ou **87,47%**, em relação a Row. Ao ler os campos 1 e 2 juntos, Hybrid continua lendo 180172 bytes. Column passa a ler 180212. Agrupar os campos usados juntos economiza 40 bytes neste caso. Essa pequena diferença é insuficiente para prever qual operação termina primeiro.

## EXP-003 · Bytes codificados para 10.000 inteiros

| Entrada | Bruto | Packing | Delta + Packing | Zstd 3 |
|---|---:|---:|---:|---:|
| $2i$ | 80000 | 18751 | **2501** | 15406 |
| $i\bmod 16$ | 80000 | 5001 | 80001 | **84** |
| Ampla | **80000** | 80001 | 80001 | 80012 |

O [experimento de codecs](../examples/codec_lab.rs) verifica a reconstrução em cada amostra. Packing ocupa $1+\lceil nw/8\rceil$ bytes, incluindo um byte para a largura. Para $2i$, as diferenças cabem em dois bits, com economia de 96,87%. Na sequência repetitiva, a passagem de 15 para 0 produz $-15$. Ao converter a diferença em inteiro sem sinal, obtém-se $2^{64}-15$, exigindo 64 bits para todo o bloco. Zstd aproveita a repetição. A distribuição ampla usa uma multiplicação fixa com retorno modular. As três codificações aumentaram essa amostra.

**Implicação para o projeto.** Manter os bytes brutos entre as opções e avaliar o bloco real antes de escolher uma codificação. Minimizar apenas o tamanho ignora o custo de CPU. O experimento mede os dados codificados isoladamente, sem cabeçalhos do contêiner ou custo de testar várias alternativas. Um próximo teste deve incluir o tempo de seleção e o tamanho do arquivo completo com 100.000 linhas.

## Como reproduzir a análise

[CSVs originais e hashes dos ZIPs](../results/50724630573) · [Todos os tempos](../results/50724630573/summary.csv) · [Analisador](../tools/analyze_density.py)

Execute na raiz do repositório com Python 3.9 ou posterior.

```sh
python3 tools/analyze_density.py > /tmp/morph-summary.csv
diff -u results/50724630573/summary.csv /tmp/morph-summary.csv
```

Os seis CSVs preservam 720 amostras de Ubuntu, Windows e macOS. Cada ambiente registrou 15 pares de layout e operação e 9 pares de distribuição e codec, com dez repetições após duas rodadas de aquecimento. O analisador rejeita grupos incompletos e repetições duplicadas. O resumo contém 99 séries de tempos, incluindo conversões, codificação e decodificação. Para observações ordenadas, $m=(x_5+x_6)/2$ e $p_{95}=x_{\lceil0.95N\rceil}=x_{10}$. Com dez observações, o p95 por posto mais próximo é o máximo. O hardware varia entre ambientes e a ordem dos codecs é fixa. Compare resultados dentro de cada ambiente e trate os tempos como exploratórios.
