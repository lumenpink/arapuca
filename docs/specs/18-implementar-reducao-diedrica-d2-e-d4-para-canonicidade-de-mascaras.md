# Especificação Técnica — Ticket #18
## feat(lut): implementar reducao diedrica D2 e D4 para canonicidade de mascaras

### 1. Contexto e Motivação
Na mineração da tabela estática de topologias (*Rainbow Table*, Seção 5.2), muitas máscaras de obstáculos geradas por força bruta combinatória $\binom{N}{B}$ são geometricamente equivalentes sob as simetrias espaciais do tabuleiro.

Para evitar redundância, desperdício de memória e garantir bijecao perfeita:
- Tabuleiros retangulares ($W \neq H$) são governados pelo grupo diédrico retangular $D_2$ (4 transformações isomórficas: identidade, reflexão horizontal, reflexão vertical e rotação de $180^\circ$).
- Tabuleiros quadrados ($W = H$) são governados pelo grupo diédrico $D_4$ (8 transformações: 4 rotações ortogonais e 4 reflexões).
- A redução canônica retém **exclusivamente o representante de menor valor numérico inteiro `u64`**:
  $$\text{canonical\_mask}(M) = \min_{\tau \in G} \tau(M)$$
- Uma máscara é dita canônica se e somente se $M = \text{canonical\_mask}(M)$.

### 2. Definição Estrutural
1. **Módulo de Redução Diédrica (`dihedral.rs` em `arapuca-gen-lut` ou `arapuca-core`):**
   - `fn transform_mask(mask: u64, width: usize, height: usize, f: impl Fn(usize, usize) -> (usize, usize)) -> u64`
   - `fn canonical_mask(mask: u64, width: usize, height: usize) -> u64`
   - `fn is_canonical_mask(mask: u64, width: usize, height: usize) -> bool`
   - `fn dihedral_orbit(mask: u64, width: usize, height: usize) -> Vec<u64>`
2. **Integração no Filtro de Mineração:**
   - Varredura de máscaras que combina:
     1. $M = \text{canonical\_mask}(M)$ (elimina 50% a 87.5% das máscaras isomórficas).
     2. $\beta_0(G \setminus B) = 1$ (conectividade simples).
     3. Invariante de paridade de xadrez bipartida.

### 3. Critérios de Aceite
- Redução $D_2$ correta em tabuleiros retangulares.
- Redução $D_4$ correta em tabuleiros quadrados.
- Retenção estrita do menor representante inteiro `u64`.
- Testes unitários com órbitas diédricas e canonicidade.

### 4. Laudo de Resolução (Fase 9)
- **Status:** Concluído com sucesso.
- **Implementações:** Módulo `dihedral` com `canonical_mask`, `is_canonical_mask` e `dihedral_orbit` implementados para grupos de simetria $D_2$ (retângulos) e $D_4$ (quadrados).
- **Validações:** Suíte `tests/dihedral_test.rs` executada com 100% de sucesso validando reflexões, rotações e canonicidade inteira u64; zero warnings em clippy e formatação limpa.

