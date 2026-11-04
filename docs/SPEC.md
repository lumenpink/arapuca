# ARAPUCA 2.0 — Especificação Técnica, Matemática e Mecânica (`SPEC.md`)

**Versão:** 2.0.0-draft  
**Status:** Congelado para Implementação  
**Arquitetura Alvo:** Rust (`no_std` core compatível) + WebAssembly (Web Workers Non-Blocking) + Exportador CAD (SVG/DXF/STL)

---

## 1. Visão Geral e Axiomas de Arquitetura

O **Arapuca 2.0** é um motor determinístico de geração, resolução, catalogação e manufatura digital de quebra-cabeças mecânicos baseados no ladrilhamento exato (*exact tiling*) de poliminós sobre grades topologicamente restritas com correspondência de símbolos e quiralidade dupla-face.

O sistema opera sob **zero armazenamento de estado dinâmico em servidor**: todo universo de jogo, conjunto de peças físicas e catálogo de desafios é reconstruído matematicamente em tempo de execução a partir de uma chave compacta (**Ticket**) combinada com uma tabela canônica de topologias pré-compilada offline (*Rainbow Table* estática em `.rodata`).

### 1.1. Os Três Namespaces de Largura Fixa (`[A-Z]{2}N`)

Todo identificador do sistema inicia com um prefixo de exatamente 3 bytes terminados em `'N'`:

1. **`VIN` (Modo Vintage / Clássico):**
   * Reproduz a topologia histórica de $7 \times 4 = 28$ células sem obstáculos ($B = 0$), peças monoface e acervo fixo de 24 peças mistas (dominós, triominós e tetraminós).
   * Contém exatamente as **508 combinações matematicamente solúveis**:
     * `VIN#001` a `VIN#050`: As 50 combinações originais do folheto histórico dos anos 1980, na ordem exata de publicação original, reclassificadas pela régua analítica de dificuldade do Arapuca 2.0.
     * `VIN#051` a `VIN#508`: As 458 combinações solúveis remanescentes, ordenadas de forma estritamente monotônica crescente pelo Escore de Maldade ($S_M$).
2. **`CAN` (Modo Canônico Arapuca 2.0):**
   * A edição física oficial de referência do projeto.
   * Grade $8 \times 5 = 40$ células com $B = 8$ obstáculos fixos assimétricos ($C = 32$ casas úteis), tríade de símbolos `E, T, C`, e caixa com 20 tetraminós dupla-face de assinaturas independentes.
   * Catálogo 100% pré-minerado offline contendo todos os subconjuntos viáveis dentre $\binom{20}{8} = 125.970$, indexados de `CAN#001` até o limite de problemas viáveis (teto $\le 4.096$, cabendo em `u12` / 3 dígitos hexadecimais), mais o atalho dinâmico `CAN#DAY` (Desafio Diário Global).
3. **`GEN` (Modo Genoma / Multiverso Procedural):**
   * Formato: `GEN-[CLASSE]-[HASH]#[PUZZLE_ID]` (ex: `GEN-S-7F2A#042`).
   * Endereça de forma bijetiva e sem colisões qualquer universo válido dentro do espaço amostral parametrizável do motor.

---

## 2. Morfologia dos Símbolos e Ergonomia Tátil (`E, T, C, L`)

Para viabilizar o reconhecimento cego pelo tato, evitar litígios de propriedade intelectual sobre conjuntos históricos e permitir manufatura digital (corte a laser 2D e impressão 3D FDM) sem furos internos cegos ou ilhas desconexas, os símbolos obedecem à simetria puntual ortogonal $D_4$ (invariância sob rotações de $90^\circ$ e reflexões axiais) e são **polígonos simplesmente conexos** ($\beta_0 = 1, \beta_1 = 0$).

### 2.1. O Catálogo de Figuras

