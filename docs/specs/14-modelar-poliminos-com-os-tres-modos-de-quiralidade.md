# Especificação Técnica — Ticket #14
## feat(core): modelar poliminos com os tres modos de quiralidade

### 1. Contexto e Motivação
Na física de quebra-cabeças com poliminós ladrilháveis sobre grade com símbolos, as peças podem ser manuseadas no plano ($SO(2)$) ou tridimensionalmente viradas do avesso ($O(2)$ com reflexão axial).

A especificação do Arapuca 2.0 (Seção 4.2) define formalmente três modos de quiralidade:
- **Modo 0 (Monoface):** A peça opera estritamente no plano com 4 rotações possíveis ($0^\circ, 90^\circ, 180^\circ, 270^\circ$). Não pode ser invertida (padrão do catálogo histórico `VIN`).
- **Modo 1 (Dupla-Face Espelhada):** A inversão espacial no eixo Y $((r, c) \mapsto (r, -c))$ é permitida, mantendo os símbolos idênticos nas coordenadas refletidas correspondentes.
- **Modo 2 (Dupla-Face Independente / Genoma Duplo — Padrão `CAN`):** A inversão espacial reflete a geometria da peça e substitui o vetor de símbolos $\vec{\sigma}_A$ por um vetor independente $\vec{\sigma}_B \neq \vec{\sigma}_A$.

### 2. Definição Estrutural
1. **Enum `ChiralityMode`:**
   - Variantes: `Mode0Monoface`, `Mode1Mirrored`, `Mode2Independent`.
2. **Enum `PieceFace`:**
   - Variantes: `FaceA`, `FaceB`.
3. **Estrutura `PolyominoPiece`:**
   - `id: String`
   - `coords: Vec<(i8, i8)>` (normalizadas)
   - `symbols_a: Vec<Symbol>`
   - `symbols_b: Option<Vec<Symbol>>`
   - `chirality: ChiralityMode`
   - Métodos:
     - `new(id, coords, symbols_a, symbols_b, chirality) -> Result<Self, ...>`
     - `orientations(&self) -> Vec<PieceOrientation>`
     - `size(&self) -> usize`
     - `symbol_counts(&self, face: PieceFace) -> SymbolCounts`
4. **Transformações Rígidas:**
   - Rotação $90^\circ$ no sentido horário: $(r, c) \mapsto (c, -r)$, seguido de translação canônica para normalizar $\min(r)=0, \min(c)=0$.
   - Reflexão no eixo Y: $(r, c) \mapsto (r, -c)$, seguido de translação canônica.
   - Deduplicação de orientações geometricamente equivalentes mantendo preservação dos símbolos de cada célula.

### 3. Critérios de Aceite
- Suporte aos 3 modos de quiralidade.
- Geração correta de orientações únicas no Modo 0 (até 4), Modo 1 e Modo 2 (até 8).
- Preservação da correspondência espacial símbolo-célula após rotações e reflexões.
- Testes unitários validando quiralidade, reflexão e símbolos independentes.

### 4. Laudo de Resolução (Fase 9)
- **Status:** Concluído com sucesso.
- **Implementações:** `ChiralityMode`, `PieceFace`, `PieceOrientation` e `PolyominoPiece` implementados com reflexão axial e rotações planas com deduplicação geométrica.
- **Validações:** Suíte `tests/polyomino_test.rs` executada com aprovação total em Modo 0, 1 e 2; deduplicação de tetrôminos simétricos validada; linters e suítes anteriores 100% íntegros.

