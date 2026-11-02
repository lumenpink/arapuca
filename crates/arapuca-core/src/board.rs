//! Representação e geometria do tabuleiro de 28 casas do jogo Cilada.

use crate::shape::Shape;

pub const BOARD_ROWS: usize = 4;
pub const BOARD_COLS: usize = 7;
pub const BOARD_CELLS: usize = 28;

pub const BOARD_FULL_MASK: u32 = (1 << BOARD_CELLS) - 1;

/// Tabuleiro oficial Cilada (4 linhas x 7 colunas = 28 casas)
/// Linha 0: b b c c c b q
/// Linha 1: b q q q c q c
/// Linha 2: q b c b b q b
/// Linha 3: q b c q c c b
pub const BOARD: [Shape; BOARD_CELLS] = [
    Shape::Circle,
    Shape::Circle,
    Shape::Cross,
    Shape::Cross,
    Shape::Cross,
    Shape::Circle,
    Shape::Square,
    Shape::Circle,
    Shape::Square,
    Shape::Square,
    Shape::Square,
    Shape::Cross,
    Shape::Square,
    Shape::Cross,
    Shape::Square,
    Shape::Circle,
    Shape::Cross,
    Shape::Circle,
    Shape::Circle,
    Shape::Square,
    Shape::Circle,
    Shape::Square,
    Shape::Circle,
    Shape::Cross,
    Shape::Square,
    Shape::Cross,
    Shape::Cross,
    Shape::Circle,
];

/// Converte coordenadas (linha, coluna) em índice linear `0..28`.
pub const fn pos_to_index(row: usize, col: usize) -> usize {
    row * BOARD_COLS + col
}

/// Converte índice linear `0..28` em coordenadas `(linha, coluna)`.
pub const fn index_to_pos(index: usize) -> (usize, usize) {
    (index / BOARD_COLS, index % BOARD_COLS)
}

/// Renderiza o tabuleiro oficial vazio em formato box-drawing espaçoso exibindo os glifos vazados ('◯', '✕', '□').
pub fn render_board() -> String {
    let mut out = String::new();
    out.push_str("┌───────┬───────┬───────┬───────┬───────┬───────┬───────┐\n");
    for r in 0..BOARD_ROWS {
        // Linha 1: espaçamento
        out.push('│');
        for _ in 0..BOARD_COLS {
            out.push_str("       │");
        }
        out.push('\n');

        // Linha 2: glifo centralizado
        out.push('│');
        for c in 0..BOARD_COLS {
            let shape = BOARD[pos_to_index(r, c)];
            out.push_str("   ");
            out.push(shape.to_glyph());
            out.push_str("   │");
        }
        out.push('\n');

        // Linha 3: espaçamento
        out.push('│');
        for _ in 0..BOARD_COLS {
            out.push_str("       │");
        }
        out.push('\n');

        if r + 1 < BOARD_ROWS {
            out.push_str("├───────┼───────┼───────┼───────┼───────┼───────┼───────┤\n");
        }
    }
    out.push_str("└───────┴───────┴───────┴───────┴───────┴───────┴───────┘");
    out
}
