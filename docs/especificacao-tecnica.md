# Arapuca: Especificação Técnica e Modelo de Classificação

O **Arapuca** é um motor analítico e gerador/classificador de quebra-cabeças baseado no tabuleiro clássico *Cilada* ($4 \times 7$, 28 cavidades com relevos geométricos).

A partir do universo de 24 peças físicas (16 dominós e 8 triominós em "L"), o motor identifica exatamente **508 quebra-cabeças viáveis**. Este documento formaliza as restrições topológicas, a filtragem de ilhas órfãs, o cálculo dos índices de isotropia, a régua de dificuldade do catálogo, a interface de linha de comando (CLI) e a arquitetura de configuração externa.

---

## 1. Topologia e Inventário Físico

### 1.1 O Tabuleiro
O tabuleiro é uma matriz retangular rígida $4 \times 7$ contendo 28 células indexadas de $0$ a $27$ ($cell = r \times 7 + c$), distribuídas nas três formas:
* **Bolinha ($B$):** 10 cavidades
* **Cruz ($C$):** 9 cavidades
* **Quadrado ($Q$):** 9 cavidades

$$\text{Total} = 10B + 9C + 9Q = 28 \text{ cavidades}$$

Distribuição matricial oficial:
```text
       C0  C1  C2  C3  C4  C5  C6
L0:    B   B   C   C   C   B   Q
L1:    B   Q   Q   Q   C   Q   C
L2:    Q   B   C   B   B   Q   B
L3:    Q   B   C   Q   C   C   B
```

### 1.2 O Inventário de Peças (24 Peças Físicas)
Peças rígidas sem espelhamento planar (apenas rotações ortogonais de $0^\circ, 90^\circ, 180^\circ, 270^\circ$):

* **Dominós Retos (Tamanho 2, 16 peças):**
  * `A` (4 un): $B - C$
  * `B` (3 un): $Q - C$
  * `C` (3 un): $B - Q$
  * `D` (2 un): $C - C$
  * `E` (2 un): $Q - Q$
  * `F` (2 un): $B - B$
* **Triominós em L (Tamanho 3, 8 peças):**
  * `G` (1 un): $B - Q - Q$
  * `H` (1 un): $B - C - Q$
  * `I` (1 un): $Q - B - C$
  * `J` (1 un): $C - C - Q$
  * `K` (1 un): $B - B - Q$
  * `L` (1 un): $Q - B - B$
  * `M` (1 un): $Q - C - B$
  * `N` (1 un): $C - Q - B$

### 1.3 Invariantes Aritméticos
Para qualquer subconjunto viável de peças:
1. **Conservação de Área:** $2 \cdot d + 3 \cdot t = 28 \implies t \in \{0, 2, 4, 6, 8\}$.
2. **Equilíbrio Formológico:** $\sum B = 10$, $\sum C = 9$, $\sum Q = 9$.

---

## 2. Poda Topológica e Filtragem de Ilhas Unitárias

Antes da exploração da árvore de busca, as máscaras de colocação de cada peça passam por uma validação topológica no tabuleiro vazio.

### 2.1 O Problema da Ilha de Tamanho 1
Como o jogo não possui monominós (todas as peças têm tamanho $s \ge 2$), qualquer posicionamento que crie um componente conexo livre de área 1 condena o jogo imediatamente.

### 2.2 Formalização da Verificação de Conectividade
Seja $M \subset \{0, \dots, 27\}$ o bitmask de colocação de uma peça.
Seja $R = \text{BOARD\_FULL\_MASK} \setminus M$ o conjunto de células livres residuais.
Para cada célula livre $c \in R$, define-se seu grau de conectividade ortogonal residual como:

$$\text{deg}_R(c) = |\{ v \in \text{Adj}(c) \mid v \in R \}|$$

Onde $\text{Adj}(c)$ são os vizinhos ortogonais de $c$ limitados pelas bordas da grade $4 \times 7$.

$$\text{Máscara Válida } (M) \iff \forall c \in R, \; \text{deg}_R(c) > 0$$

