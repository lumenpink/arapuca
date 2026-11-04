# Spec: Implementar Particionamento Percentilar P00 a P100 e Troféu de 1%

- **Ticket:** #29
- **Status:** Concluído e Validado (Fase 9 - Aprovado)
- **Autor:** Antigravity / GOST DD-TDD

---

## 1. Contexto e Motivação

Com o cálculo contínuo do Escore de Maldade ($S_M$), os desafios solúveis de qualquer catálogo (seja `VIN`, `CAN` ou `GEN`) podem ser ordenados em escala estritamente monotônica crescente.
Para a experiência do usuário e categorização comercial, esse espectro contínuo é particionado em 5 níveis através de fatiamento percentilar ($P_{00}$ a $P_{100}$).

## 2. Fatias Percentilares

Para um conjunto de $N$ desafios solúveis ordenados por $S_M$ crescente, com índice de rank $r \in [0, N-1]$ e percentil relativo $p = \frac{r}{N}$:

| Nível | Título Comercial | Intervalo | Proporção |
| :---: | :--- | :---: | :---: |
| **1** | **Passeio no Parque** | $p \in [0.00, 0.25)$ | $25\%$ |
| **2** | **Na Maciota** | $p \in [0.25, 0.60)$ | $35\%$ |
| **3** | **Fora da Curva** | $p \in [0.60, 0.85)$ | $25\%$ |
| **4** | **Gênio** | $p \in [0.85, 0.99)$ | $14\%$ |
| **5** | **Quase Impossível** | $p \in [0.99, 1.00]$ | Top $1\%$ |

*Nota:* O nível 5 ("Troféu de 1%") é intencionalmente restrito ao topo 1% da distribuição ($p \ge 0.99$), garantindo raridade e valor de conquista.

## 3. Estruturas e API

- `classify_by_percentile(rank: usize, total: usize) -> Difficulty`
- `assign_percentile_difficulties(evil_scores: &[f64]) -> Vec<Difficulty>`
