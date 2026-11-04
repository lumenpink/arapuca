# Especificação Técnica — Ticket #21
## feat(lut): implementar decodificador mixed-radix entre hash de universo e sementes

### 1. Contexto e Motivação
Na arquitetura do multiverso procedual do Arapuca 2.0 (Seção 5.3), após aplicar a rede Feistel ao hash de entrada para obter o valor permutado $Y = \text{Feistel}_{\Omega}(X)$, o sistema decompõe $Y$ nos parâmetros fundamentais que definem univocamente o universo de jogo:
1. Índice da máscara canônica na *Rainbow Table* (`topology_index` $\in [0, N_{\text{topo}} - 1]$).
2. Semente canônica do gerador de símbolos do tabuleiro (`symbol_seed`).
3. Semente canônica do gerador do acervo de peças físicas (`piece_seed`).
4. Flags de filtros morfológicos de simetria (`filter_flags` $\in [0, 7]$).

Essa decomposição utiliza um sistema numérico misto (*mixed-radix* positional numeral system), garantindo bijeção estrita, sem sobreposições e sem desperdício de espaço combinatório.

### 2. Definição Estrutural
1. **Estrutura `UniverseParams`:**
   - `topology_index: usize`
   - `symbol_seed: u32`
   - `piece_seed: u32`
   - `filter_flags: u8`
2. **Estrutura `MixedRadixCodec`:**
   - Bases: $(B_{\text{topo}}, B_{\text{sym}}, B_{\text{piece}}, B_{\text{filter}})$.
   - $\Omega = \prod_{i} B_i$.
   - `pub fn encode(&self, params: &UniverseParams) -> u64`
   - `pub fn decode(&self, y: u64) -> UniverseParams`
   - Invariante: $\text{decode}(\text{encode}(P)) = P$ e $\text{encode}(\text{decode}(Y)) = Y$.
3. **Pipeline Completo `UniverseCodec`:**
   - Combina `FeistelPermutation` e `MixedRadixCodec`:
     - $X \leftrightarrow Y \leftrightarrow \text{UniverseParams}$.

### 3. Critérios de Aceite
- Decomposição e recomposição mixed-radix determinísticas e sem perdas.
- Integração harmoniosa com o tamanho de domínio $\Omega$ da rede Feistel.
- Testes unitários com roundtrip de parâmetros e integridade de limites.

### 4. Laudo de Resolução (Fase 9)
- **Status:** Concluído com sucesso.
- **Implementações:** `UniverseParams`, `MixedRadixCodec` e `UniverseCodec` implementados para mapeamento bijetivo entre hash, rede Feistel e parâmetros posicionais mistos.
- **Validações:** Suíte `tests/mixed_radix_test.rs` executada com 100% de sucesso cobrindo roundtrip de parâmetros e reversibilidade com Feistel; clippy e formatação aprovados.