Se existir qualquer $c \in R$ com $\text{deg}_R(c) = 0$, a máscara $M$ empareda uma casa e é **descartada sumariamente** da tabela de movimentos permitidos (`valid_masks`).

### 2.3 Impacto nos Triominós em L
A aplicação desse filtro remove posições suicidas nas bordas do tabuleiro:
* **H (`B-C-Q`):** 13 encaixes puros $\rightarrow$ **12 posições viáveis** (1 descartada por isolar quina).
* **I (`Q-B-C`):** 10 encaixes puros $\rightarrow$ **8 posições viáveis** (2 descartadas).
* **K (`B-B-Q`):** 4 encaixes puros $\rightarrow$ **3 posições viáveis** (1 descartada).
* **N (`C-Q-B`):** 6 encaixes puros $\rightarrow$ **5 posições viáveis** (1 descartada).
* **G, J, L, M:** Mantêm 100% dos seus encaixes puros (nenhum isola casas).

---

## 3. Modelo de Isotropia e Peças-Âncora

A dificuldade humana não depende apenas de travar no final, mas também de quão óbvia é a dedução do primeiro movimento.

### 3.1 Definição do Fator Âncora ($A_{\min}$)
O grau de restrição inicial não se restringe a triominós: dominós de formas repetidas (`E: Q-Q` ou `D: C-C`) sofrem restrições severas de vizinhança na topologia do tabuleiro.

O **Fator Âncora** de um quebra-cabeça com conjunto de peças ativas $S$ é o mínimo de opções de colocação entre todas as suas peças:

$$A_{\min} = \min_{p \in S} |\text{valid\_masks}[p]|$$

* **Super-Âncora ($A_{\min} \le 3$):** O jogador possui um ponto de partida analítico claro. Peças como `G`, `K`, `L` ou dominós duplos só cabem em 3 lugares, eliminando grande parte da incerteza inicial.
* **Âncora Moderada ($A_{\min} \in [4, 6]$):** Ponto de partida exige atenção nas bordas, mas ainda há caminhos claros.
* **Isotropia Total ($A_{\min} \ge 7$):** Nenhuma peça possui menos de 7 posicionamentos no tabuleiro. O início é puramente exploratório/cego, elevando a carga cognitiva.

### 3.2 Coeficiente de Isotropia Média ($I_{iso}$)
Mede a dispersão global de opções do conjunto:

$$I_{iso} = \frac{1}{|S|} \sum_{p \in S} |\text{valid\_masks}[p]|$$

---

## 4. O Índice de Arapuca ($I_A$ — Métricas de Cilada)

O comportamento enganoso do quebra-cabeça é quantificado contando os becos sem saída profundos durante a busca por bitboards podada na primeira casa aberta:

* **$F_1$ (Ciladas Críticas):** Ramos da árvore onde $25$ ou $26$ casas foram ocupadas (resta apenas 1 peça) e nenhuma peça restante cabe no espaço órfão.
* **$F_2$ (Ciladas Profundas):** Ramos onde $22$ a $24$ casas foram ocupadas (restam 2 peças) e o ramo é sem saída.

$$I_A = F_1 + 0.3 \cdot F_2$$

---

## 5. Régua de Dificuldade Calibrada (5 Níveis)

A categorização final de cada um dos 508 quebra-cabeças integra a multiplicidade de soluções ($N_{sol}$), o índice de armadilhas ($F_1$), a rigidez de triominós ($T$) e o fator âncora ($A_{\min}$):

