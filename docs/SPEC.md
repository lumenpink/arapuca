# ARAPUCA 2.0 — Especificação Técnica Canônica (`SPEC.md`)

**Versão:** 2.0.0-canonical  
**Status:** Congelado para Implementação  
**Arquitetura Alvo:** Rust (`no_std` core compatível) + WebAssembly (Web Workers Non-Blocking) + Exportador CAD (SVG/DXF/STL)

---

## 1. Visão Geral e Axiomas de Sistema

Motor matemático determinístico de empacotamento topológico (*Exact Cover* tricolor), projetado para execução *zero-allocation* (`no_std`) em WebAssembly e manufatura física em corte a laser / impressão 3D.

* **Símbolos do Grupo $\mathbb{Z}_3$:** Estrela (`E = 1`), Trevo (`T = 2`), Círculo (`C = 3`), Parede/Dente (`Wall = 0`).
* **Zero Escolhas Subjetivas:** Todas as peças e tabuleiros emergem como o conjunto solução exato de equações de restrição locais.
* **Namespaces de Operação:**
  * `VIN`: Modo Histórico / Legado (7x4, 28 casas, 24 peças originais).
  * `CAN`: Modo Canônico (Tabuleiro #00 a #3F do porte de 32 casas).
  * `GEN`: Multiverso Procedural Auditado (256 Universos divididos nos 4 portes).

---

## 2. O Baralho Mestre (v2: 30 Peças Ativas | v3: +12 Pentaminós)

Todas as faces de peças obedecem à **Lei Interna de Peça**:
1. Zero adjacência ortogonal igual ($\text{adj}(u, v) \implies \sigma(u) \neq \sigma(v)$).
2. Tricromia obrigatória para tamanho $s \ge 3$ (presença estrita de `{E, T, C}`).
3. Zero quadrados $2 \times 2$ bicolores (`O4` e `P5`).
4. **Lei do Caminho Tricolor (`Zero A-B-A`):** Nenhum caminho simples conectado de 3 blocos (retilíneo nos tetraminós; retilíneo ou curvo nos pentaminós de caminho simples) pode repetir símbolo nas pontas, forçando a progressão cíclica `A-B-C-A` ($s=4$) e `A-B-C-A-B` ($s=5$).

### 2.1. Composição por Gaveta (Dupla-Face: Lado A = Face Única / Lados A+B = Dupla-Face)
* **Gaveta D — Dominós ($s=2$):** **3 peças** (`D01..D03`). Pares distintos pareados em ciclo $\mathbb{Z}_3$ entre Face A e Face B.
* **Gaveta R — Triominós ($s=3$):** **9 peças** (`R01..R09`). 3 retas `I3` + 6 cantos `L3`.
* **Gaveta T — Tetraminós ($s=4$):** **18 peças** (`T01..T18`, totalizando 30 faces únicas na matemática):
  * `O4` (Quadrado): **3 peças** (3 faces tricolores pareadas em deslocamento cíclico $\mathbb{Z}_3$ A/B).
  * `I4` (Barra): **3 peças** (3 faces `A-B-C-A` pareadas em ciclo $\mathbb{Z}_3$ A/B).
  * `Z4` (Degrau): **3 peças** (6 faces quirais tricolores divididas em 3 pares A/B).
  * `T4` (Tê): **3 peças** (6 faces com barra reta `A-B-C` e perna $\neq B$, divididas em 3 pares A/B).
  * `L4` (Canto): **6 peças** (12 faces com perna reta `A-B-C` e dobra $\neq C$, divididas em 6 pares A/B).
* **Gaveta P — Pentaminós ($s=5$, Validação Estrutural v2 / Expansão v3):** **12 peças** (`F, I, L, N, P, T, U, V, W, X, Y, Z`), com símbolo solitário da partição `(2, 2, 1)` ancorado no baricentro/ramificação e caminhos regidos por `A-B-C-A-B`.

---

## 3. Portes de Tabuleiro e Deltas de Compatibilidade (v2 / v3)

Progressão geométrica de área útil $C \in \{20, 24, 32, 48\}$ ($\Delta = +4, +8, +16$). Cada porte possui **64 Universos** (`#00` = Versão Lisa sem dentes; `#01` a `#3F` = Versões com dentes):

| Porte | Código | Casas v2 ($C_4$) | Grade Lisa (`#00`) | Grade com Dentes (`#01..#3F`) | Ajuste Modo Penta v3 ($\Delta B \to C_5$) |
| :--- | :---: | :---: | :---: | :---: | :--- |
| **Pocket** | `20` | **20** | $5 \times 4$ ($B=0$) | $6 \times 4$ ($B=4$) | $\Delta B = 0 \implies \mathbf{20}$ casas (4 pentas) |
| **Clássico** | `24` | **24** | $6 \times 4$ ($B=0$) | $6 \times 5$ ($B=6$) | $\Delta B = -1$ dente (ou $+1$ casa) $\implies \mathbf{25}$ casas (5 pentas) |
| **Canônico** | `32` | **32** | $8 \times 4$ ($B=0$) | $8 \times 5$ ($B=8$) | $\Delta B = +2$ dentes $\implies \mathbf{30}$ casas (6 pentas) |
| **Grão-Mestre** | `48` | **48** | $8 \times 6$ ($B=0$) | $9 \times 6$ ($B=6$) | $\Delta B = +3$ dentes ($B=9$) $\implies \mathbf{45}$ casas (9 pentas) |

*(Nota: No Clássico `#00` liso $6 \times 4$, o modo pentaminó puro opera reduzindo 4 bordas para $C_5 = 20$; nos esburacados $6 \times 5$, opera com $B=5 \implies C_5 = 25$).*

---

## 4. Leis da Malha Quase-Cristalina (Pintura do Chão)

Para eliminar pontos focais de Gestalt e forçar varredura combinatória, todo tabuleiro obedece a:
1. **Zero Adjacência Ortogonal (`A-A`):** Casas vizinhas N/S/L/O nunca repetem símbolo.
2. **Zero Quadrado $2 \times 2$ Bicolor:** Toda janela $2 \times 2$ livre contém obrigatoriamente `{E, T, C}`.
3. **Zero Alternância Linear (`A-B-A-B`):** Nenhuma sequência reta de 4 casas livres (horizontal ou vertical) oscila apenas entre 2 símbolos.
4. **Filtro Anti-Gestalt Diagonal (Variável por Topologia):**
   * **Tabuleiros com Dentes (`#01..#3F`):** Proibida qualquer trinca diagonal **`A-A-A`** ($\text{Diag } 3$) nas direções `\` e `/`.
   * **Tabuleiros Lisos (`#00`, $B=0$):** Proibida qualquer quadra diagonal **`A-A-A-A`** ($\text{Diag } 4$) nas direções `\` e `/`.
5. **Critério de Aceite de Esqueleto:** Conectividade ortogonal plena, zero gargalos mortos e mínimo de $N \ge 64$ desafios válidos nos modos ativos + existência de cobertura válida no gabarito de 12 Pentaminós.

---

## 5. Matriz de Modos de Jogo (16 Experiências Oficiais)

* **Famílias de Baralho por Porte:**
  * `DTR` (`Do+Tri`): Habilitado em Pocket (`20`) e Clássico (`24`).
  * `TRT` (`Tri+Tetra` — quartetos de triominós + tetraminós): Habilitado em Clássico (`24`) e Canônico (`32`).
  * `TET` (`Tetra` Puro): Habilitado em todos os 4 portes (`20, 24, 32, 48`).
  * *(Cada combinação acima opera em **Modo Face Única [A]** ou **Modo Dupla-Face [A+B]**, totalizando $(2 + 3 + 2 + 1) \times 2 = \mathbf{16}$ contextos de jogo).*

---

## 6. Empacotamento Binário, Curadoria e Métrica de Maldade ($S_M$)

* **Arquitetura de Rainbow Table Estática (Zero Overhead no Cliente):**
  * Para eliminar custo computacional de mineração no cliente, todos os tabuleiros, baralhos mestre, desafios curados e pontuações de maldade são pré-computados offline via minerador dedicado e armazenados em tabela imutável (*Rainbow Table* binária em `.rodata`).
* **Representação em Memória (`BitBoard` de 32 bytes alinhado):**
  * `mask_walls: u64`, `plane_e: u64`, `plane_t: u64`, `plane_c: u64` (com $W \times H \le 54 \le 64$ bits).
  * Colisão e correspondência de símbolos avaliadas em 1 ciclo via bitwise: `(p_e & avail_e == p_e) && (p_t & avail_t == p_t) && (p_c & avail_c == p_c)`.
* **Pontuação de Maldade ($S_M$ Embutida):**
  $$S_M = \frac{N_{\text{nodes}} + 10 \cdot D_{\text{dead}}}{S^2}$$
  Onde $S$ é o total de soluções, $N_{\text{nodes}}$ o total de nós da árvore de busca e $D_{\text{dead}}$ as ciladas críticas na profundidade $\ge K - 2$.
* **Escada Curatorial (64 Desafios por Tabuleiro/Modo):**
  Amostragem normalizada por percentil de $S_M$ em 5 níveis:
  * **Nível 1:** 20 desafios (`#00..#13`)
  * **Nível 2:** 20 desafios (`#14..#27`)
  * **Nível 3:** 12 desafios (`#28..#33`)
  * **Nível 4:** 8 desafios (`#34..#3B` — solução única)
  * **Nível 5:** 4 desafios (`#3C..#3F` — Top 1% de $S_M$)
* **Formato do Ticket:** `[MODO]-[PORTE][SEED_HEX]-[DESAFIO_HEX]` (ex: `TET-3200-3F`).

---

## 7. Engenharia de Manufatura Digital (CAD / Laser 2D / Impressão 3D)

O sistema mantém compatibilidade com os perfis de exportação física paramétrica (SVG, DXF e STL) gerados pelo módulo `arapuca-cad`:
* **Pinos em Alto-Relevo (Macho):** Distribuição física com passo de célula padronizado ($P_{\text{cell}} = 20,0\text{ mm}$).
* **Peças em Sanduíche Dupla-Face (Fêmea):** Lâmina A e Lâmina B unidas costas com costas com tolerância mecânica e folga radial configurável para impressão 3D FDM ou corte a laser.
