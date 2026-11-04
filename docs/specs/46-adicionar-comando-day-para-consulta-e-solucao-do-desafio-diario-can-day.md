# Especificação Técnica — Ticket #46

**Título:** feat(cli): adicionar comando day para consulta e solução do desafio diário CAN#DAY  
**Status:** Em Implementação  
**Ticket:** #46  
**Contexto:** Subcomando CLI `arapuca day` para consulta, renderização e resolução direta do desafio diário global `CAN#DAY` (calculado de forma determinística a partir de dias desde a época unix).

---

## 1. Objetivos
- Adicionar `arapuca day` com opções:
  - `--date <YYYY-MM-DD>` (opcional, default: data atual UTC).
  - `--render` para exibir o tabuleiro formatado.
  - `--solve` para resolver e exibir o plano de montagem das peças.
  - `--format <plain|json>` para saída estruturada ou humana.

## 2. Critérios de Aceite
1. Subcomando `day` integrado à CLI.
2. Integração com a função `arapuca_core::namespaces::can::get_daily_challenge`.
3. Teste automatizado validando a execução do comando com `--format json`.
