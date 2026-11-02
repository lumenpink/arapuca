# Especificação Técnica: Subcomandos CLI Estruturados (Ticket #2)

## 1. Visão Geral
Esta especificação define a interface de linha de comando estruturada da ferramenta `arapuca` (`arapuca-cli`) e as extensões necessárias na biblioteca de domínio (`arapuca-core`) para suportar a resolução individual de quebra-cabeças com renderização gráfica da disposição das peças no tabuleiro, inspeção detalhada de inventários e varredura combinatória configurável.

## 2. Gramática de Comandos da CLI (`arapuca`)

A CLI adota a gramática de subcomandos via `clap` (derive):

```
arapuca <SUBCOMANDO> [OPÇÕES]
```

### 2.1 Subcomando `solve`
Resolve um quebra-cabeça identificado por sua seed hexadecimal de 24 bits (6 caracteres).

**Sintaxe:**
```bash
arapuca solve <HEX> [--render] [--stats] [--all]
```

**Parâmetros e Flags:**
- `<HEX>`: Seed canônica hexadecimal de 6 caracteres (ex: `E847B1`).
- `-r, --render`: Desenha o tabuleiro 4x7 em formato ASCII/Unicode exibindo a letra identificadora de cada peça em sua respectiva casa.
- `-s, --stats`: Exibe o cálculo detalhado de ciladas (dead ends com 1 e 2 peças restantes).
- `-a, --all`: Busca todas as soluções possíveis (padrão busca ao menos a primeira e informa o total).

### 2.2 Subcomando `scan`
Varre todos os subconjuntos viáveis do tabuleiro aplicando filtros analíticos.

**Sintaxe:**
```bash
arapuca scan [--sample <N>] [--unique-only] [--level <NÍVEL>] [--min-ciladas <N>]
```

**Parâmetros e Flags:**
- `-s, --sample <N>`: Limite de registros na tabela ordenada dos quebra-cabeças mais desafiadores (padrão: 15).
- `-u, --unique-only`: Filtra exclusivamente desafios com solução única (`solutions == 1`).
- `-l, --level <NÍVEL>`: Filtra por nível de dificuldade (`"Quase Impossivel"`, `"Genio"`, `"Fora da Curva"`, etc.).
- `-c, --min-ciladas <N>`: Filtra apenas quebra-cabeças com quantidade de becos sem saída com 1 peça restante maior ou igual a N.

### 2.3 Subcomando `inspect`
Inspeciona as propriedades físicas e geométricas de uma seed sem executar busca exaustiva.

**Sintaxe:**
```bash
arapuca inspect <HEX>
```

**Saída estruturada:**
- Peças selecionadas agrupadas por tipo (ex: `1A 2B 3C 1D 1F 1J 1L 1M 1N`).
- Contagem por tipo de peça (dominós de 2 casas vs triominós de 3 casas).
- Somatório de formas: Bolinhas, Cruzes e Quadrados.
- Percentual de utilização do inventário físico (ex: 12 de 24 peças).

## 3. Extensões de Domínio (`arapuca-core`)

### 3.1 Rastreamento de Soluções (`PlacedPiece` e `BoardSolution`)
- `PlacedPiece`:
  - `piece_idx: usize`
  - `id: char`
  - `mask: u32`
- `BoardSolution`:
  - `placements: Vec<PlacedPiece>`
  - `render_ascii(&self) -> String`: gera uma grade 4x7 onde cada célula exibe o caractere identificador da peça correspondente.

### 3.2 Extensão do `FastSolver`
- `solve_and_capture(&self, inv: &Inventory) -> (SolveStats, Option<BoardSolution>)`:
  Executa a busca capturando a primeira solução encontrada com os posicionamentos exatos das peças no tabuleiro.
