# Especificação Técnica — Ticket #13
## feat(core): validar conectividade simples beta_0 e paridade de xadrez do grid

### 1. Contexto e Motivação
Na especificação do Arapuca 2.0 (Seção 3.3), as máscaras de obstáculos do tabuleiro só são admissíveis se respeitarem duas propriedades fundamentais da topologia e combinatória de cobertura:
1. **Conectividade Simples Ortogonal ($\beta_0(G \setminus B) = 1$):** As células jogáveis devem formar exatamente uma componente conexa conexa por vizinhança von Neumann (4-vizinhos).
2. **Invariante de Paridade Bipartida (Coloração de Xadrez):**
   Colorindo as células em preto e branco conforme $(r + c) \pmod 2 \in \{0, 1\}$, a diferença $\Delta_{\text{grid}} = |C_{\text{preto}} - C_{\text{branco}}|$ deve ser compatível com as peças da mão.
   Peças retangulares e balanceadas (`I2`, `I4`, `O4`, `L4`, `Z4`) possuem $\Delta_p = 0$. Peças assimétricas no grid bipartido como o tetraminó `T4` possuem $\Delta_{T4} = \pm 2$.
   Logo:
   - Se todas as peças possuírem $\Delta_p = 0$, exige-se $\Delta_{\text{grid}} = 0$.
   - Mais geralmente, para tetraminós com $n_{T4}$ peças `T4`: $\Delta_{\text{grid}} \le 2 \cdot n_{T4}$ e $\Delta_{\text{grid}} \equiv 2 \cdot n_{T4} \pmod 4$. Em retângulos maciços ($\Delta_{\text{grid}} = 0$), $n_{T4}$ deve ser par.

### 2. Definição Estrutural
1. **Algoritmo de Conectividade $\beta_0$:**
   - Implementar método `is_simply_connected(&self) -> bool` em `BoardTopology`.
   - Utilizar flood fill sobre o bitboard de 64 bits a partir da primeira célula jogável (usando `trailing_zeros`).
   - Se a máscara alcançada pelo flood fill igualar exatamente `self.playable_mask()`, então $\beta_0 = 1$. Se for menor ou se houver ilhas desconexas, $\beta_0 > 1$.
2. **Cálculo da Paridade Bipartida:**
   - Métodos em `BoardTopology`:
     - `black_cells_count(&self) -> usize`
     - `white_cells_count(&self) -> usize`
     - `bipartite_delta(&self) -> usize`: $|C_{\text{preto}} - C_{\text{branco}}|$.
     - `satisfies_bipartite_parity(&self, t4_count: usize) -> bool`.

### 3. Critérios de Aceite
- `is_simply_connected()` detecta com precisão grades desconexas ($\beta_0 \ge 2$) e conexas ($\beta_0 = 1$).
- `bipartite_delta()` calcula corretamente a disparidade de xadrez do grid jogável.
- `satisfies_bipartite_parity()` valida a restrição de paridade e número de peças T4.
- Testes cobrindo tabuleiros conexos, desconexos e verificação de paridade de xadrez.

### 4. Laudo de Resolução (Fase 9)
- **Status:** Concluído com sucesso.
- **Implementações:** `is_simply_connected`, `connected_components`, `bipartite_delta` e `satisfies_bipartite_parity` implementados em `BoardTopology`.
- **Validações:** Suíte `tests/connectivity_parity_test.rs` executada com 100% de sucesso cobrindo anéis, cortes, ilhas e invariantes de paridade com peças T4; linters e testes legados aprovados.

