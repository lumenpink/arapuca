# Spec: Contabilizar Nós de Árvore Ponderados por Profundidade

- **Ticket:** #27
- **Status:** Concluído e Validado (Fase 9 - Aprovado)
- **Autor:** Antigravity / GOST DD-TDD

---

## 1. Contexto e Motivação

Na versão preliminar do Arapuca 1.0, o índice de ciladas contava apenas falhas estáticas na profundidade $K-1$ e $K-2$.
Para o Arapuca 2.0, a régua analítica contínua de dificuldade exige o custo ponderado real da árvore de busca de Knuth ($W_{\text{nodes}}$), onde podas profundas penalizam mais a cognição humana do que podas superficiais, somadas aos becos sem saída terminais $F_1$ em profundidade $K-1$.

## 2. Fórmulas Matemáticas

1. **Custo Ponderado da Árvore ($W_{\text{nodes}}$):**
   A cada poda ou falha em que uma ramificação não consegue prosseguir na profundidade $d \in [1, K]$:
   $$W_{\text{nodes}} = \sum_{\text{falhas}} d^2$$
2. **Becos Sem Saída Terminais ($F_1$):**
   Falhas onde exatamente $K-1$ peças foram encaixadas com sucesso, mas a última peça restante não encontra colocação válida ($d = K-1$).

## 3. Estruturas e API

- `SearchMetrics`:
  - `solutions: usize`
  - `weighted_nodes: u64`
  - `terminal_dead_ends: usize`
  - `record_failure(&mut self, depth: usize, total_pieces: usize)`
  - `record_solution(&mut self)`
