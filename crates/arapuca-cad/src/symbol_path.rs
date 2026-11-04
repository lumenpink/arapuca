//! Geração de paths vetoriais 2D (SVG) para os 4 símbolos táteis $D_4$ simplesmente conexos.

use arapuca_core::symbol::Symbol;
use std::f64::consts::PI;

/// Gera a string do atributo `d` de um path SVG para um dos símbolos táteis canônicos.
///
/// Todas as figuras geradas são polígonos simplesmente conexos ($\beta_0=1, \beta_1=0$),
/// fechados com `Z` e centralizados em `(cx, cy)` com raio característico `r`.
pub fn render_symbol_svg_path(symbol: Symbol, cx: f64, cy: f64, r: f64) -> String {
    match symbol {
        Symbol::Star => {
            // Estrela de 4 pontas nas diagonais (45°, 135°, 225°, 315°)
            // Raio externo nas pontas = r, raio interno nos vales ortogonais = r * 0.382
            let r_inner = r * 0.382;
            let mut points = Vec::with_capacity(8);
            for i in 0..8 {
                let angle = (i as f64) * PI / 4.0 + (PI / 4.0);
                let radius = if i % 2 == 0 { r } else { r_inner };
                let x = cx + radius * angle.cos();
                let y = cy + radius * angle.sin();
                points.push((x, y));
            }
            let mut path = format!("M {:.3} {:.3}", points[0].0, points[0].1);
            for p in &points[1..] {
                path.push_str(&format!(" L {:.3} {:.3}", p.0, p.1));
            }
            path.push_str(" Z");
            path
        }
        Symbol::Clover => {
            // Trevo de 4 folhas voltado para os eixos ortogonais (0°, 90°, 180°, 270°)
            // Raio externo nos lóbulos = r, raio reentrante nas diagonais = r * 0.42
            let r_inner = r * 0.42;
            let mut points = Vec::with_capacity(16);
            for i in 0..16 {
                let angle = (i as f64) * 2.0 * PI / 16.0;
                // Modulação suave harmônica com simetria 4
                let factor = (4.0 * angle).cos();
                let radius = r_inner + (r - r_inner) * (0.5 + 0.5 * factor);
                let x = cx + radius * angle.cos();
                let y = cy + radius * angle.sin();
                points.push((x, y));
            }
            let mut path = format!("M {:.3} {:.3}", points[0].0, points[0].1);
            for p in &points[1..] {
                path.push_str(&format!(" L {:.3} {:.3}", p.0, p.1));
            }
            path.push_str(" Z");
            path
        }
        Symbol::Circle => {
            // Círculo maciço de curvatura constante
            format!(
                "M {:.3} {:.3} A {:.3} {:.3} 0 1 0 {:.3} {:.3} A {:.3} {:.3} 0 1 0 {:.3} {:.3} Z",
                cx - r,
                cy,
                r,
                r,
                cx + r,
                cy,
                r,
                r,
                cx - r,
                cy
            )
        }
        Symbol::Diamond => {
            // Losango / quadrado reto de vértices nas diagonais ou eixos
            format!(
                "M {:.3} {:.3} L {:.3} {:.3} L {:.3} {:.3} L {:.3} {:.3} Z",
                cx,
                cy - r,
                cx + r,
                cy,
                cx,
                cy + r,
                cx - r,
                cy
            )
        }
    }
}