| Nível | Denominação | Critérios Computacionais | Sensação de Jogo |
| :---: | :--- | :--- | :--- |
| **1** | **Passeio no Parque** | $N_{sol} \ge 8$, ou $N_{sol} \ge 4$ com $F_1 \le 2$ e $T \le 2$ | Altamente permissivo. Encaixes intuitivos quase sempre fecham sem travamento. |
| **2** | **Na Maciota** | $N_{sol} \in [4, 7]$ com $F_1 \le 5$, ou $N_{sol} \in [2, 3]$ com $A_{\min} \le 4$ | Fluido. Exige atenção pontual nas quinas, mas raramente gera becos sem saída traumáticos. |
| **3** | **Fora da Curva** | $N_{sol} \in [2, 3]$ com $A_{\min} \ge 5$, ou $N_{sol} = 1$ com $F_1 < 5$ | Exige planejamento de espaço. A unicidade ou semi-unicidade pune erros, mas as armadilhas são fáceis de desfazer. |
| **4** | **Gênio** | $N_{sol} = 1$, $F_1 \in [5, 14]$, $T \ge 2$, OU $F_1 \ge 3$ com $A_{\min} \ge 6$ | Falsa sensação contínua de sucesso. O tabuleiro parece quase resolvido até travar na última peça, forçando desmanches parciais. |
| **5** | **Quase Impossível** | $N_{sol} = 1$, $F_1 \ge 15$, $T \ge 4$ e $A_{\min} \ge 4$ (sem super-âncoras) | Ápice do Arapuca. O jogador cai repetidamente em armadilhas de 26 casas preenchidas sem nenhuma pista óbvia de início. Cria a ilusão física de que o quebra-cabeça veio com defeito. |

---

## 6. Catálogo dos 50 Desafios Originais da Estrela (`#001` a `#050`)

Os 50 quebra-cabeças históricos da edição física do jogo *Cilada* (Estrela) constituem o conjunto canônico primário:

| #ID | Composição de Peças | Triominós |
| :---: | :--- | :---: |
| **#001** | `2A 1B 1C 2D 1E 1F 1G 1I 1K 1N` | 4 |
| **#002** | `1A 1B 1C 2D 1E 2F 1G 1J 1K 1M` | 4 |
| **#003** | `1A 1B 2C 1D 1E 2F 1I 1J 1M 1N` | 4 |
| **#004** | `1A 1B 2D 2E 2F 1I 1K 1M 1N` | 4 |
| **#005** | `1A 2B 1C 1D 1E 2F 1I 1J 1K 1M` | 4 |
| **#006** | `1A 2B 3C 1D 1F 1I 1J 1K 1M` | 4 |
| **#007** | `1A 2B 3C 2D 1E 2F 1J 1K` | 2 |
| **#008** | `1A 2B 3C 2D 1H 1K 1L 1N` | 4 |
| **#009** | `1A 3B 2C 2D 1E 2F 1H 1L` | 2 |
| **#010** | `1A 3B 2C 2D 1E 2F 1L 1N` | 2 |
| **#011** | `1A 3B 3C 2D 2F 1G 1I` | 2 |
| **#012** | `2A 1B 1C 1D 1E 2F 1G 1I 1J 1M` | 4 |
| **#013** | `2A 1B 1C 2D 1E 1F 1G 1K 1M 1N` | 4 |
| **#014** | `2A 1B 1C 1D 1E 2F 1G 1H 1I 1J` | 4 |
| **#015** | `2A 1B 1C 1D 1E 2F 1G 1J 1M 1N` | 4 |
| **#016** | `2A 1B 2C 1D 1E 1F 1I 1J 1K 1M` | 4 |
| **#017** | `2A 1B 2C 2D 2E 1F 1H 1N` | 2 |
| **#018** | `2A 1B 3C 2D 1G 1H 1I 1L` | 4 |
| **#019** | `2A 2B 2C 1D 1F 1G 1I 1J 1K` | 4 |
| **#020** | `2A 2B 2C 1D 1F 1G 1J 1L 1N` | 4 |
| **#021** | `2A 2B 3C 1D 1E 2F 1I 1J` | 2 |
| **#022** | `2A 2B 3C 1D 1E 2F 1J 1N` | 2 |
| **#023** | `2A 2B 3C 1D 1J 1K 1L 1M` | 4 |
| **#024** | `2A 2B 3C 2D 1E 1F 1H 1K` | 2 |
| **#025** | `2A 2B 3C 1D 1E 2F 1I 1J` | 2 |
| **#026** | `2A 2B 1F 1G 1I 1J 1K 1M 1N` | 6 |
| **#027** | `2A 3B 1C 2F 1G 1J 1M 1N` | 4 |
| **#028** | `2A 3B 3C 2D 1F 1G 1L` | 2 |
| **#029** | `3A 1B 2C 1D 2E 2F 1I 1J` | 2 |
| **#030** | `3A 1B 2C 1D 2E 2F 1H 1J` | 2 |
| **#031** | `3A 1B 1C 2D 2E 2F 1G 1N` | 2 |
| **#032** | `3A 1B 2C 2D 2E 1F 1K 1M` | 2 |
| **#033** | `3A 2B 1C 1E 1F 1J 1K 1M 1N` | 4 |
| **#034** | `3A 2B 1E 2F 1G 1J 1M 1N` | 4 |
| **#035** | `3A 3B 3C 1D 1F 1G 1H` | 2 |
| **#036** | `3A 3B 2C 1E 2F 1I 1J` | 2 |
| **#037** | `3A 1B 1C 1D 1E 1F 1G 1I 1M 1N` | 4 |
| **#038** | `3A 1B 2C 2D 2E 1F 1H 1L` | 2 |
| **#039** | `3A 1B 3C 1D 1G 1I 1J 1L` | 4 |
| **#040** | `3A 2B 1C 1E 1F 1I 1J 1K 1M` | 4 |
| **#041** | `3A 2B 3C 2D 2E 2F` | 0 |
| **#042** | `3A 2B 2C 1D 1G 1H 1K 1M` | 4 |
| **#043** | `4A 2B 2C 1D 1E 1F 1G 1I` | 2 |
| **#044** | `3A 3C 1D 1E 1I 1J 1L 1N` | 4 |
| **#045** | `3A 2B 3C 1I 1J 1L 1N` | 4 |
| **#046** | `4A 1B 2C 1D 2E 1F 1H 1M` | 2 |
| **#047** | `4A 1B 2C 1D 2E 1F 1I 1M` | 2 |
| **#048** | `4A 3B 3C 1F 1G 1J` | 2 |
| **#049** | `4A 3B 2C 1D 2E 2F` | 0 |
| **#050** | `3B 2D 1E 2F 1K 1L 1M 1N` | 4 |

