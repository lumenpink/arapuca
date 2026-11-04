# Especificação Técnica — Ticket #12
## feat(core): expandir bitboard do tabuleiro para u64 suportando celulas cegas B

### 1. Contexto e Motivação
Na especificação do Arapuca 2.0 (Seção 3), os tabuleiros podem variar de dimensões até 50 células (ex.: $8 \times 5 = 40$ no modo `CAN`, $7 \times 4 = 28$ no modo `VIN`, ou até $10 \times 5 = 50$ em genomas procedurais `GEN`). A representação legada de bitboard baseada em `u32` (limitada a 32 bits) é insuficiente e incapaz de representar células cegas (obstáculos fixos $B$).

É necessário expandir os bitboards do tabuleiro para `u64`, definindo a topologia paramétrica com suporte a células cegas $B$, densidade de obstáculos $\rho_B = B / (W \cdot H)$, invariantes de divisibilidade modular e validação do Teorema de Klarner para retângulos maciços ($B = 0$).

### 2. Definição Estrutural
1. **Estrutura `BoardTopology`:**
   - Campos: `width: u8`, `height: u8`, `blind_mask: u64`.
   - Limites de escala: $W \cdot H \le 64$ (com suporte ótimo a $N \le 50$), $\min(W, H) \ge 1$.
   - Bitboards:
     - `full_mask() -> u64`: $(1 \ll (W \cdot H)) - 1$.
     - `blind_mask() -> u64`: bit 1 na célula cega.
     - `playable_mask() -> u64`: `full_mask & !blind_mask`.
   - Métricas:
     - $N = W \cdot H$ (`total_cells()`).
     - $B = \text{popcount}(\text{blind\_mask})$ (`blind_count()`).
     - $C = N - B$ (`playable_count()`).
     - $\rho_B = B / N$ (`obstacle_density()`).
2. **Regras de Validação:**
   - **Densidade Áurea:** Quando $B > 0$, $0.15 \le \rho_B \le 0.25$ (tolerância opcional configurável para $B=0$).
   - **Divisibilidade Modular:** $(W \cdot H - B) \equiv 0 \pmod{\gcd(S)}$.
   - **Teorema de Klarner ($B = 0$ para Tetraminós $s=4$):**
     Se $B = 0$ e $s=4$, exige $\min(W, H) \ge 4$ e $(W \cdot H) \equiv 0 \pmod 4$.

### 3. Critérios de Aceite
- `BoardTopology` implementado com bitboards `u64`, conversões $(r, c) \leftrightarrow \text{index}$ e máscaras jogáveis.
- Validação de densidade de obstáculos $\rho_B$ e cálculo de células úteis $C$.
- Verificação do Teorema de Klarner para retângulos maciços sem obstáculos.
- Compatibilidade retroativa com constantes e funções do tabuleiro vintage 7x4.

### 4. Laudo de Resolução (Fase 9)
- **Status:** Concluído com sucesso.
- **Implementações:** `BoardTopology` criado com bitboard `u64`, validações de densidade $\rho_B$, divisibilidade modular e Teorema de Klarner.
- **Validações:** Suíte `tests/topology_test.rs` executada com sucesso; testes de compatibilidade de catálogo e tabuleiro passando; clippy e formatação 100% limpos.

