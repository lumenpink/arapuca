# Spec: Implementar Amostragem de Monte Carlo para Classificação A, B, C, S

- **Ticket:** #30
- **Status:** Concluído e Validado (Fase 9 - Aprovado)
- **Autor:** Antigravity / GOST DD-TDD

---

## 1. Contexto e Motivação

No modo procedural `GEN`, cada genoma define um universo combinatório potencialmente vasto (até $\approx 125.970$ subconjuntos de peças).
Para categorizar a hostilidade global do universo em tempo real sem bloquear a thread principal ou incorrer em varreduras exaustivas lentas, realiza-se uma **Amostragem Determinística de Monte Carlo** ($N_{\text{sample}} = 200$ amostras, avaliadas em $< 20\text{ ms}$).

## 2. Critérios de Classificação do Genoma

A classificação baseia-se na taxa de viabilidade $D_v = \frac{N_{\text{viáveis}}}{N_{\text{amostra}}}$, na taxa de soluções únicas $U = \frac{N_{\text{únicas}}}{N_{\text{viáveis}}}$ e na mediana dos escores de maldade $\widetilde{S_M}$:

- **Classe A (Harmônica):** $D_v \ge 35\%$. Amplo espaço de soluções e múltiplos caminhos.
- **Classe B (Estratégica):** $20\% \le D_v < 35\%$. Equilíbrio clássico e engajamento tático equilibrado.
- **Classe C (Labiríntica):** $8\% \le D_v < 20\%$ ou taxa de solução única $U > 60\%$. Ciladas frequentes.
- **Classe S (Maligna / Pesadelo):** $D_v < 8\%$ e $\widetilde{S_M}$ elevado. Gargalos severos e altíssima frustração.

## 3. Estruturas e API

- `GenomeClass`: variantes `ClassA`, `ClassB`, `ClassC`, `ClassS`.
- `classify_genome(viability_rate: f64, unique_sol_rate: f64, median_sm: f64) -> GenomeClass`.
- `MonteCarloSampleResult` e `evaluate_monte_carlo_sample(results: &[SearchMetrics], evil_scores: &[f64]) -> MonteCarloSampleResult`.