---

## 7. Interface de Linha de Comando (CLI)

O Arapuca expõe suas funcionalidades através do binário `arapuca` estruturado em subcomandos:

### 7.1 Subcomandos Principais

#### 1. `arapuca solve [HEX]`
Resolve exatamente o quebra-cabeça representado pelo hash hexadecimal de 6 dígitos, desafio original ou ID canônico:
* `[HEX]`: Hash hexadecimal canônica do quebra-cabeça (ex: `E847B1`). Opcional se `--challenge` ou `--id` for fornecido.
* `-c, --challenge <N>`: Número do desafio histórico original do Cilada (1 a 50).
* `--id <N>`: ID canônico no catálogo completo (1 a 508).
* `-r, --render`: Exibe a representação rica do tabuleiro montado em ASCII (espaçoso 7x3 com glifos vazados `◯`, `✕`, `□`, identificação da letra apenas na célula âncora e divisórias internas suprimidas).
* `-g, --grid`: Exibe o tabuleiro quadriculado completo com todas as 28 divisórias explícitas.
* `-s, --stats`: Exibe estatísticas analíticas de ciladas ($F_1$ e $F_2$, índice $I_A$, fator âncora $A_{\min}$, isotropia $I_{iso}$).
* `--format <plain|json>`: Formato de saída (`plain` textual ou `json` canônico estruturado).

