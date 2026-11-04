# Especificação Técnica — Ticket #44

**Título:** feat(cli): renderizar tabuleiro com obstáculos XX e figuras táteis em ASCII rico  
**Status:** Em Implementação  
**Ticket:** #44  
**Contexto:** Renderização rica em terminal dos tabuleiros dos 3 namespaces (VIN 7x4, CAN 8x5 com obstáculos XX e símbolos E, T, C, L, e GEN).

---

## 1. Objetivos
- Renderizar na CLI tabuleiros em ASCII formatado, suportando:
  - Células ativas com seus respectivos símbolos geométricos (`E`, `T`, `C`, `L`).
  - Células de obstáculo fixo representadas com destaque (`XX` ou `██`).
  - Suporte ao comando `arapuca board` adaptado aos namespaces canônico (`CAN`), vintage (`VIN`) ou genoma (`GEN`).
  - Renderização de soluções com preenchimento das peças sobre a topologia com obstáculos.

## 2. Requisitos e Critérios de Aceite
1. Função de renderização modular em `arapuca-cli` (ou módulo compartilhado de renderização).
2. Obstáculos do modo CAN `(0,0), (0,7), (1,2), (2,4), (2,5), (2,7), (3,6), (4,0)` claramente identificados como `XX` (ou bloco sólido `██`).
3. Símbolos exibidos de forma limpa e alinhada por linhas e colunas.
4. Teste de integração cobrindo a renderização visual do modo canônico e vintage.
