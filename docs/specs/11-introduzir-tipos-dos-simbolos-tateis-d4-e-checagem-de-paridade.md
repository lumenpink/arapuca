# Especificação Técnica — Ticket #11
## feat(core): introduzir tipos dos simbolos tateis D4 e checagem de paridade

### 1. Contexto e Motivação
Na arquitetura do Arapuca 2.0, os símbolos presentes no tabuleiro e nas peças físicas foram formalizados em torno da simetria puntual diédrica $D_4$ (invariância estrita sob rotações ortogonais de $90^\circ$ e reflexões axiais), garantindo que a identificação tátil e o acoplamento mecânico independam da orientação espacial da célula.

O catálogo oficial de símbolos é composto por:
- `E` — Estrela de 4 pontas (diagonais em $45^\circ$, glifo '✦' ou '★')
- `T` — Trevo de 4 folhas (ortogonal em $0^\circ/90^\circ$, glifo '✤' ou '♣')
- `C` — Círculo maciço (curvatura constante centralizada, glifo '●')
- `L` — Losango / Quadrado reto (exclusivo para universos $K_{\text{sym}} = 4$, glifo '◆')

Para manter compatibilidade reversa com o namespace `VIN` (modo vintage), a representação deve mapear transparentemente os caracteres legados (`b` -> `C`, `c` -> `T`, `q` -> `E` ou mapeamentos clássicos).

### 2. Definição Estrutural
1. **Enum `Symbol` / `TactileSymbol`:**
   - Variantes: `Star` (`E`), `Clover` (`T`), `Circle` (`C`), `Diamond` (`L`).
   - Implementa: `Copy`, `Clone`, `Debug`, `PartialEq`, `Eq`, `Hash`, `Serialize`, `Deserialize`.
   - Métodos: `to_char()`, `from_char()`, `to_glyph()`, `has_d4_symmetry() -> bool` (sempre `true`).
2. **Vetor de Símbolos (`SymbolCounts`):**
   - Estrutura compacta `[u8; 4]` para contagem de $(n_E, n_T, n_C, n_L)$.
   - Operações: adição de vetores (`Add`, `AddAssign`), subtração (`Sub`), verificação de compatibilidade.
3. **Checagem de Paridade / Conservação:**
   - Invariante de conservação estrita: para qualquer conjunto de $K$ faces de peças posicionadas sobre um tabuleiro com contagem de símbolos $\vec{\sigma}_{\text{board}}$, deve valer:
     $$\sum_{i=1}^K \vec{\sigma}(P_i, \text{face}_i) = \vec{\sigma}_{\text{board}}$$
   - Rejeição em $O(1)$ de qualquer subconjunto ou atribuição de face cuja soma vetorial não iguale exatamente a demanda do tabuleiro.

### 3. Critérios de Aceite
- Símbolos `E, T, C, L` modelados com conversão bidirecional sem perda de precisão.
- `SymbolCounts` implementado com suporte a soma vetorial, igualdade e conferência de conservação estrita.
- Testes unitários cobrindo invariantes $D_4$, parsing ASCII/caracteres, aritmética de contagem e rejeição de incompatibilidade de paridade.

### 4. Laudo de Resolução (Fase 9)
- **Status:** Concluído com sucesso.
- **Implementações:** `Symbol` e `SymbolCounts` criados e integrados à lib do `arapuca-core`.
- **Validações:** Suíte `tests/symbol_test.rs` executada com 100% de aprovação e sem regressões nas suítes legadas.

