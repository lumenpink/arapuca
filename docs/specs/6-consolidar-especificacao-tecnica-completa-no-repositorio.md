# Especificação — Ticket #6: Consolidação da Especificação Técnica

## 1. Objetivo
Importar a especificação técnica formal elaborada no Obsidian (`Especificação Técnica do Arapuca.md`) para o repositório como documento perene em `docs/especificacao-tecnica.md`, estabelecendo a Fonte Única da Verdade (SSOT) para os algoritmos de poda topológica, modelo de ancoragem/isotropia, régua calibrada de 5 níveis, catálogo dos 50 desafios originais e os comandos e flags da interface CLI.

## 2. Requisitos de Conteúdo
1. **Topologia e Inventário**: tabuleiro $4 \times 7$ com 28 cavidades ($10B + 9C + 9Q$), 24 peças físicas (16 dominós e 8 triominós em L).
2. **Poda Topológica de Ilhas Unitárias**: critério formal $\text{deg}_R(c) > 0$ e impacto nos triominós H, I, K, N.
3. **Isotropia e Âncoras**: definição de $A_{\min}$ e $I_{iso}$.
4. **Índice de Arapuca**: definição de $I_A = F_1 + 0.3 \cdot F_2$.
5. **Régua de Dificuldade Calibrada**: tabela de 5 níveis de dificuldade.
6. **Catálogo Oficial Estrela**: tabela com os 50 desafios originais (`#001` a `#050`).
7. **Documentação de CLI**: subcomandos `solve`, `scan`, `inspect`, `board`, `pieces` e suas flags.
8. **Configuração Externa XDG**: arquitetura de resolução local-first e fallback `include_str!`.
9. **Schema JSON Canônico**: estrutura formal de exportação.

## 3. Validação
Um teste automatizado em `crates/arapuca-cli/tests/doc_test.rs` deve validar que `docs/especificacao-tecnica.md` existe, não está vazio, possui tamanho mínimo adequado e contém todas as seções obrigatórias e os 50 desafios originais.