#### 2. `arapuca scan`
Varre o espaço combinatório completo (1.410 subconjuntos equilibrados $\rightarrow$ 508 quebra-cabeças viáveis):
* `-s, --sample <N>`: Número de itens exibidos no ranking (padrão: 15).
* `-u, --unique-only`: Filtra exclusivamente problemas com solução única ($N_{sol} = 1$).
* `-l, --level <N>`: Filtra por nível numérico (1 a 5) ou textual (`"Passeio no Parque"`, `"Genio"`, `"Quase Impossivel"`).
* `-c, --min-ciladas <N>`: Filtra quebra-cabeças com $F_1 \ge N$.
* `--sort-by <CAMPO>`: Permite ordenar o ranking por qualquer métrica: `solutions` (padrão), `dead-ends-1`, `dead-ends-2`, `trap-index`, `anchor-min`, `isotropy`, `triominos`, `level`, `hex`.
* `--reverse`: Inverte a ordem de classificação.
* `--format <plain|markdown|json>`: Formato de saída:
  * `plain` (padrão): Tabela ASCII de largura dinâmica (calculada por coluna pelo `max(len)` das peças para alinhamento perfeito).
  * `markdown`: Tabela GFM para conversão direta em PDF (via Obsidian, Pandoc ou Typst), contendo rodapé técnico explicativo das métricas ($F_1, F_2, I_A, A_{\min}, I_{iso}$) e régua de dificuldade.
  * `json`: Array JSON de objetos `CatalogEntry` conforme o schema canônico.

#### 3. `arapuca catalog`
Lista e exporta o catálogo canônico completo (508 puzzles) ou histórico (50 originais):
* `-o, --original`: Exibe exclusivamente os 50 desafios históricos originais do Cilada.
* `--sort-by <CAMPO>`: Permite ordenar por: `id` (padrão), `solutions`, `dead-ends-1`, `dead-ends-2`, `trap-index`, `anchor-min`, `isotropy`, `triominos`, `level`, `hex`.
* `--reverse`: Inverte a ordem de classificação.
* `--format <plain|markdown|json>`: Formatos de saída textual, markdown com rodapé analítico ou JSON estruturado.

#### 4. `arapuca inspect <SEED_HEX>`
Inspeciona as propriedades analíticas detalhadas do quebra-cabeça: total de peças, triominos, soluções, ciladas $F_1$ e $F_2$, índice $I_A$, fator âncora $A_{\min}$, coeficiente $I_{iso}$ e o nível formal.

#### 5. `arapuca board`
Renderiza o tabuleiro oficial $4 \times 7$ vazio com a matriz de formas vazadas (`◯`, `✕`, `□`), contagem de formatos e dimensões.

#### 6. `arapuca pieces`
Lista analiticamente as 14 peças do jogo (`A` a `N`):
* Tipo (Dominó reto ou Triominó em L) e formas geométricas componentes.
* Posições brutas (antes do filtro de ilha).
* Posições inválidas (que isolam células únicas livres com $\text{deg}_R(c) = 0$).
* Posições válidas viáveis.
* Quantidade de peças físicas disponíveis no jogo.
* Opção `--sort-by <coluna>` para ordenação customizada (por `id`, `size`, `raw`, `invalid`, `valid`, `count`).
* Opção `--reverse` para inverter a ordenação.

---

## 8. Configuração Externa, Portabilidade XDG e Variantes

Para garantir flexibilidade sem exigir recompilação de código ao criar variantes (ex.: tabuleiros menores, novas peças ou conjuntos de desafios alternativos), as definições do jogo são desacopladas em arquivo de dados estruturado (`cilada.json` ou `cilada.toml`).

### 8.1 Ordem de Precedência de Resolução (Local-First e XDG Base Directory)
Conforme as normas GOST e a especificação XDG:
1. **Flag CLI explícita:** `--game <ARQUIVO>` ou variável de ambiente `ARAPUCA_GAME_PATH`.
2. **Diretório de trabalho local:** `./cilada.json` ou `./data/cilada.json` (preferência ao contexto de execução).
3. **XDG Config Home:** `$XDG_CONFIG_HOME/arapuca/cilada.json` (ou `~/.config/arapuca/cilada.json`).
4. **XDG Data Dirs:** `$XDG_DATA_HOME/arapuca/cilada.json` (ou `~/.local/share/arapuca/cilada.json`, `/usr/share/arapuca/cilada.json`).
5. **Fallback interno embutido:** Cópia serializada embutida no binário via `include_str!` garantindo resiliência total mesmo se nenhum arquivo externo estiver presente.