1. **`E` — Estrela de 4 Pontas (em $45^\circ$):**
   * Asteroide côncavo de 4 vértices agudos orientados estritamente para as **diagonais** da célula quadrada ($\theta \in \{45^\circ, 135^\circ, 225^\circ, 315^\circ\}$).
   * *Assinatura tátil:* Espinhosa/aguda nos cantos e cavada no centro das faces. Aproveita o fator $\sqrt{2}$ da diagonal para maximizar a proeminência das pontas.
2. **`T` — Trevo de 4 Folhas (em $0^\circ / 90^\circ$):**
   * Quatro lóbulos semicirculares convexos orientados para os **eixos ortogonais** da célula ($\theta \in \{0^\circ, 90^\circ, 180^\circ, 270^\circ\}$), com reentrâncias suaves nas diagonais.
   * *Assinatura tátil:* Lobulada/macia nas faces ortogonais, em oposição de fase angular exata ($45^\circ$ de defasagem) em relação à Estrela (`E`).
3. **`C` — Círculo Maciço:**
   * Disco de curvatura constante $\kappa = 1/R$ centralizado na célula.
   * *Assinatura tátil:* Contínua/isotrópica, isenta de vértices ou lóbulos. Garante o menor atrito mecânico de acoplamento vertical.
4. **`L` — Losango / Quadrado Reto (Exclusivo para Genomas de $K_{\text{sym}} = 4$):**
   * Polígono convexo de 4 lados retos alinhados às bordas da célula.

### 2.2. Registro Histórico de Hipóteses Descartadas (Símbolos)
* **Anel Vazado (Descartado):** Em manufatura por corte a laser com inversão macho-fêmea, um anel vazado gera um "miolo solto" (ilha desconexa) que se perde no corte passante e exige colagem manual peça a peça.
* **Octógono Regular (Descartado):** Em escala reduzida (células de $15\text{ mm}$ a $20\text{ mm}$), as 8 arestas de $\approx 4\text{ mm}$ com ângulos internos de $135^\circ$ sofrem arredondamento pelo *kerf* do laser ou pelo bico de $0,4\text{ mm}$ da impressora 3D, tornando-se tatilmente indistinguíveis do Círculo (`C`).
* **Calibragem da Quantidade de Símbolos ($K_{\text{sym}}$):**
  * A probabilidade de uma peça de tamanho $s$ encaixar aleatoriamente em uma posição e orientação geométrica válida é $P = (1 / K_{\text{sym}})^s$.
  * Para tetraminós ($s = 4$):
    * Com $K_{\text{sym}} = 2$: $P = (1/2)^4 = 6,25\%$ (alta permissividade; excesso de soluções múltiplas e baixa tensão tática).
    * Com **$K_{\text{sym}} = 3$ (Padrão Áureo)**: $P = (1/3)^4 \approx 1,23\%$ (equilíbrio ideal entre restrição e solubilidade).
    * Com $K_{\text{sym}} = 4$: $P = (1/4)^4 \approx 0,39\%$ (altíssima restrição; exige tabuleiros menores ou caixas mais permissivas para evitar morte térmica combinatória).

---

## 3. Teoria Topológica do Tabuleiro e Invariantes de Cobertura

Seja o grid delimitador $G$ de dimensões $W \times H$, com área bruta $N = W \cdot H$. Seja $B$ o número de células cegas (obstáculos fixos) e $C = N - B$ o número de células jogáveis. Seja $S = \{s_1, s_2, \dots, s_m\}$ o conjunto de tamanhos (em blocos) dos poliminós ativos no genoma, e $K$ o número de peças utilizadas simultaneamente em um desafio ("tamanho da mão").

### 3.1. Limites de Escala e a Trava da Mão ($K$)

Para evitar explosão na árvore de busca (*Exact Cover*) e preservar a ergonomia humana na mesa:

1. **No Modo `VIN` (Exceção Histórica):**
   * $C = 28$ ($7 \times 4$, $B = 0$), $N_{\text{caixa}} = 24$, $S = \{2, 3, 4\}$.
   * A mão $K$ varia livremente conforme a partição de 28, alcançando até **$K \in [7, 14]$ peças**.
