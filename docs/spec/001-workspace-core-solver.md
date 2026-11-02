# Especificação Técnica: Workspace e Engine do Solver (Ticket #1)

## 1. Visão Geral
Esta especificação define a arquitetura em workspace para o projeto `arapuca`, separando as regras de negócio e algoritmos de resolução (`arapuca-core`) da interface de linha de comando (`arapuca-cli`). O objetivo primordial deste ciclo é viabilizar o cálculo exato do número de soluções possíveis para inventários do jogo de tabuleiro Cilada (Estrela).

## 2. Topologia do Cargo Workspace

```
arapuca/
├── Cargo.toml                  # Workspace raiz com dependências compartilhadas
├── crates/
│   ├── arapuca-core/           # Crate de domínio e motor de resolução (lib)
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs          # Fachada da biblioteca
│   │       ├── shape.rs        # Enums de forma geométrica
│   │       ├── board.rs        # Tabuleiro 4x7 e máscaras de bitboard
│   │       ├── piece.rs        # Inventário físico e rotações geométricas
│   │       ├── inventory.rs    # Combinatória de peças e conversão hex/seed
│   │       └── solver.rs       # Backtracking de Exact Cover e contagem de soluções
│   └── arapuca-cli/            # Interface de terminal (binário)
│       ├── Cargo.toml
│       └── src/
│           └── main.rs         # Ponto de entrada CLI
```

## 3. Contratos de Domínio (`arapuca-core`)

### 3.1 Formas (`Shape`)
- `Shape::Circle` (Bolinha / `b`, índice 0)
- `Shape::Cross` (Cruz / `c`, índice 1)
- `Shape::Square` (Quadrado / `q`, índice 2)

### 3.2 Tabuleiro (`Board`)
- Dimensões canônicas: 4 linhas por 7 colunas = 28 células.
- Representação interna: `u32` (bitboard), onde cada bit `0..28` representa uma coordenada `(linha, coluna)`.
- Tabuleiro oficial Estrela:
  - Linha 0: B B C C C B Q
  - Linha 1: B Q Q Q C Q C
  - Linha 2: Q B C B B Q B
  - Linha 3: Q B C Q C C B
  - Contagem total obrigatória: 10 Bolinhas, 9 Cruzes, 9 Quadrados.

### 3.3 Peças Físicas e Rotações (`PieceDef`)
- 14 tipos distintos de peças (`A` até `N`), totalizando 24 peças no jogo físico:
  - Dominós (`A` a `F`): tamanho 2.
  - Triominós L (`G` a `N`): tamanho 3.
- Pré-computação de máscaras válidas: para cada rotação e posição no tabuleiro, calcula-se a máscara `u32` se todas as células da peça coincidirem com os formatos exigidos nas casas correspondentes.

### 3.4 Inventário e Seeds (`Inventory`)
- `Inventory`: array fixo `[u8; 14]`.
- Conversão Bidirecional:
  - `inventory_to_hex(&Inventory) -> String` (codifica para hash hex de 6 caracteres).
  - `hex_to_inventory(&str) -> Result<Inventory, SeedError>` (decodifica de volta para inventário físico).

### 3.5 Solver (`Solver`)
- `Solver::new(piece_defs: &'a [PieceDef])`: inicializa com as definições de máscaras pré-computadas.
- `count_solutions(&self, inv: &Inventory) -> usize`: calcula a quantidade exata de soluções válidas preenchendo as 28 casas.
- `solve(&self, inv: &Inventory) -> SolveStats`: calcula soluções e becos sem saída (ciladas com 1 ou 2 peças restantes).
