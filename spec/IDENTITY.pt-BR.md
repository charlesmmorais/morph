# Identity v0.3 — especificação experimental

[English](IDENTITY.md) | **Português**

MLID = SHA-256("MORPH:MLID:v1\0" || profile_id:u32 LE || canonical_version:u32 LE || bytes_canônicos).
MPID = SHA-256("MORPH:MPID:v1\0" || bytes_físicos).

As strings de domínio terminam com byte zero. O perfil tabular tem ID 1 e versão canônica 1. Sua representação canônica é um arquivo MORPH002 válido com exatamente um grupo contendo todos os campos na ordem do esquema. Nomes, IDs, tipos, nulabilidade, ordem de linhas e campos, bytes UTF-8 e bits IEEE 754 são significativos. Não há normalização Unicode ou de NaN/zero com sinal. Alterar layout preserva MLID; alterar valores ou esquema pode alterá-lo.

A interface LogicalProfile exige identificador, versão e serialização canônica validada. Outros perfis ainda não são implementados. A identidade é calculada externamente; não modifica MORPH002.

## Merkle

Folha = SHA-256("MORPH:LEAF:v1\0" || chunk). Nó = SHA-256("MORPH:NODE:v1\0" || esquerda || direita). Nó ímpar é promovido sem alteração. Raiz = SHA-256("MORPH:ROOT:v1\0" || quantidade_folhas:u64 LE || nó_final); para zero folhas, omitir nó_final. Fronteiras canônicas de chunks ainda devem ser definidas por perfil; esta raiz não integra MLID v1.

## Segurança e validação

Verificar MLID e MPID contra valores esperados confiáveis; a fonte deve permanecer imutável durante a leitura. Hash não autentica autoria. [Memory v0.5.0](MEMORY.pt-BR.md) armazena snapshots imutáveis de tabelas no MORPH008. Um manifesto incremental reaproveita tabelas inalteradas. Cada MSID vincula uma geração à anterior. Provas Merkle continuam previstas. Testes de invariância, alteração de conteúdo e ordem Merkle foram adicionados; execução ainda não confirmada. O perfil tabular mantém os limites Structure.

## Explicação visual

![Identidade](../assets/identity.pt-BR.svg)

![Merkle](../assets/merkle.pt-BR.svg)

[Visão consolidada](../docs/VISION.pt-BR.md).