2. **Nos Modos `CAN` e `GEN` (Regra Geral do Motor):**
   * O número de peças na mão é estritamente limitado ao intervalo cognitivo:
     $$6 \le K \le 12$$
   * O número de casas úteis $C$ escala dinamicamente em função do tamanho médio das peças selecionadas, respeitando o piso global $C_{\min} = 16$ (ou $12$ no modo exclusivo de dominós) e o teto global $C_{\max} = 48$ (ou $50$ para pentaminós):
     * **Dominós puros ($s=2$):** $6 \le K \le 12 \implies 12 \le C \le 24$.
     * **Triominós puros ($s=3$):** $6 \le K \le 12 \implies 18 \le C \le 36$.
     * **Tetraminós puros ($s=4$):** $6 \le K \le 12 \implies 24 \le C \le 48$.
     * **Pentaminós puros ($s=5$):** $6 \le K \le 10 \implies 30 \le C \le 50$.

### 3.2. Equação Diofantina de Área e Proporção de Obstáculos ($\rho_B$)

1. **Divisibilidade Modular:**
   $$C = N - B = \sum_{i=1}^{K} s_i \implies (W \cdot H - B) \equiv 0 \pmod{\gcd(S)}$$
   Quando a família de peças é homogênea de tamanho $s$, o slider de casas cegas salta exclusivamente em passos congruentes a $(W \cdot H) \pmod s$.
2. **Janela Áurea de Obstáculos:**
   * Exceto quando o modo sem obstáculos ($B = 0$) é explicitamente acionado, a densidade de casas cegas $\rho_B = B / (W \cdot H)$ é restrita a:
     $$0,15 \le \rho_B \le 0,25 \quad (\text{ótimo em } \rho_B \approx 0,20)$$
   * *Justificativa:* Abaixo de $15\%$, o tabuleiro comporta-se como um retângulo aberto com excesso de graus de liberdade translacionais; acima de $25\%$, o grafo sofre estrangulamento severo e fragmentação em componentes desconexas.
3. **Teorema de Klarner para $B = 0$ (Retângulos Maciços):**
   * Quando $B = 0$ com tetraminós completos, exige-se $\min(W, H) \ge 4$ e $(W \cdot H) \equiv 0 \pmod 4$.

### 3.3. Invariantes Topológicos da Máscara Jogável

Uma máscara de obstáculos $B \subset G$ só é aceita na *Rainbow Table* se satisfizer simultaneamente:

1. **Conectividade Simples Ortogonal:**
   O grafo induzido pelas células livres $G \setminus B$ deve possuir exatamente uma componente conexa:
   $$\beta_0(G \setminus B) = 1$$
2. **Invariante de Paridade Bipartida (Coloração de Xadrez):**
   Pintando o grid com cores alternadas $(r + c) \pmod 2 \in \{0, 1\}$, seja $\Delta_{\text{grid}} = |C_{\text{preto}} - C_{\text{branco}}|$.
   * Poliminós como `I2`, `I4`, `O4`, `L4`, `Z4` cobrem igual número de casas pretas e brancas ($\Delta_p = 0$).
   * O tetraminó `T4` cobre 3 casas de uma cor e 1 da outra ($\Delta_{T4} = \pm 2$).
   * Se o conjunto de peças ativo possuir $\Delta_p = 0$ para todas as formas (ex: tetraminós com `T4` excluído), exige-se estritamente $\Delta_{\text{grid}} = 0$.
   * Em um retângulo maciço ($B = 0$) de área par, $\Delta_{\text{grid}} = 0$, o que implica que **qualquer solução válida utiliza obrigatoriamente um número par de peças `T4`**.
3. **Condição de Não-Asfixia (Cobertura Primária Completa):**
   Para toda célula livre $c \in G \setminus B$, deve existir pelo menos uma forma permitida $p \in \mathcal{P}$ e uma transformação rígida $\tau \in D_4$ tal que a peça posicionada cubra $c$ e esteja inteiramente contida em $G \setminus B$, sem deixar componentes conexas residuais inválidas.
