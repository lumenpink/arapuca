# Spec: Implementar Atalho CAN#DAY para Desafio Diário Global

- **Ticket:** #33
- **Status:** Em Especificação
- **Autor:** Antigravity / GOST DD-TDD

---

## 1. Contexto e Motivação

O modo canônico `CAN` inclui o atalho dinâmico `CAN#DAY` (Desafio Diário Global).
O objetivo é fornecer uma seleção determinística diária de quebra-cabeça do catálogo `CAN` baseada na data UTC global (`YYYY-MM-DD`), garantindo que todas as jogadoras e instâncias do Arapuca 2.0 no mundo enfrentem o mesmo desafio no mesmo dia, sem necessidade de servidor central ou coordenação dinâmica.

## 2. Requisitos Técnicos

1. **Mapeamento Determinístico por Data:**
   - Função de hash/embaralhamento pseudo-aleatório criptográfico ou determinístico (utilizando FNV-1a ou Feistel) sobre a data `YYYY-MM-DD` ou dia juliano/dias desde a época Unix.
   - Seleção do índice dentro da faixa viável do catálogo `1..=total_can_puzzles`.
2. **Resolução de Identificadores:**
   - Reconhecimento de `CAN#DAY` como alias para a data atual (UTC).
   - Suporte a `CAN#DAY:YYYY-MM-DD` para reprodução determinística de desafios de dias passados ou futuros.
3. **API Funcional:**
   - `resolve_can_day(date_str: &str, total_puzzles: usize) -> Result<usize, CanDayError>`
   - `days_since_epoch(year: i32, month: u32, day: u32) -> i64`
   - `can_day_id_from_date(year: i32, month: u32, day: u32, total_puzzles: usize) -> usize`
   - Compatível com `no_std` (cálculo de calendário gregoriano puramente aritmético).
