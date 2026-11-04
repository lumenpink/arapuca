# Spec: Aplicar Trava de Tamanho da Mão Cognitiva entre 6 e 12 Peças

- **Ticket:** #35
- **Status:** Em Especificação
- **Autor:** Antigravity / GOST DD-TDD

---

## 1. Contexto e Motivação

Para evitar explosão combinatória na árvore de busca (*Exact Cover*) e preservar a ergonomia cognitiva humana durante o jogo físico ou virtual, os modos modernos (`CAN` e `GEN`) exigem que o número de peças em jogo $K$ respeite rigorosamente o intervalo:
$$6 \le K \le 12$$

Exceção Histórica:
- No modo vintage `VIN`, a mão varia livremente conforme a partição histórica de 28 células ($K \in [7, 14]$).

Regra Geral (`CAN` e `GEN`):
- Todo desafio gerado ou subconjunto de inventário avaliado deve satisfazer $6 \le K \le 12$.
- No modo `CAN`, $K = 8$ peças tetraminós ($8 \times 4 = 32$), o que atende estritamente à restrição ($6 \le 8 \le 12$).
- No modo `GEN`, qualquer subconjunto que resulte em $K < 6$ ou $K > 12$ deve ser rejeitado pela validação de integridade do universo.

## 2. Requisitos Técnicos

1. **Constantes Canônicas:**
   - `MIN_HAND_SIZE: usize = 6;`
   - `MAX_HAND_SIZE: usize = 12;`
   - `VIN_MIN_HAND_SIZE: usize = 7;`
   - `VIN_MAX_HAND_SIZE: usize = 14;`
2. **Função de Validação:**
   - `validate_hand_size(k: usize, is_vintage: bool) -> Result<(), HandSizeError>`
   - `is_valid_hand_size(k: usize, is_vintage: bool) -> bool`
3. **Erros:**
   - `HandSizeError::TooSmall(usize)`
   - `HandSizeError::TooLarge(usize)`
