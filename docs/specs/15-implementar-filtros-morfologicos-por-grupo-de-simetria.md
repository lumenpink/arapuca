# Especificação Técnica — Ticket #15
## feat(core): implementar filtros morfologicos por grupo de simetria

### 1. Contexto e Motivação
Na especificação do Arapuca 2.0 (Seção 4.1), para controlar a complexidade tática e a estética geométrica dos quebra-cabeças procedurais gerados, o genoma expõe três filtros morfológicos independentes fundamentados no grupo de simetria pontual de cada poliminó:

1. **`exclude_straight`:**
   - Remove formas unidimensionais retas ($1 \times s$ para $s \ge 3$, ex: `I3`, `I4`, `I5`).
   - Preserva dominós (`I2`).
   - Efeito: força todas as peças maiores a possuírem cantos/curvas.
2. **`exclude_isotropic`:**
   - Remove formas com simetria pontual diédrica completa $D_4$ ($N_{D_4} = 1$, ex: `O4` Quadrado 2x2, `X5` Cruz 3x3).
   - Efeito: elimina peças perfeitamente simétricas sob qualquer reflexão ou rotação.
3. **`strict_chiral`:**
   - Exige que o poliminó seja estritamente quiral em 2D (grupo $C_1$ ou $C_2$, sem eixos de reflexão).
   - Remove formas aquirais com simetria reflexiva ($D_1, D_2, D_4$).
   - Para tetraminós ($s=4$): remove `I4`, `O4`, `T4`, mantendo apenas `L4` e `Z4`.
   - Efeito: 100% das peças da caixa mudam de forma física quando viradas no tabuleiro.

### 2. Definição Estrutural
1. **Estrutura `SymmetryFilters`:**
   - Campos: `exclude_straight: bool`, `exclude_isotropic: bool`, `strict_chiral: bool`.
   - Construtores: `none()`, `new(exclude_straight, exclude_isotropic, strict_chiral)`.
2. **Classificação Algébrica de Coordenadas:**
   - `fn is_straight(coords: &[(i8, i8)]) -> bool`
   - `fn is_isotropic(coords: &[(i8, i8)]) -> bool`
   - `fn is_chiral(coords: &[(i8, i8)]) -> bool`
   - `fn is_achiral(coords: &[(i8, i8)]) -> bool`
   - `fn allows(&self, coords: &[(i8, i8)]) -> bool`

### 3. Critérios de Aceite
- Classificação correta de poliminós retos ($1 \times s$ para $s \ge 3$), isotrópicos ($D_4$) e quirais/aquirais.
- Filtragem fiel de tetraminós (`I4`, `O4`, `T4`, `L4`, `Z4`) conforme a tabela da Seção 4.1.
- Testes unitários com todos os tetraminós livres.

### 4. Laudo de Resolução (Fase 9)
- **Status:** Concluído com sucesso.
- **Implementações:** Módulo `symmetry` com classificadores `is_straight`, `is_isotropic`, `is_chiral` e struct `SymmetryFilters` implementados.
- **Validações:** Suíte `tests/symmetry_test.rs` executada com 100% de sucesso cobrindo I2, I4, O4, T4, L4, Z4; conformidade em linters e testes legados.