### 8.2 Instalação no Sistema (`Makefile`)
O `Makefile` do projeto instala tanto o binário quanto os metadados do jogo:
```makefile
PREFIX  ?= $(HOME)/.local
BINDIR  ?= $(PREFIX)/bin
DATADIR ?= $(PREFIX)/share/arapuca

install: build
	install -d $(DESTDIR)$(BINDIR)
	install -m 755 target/release/arapuca $(DESTDIR)$(BINDIR)/arapuca
	install -d $(DESTDIR)$(DATADIR)
	install -m 644 data/cilada.json $(DESTDIR)$(DATADIR)/cilada.json
```

---

## 9. Schema Canônico de Exportação (JSON)

Cada registro de quebra-cabeça exportado no catálogo obedece ao seguinte schema:

```json
{
  "id": 84,
  "hex": "5B802E",
  "name": "#084",
  "level": "Quase Impossível",
  "difficulty_rank": 5,
  "pieces_summary": "3A 2B 2C 1D 1G 1H 1I 1N",
  "inventory": {
    "A": 3, "B": 2, "C": 2, "D": 1, "E": 0, "F": 0,
    "G": 1, "H": 1, "I": 1, "J": 0, "K": 0, "L": 0, "M": 0, "N": 1
  },
  "metrics": {
    "total_pieces": 12,
    "triominos": 4,
    "solutions": 1,
    "dead_ends_1": 18,
    "dead_ends_2": 52,
    "trap_index": 33.6,
    "anchor_min": 5,
    "isotropy_mean": 8.75
  }
}
```

---

## 10. Catálogo dos 50 Desafios Históricos Originais do Cilada

Abaixo consta a catalogação analítica completa dos 50 desafios históricos originais do manual do jogo, correlacionados aos índices matemáticos e régua formal de dificuldade do Arapuca:

