# Spec: Implementar Quebra de Simetria de Clones Lexicográfica

- **Ticket:** #25
- **Status:** Concluído e Validado (Fase 9 - Aprovado)
- **Autor:** Antigravity / GOST DD-TDD

---

## 1. Contexto e Motivação

No modo `VIN` (Vintage / Clássico) e em modos procedurais com repetição de peças na mão, o acervo pode conter múltiplas peças fisicamente e funcionalmente idênticas (ex.: 4 dominós `A`, 3 dominós `B`).

Sem tratamento específico, se uma mão possui $m$ peças idênticas de um tipo, o algoritmo de *Exact Cover* explora as $m!$ permutações redundantes dessas peças nos mesmos conjuntos de células, gerando explosão combinatória na árvore de busca e contagens de soluções duplicadas que distorcem o cálculo da dificuldade.

## 2. Restrição Lexicográfica Canônica

Se duas peças na mão $i < j$ pertencem ao mesmo grupo de clones (possuem o mesmo acervo de máscaras válidas $M_i = M_j$):
Imposta a restrição de ordenação lexicográfica estrita baseada na célula âncora (bit mais baixo) ocupada por cada peça:
$$\text{trailing\_zeros}(\text{mask}_i) < \text{trailing\_zeros}(\text{mask}_j)$$

Essa regra garante que:
1. Das $m!$ permutações de atribuição das posições às peças clone, exatamente 1 representante canônico é explorado.
2. Nenhuma solução fisicamente distinta é perdida.
3. Todas as ramificações redundantes são podadas no momento da colocação da peça.

## 3. Estruturas e API

- `CloneSymmetryBreaker`:
  - `from_piece_masks(piece_masks: &[&[u64]]) -> Self`
  - `is_valid_placement(&self, piece_idx: usize, mask: u64, placed_masks: &[Option<u64>]) -> bool`
  - `clone_groups(&self) -> &[Vec<usize>]`
