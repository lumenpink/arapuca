# Spec: Implementar Worker Assíncrono Não-Bloqueante para Busca e Monte Carlo

- **Ticket:** #42
- **Status:** Em Especificação
- **Autor:** Antigravity / GOST DD-TDD

---

## 1. Contexto e Motivação

Conforme a Seção 6.4 de `SPEC.md`, a classificação da hostilidade de um universo no modo `GEN` e a avaliação de catálogos devem ocorrer sem bloquear a thread principal da interface web:
- Uma amostragem determinística de Monte Carlo sob uma semente procedural ($N_{\text{sample}} = 200$, com tempo de execução $< 20\text{ ms}$) avalia a taxa de viabilidade $D_v$ e a mediana amostral $\widetilde{S_M}$.
- Classifica o universo em `Classe A, B, C, S`.
- Expõe funções prontas para Web Workers através de `wasm-bindgen`.

## 2. Requisitos Técnicos

1. **Bindings WASM de Monte Carlo:**
   - `evaluate_genome_monte_carlo(seed: u64, sample_size: usize) -> Result<String, String>`:
     Retorna JSON com `viability_rate`, `unique_solution_rate`, `median_evil_score` e `genome_class` (`A`, `B`, `C` ou `S`).
   - `classify_genome_from_metrics(viability_rate: f64, unique_rate: f64, median_sm: f64) -> String`.
2. **Resolução de Identificadores Universal:**
   - `resolve_challenge_identifier(identifier: &str) -> Result<String, String>`:
     Resolve atalhos `CAN#DAY`, `CAN#DAY:YYYY-MM-DD`, `VIN#{:03}` e `GEN-...`.