4. **Filtro de Poda por *Flood Fill* Modular:**
   Uma colocação de peça com máscara `piece_mask` sobre um estado `placed_mask` é descartada imediatamente se o espaço livre residual $R = \text{playable\_mask} \setminus (\text{placed\_mask} \cup \text{piece\_mask})$ contiver qualquer componente conexa $R_i$ tal que:
   $$|R_i| < \min(S) \quad \lor \quad |R_i| \not\equiv 0 \pmod{\gcd(S)}$$
   *(Nota histórica: a versão preliminar testava apenas células isoladas de grau zero $\deg(c)=0$, o que falhava ao permitir bolsões mortos de 2 ou 3 células em jogos de tetraminós).*

---

## 4. Álgebra das Peças, Filtros de Simetria e Quiralidade

### 4.1. Filtros Morfológicos por Grupo de Simetria

Para controlar a estética e a complexidade tática das famílias $s \in \{3, 4, 5\}$, o genoma expõe 3 filtros algébricos baseados no grupo de simetria puntual de cada poliminó:

| Filtro | Regra Algébrica | Formas Removidas | Efeito Tático |
| :--- | :--- | :--- | :--- |
| **`exclude_straight`** | Remove formas de dimensão $1 \times s$ para $s \ge 3$ | `I3`, `I4`, `I5` *(preserva `I2`)* | Obriga 100% das peças maiores que dominós a dobrarem esquinas. |
| **`exclude_isotropic`** | Remove formas com simetria total $D_4$ | `O4` (Quadrado $2\times 2$), `X5` (Cruz $3\times 3$) | Elimina peças invariantes à rotação/reflexão. |
| **`strict_chiral`** | Remove formas aquirais (que possuem eixo de reflexão $D_1, D_2, D_4$) | Em $s=4$: `I4, O4, T4` (sobram `L4, Z4`). Em $s=5$: `I5, X, T5, U, V, W` (sobram `F, L5, N, P, Y, Z5`). | Todas as peças na mesa mudam de forma física quando viradas do avesso. |

### 4.2. Os Três Modos de Quiralidade de Face

Cada peça possui um corpo geométrico planar base e duas faces (`Face A` e `Face B`):

* **Modo 0 (Monoface):** A peça só rotaciona em $SO(2)$ ($0^\circ, 90^\circ, 180^\circ, 270^\circ$). Proibido inverter a peça.
* **Modo 1 (Dupla-Face Espelhada):** Permite inversão espacial (reflexão no eixo $Y$: $(r, c) \mapsto (r, -c)$), mas os símbolos da Face B são idênticos aos da Face A nas respectivas coordenadas refletidas.
* **Modo 2 (Dupla-Face Independente / Genoma Duplo — Padrão `CAN`):** A inversão espacial reflete o poliminó em $(r, -c)$ **e** substitui o vetor de símbolos $\vec{\sigma}_A$ por um vetor independente $\vec{\sigma}_B \neq \vec{\sigma}_A$.

### 4.3. Critérios de Mineração do Acervo de Peças

Seja $V(P, \text{face})$ o número de máscaras de 64 bits distintas nas quais a face da peça $P$ encaixa validamente no tabuleiro vazio (respeitando símbolos e o filtro de *Flood Fill* modular). No Modo 2, uma peça candidata gerada pelo PRNG só entra na caixa se satisfizer:

1. **Ausência de Face Morta:** $1 \le V(P, A) \le 6$ e $1 \le V(P, B) \le 6$.
2. **Janela de Permissividade Total:** $3 \le V(P, A) + V(P, B) \le 9$.
3. **Assimetria de Identidade:** O conjunto de máscaras da Face A não pode ser idêntico ao da Face B.

### 4.4. Lei de Escala da Caixa ($N_{\text{caixa}}$) e Teto `u12`

Para garantir que o número de quebra-cabeças solúveis por universo nunca ultrapasse $4.096$ (`u12`, armazenável em `u16` e representável em 3 dígitos hexadecimais `001..FFF`) e que a varredura completa não exceda $\sim 130.000$ combinações brutas:

