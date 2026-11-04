# Especificação Técnica — Ticket #16
## feat(core): validar criterios de mineracao de pecas e permissividade de faces

### 1. Contexto e Motivação
Na especificação do Arapuca 2.0 (Seção 4.3), no Modo 2 (Dupla-Face Independente, padrão oficial `CAN`), uma peça física candidata só é admitida no acervo da caixa se atender rigorosamente a três critérios de permissividade e jogabilidade sobre o tabuleiro vazio:

1. **Ausência de Face Morta:**
   O número de encaixes válidos de 64 bits $V(P, \text{face})$ deve situar-se entre 1 e 6:
   $$1 \le V(P, A) \le 6 \quad \text{e} \quad 1 \le V(P, B) \le 6$$
   Evita tanto faces inúteis ($V=0$, sem encaixes possíveis) quanto hiper-permissivas ($V > 6$, que trivilizam o espaço de busca).
2. **Janela de Permissividade Total:**
   A soma combinada de opções de encaixe das duas faces deve satisfazer:
   $$3 \le V(P, A) + V(P, B) \le 9$$
3. **Assimetria de Identidade de Máscaras:**
   O conjunto ordenado de máscaras válidas da Face A não pode ser idêntico ao conjunto da Face B:
   $$\mathcal{M}(P, A) \neq \mathcal{M}(P, B)$$

### 2. Definição Estrutural
1. **Estrutura `PiecePermissiveness`:**
   - Campos: `valid_masks_a: Vec<u64>`, `valid_masks_b: Vec<u64>`.
   - Métodos:
     - `count_a(&self) -> usize`
     - `count_b(&self) -> usize`
     - `total_permissiveness(&self) -> usize`
     - `has_dead_face(&self) -> bool`
     - `is_valid_candidate(&self) -> bool`
2. **Cálculo de Máscaras Válidas:**
   - Função `compute_face_valid_masks`:
     Varre todas as orientações da face indicada, testando todas as translações $(r, c)$ no grid, conferindo correspondência de símbolos e o filtro de conectividade residual (sem componentes $R_i$ com $|R_i| < \min(S)$ ou $|R_i| \not\equiv 0 \pmod{\gcd(S)}$).

### 3. Critérios de Aceite
- Função de cálculo de máscaras válidas sobre bitboard `u64`.
- Verificação exata das 3 regras de mineração do Modo 2.
- Testes unitários com peças candidatas aceitas e rejeitadas.

### 4. Laudo de Resolução (Fase 9)
- **Status:** Concluído com sucesso.
- **Implementações:** `PiecePermissiveness`, `compute_face_valid_masks` e `evaluate_piece_candidate` implementados com poda por flood fill modular e validação das 3 regras do Modo 2.
- **Validações:** Suíte `tests/mining_test.rs` executada com 100% de sucesso validando ausência de face morta, janela de permissividade [3, 9] e assimetria de identidade; clippy e suítes anteriores 100% limpos.

