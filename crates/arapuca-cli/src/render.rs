//! Módulo de renderização rica para o Arapuca CLI.

use arapuca_core::can::{CAN_COLS, CAN_OBSTACLES_COORDS, CAN_ROWS, CanBoard};
use arapuca_core::symbol::Symbol;

/// Renderiza o tabuleiro oficial canônico 8x5 com obstáculos (XX) e símbolos táteis (E, T, C).
pub fn render_canonical_board() -> String {
    let board = CanBoard::official();
    let mut out = String::new();
    out.push_str("┌───────┬───────┬───────┬───────┬───────┬───────┬───────┬───────┐\n");
    for r in 0..CAN_ROWS {
        // Linha 1: espaçamento
        out.push('│');
        for _ in 0..CAN_COLS {
            out.push_str("       │");
        }
        out.push('\n');

        // Linha 2: glifo ou obstáculo
        out.push('│');
        for c in 0..CAN_COLS {
            if is_canonical_obstacle(r, c) {
                out.push_str("  XX   │");
            } else {
                let sym = board.get(r, c);
                let ch = match sym {
                    Some(Symbol::E) => 'E',
                    Some(Symbol::T) => 'T',
                    Some(Symbol::C) => 'C',
                    Some(Symbol::L) => 'L',
                    None => ' ',
                };
                out.push_str(&format!("   {}   │", ch));
            }
        }
        out.push('\n');

        // Linha 3: espaçamento
        out.push('│');
        for _ in 0..CAN_COLS {
            out.push_str("       │");
        }
        out.push('\n');

        if r + 1 < CAN_ROWS {
            out.push_str("├───────┼───────┼───────┼───────┼───────┼───────┼───────┼───────┤\n");
        }
    }
    out.push_str("└───────┴───────┴───────┴───────┴───────┴───────┴───────┴───────┘");
    out
}

fn is_canonical_obstacle(r: usize, c: usize) -> bool {
    CAN_OBSTACLES_COORDS.contains(&(r, c))
}

/// Renderiza tabuleiro arbitrário com dimensões dadas, obstáculos e símbolos
pub fn render_topology_board(
    rows: usize,
    cols: usize,
    obstacles: &[(usize, usize)],
    symbols: &[Option<Symbol>],
) -> String {
    let mut out = String::new();
    let col_border = "───────┬".repeat(cols.saturating_sub(1));
    out.push_str(&format!("┌{}───────┐\n", col_border));

    for r in 0..rows {
        out.push('│');
        for _ in 0..cols {
            out.push_str("       │");
        }
        out.push('\n');

        out.push('│');
        for c in 0..cols {
            if obstacles.contains(&(r, c)) {
                out.push_str("  XX   │");
            } else {
                let idx = r * cols + c;
                let ch = match symbols.get(idx).copied().flatten() {
                    Some(Symbol::E) => 'E',
                    Some(Symbol::T) => 'T',
                    Some(Symbol::C) => 'C',
                    Some(Symbol::L) => 'L',
                    None => ' ',
                };
                out.push_str(&format!("   {}   │", ch));
            }
        }
        out.push('\n');

        out.push('│');
        for _ in 0..cols {
            out.push_str("       │");
        }
        out.push('\n');

        if r + 1 < rows {
            let mid_border = "───────┼".repeat(cols.saturating_sub(1));
            out.push_str(&format!("├{}───────┤\n", mid_border));
        }
    }

    let bot_border = "───────┴".repeat(cols.saturating_sub(1));
    out.push_str(&format!("└{}───────┘", bot_border));
    out
}