$$\binom{N_{\text{caixa}}}{K} \le 130.000 \implies N_{\text{caixa}} \le 20 \quad (\text{exceto `VIN` onde } N_{\text{caixa}} = 24)$$

* Pela simetria binomial $\binom{20}{8} = \binom{20}{12} = 125.970$, uma caixa máxima de **20 peças físicas** atende desde o tabuleiro padrão de 32 casas ($K=8$) até o tabuleiro máximo de 48 casas ($K=12$) com o exato mesmo custo computacional.

---

## 5. Arquitetura Offline: *Rainbow Table* e Bijeção Feistel

### 5.1. Por que o Unranking Direto de Lehmer foi Rejeitado para Topologias
O código de Lehmer (*combinatorial unranking*) só opera em $O(1)$ sobre espaços combinatórios uniformes (como $\binom{N}{B}$ bruto). Como as nossas máscaras de obstáculos exigem conectividade $\beta_0 = 1$, paridade bipartida, ausência de ilhas modulares e redução por simetria diédrica do retângulo, o subconjunto válido é **esparso e irregular**. Tentar filtrar em tempo real por força bruta a partir de um índice linear causaria colisões ou latência imprevisível.

### 5.2. O Pipeline de Compilação Offline (`arapuca-gen-lut`)
Um binário utilitário executado em tempo de build varre exaustivamente todas as matrizes $(W, H, B, \mathcal{P})$ permitidas:
1. Elimina máscaras isomórficas sob o grupo $D_2$ (retângulos) ou $D_4$ (quadrados), retendo apenas o representante canônico de menor valor inteiro `u64`.
2. Aplica os filtros topológicos da Seção 3.3.
3. Grava os vetores resultantes de máscaras `u64` no arquivo binário estático `arapuca_lut.bin` ($\approx 80\text{–}150\text{ KB}$ embarcados via `include_bytes!` na `.rodata`).

### 5.3. Endereçamento Bijetivo via Rede Feistel Generalizada
Dado o número total finito de universos válidos $\Omega$ mapeados pelos índices da *Rainbow Table* multiplicados pelos parâmetros de configuração:

1. Todo inteiro sequencial de entrada $X \in [0, \Omega - 1]$ passa por uma **Rede Feistel de Domínio Finito (Format-Preserving Permutation)**:
   $$Y = \text{Feistel}_{\Omega}(X)$$
2. Como a rede Feistel é matematicamente bijetiva ($1\text{-para-}1$ e invertível), **dois hashes distintos nunca geram o mesmo universo** (zero colisão), e hashes sequenciais (`0001`, `0002`) produzem universos visualmente descorrelacionados.
3. A partir de $Y$, decodificam-se via sistema numérico misto (*mixed-radix*) o índice da topologia na `arapuca_lut.bin` e a semente canônica de geração de símbolos e peças.

---

## 6. O Motor de Resolução (*Exact Cover*) e Calibração de Dificuldade

### 6.1. Estrutura de Dados e Correções Críticas de Algoritmo

O solver opera sobre bitboards `u64` (para o tabuleiro de até 50 células), `u16` (para a máscara de peças na mão, suportando até $K=16$) e `u32` (para o acervo da caixa).

1. **Separação Estrita de Partições de Face (Correção do Bug de Fusão):**
   * Para um subconjunto de $K$ peças da caixa, o solver avalia todas as $2^K$ atribuições de faces possíveis.
   * Uma atribuição `face_bits` é válida se e somente se a soma vetorial dos símbolos das faces selecionadas igualar exatamente o inventário de símbolos do tabuleiro:
     $$\sum_{p=0}^{K-1} \vec{\text{count}}(p, \text{bit}_p) = (C_E, C_T, C_C, C_L)$$
   * **Regra Inegociável:** O backtracking de *Exact Cover* deve ser executado **isoladamente para cada `face_bits` válido** (ou mantendo o vínculo estrito de estado). É proibido fundir máscaras de `Face A` e `Face B` no mesmo passe de busca sem travar a paridade global das demais peças.
