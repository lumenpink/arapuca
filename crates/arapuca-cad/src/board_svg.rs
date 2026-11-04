//! Exportador 2D SVG do tabuleiro macho canônico para corte e gravação a laser.

use crate::params::CadParams;
use crate::symbol_path::render_symbol_svg_path;
use arapuca_core::can::{CAN_COLS, CAN_ROWS, CanBoard};

/// Margem de moldura ao redor da área ativa em mm.
pub const BOARD_MARGIN_MM: f64 = 10.0;

/// Exporta o tabuleiro macho oficial 8x5 com pinos elevados em formato vetorial SVG.
///
/// Utiliza padrão cromático industrial para cortadoras a laser:
/// - Vermelho (`#FF0000`): Corte passante de contorno externo e geometrias dos pinos.
/// - Azul (`#0000FF`): Gravação/marcação das linhas de alinhamento e grade.
pub fn export_male_board_svg(board: &CanBoard, params: &CadParams) -> String {
    let margin = 10.0;
    let grid_w = CAN_COLS as f64 * params.cell_pitch;
    let grid_h = CAN_ROWS as f64 * params.cell_pitch;
    let total_w = grid_w + 2.0 * margin;
    let total_h = grid_h + 2.0 * margin;

    let mut svg = String::with_capacity(4096);

    svg.push_str(&format!(
        "<svg width=\"{:.1}mm\" height=\"{:.1}mm\" viewBox=\"0 0 {:.1} {:.1}\" xmlns=\"http://www.w3.org/2000/svg\">\n",
        total_w, total_h, total_w, total_h
    ));

    // Camada de corte passante: Contorno externo do tabuleiro
    svg.push_str(&format!(
        "  <!-- Borda externa (Corte Passante) -->\n  <rect x=\"0\" y=\"0\" width=\"{:.1}\" height=\"{:.1}\" rx=\"3.0\" fill=\"none\" stroke=\"#FF0000\" stroke-width=\"0.1\"/>\n",
        total_w, total_h
    ));

    // Camada de gravação: Linhas de guia da grade
    svg.push_str("  <!-- Guias de alinhamento e colagem (Gravação Azul) -->\n  <g fill=\"none\" stroke=\"#0000FF\" stroke-width=\"0.05\">\n");
    for c in 0..=CAN_COLS {
        let x = margin + c as f64 * params.cell_pitch;
        svg.push_str(&format!(
            "    <line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\"/>\n",
            x,
            margin,
            x,
            margin + grid_h
        ));
    }
    for r in 0..=CAN_ROWS {
        let y = margin + r as f64 * params.cell_pitch;
        svg.push_str(&format!(
            "    <line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\"/>\n",
            margin,
            y,
            margin + grid_w,
            y
        ));
    }
    svg.push_str("  </g>\n");

    // Camada de corte: Símbolos táteis e obstáculos fixos
    svg.push_str("  <!-- Pinos dos símbolos e obstáculos (Corte Vermelho) -->\n  <g fill=\"none\" stroke=\"#FF0000\" stroke-width=\"0.1\">\n");
    let kerf_radius = params.symbol_radius + (params.kerf / 2.0);

    for r in 0..CAN_ROWS {
        for c in 0..CAN_COLS {
            let cx = margin + (c as f64 + 0.5) * params.cell_pitch;
            let cy = margin + (r as f64 + 0.5) * params.cell_pitch;

            if let Some(symbol) = board.get(r, c) {
                let path_d = render_symbol_svg_path(symbol, cx, cy, kerf_radius);
                svg.push_str(&format!("    <path d=\"{}\"/>\n", path_d));
            } else {
                // Obstáculo fixo (bloco maciço com folga de encaixe)
                let half_size = (params.cell_pitch / 2.0) - params.piece_clearance;
                svg.push_str(&format!(
                    "    <rect x=\"{:.3}\" y=\"{:.3}\" width=\"{:.3}\" height=\"{:.3}\" rx=\"1.0\"/>\n",
                    cx - half_size,
                    cy - half_size,
                    2.0 * half_size,
                    2.0 * half_size
                ));
            }
        }
    }
    svg.push_str("  </g>\n");

    svg.push_str("</svg>\n");
    svg
}
