# Especificação — Ticket #8: Subcomando Pieces, Alinhamento Dinâmico e Markdown no Scan

## 1. Objetivo
Implementar na interface CLI (`arapuca-cli`):
1. Subcomando `pieces`: catálogo detalhado das 14 peças físicas do jogo com métricas brutas, descartadas por poda topológica e válidas, além de suporte a ordenação por qualquer coluna.
2. Alinhamento dinâmico da tabela do subcomando `scan`, eliminando truncamentos e deslocamentos.
3. Ordenação flexível no `scan` via `--sort-by` e `--reverse`.
4. Formato de exportação `--format markdown` no `scan` contendo tabela GFM e rodapé analítico explicativo para conversão em PDF.

## 2. Requisitos Técnicos

### 2.1 Subcomando `arapuca pieces`
- Opções:
  - `--sort-by <CAMPO>`: `id` (padrão), `size`, `raw`, `invalid`, `valid`, `count`.
  - `--reverse`: inverte a ordenação.
- Exibição:
  - Tabela formatada contendo colunas: `Peça`, `Tipo`, `Formas`, `Encaixes Brutos`, `Ilhas Órfãs (Inválidas)`, `Válidas`, `Quantidade`.

### 2.2 Alinhamento Dinâmico no `scan`
- A largura da coluna `Peças` deve ser calculada dinamicamente:
  `let pieces_width = sample_puzzles.iter().map(|p| p.pieces_str.len()).max().unwrap_or(25).max(5);`
- Assegurar que os separadores da tabela acompanhem a largura dinâmica calculada.

### 2.3 Ordenação Flexível no `scan`
- `--sort-by <CAMPO>`:
  - `solutions` (padrão)
  - `ciladas` / `dead-ends-1`
  - `dead-ends-2`
  - `trap-index` / `ia`
  - `anchor-min` / `anchor`
  - `isotropy`
  - `triominos`
  - `level`
  - `hex`
- `--reverse`: inverte a ordem.

### 2.4 Formato Markdown
- `--format <plain|markdown>` (padrão: `plain`).
- Quando `markdown` for selecionado:
  - Emite a tabela no formato GitHub Flavored Markdown (`| Col | Col |`).
  - Inclui rodapé técnico documentando o significado de cada métrica ($F_1, F_2, I_A, A_{\min}, I_{iso}$) e a régua de 5 níveis.
