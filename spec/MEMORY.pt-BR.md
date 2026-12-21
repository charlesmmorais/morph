# Memory v0.5.0 · MORPH008

[English](MEMORY.md) · **Português** · [Rust](../src/memory.rs) · [Testes](../tests/memory.rs)

Memory armazena um histórico linear de snapshots imutáveis de tabelas em um único arquivo que cresce por acréscimo. Cada gravação contém um manifesto incremental. Sua aplicação reconstrói o mapa completo de objetos daquela geração. O leitor localiza a tabela pelo identificador do snapshot e pelo ID do objeto. A leitura histórica recupera os bytes originais mesmo após atualização ou exclusão posterior.

![Snapshots A e B compartilham o objeto 7](../assets/memory.pt-BR.svg)

## Como reproduzir o exemplo

Use Rust 1.89 ou posterior para os bloqueios de arquivo da biblioteca padrão. Escolha um nome novo a cada execução. A criação recusa sobrescrever um arquivo existente.

```sh
cargo test --test memory
cargo run --example memory -- history.morph
python3 tools/memory_vector.py > /tmp/memory.hex
diff -u tests/memory.hex /tmp/memory.hex
```

O [exemplo](../examples/memory.rs) grava duas tabelas, fecha o arquivo, reabre e verifica as duas revisões. O [gerador Python](../tools/memory_vector.py) produz os [mesmos bytes](../tests/memory.hex) de forma independente. O teste de integração Rust compara cada byte.

| Geração | Objeto 7 | Objeto 42 | Bytes acrescentados |
|---|---|---|---:|
| A | count = 10 | count = 10 | 362 |
| B | herdado de A | count = 11 | 221 |

Cada tabela ocupa 56 bytes. Uma gravação de tabela acrescenta 85 bytes de metadados. Uma exclusão ocupa 9 bytes. Para $p_i$ gravações e $d_i$ exclusões na geração $i$, com tabelas de tamanhos $b_{ij}$, o tamanho exato do arquivo é

$$
S_k=8+\sum_{i=1}^{k}\left(80+85p_i+9d_i+\sum_{j=1}^{p_i} b_{ij}\right).
$$

O exemplo totaliza $8+362+221=591$ bytes. Um objeto inalterado omitido da lista de mudanças ocupa zero bytes adicionais no arquivo. Cada gravação explícita escreve a tabela inteira, mesmo quando o conteúdo coincide com o de outro objeto. Memory copia o mapa de descritores em RAM para cada snapshot. A deduplicação por blocos fica para uma etapa futura.

## Contrato binário

Todos os inteiros são sem sinal em ordem little-endian. Os resumos têm 32 bytes brutos. O arquivo começa com os oito bytes ASCII MORPH008. Um histórico vazio termina ali. Acrescente os registros sem preenchimento.

```text
frame  = body_len:u32 || body || MSID
body   = generation:u64 || parent:32 || count:u32 || edit[count]
delete = object:u64 || 0:u8
put    = object:u64 || 1:u8 || profile:u32 || version:u32 ||
         MLID:32 || MPID:32 || size:u32 || MORPH002[size]
MSID   = SHA-256("MORPH:MSID:v1\0" || body)
```

O domínio termina com um byte zero. A geração começa em 1 e avança de uma em uma. O ancestral inicial contém 32 bytes zero. Cada ancestral seguinte corresponde ao MSID anterior. Ordene as alterações por ID de objeto positivo e estritamente crescente. A exclusão exige objeto ativo. IDs excluídos ficam reservados. Objetos ausentes das alterações herdam o descritor anterior, inclusive o intervalo absoluto de bytes. A publicação aplica todas as alterações em conjunto.

O núcleo aceita somente perfil tabular 1, versão canônica 1 e [MORPH002](STRUCTURE.pt-BR.md). Valide o MPID sobre os bytes exatos da tabela e o MLID sobre a tabela lógica reconstruída conforme [Identity](IDENTITY.pt-BR.md). Um reagrupamento pode preservar o MLID e alterar MPID e MSID. Históricos idênticos produzem MSIDs idênticos. O MSID inclui conteúdo físico e ancestralidade, sem relógio ou número aleatório. O leitor rejeita perfis desconhecidos. [Graph](GRAPH.pt-BR.md) continua como proposta.

Os limites são 64 MiB por arquivo incluindo metadados, 256 gerações, 1 a 1.024 alterações por gravação e até 1.024 objetos ativos. Aplicam-se também os limites de Structure. A abertura lê e verifica todo o histórico. O consumo de memória pode exceder o tamanho do arquivo. O protótipo destina-se a arquivos locais pequenos.

## Publicação e recuperação

1. Store::create e Store::open mantêm bloqueio exclusivo cooperativo até a liberação do arquivo. Use sistema de arquivos local com bloqueios confiáveis e caminhos estáveis. Escritores externos que ignorem o bloqueio ficam fora do protocolo.
2. Store::commit confere o último MSID esperado (None na primeira gravação) e o tamanho do arquivo. Monta e valida a nova geração antes da escrita. Rejeita versões desatualizadas, alterações duplicadas e tabelas inválidas.
3. Grava comprimento e corpo, chama sync_all, grava o marcador MSID e chama sync_all novamente. Só então instala o novo mapa. Uma falha de E/S durante a escrita desabilita novas gravações nessa instância. Reabra e confira o resultado antes de tentar novamente. Sincronizar o arquivo isoladamente não garante a persistência do diretório pai.
4. Store::open e History::decode rejeitam qualquer sufixo inválido. History::recover devolve o maior prefixo contínuo verificado de uma entrada dentro do limite com assinatura válida. Para na primeira falha, inclusive em versões desconhecidas. Preserva o original e ignora o restante após a falha.

Compare History::valid_len() com o tamanho da entrada. Só o cabeçalho válido pode resultar em zero snapshots. Confira o último MSID recuperado com um registro externo confiável. Um histórico válido mais curto pode indicar reversão, corrupção ou interrupção. Preserve o original, investigue o sufixo e copie apenas um prefixo aceito para um novo arquivo. A cadeia de hashes por si só não autentica autoria nem detecta a remoção de um sufixo completo.

Os testes cobrem cada ponto de truncamento de um exemplo com duas gerações, inversão de um bit em cada byte da última geração, alterações inválidas com resumo externo recalculado, bloqueio, gravações desatualizadas, exclusão, compartilhamento de segmentos e leituras históricas. São simulações de falhas em bytes. Perda de energia, falhas do sistema de arquivos, leitores simultâneos, datas de gravação e referências entre perfis ainda precisam de validação ou implementação.

[Memory Temporal v0.5.1](TEMPORAL.pt-BR.md) seleciona os fatos válidos em um instante conforme registrados em uma geração exata. A API Rust compara registros completos por chave I64. Os bytes do MORPH008 permanecem compatíveis.

## MORPH009

[Memory Branches v0.5.2](BRANCHES.pt-BR.md) introduz ramos nomeados no MORPH009. Cada ramo começa compartilhando os segmentos de tabela de um snapshot existente. Históricos MORPH008 continuam lineares. Use branch_as_of para localizar o snapshot de um ramo em determinada geração global antes de selecionar os registros.

## MORPH010

[Memory Compaction v0.5.4](COMPACTION.pt-BR.md) cria um arquivo MORPH010 separado, somente para leitura. Escolha entre preservar o histórico completo ou manter os últimos N snapshots por ramo. Apenas o modo integral permite restaurar a origem.
