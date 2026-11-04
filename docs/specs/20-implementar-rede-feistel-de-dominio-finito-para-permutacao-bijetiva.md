# Especificação Técnica — Ticket #20
## feat(lut): implementar rede feistel de dominio finito para permutacao bijetiva

### 1. Contexto e Motivação
Na arquitetura do multiverso procedual do Arapuca 2.0 (Seção 5.3), a geração de quebra-cabeças e identificadores de universo exige um mapeamento bijetivo estrito entre inteiros sequenciais e chaves de universo:
- Zero colisões: dois hashes distintos nunca podem colidir no mesmo universo.
- Espalhamento/Avalanche: chaves sequenciais (`0001`, `0002`) devem produzir universos radicalmente distintos e descorrelacionados.
- Reversibilidade exata: qualquer chave de universo pode ser decodificada de volta ao seu índice original em $O(1)$.

Para isso, implementa-se uma **Rede Feistel de Domínio Finito (Format-Preserving Encryption com Cycle-Walking)** parametrizada pelo tamanho de domínio $\Omega$:
$$Y = \text{Feistel}_{\Omega}(X)$$

### 2. Definição Estrutural
1. **Estrutura `FeistelPermutation`:**
   - Campos: `domain_size: u64`, `key: u64`, `rounds: u8`.
   - `pub fn new(domain_size: u64, key: u64) -> Result<Self, FeistelError>`
   - `pub fn permute(&self, x: u64) -> u64` ($X \mapsto Y$)
   - `pub fn invert(&self, y: u64) -> u64` ($Y \mapsto X$)
2. **Algoritmo de Permutação Balanceada com Cycle-Walking:**
   - Fatoração em base $(a, b)$ com $a = \lceil \sqrt{\Omega} \rceil$ e $b = \lceil \Omega / a \rceil$ tal que $a \cdot b \ge \Omega$.
   - Função de rodada pseudo-aleatória não-linear $F_i(R, \text{key})$.
   - Rotação alternada de sub-blocos com aritmética modular $\bmod a$ e $\bmod b$.
   - Cycle-walking: caso o valor transformado caia no intervalo residual $[\Omega, a \cdot b - 1]$, o ciclo de Feistel continua até convergir dentro de $[0, \Omega - 1]$.

### 3. Critérios de Aceite
- Bijeção estrita comprovada: $\text{invert}(\text{permute}(X)) = X$ para todo $X \in [0, \Omega - 1]$.
- Injetividade total: sem colisões ($X_1 \neq X_2 \implies \text{permute}(X_1) \neq \text{permute}(X_2)$).
- Testes unitários com domínios arbitrários pequenos e grandes (ex: $\Omega = 10$, $\Omega = 1000$, $\Omega = 2^{20}$).

### 4. Laudo de Resolução (Fase 9)
- **Status:** Concluído com sucesso.
- **Implementações:** `FeistelPermutation` com fatoração balanceada $(a, b)$, 6 rodadas pseudo-aleatórias não-lineares e cycle-walking estrito garantindo bijeção 1-para-1 reversível sem colisões.
- **Validações:** Suíte `tests/feistel_test.rs` executada com 100% de sucesso cobrindo exaustão de domínio ($\Omega=100$, 0 colisões), avalanche e descorrelação ($\Omega=1.000.000$) e domínios unitários/binários; clippy e formatação aprovados.