2. **Quebra de Simetria para Peças Idênticas (Clone Symmetry Breaking):**
   * Necessário para o modo `VIN` (onde há peças fisicamente idênticas na caixa).
   * Se duas peças na mão $i < j$ possuem exatamente o mesmo conjunto de máscaras válidas ($M_i = M_j$), o solver impõe a restrição lexicográfica:
     $$\text{trailing\_zeros}(\text{mask}_i) < \text{trailing\_zeros}(\text{mask}_j)$$
3. **Heurística MRV (*Minimum Remaining Values*):**
   * A cada nível de recursão, o solver inspeciona todas as células vazias do bitboard e escolhe ramificar na célula $c^*$ que possui o **menor número de colocações de peças disponíveis**. Se $\text{deg}(c^*) = 0$, o ramo sofre poda imediata.

### 6.2. Métrica Contínua de Dificuldade: O Escore de Maldade ($S_M$)

*(Nota histórica: a contagem simples de falhas na profundidade $K-1$ sob MRV foi substituída como métrica primária por ser dependente da ordem de escolha das células e cega a podas precoces).*

Durante a busca exaustiva de um quebra-cabeça, o solver contabiliza:
* $N_{\text{sol}}$: Número total de soluções válidas distintas.
* $W_{\text{nodes}}$: Custo ponderado da árvore de busca de Knuth (soma de todos os nós de backtrack ponderados pela profundidade $d \in [1, K]$ em que ocorrem: $\sum_{\text{falhas}} d^2$).
* $F_1$: Becos sem saída terminais na profundidade $K-1$ (onde $K-1$ peças encaixaram perfeitamente, mas a $K$-ésima peça falha).
* $A_{\min} = \min_{p} |M_p|$: Fator âncora (menor número de colocações válidas de uma peça da mão no tabuleiro vazio).

O **Escore de Maldade ($S_M$)** do desafio é definido por:

$$S_M = \left( \frac{W_{\text{nodes}} + 25 \cdot F_1}{N_{\text{sol}}^{0,75}} \right) \times \ln(A_{\min} + 1)$$

### 6.3. Normatização Percentilar e o Troféu de 1%

Dentro de um universo, todos os desafios solúveis ($N_{\text{sol}} \ge 1$) são ordenados por $S_M$ crescente e fatiados em 5 níveis comerciais:

| Nível | Título Comercial | Fatia Percentilar | Proporção | Objetivo de Design / Psicologia |
| :---: | :--- | :---: | :---: | :--- |
| **1** | **Passeio no Parque** | $P_{00} \text{ – } P_{25}$ | $25\%$ | Onboarding rápido; alta contagem de soluções e âncoras óbvias. |
| **2** | **Na Maciota** | $P_{25} \text{ – } P_{60}$ | $35\%$ | Fluxo principal de jogo casual; exige atenção moderada. |
| **3** | **Fora da Curva** | $P_{60} \text{ – } P_{85}$ | $25\%$ | Primeiras ciladas estruturais; poucas soluções ($N_{\text{sol}} \in [1, 2]$). |
| **4** | **Gênio** | $P_{85} \text{ – } P_{99}$ | $14\%$ | Solução única ($N_{\text{sol}} = 1$) com árvore de backtrack densa. |
| **5** | **Quase Impossível** | **$P_{99} \text{ – } P_{100}$** | **Top 1%** | Raridade intencional (ex: 5 em 500). Máxima frustração tática e valor de compartilhamento social. |

### 6.4. Classificação Global do Genoma (`Classe A, B, C, S`) e Execução Non-Blocking

