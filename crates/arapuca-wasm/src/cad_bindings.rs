//! Bindings WASM para exportação CAD e consulta instantânea aos catálogos dos 3 namespaces.

use arapuca_cad::board_svg::export_male_board_svg;
use arapuca_cad::dxf::{PieceFaceSide, export_piece_lamina_dxf};
use arapuca_cad::params::CadParams;
use arapuca_cad::stl::generate_tactile_pin_stl;
use arapuca_core::can::{CAN_PIECES, CanBoard};
use arapuca_core::catalog::build_vin_catalog;
use arapuca_core::piece::precompute_valid_masks;
use arapuca_core::symbol::Symbol;
use wasm_bindgen::prelude::*;

/// Exporta o tabuleiro oficial 8x5 com pinos elevados em formato vetorial SVG.
#[wasm_bindgen]
pub fn export_board_svg_wasm() -> String {
    let board = CanBoard::official();
    let params = CadParams::default();
    export_male_board_svg(&board, &params)
}

/// Exporta a lâmina 2D (Face A ou B) de uma das 20 peças oficiais do modo CAN em formato DXF.
#[wasm_bindgen]
pub fn export_piece_dxf_wasm(piece_id: &str, is_face_b: bool) -> Result<String, String> {
    let piece = CAN_PIECES
        .iter()
        .find(|p| p.id.eq_ignore_ascii_case(piece_id))
        .ok_or_else(|| format!("Peça '{}' não encontrada no catálogo CAN", piece_id))?;

    let face = if is_face_b {
        PieceFaceSide::FaceB
    } else {
        PieceFaceSide::FaceA
    };
    let params = CadParams::default();

    Ok(export_piece_lamina_dxf(piece, face, &params))
}

/// Exporta a malha 3D STL de um pino tátil correspondente ao símbolo ('E', 'T', 'C', 'L').
#[wasm_bindgen]
pub fn export_pin_stl_wasm(symbol_char: char) -> Result<String, String> {
    let symbol = match symbol_char.to_ascii_uppercase() {
        'E' => Symbol::E,
        'T' => Symbol::T,
        'C' => Symbol::C,
        'L' => Symbol::L,
        _ => {
            return Err(format!(
                "Símbolo inválido: '{}' (esperado: E, T, C, L)",
                symbol_char
            ));
        }
    };

    let params = CadParams::default();
    let mesh = generate_tactile_pin_stl(symbol, &params);
    Ok(mesh.to_ascii_stl())
}

/// Consulta os dados e métricas de um quebra-cabeça no catálogo por seu identificador (ex: `VIN#001`).
#[wasm_bindgen]
pub fn get_catalog_entry_wasm(identifier: &str) -> Result<String, String> {
    if let Some(num_str) = identifier.strip_prefix("VIN#") {
        let id: usize = num_str
            .parse()
            .map_err(|_| "ID inválido em VIN#".to_string())?;

        let piece_defs = precompute_valid_masks();
        let catalog = build_vin_catalog(&piece_defs, None);

        let entry = catalog
            .iter()
            .find(|e| e.id == id)
            .ok_or_else(|| format!("Quebra-cabeça VIN#{} não encontrado (válidos: 1 a 508)", id))?;

        return serde_json::to_string(entry)
            .map_err(|e| format!("Erro ao serializar entrada do catálogo: {}", e));
    }

    Err(format!(
        "Namespace ou formato não suportado para consulta direta: {}",
        identifier
    ))
}
