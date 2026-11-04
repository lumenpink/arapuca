//! Exportador 2D DXF padrão industrial com camadas de corte passante e gravação.

use crate::params::CadParams;
use arapuca_core::can::{CanPieceDef, CanShape};

/// Face da lâmina do tetraminó em sanduíche.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PieceFaceSide {
    /// Lâmina da Face A (geometria base canônica).
    FaceA,
    /// Lâmina da Face B (geometria espelhada).
    FaceB,
}

/// Retorna as 4 coordenadas locais das células do tetraminó.
///
/// As coordenadas são normalizadas a partir da origem (0, 0).
pub fn get_tetromino_coords(shape: CanShape, face: PieceFaceSide) -> [(usize, usize); 4] {
    let base = match shape {
        CanShape::L => [(0, 0), (1, 0), (2, 0), (2, 1)],
        CanShape::Z => [(0, 0), (0, 1), (1, 1), (1, 2)],
        CanShape::T => [(0, 0), (0, 1), (0, 2), (1, 1)],
        CanShape::I => [(0, 0), (0, 1), (0, 2), (0, 3)],
        CanShape::O => [(0, 0), (0, 1), (1, 0), (1, 1)],
    };

    match face {
        PieceFaceSide::FaceA => base,
        PieceFaceSide::FaceB => {
            // Espelhamento na coordenada horizontal (eixo Y)
            let max_c = base.iter().map(|&(_, c)| c).max().unwrap_or(0);
            [
                (base[0].0, max_c - base[0].1),
                (base[1].0, max_c - base[1].1),
                (base[2].0, max_c - base[2].1),
                (base[3].0, max_c - base[3].1),
            ]
        }
    }
}

/// Exporta uma lâmina fêmea (Face A ou B) de uma peça em formato DXF com camadas CUT e ENGRAVE.
pub fn export_piece_lamina_dxf(
    piece: &CanPieceDef,
    face: PieceFaceSide,
    params: &CadParams,
) -> String {
    let coords = get_tetromino_coords(piece.shape, face);
    let face_suffix = match face {
        PieceFaceSide::FaceA => "A",
        PieceFaceSide::FaceB => "B",
    };
    let label = format!("{}-{}", piece.id, face_suffix);

    let mut dxf = String::with_capacity(2048);

    // Seção HEADER
    dxf.push_str("  0\nSECTION\n  2\nHEADER\n  0\nENDSEC\n");

    // Seção TABLES com camadas CUT (vermelho ACI 1) e ENGRAVE (azul ACI 5)
    dxf.push_str("  0\nSECTION\n  2\nTABLES\n  0\nTABLE\n  2\nLAYER\n");
    dxf.push_str("  0\nLAYER\n  2\nCUT\n 70\n  0\n 62\n  1\n  6\nCONTINUOUS\n");
    dxf.push_str("  0\nLAYER\n  2\nENGRAVE\n 70\n  0\n 62\n  5\n  6\nCONTINUOUS\n");
    dxf.push_str("  0\nENDTAB\n  0\nENDSEC\n");

    // Seção BLOCKS
    dxf.push_str("  0\nSECTION\n  2\nBLOCKS\n  0\nENDSEC\n");

    // Seção ENTITIES
    dxf.push_str("  0\nSECTION\n  2\nENTITIES\n");

    // Camada CUT: Círculos dos furos centrais de cada uma das 4 células
    let hole_radius = params.symbol_radius - (params.kerf / 2.0);
    for &(r, c) in &coords {
        let cx = (c as f64 + 0.5) * params.cell_pitch;
        let cy = (r as f64 + 0.5) * params.cell_pitch;

        dxf.push_str(&format!(
            "  0\nCIRCLE\n  8\nCUT\n 10\n{:.3}\n 20\n{:.3}\n 30\n0.0\n 40\n{:.3}\n",
            cx, cy, hole_radius
        ));
    }

    // Camada ENGRAVE: Identificador gravado a laser
    let label_x = (coords[0].1 as f64 + 0.2) * params.cell_pitch;
    let label_y = (coords[0].0 as f64 + 0.2) * params.cell_pitch;
    dxf.push_str(&format!(
        "  0\nTEXT\n  8\nENGRAVE\n 10\n{:.3}\n 20\n{:.3}\n 30\n0.0\n 40\n2.5\n  1\n{}\n",
        label_x, label_y, label
    ));

    dxf.push_str("  0\nENDSEC\n  0\nEOF\n");
    dxf
}