Para classificar a hostilidade global de um universo no modo `GEN` sem bloquear a thread principal da UI:
1. Um **Web Worker** em segundo plano realiza uma **Amostragem Determinística de Monte Carlo** sob a semente daquele genoma ($N_{\text{sample}} = 200$ subconjuntos válidos de soma de símbolos, avaliados em $< 20\text{ ms}$).
2. Com base na taxa de viabilidade $D_v$ e na mediana amostral $\widetilde{S_M}$:
   * **Classe A (Harmônica):** $D_v \ge 35\%$ das somas válidas possuem solução; múltiplos caminhos.
   * **Classe B (Estratégica):** $20\% \le D_v < 35\%$; equilíbrio clássico.
   * **Classe C (Labiríntica):** $8\% \le D_v < 20\%$ e taxa de solução única $> 60\%$.
   * **Classe S (Maligna / Pesadelo):** $D_v < 8\%$ e $\widetilde{S_M}$ elevado; gargalos severos.

---

## 7. Especificação Congelada do Modo Canônico (`CAN`)

### 7.1. Mapa Topológico Oficial ($8 \times 5$, $B = 8$, $C = 32$)

Contagem exata de símbolos no tabuleiro: **$11\text{ Estrelas (`E`)} + 11\text{ Trevos (`T`)} + 10\text{ Círculos (`C`)} = 32$**.  
 Obstáculos fixos (`XX`): `(0,0), (0,7), (1,2), (2,4), (2,5), (2,7), (3,6), (4,0)`.

```text
      Col 0   Col 1   Col 2   Col 3   Col 4   Col 5   Col 6   Col 7
    +-------+-------+-------+-------+-------+-------+-------+-------+
L0  |  XX   |   E   |   T   |   C   |   E   |   T   |   C   |  XX   |
    +-------+-------+-------+-------+-------+-------+-------+-------+
L1  |   C   |   T   |  XX   |   E   |   C   |   E   |   T   |   E   |
    +-------+-------+-------+-------+-------+-------+-------+-------+
L2  |   E   |   C   |   T   |   C   |  XX   |  XX   |   E   |  XX   |
    +-------+-------+-------+-------+-------+-------+-------+-------+
L3  |   T   |   E   |   C   |   T   |   E   |   C   |  XX   |   T   |
    +-------+-------+-------+-------+-------+-------+-------+-------+
L4  |  XX   |   T   |   E   |   C   |   T   |   E   |   C   |   E   |
    +-------+-------+-------+-------+-------+-------+-------+-------+
```

### 7.2. As 20 Peças Oficiais do Modo `CAN` (Mapeadas para `E, T, C`)

Coordenadas base canônicas antes de transformações:
* `L`: `[(0,0), (1,0), (2,0), (2,1)]`
* `Z`: `[(0,0), (0,1), (1,1), (1,2)]`
* `T`: `[(0,0), (0,1), (0,2), (1,1)]`
* `I`: `[(0,0), (0,1), (0,2), (0,3)]`
* `O`: `[(0,0), (0,1), (1,0), (1,1)]`

