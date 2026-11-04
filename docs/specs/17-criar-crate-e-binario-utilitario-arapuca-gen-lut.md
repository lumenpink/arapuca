# Especificação Técnica — Ticket #17
## feat(lut): criar crate e binario utilitario arapuca-gen-lut

### 1. Contexto e Motivação
Na arquitetura do Arapuca 2.0 (Seção 5.2), o motor opera com **zero alocação dinâmica em servidor** e recuperação determinística em $O(1)$ de topologias válidas. Para gerar a tabela canônica offline (*Rainbow Table*) contendo máscaras de obstáculos válidas e canônicas, é necessário um crate utilitário auxiliar no workspace: `arapuca-gen-lut`.

Este crate é um utilitário de mineração e build offline que:
1. Faz parte do workspace Cargo (`crates/arapuca-gen-lut`).
2. Depende de `arapuca-core` para reaproveitar `BoardTopology`, conectividade simples e paridade bipartida.
3. Fornece uma CLI/binário (`arapuca-gen-lut`) com comandos para varredura combinatória de matrizes $(W, H, B)$, filtragem e serialização de saída.

### 2. Definição Estrutural
1. **Estrutura do Crate (`crates/arapuca-gen-lut`):**
   - `Cargo.toml`: pacote `arapuca-gen-lut` com dependências de `arapuca-core`, `clap` (derive), `serde`, `serde_json`.
   - `src/main.rs`: CLI utilitária com comandos:
     - `generate`: gera máscaras válidas para dimensões $(W, H, B)$ especificadas.
     - `stats`: exibe estatísticas do espaço combinatório.
   - `src/lib.rs`: biblioteca interna com geradores combinatórios de subconjuntos de bits $\binom{N}{B}$.
2. **Algoritmo Combinatório:**
   - Enumeração de combinações de $B$ bits ativos em $N = W \cdot H$ posições (`Gosper's Hack` ou gerador combinatório lexicográfico).
   - Filtragem inicial de topologias candidatas.

### 3. Critérios de Aceite
- Crate `arapuca-gen-lut` criado e adicionado aos `members` do workspace no `Cargo.toml` raiz.
- Binário executável via `cargo run -p arapuca-gen-lut`.
- Funções de enumeração combinatória testadas com valores de $\binom{N}{B}$.
- Compilação limpa no workspace e suíte de testes passando.

### 4. Laudo de Resolução (Fase 9)
- **Status:** Concluído com sucesso.
- **Implementações:** Crate `arapuca-gen-lut` criado no workspace com lib exportando `comb_bits` (Gosper's hack) e binário CLI com subcomando `scan`.
- **Validações:** Suíte `tests/comb_test.rs` executada com 100% de sucesso; binário testado; cargo fmt e clippy sem warnings.