| ID | Orig. | Hash | Peças | Triominós | Soluções | Ciladas F1 | Ciladas F2 | Índice IA | Âncora | Nível |
| :---: | :---: | :--- | :--- | :---: | :---: | :---: | :---: | :---: | :---: | :--- |
| #001 | #01 | `955C93` | 2A 1B 1C 2D 1E 1F 1G 1I 1K 1N | 4 | 2 | 13 | 53 | 28.9 | 3 | [2] Na Maciota |
| #002 | #02 | `59DC91` | 1A 1B 1C 2D 1E 2F 1G 1J 1K 1M | 4 | 3 | 6 | 10 | 9.0 | 3 | [2] Na Maciota |
| #003 | #03 | `CCD591` | 1A 1B 2C 1D 1E 2F 1I 1J 1M 1N | 4 | 9 | 53 | 117 | 88.1 | 4 | [1] Passeio no Parque |
| #004 | #04 | `D4FC11` | 1A 1B 2D 2E 2F 1I 1K 1M 1N | 4 | 2 | 5 | 10 | 8.0 | 3 | [2] Na Maciota |
| #005 | #05 | `5CD4B1` | 1A 2B 1C 1D 1E 2F 1I 1J 1K 1M | 4 | 7 | 29 | 33 | 38.9 | 3 | [2] Na Maciota |
| #006 | #06 | `5C47B1` | 1A 2B 3C 1D 1F 1I 1J 1K 1M | 4 | 4 | 40 | 127 | 78.1 | 3 | [2] Na Maciota |
| #007 | #07 | `18DFB1` | 1A 2B 3C 2D 1E 2F 1J 1K | 2 | 25 | 31 | 80 | 55.0 | 3 | [1] Passeio no Parque |
| #008 | #08 | `B20FB1` | 1A 2B 3C 2D 1H 1K 1L 1N | 4 | 2 | 0 | 20 | 6.0 | 3 | [2] Na Maciota |
| #009 | #09 | `22DDF1` | 1A 3B 2C 2D 1E 2F 1H 1L | 2 | 5 | 4 | 42 | 16.6 | 3 | [2] Na Maciota |
| #010 | #10 | `A0DDF1` | 1A 3B 2C 2D 1E 2F 1L 1N | 2 | 9 | 17 | 59 | 34.7 | 3 | [1] Passeio no Parque |
| #011 | #11 | `05CFF1` | 1A 3B 3C 2D 2F 1G 1I | 2 | 20 | 24 | 85 | 49.5 | 4 | [1] Passeio no Parque |
| #012 | #12 | `4DD493` | 2A 1B 1C 1D 1E 2F 1G 1I 1J 1M | 4 | 2 | 17 | 22 | 23.6 | 4 | [2] Na Maciota |
| #013 | #13 | `D15C93` | 2A 1B 1C 2D 1E 1F 1G 1K 1M 1N | 4 | 6 | 33 | 64 | 52.2 | 3 | [2] Na Maciota |
| #014 | #14 | `0FD493` | 2A 1B 1C 1D 1E 2F 1G 1H 1I 1J | 4 | 5 | 9 | 25 | 16.5 | 3 | [2] Na Maciota |
| #015 | #15 | `C9D493` | 2A 1B 1C 1D 1E 2F 1G 1J 1M 1N | 4 | 5 | 33 | 35 | 43.5 | 4 | [2] Na Maciota |
| #016 | #16 | `5C5593` | 2A 1B 2C 1D 1E 1F 1I 1J 1K 1M | 4 | 10 | 13 | 115 | 47.5 | 3 | [1] Passeio no Parque |
| #017 | #17 | `82FD93` | 2A 1B 2C 2D 2E 2F 1H 1N | 2 | 6 | 25 | 78 | 48.4 | 3 | [2] Na Maciota |
| #018 | #18 | `270F93` | 2A 1B 3C 2D 1G 1H 1I 1L | 4 | 1 | 1 | 3 | 1.9 | 3 | [3] Fora da Curva |
| #019 | #19 | `1D45B3` | 2A 2B 2C 1D 1F 1G 1I 1J 1K | 4 | 4 | 16 | 67 | 36.1 | 3 | [2] Na Maciota |
| #020 | #20 | `A945B3` | 2A 2B 2C 1D 1F 1G 1J 1L 1N | 4 | 5 | 4 | 77 | 27.1 | 3 | [2] Na Maciota |
| #021 | #21 | `0CD7B3` | 2A 2B 3C 1D 1E 2F 1I 1J | 2 | 30 | 53 | 170 | 104.0 | 4 | [1] Passeio no Parque |
| #022 | #22 | `88D7B3` | 2A 2B 3C 1D 1E 2F 1J 1N | 2 | 49 | 70 | 162 | 118.6 | 4 | [1] Passeio no Parque |
| #023 | #23 | `7807B3` | 2A 2B 3C 1D 1J 1K 1L 1M | 4 | 1 | 9 | 47 | 23.1 | 3 | [4] Genio |
| #024 | #24 | `125FB3` | 2A 2B 3C 2D 1E 1F 1H 1K | 2 | 12 | 18 | 88 | 44.4 | 3 | [1] Passeio no Parque |
| #025 | #25 | `0CD7B3` | 2A 2B 3C 1D 1E 2F 1I 1J | 2 | 30 | 53 | 170 | 104.0 | 4 | [1] Passeio no Parque |
| #026 | #26 | `DD4033` | 2A 2B 1F 1G 1I 1J 1K 1M 1N | 6 | 3 | 14 | 3 | 14.9 | 3 | [2] Na Maciota |
| #027 | #27 | `C9C0F3` | 2A 3B 1C 2F 1G 1J 1M 1N | 4 | 8 | 8 | 6 | 9.8 | 4 | [1] Passeio no Parque |
| #028 | #28 | `214FF3` | 2A 3B 3C 2D 1F 1G 1L | 2 | 8 | 3 | 60 | 21.0 | 3 | [1] Passeio no Parque |
| #029 | #29 | `0CF597` | 3A 1B 2C 1D 2E 2F 1I 1J | 2 | 18 | 14 | 63 | 32.9 | 4 | [1] Passeio no Parque |
| #030 | #30 | `0AF597` | 3A 1B 2C 1D 2E 2F 1H 1J | 2 | 4 | 17 | 49 | 31.7 | 3 | [2] Na Maciota |
| #031 | #31 | `81FC97` | 3A 1B 1C 2D 2E 2F 1G 1N | 2 | 3 | 7 | 34 | 17.2 | 4 | [2] Na Maciota |
| #032 | #32 | `507D97` | 3A 1B 2C 2D 2E 1F 1K 1M | 2 | 6 | 4 | 48 | 18.4 | 3 | [2] Na Maciota |
| #033 | #33 | `D850B7` | 3A 2B 1C 1E 1F 1J 1K 1M 1N | 4 | 14 | 26 | 51 | 41.3 | 3 | [1] Passeio no Parque |
| #034 | #34 | `C9D037` | 3A 2B 1E 2F 1G 1J 1M 1N | 4 | 4 | 4 | 3 | 4.9 | 4 | [2] Na Maciota |
| #035 | #35 | `0347F7` | 3A 3B 3C 1D 1F 1G 1H | 2 | 8 | 14 | 6 | 15.8 | 3 | [1] Passeio no Parque |
| #036 | #36 | `0CD1F7` | 3A 3B 2C 1E 2F 1I 1J | 2 | 26 | 20 | 45 | 33.5 | 4 | [1] Passeio no Parque |
| #037 | #37 | `C55497` | 3A 1B 1C 1D 1E 1F 1G 1I 1M 1N | 4 | 5 | 6 | 14 | 10.2 | 4 | [2] Na Maciota |
| #038 | #38 | `227D97` | 3A 1B 2C 2D 2E 1F 1H 1L | 2 | 2 | 0 | 10 | 3.0 | 3 | [2] Na Maciota |
| #039 | #39 | `2D0797` | 3A 1B 3C 1D 1G 1I 1J 1L | 4 | 2 | 1 | 1 | 1.3 | 3 | [2] Na Maciota |
| #040 | #40 | `5C50B7` | 3A 2B 1C 1E 1F 1I 1J 1K 1M | 4 | 11 | 12 | 26 | 19.8 | 3 | [1] Passeio no Parque |
| #041 | #41 | `00FFB7` | 3A 2B 3C 2D 2E 2F | 0 | 42 | 5 | 71 | 26.3 | 4 | [1] Passeio no Parque |
| #042 | #42 | `5305B7` | 3A 2B 2C 1D 1G 1H 1K 1M | 4 | 11 | 15 | 9 | 17.7 | 3 | [1] Passeio no Parque |
| #043 | #43 | `0555BF` | 4A 2B 2C 1D 1E 1F 1G 1I | 2 | 19 | 14 | 2 | 14.6 | 4 | [1] Passeio no Parque |
| #044 | #44 | `AC1787` | 3A 3C 1D 1E 1I 1J 1L 1N | 4 | 2 | 0 | 8 | 2.4 | 3 | [2] Na Maciota |
| #045 | #45 | `AC03B7` | 3A 2B 3C 1I 1J 1L 1N | 4 | 6 | 0 | 19 | 5.7 | 3 | [2] Na Maciota |
| #046 | #46 | `42759F` | 4A 1B 2C 1D 2E 1F 1H 1M | 2 | 6 | 10 | 14 | 14.2 | 3 | [2] Na Maciota |
| #047 | #47 | `44759F` | 4A 1B 2C 1D 2E 1F 1I 1M | 2 | 11 | 14 | 18 | 19.4 | 4 | [1] Passeio no Parque |
| #048 | #48 | `0943FF` | 4A 3B 3C 1F 1G 1J | 2 | 8 | 4 | 6 | 5.8 | 4 | [1] Passeio no Parque |
| #049 | #49 | `00F5FF` | 4A 3B 2C 1D 2E 2F | 0 | 38 | 0 | 26 | 7.8 | 4 | [1] Passeio no Parque |
| #050 | #50 | `F0DC70` | 3B 2D 1E 2F 1K 1L 1M 1N | 4 | 2 | 0 | 0 | 0.0 | 3 | [2] Na Maciota |