| ID | Forma | Face A (Ordem Base) | Face B (Espelhada em $Y$) | $V(A)$ | $V(B)$ | $V_{\text{total}}$ |
| :---: | :---: | :---: | :---: | :---: | :---: | :---: |
| **L01** | `L` | `[E, C, T, T]` | `[C, T, T, E]` | 2 | 2 | **4** |
| **L02** | `L` | `[C, T, C, T]` | `[E, T, C, E]` | 4 | 2 | **6** |
| **L03** | `L` | `[T, E, T, E]` | `[T, C, E, C]` | 4 | 1 | **5** |
| **L04** | `L` | `[E, E, C, C]` | `[T, E, E, T]` | 2 | 3 | **5** |
| **L05** | `L` | `[C, C, E, T]` | `[T, C, C, E]` | 4 | 3 | **7** |
| **L06** | `L` | `[T, C, E, T]` | `[C, E, T, C]` | 3 | 2 | **5** |
| **Z01** | `Z` | `[C, E, T, E]` | `[E, C, T, C]` | 4 | 1 | **5** |
| **Z02** | `Z` | `[T, E, T, C]` | `[C, T, C, E]` | 2 | 3 | **5** |
| **Z03** | `Z` | `[E, T, C, T]` | `[C, E, E, T]` | 2 | 3 | **5** |
| **Z04** | `Z` | `[T, C, E, C]` | `[E, T, E, C]` | 4 | 2 | **6** |
| **T01** | `T` | `[C, T, E, T]` | `[T, C, E, C]` | 3 | 2 | **5** |
| **T02** | `T` | `[E, C, T, E]` | `[C, E, T, T]` | 2 | 2 | **4** |
| **T03** | `T` | `[T, E, C, T]` | `[E, T, C, E]` | 4 | 3 | **7** |
| **T04** | `T` | `[E, T, E, C]` | `[T, C, T, E]` | 2 | 3 | **5** |
| **I01** | `I` | `[C, T, E, C]` | `[T, E, C, T]` | 2 | 2 | **4** |
| **I02** | `I` | `[E, C, E, T]` | `[C, T, E, E]` | 3 | 1 | **4** |
| **I03** | `I` | `[T, E, C, E]` | `[E, C, T, C]` | 3 | 3 | **6** |
| **O01** | `O` | `[C, E, T, C]` | `[E, T, C, T]` | 2 | 2 | **4** |
| **O02** | `O` | `[T, C, E, T]` | `[C, E, T, E]` | 3 | 2 | **5** |
| **O03** | `O` | `[E, T, C, E]` | `[T, C, E, C]` | 2 | 2 | **4** |

---

## 8. Engenharia de Manufatura Digital (CAD / Laser 2D / Impressão 3D)

Para viabilizar a fabricação física de peças dupla-face com assinaturas independentes tanto em cortadoras a laser (corte 2D passante em chapas de MDF/acrílico de $3\text{ mm}$) quanto em impressoras 3D FDM (sem utilização de suportes no fatiador), o módulo `arapuca-cad` adota a arquitetura de **Inversão Macho-Fêmea com Laminação Dupla-Placa**.

### 8.1. Topologia Mecânica de Encaixe

1. **Tabuleiro com Pinos em Alto-Relevo (Macho):**
   * Base inferior maciça de $3\text{ mm}$ com gravação de guia de colagem.
   * Os 32 símbolos (`E, T, C`) e os blocos de obstáculo (`XX`) são cortados como peças positivas e colados sobre a base.
2. **Peças em Sanduíche de Dupla Lâmina Vazada (Fêmea):**
   * Cada peça é composta por duas lâminas independentes de $3\text{ mm}$ (**Lâmina A** e **Lâmina B**), unidas costas com costas (opcionalmente intercaladas por um espaçador cego central de $1\text{ mm}$ para contraste cromático e fundo de cavidade).
   * A **Lâmina A** possui o contorno do poliminó e os furos passantes da assinatura $\vec{\sigma}_A$.
   * A **Lâmina B** possui o contorno espelhado e os furos passantes da assinatura $\vec{\sigma}_B$.

### 8.2. Parâmetros Dimensionais e Tolerâncias Padrão

* **Passo da Grade ($P_{\text{cell}}$):** $20,0\text{ mm}$ por célula.
* **Folga Externa entre Peças (*Clearance*):** $-0,20\text{ mm}$ por borda (um bloco $1 \times 1$ mede $19,6\text{ mm}$, evitando travamento por acúmulo de tolerância entre 8 peças adjacentes).
* **Raio Inscrito Máximo do Símbolo:** $6,5\text{ mm}$ (diâmetro externo de $13,0\text{ mm}$, preservando parede mínima estrutural de $3,3\text{ mm}$ ao redor do furo na peça).
* **Tolerância de Encaixe Pino-Cavidade ($\Delta_{\text{fit}}$):**
  * Para Impressão 3D FDM: cavidade da peça expandida em $+0,20\text{ mm}$ radial em relação ao pino do tabuleiro, com chanfro de entrada de $0,6\text{ mm} \times 45^\circ$.
  * Para Corte a Laser: compensação paramétrica de *kerf* configurável (padrão $k = 0,15\text{ mm}$).
