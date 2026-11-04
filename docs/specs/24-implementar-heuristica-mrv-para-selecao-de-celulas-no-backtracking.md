# Spec: Implementar Heurística MRV para Seleção de Células no Backtracking

- **Ticket:** #24
- **Status:** Concluído e Validado (Fase 9 - Aprovado)
- **Autor:** Antigravity / GOST DD-TDD

---

## 1. Contexto e Motivação

No algoritmo clássico de *Exact Cover* (como no Arapuca 1.0), a escolha da próxima célula livre para expansão utilizava uma ordem estática fixa (`(!board_mask).trailing_zeros()`).
Embora funcional para tabuleiros pequenos e peças simples, essa estratégia é cega para gargalos espaciais remotos: se uma célula distante ficar impossibilitada de ser preenchida pelas peças remanescentes na mão ($\text{deg}(c) = 0$), a ordem estática continua ramificando inutilmente milhares de nós nas células anteriores antes de descobrir o beco sem saída.

## 2. Princípio da Heurística MRV (*Minimum Remaining Values*)

A cada passo de recursão no backtracking:
1. Inspecionam-se todas as células livres pertencentes ao tabuleiro útil:
   $$c \in \text{playable\_mask} \setminus \text{board\_mask}$$
2. Para cada célula livre $c$, calcula-se o grau de liberdade $\text{deg}(c)$, que é o número de colocações válidas (máscaras de peças disponíveis) que cobrem a célula $c$ e não colidem com o tabuleiro ocupado.
3. **Poda Imediata (Fail-Fast):** Se existir qualquer célula livre com $\text{deg}(c) = 0$, o ramo é um beco sem saída estrito. Poda-se a busca imediatamente (`return`).
4. **Seleção Ótima:** Escolhe-se a célula $c^*$ com menor grau de liberdade estritamente positivo:
   $$c^* = \arg\min_c \{ \text{deg}(c) \mid \text{deg}(c) > 0 \}$$
5. A ramificação naquele nó expande exclusivamente sobre as colocações válidas que cobrem $c^*$, minimizando o fator de ramificação da árvore de Knuth.

## 3. Estruturas e Contrato da API

- `MrvChoice`:
  - `AllCovered`: Tabuleiro completo (solução encontrada).
  - `DeadEnd(usize)`: Célula livre sem nenhuma colocação possível (poda imediata).
  - `Cell { cell_idx: usize, candidate_count: usize }`: Célula com menor número de candidatos.
- Função `select_mrv_cell(empty_mask: u64, active_piece_masks: &[&[u64]]) -> MrvChoice`.
- Integração no solucionador exato guiado por MRV.
