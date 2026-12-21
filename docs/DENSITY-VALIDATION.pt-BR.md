# Density Validation v0.4.5

![Fluxo](../assets/density-validation.pt-BR.svg)

Objetivo: reversibilidade, identidade lógica, compatibilidade binária e rejeição de arquivos inválidos. Sem novo formato. Para cada codificação C, exigir $decode_C(encode_C(D))=D$ e $MLID(decode_C(encode_C(D)))=MLID(D)$. Projeção deve preservar ordem do esquema e valores: $project_C(D,Q)=project(D,Q)$.

| Teste | Cobertura |
|---|---|
| Roundtrip cruzado | MORPH002/003/006/007 |
| Compatibilidade | fixtures raw MORPH004/005/007 construídas no teste, não arquivos históricos independentes |
| Valores extremos | i64 mínimo/máximo, NULL, UTF8 Olá, zero negativo e NaN com payload |
| Projeção | IDs fora de ordem, duplicados e desconhecidos |
| Arquivos inválidos | todos os prefixos truncados de duas amostras e byte extra |

Evidência anterior: [CI v0.4.3](https://github.com/charlesmmorais/morph/actions/runs/50724123202) três sistemas aprovados; [CI v0.4.4](https://github.com/charlesmmorais/morph/actions/runs/50724364987) Ubuntu aprovado, Windows/macOS em execução na consulta. CSV EXP-003 disponível como artefatos da CI v0.4.3, ainda não analisado. Novos testes aguardam CI. Não constitui fuzzing, auditoria de segurança ou prova formal. Próximo marco Memory condicionado à validação e análise dos resultados. Inspeção visual anterior pendente.
