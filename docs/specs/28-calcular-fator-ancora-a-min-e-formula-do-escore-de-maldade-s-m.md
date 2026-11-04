# Spec: Calcular Fator Âncora A_min e Fórmula do Escore de Maldade S_M

- **Ticket:** #28
- **Status:** Concluído e Validado (Fase 9 - Aprovado)
- **Autor:** Antigravity / GOST DD-TDD

---

## 1. Contexto e Motivação

No Arapuca 2.0, a régua unificada e contínua de dificuldade matemática é o **Escore de Maldade ($S_M$)**.
Ele sintetiza:
1. O esforço computacional ponderado da árvore de backtrack ($W_{\text{nodes}}$).
2. A penalidade tática por frustração cognitiva terminal ($25 \times F_1$).
3. A densidade de soluções ($N_{\text{sol}}^{0,75}$ no denominador).
4. O fator de liberdade inicial da mão no tabuleiro vazio ($\ln(A_{\min} + 1)$).

## 2. Fórmulas Matemáticas

1. **Fator Âncora ($A_{\min}$):**
   $$A_{\min} = \min_{p \in [0, K-1]} |M_p|$$
   onde $|M_p|$ é o número de colocações válidas da peça $p$ no tabuleiro vazio. Se uma peça possui pouquíssimas colocações possíveis (ex.: $A_{\min} = 1$ ou $2$), ela funciona como "âncora" natural para o jogador, facilitando a dedução humana.

2. **Fórmula Analítica de $S_M$:**
   Para todo desafio solúvel ($N_{\text{sol}} \ge 1$):
   $$S_M = \left( \frac{W_{\text{nodes}} + 25 \cdot F_1}{N_{\text{sol}}^{0,75}} \right) \times \ln(A_{\min} + 1)$$
   Se $N_{\text{sol}} = 0$, $S_M = 0.0$.

## 3. Estruturas e API

- `calculate_anchor_min(counts: &[usize]) -> usize`
- `calculate_evil_score(w_nodes: u64, f_1: usize, n_sol: usize, anchor_min: usize) -> f64`
- Método `evil_score(&self, anchor_min: usize) -> f64` em `SearchMetrics`.
