# Especificação Técnica: Representação Gráfica do Tabuleiro em ASCII (Ticket #4)

## 1. Visão Geral
Esta especificação estabelece os algoritmos e formatos visuais para renderização gráfica do tabuleiro do jogo Cilada (4x7) em arte ASCII/Unicode, permitindo visualizar com clareza a disposição das 28 células e a montagem física das peças contíguas.

## 2. Formatos de Renderização (`BoardSolution`)

### 2.1 Modo Grade Canônica Box-Drawing (`render_grid`)
Exibe o tabuleiro 4x7 delimitado por caracteres de desenho de caixas (*box-drawing* `┌`, `─`, `┬`, `┐`, `│`, `├`, `┼`, `┤`, `└`, `┴`, `┘`), com cada casa isolada exibindo o identificador da peça correspondente:

```text
┌───┬───┬───┬───┬───┬───┬───┐
│ L │ L │ B │ D │ D │ N │ N │
├───┼───┼───┼───┼───┼───┼───┤
│ C │ L │ B │ C │ M │ M │ N │
├───┼───┼───┼───┼───┼───┼───┤
│ C │ A │ A │ C │ M │ J │ F │
├───┼───┼───┼───┼───┼───┼───┤
│ C │ C │ B │ B │ J │ J │ F │
└───┴───┴───┴───┴───┴───┴───┘
```

### 2.2 Modo Peças Montadas / Contíguas (`render_merged`)
Conforme concepção visual inovadora, este modo remove as paredes e linhas intermediárias internas entre células adjacentes que pertencem à **mesma peça colocada**, mantendo apenas as divisórias externas entre peças distintas e as bordas perimetrais do tabuleiro.

Dessa forma, os dominós (2 células) e triominós (3 células em formato de L) aparecem visualmente fundidos como peças físicas inteiriças encaixadas na grade:
- Se duas células vizinhas horizontais pertencem à mesma peça, a parede vertical `│` entre elas é suprimida (` `).
- Se duas células vizinhas verticais pertencem à mesma peça, a linha horizontal `───` entre elas é suprimida (`   `).
- Os vértices de junção calculam dinamicamente a conexão de suas 4 direções (Norte, Sul, Leste, Oeste), gerando os cantos adequados (`┌`, `┐`, `└`, `┘`, `┬`, `┴`, `├`, `┤`, `┼`, `│`, `─` ou vazio).

## 3. Contratos de API em `arapuca-core`

```rust
impl BoardSolution {
    /// Renderiza a grade padrão com moldura completa e divisórias entre todas as casas.
    pub fn render_grid(&self) -> String;

    /// Renderiza o tabuleiro unificando as células da mesma peça sem divisórias internas.
    pub fn render_merged(&self) -> String;
}
```

## 4. Integração na CLI (`arapuca-cli`)

- No subcomando `solve <HEX> --render`:
  - Por padrão, exibe a representação gráfica rica com as peças montadas (`render_merged`).
  - Flag `--grid` / `-g`: alterna para a grade completa com divisórias em todas as casas (`render_grid`).
- Adiciona o subcomando `board` na CLI para exibir o gabarito do tabuleiro original (formas B, C, Q).
