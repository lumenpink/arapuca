# Especificação Técnica — Ticket #59

**Título:** docs(spec): atualizar spec canonica com baralho mestre e 4 portes  
**Status:** Em Implementação  
**Ticket:** #59  
**Contexto:** Atualização da especificação técnica integral em `docs/SPEC.md` refletindo os axiomas matemáticos do empacotamento topológico tricolor no grupo $\mathbb{Z}_3$, a Lei Interna de Peça (sem adjacências iguais, tricromia obrigatória, sem $2\times 2$ bicolores e Lei do Caminho Tricolor), o Baralho Mestre (30 peças ativas em v2 divididas nas gavetas D, R e T, mais os 12 pentaminós estruturais), os 4 portes de tabuleiro com 64 universos cada, as Leis da Malha Quase-Cristalina e a arquitetura de Rainbow Table estática (com métrica de maldade $S_M$ e desafios pré-minerados).

---

## 1. Objetivos Técnicos

1. **Atualização da SSOT (`docs/SPEC.md`):**
   - Incorporar a redação canônica completa da versão 2.0 do Arapuca.
   - Definir os axiomas do grupo $\mathbb{Z}_3$ (`E=1, T=2, C=3, Wall=0`).
   - Formalizar as regras de derivação de peças e o Baralho Mestre de 30 peças.
   - Especificar a progressão dos 4 portes ($C \in \{20, 24, 32, 48\}$) com versões lisas (`#00`) e com dentes (`#01..#3F`).
   - Formalizar as Leis da Malha Quase-Cristalina e a arquitetura offline de Rainbow Table estática.
   - Formalizar a métrica de maldade $S_M$ e o padrão canônico de tickets `[MODO]-[PORTE][SEED_HEX]-[DESAFIO_HEX]`.

2. **Validação Automatizada:**
   - Implementar suíte de testes dedicados em `crates/arapuca-cli/tests/spec_test.rs` assegurando que a documentação atenda integralmente a todos os axiomas canônicos definidos.

---

## 2. Critérios de Aceite

1. O arquivo `docs/SPEC.md` contém a especificação integral atualizada sem divergências ou lacunas conceituais.
2. Testes de integridade de documentação no workspace passam com 100% de sucesso.
3. Auditoria `cccp check --strict` aprovada com 100% de conformidade Gosplan.
