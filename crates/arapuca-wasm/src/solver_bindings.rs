//! Bindings WASM para resolução exata e captura de soluções.

use arapuca_core::inventory::{format_inventory, hex_to_inventory};
use arapuca_core::metrics::calculate_evil_score;
use arapuca_core::piece::precompute_valid_masks;
use arapuca_core::solver::{FastSolver, classify, compute_anchoring_metrics, compute_trap_index};
use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;

/// Estrutura de dados serializada para relatório de resolução WASM.
#[derive(Serialize, Deserialize)]
pub struct WasmSolveReport {
    pub hex: String,
    pub pieces_summary: String,
    pub solutions: usize,
    pub dead_ends_1: usize,
    pub dead_ends_2: usize,
    pub difficulty: String,
    pub difficulty_rank: u8,
    pub trap_index: f64,
    pub anchor_min: usize,
    pub isotropy_mean: f64,
    pub evil_score: f64,
}

#[derive(Serialize, Deserialize)]
pub struct WasmSolutionCapture {
    pub found: bool,
    pub hex: String,
    pub board: Option<String>,
}

/// Resolve um inventário vintage codificado em hexadecimal de 6 caracteres.
#[wasm_bindgen]
pub fn solve_hex(hex: &str) -> Result<String, String> {
    let inv = hex_to_inventory(hex).map_err(|e| format!("Erro ao decodificar hex: {:?}", e))?;

    let piece_defs = precompute_valid_masks();
    let solver = FastSolver::new(&piece_defs);
    let stats = solver.solve(&inv);

    let triominos = inv.iter().skip(6).sum::<u8>() as usize;
    let (anchor_min, isotropy_mean) = compute_anchoring_metrics(&piece_defs, &inv);
    let trap_index = compute_trap_index(stats.dead_ends_1, stats.dead_ends_2);
    let evil_score = calculate_evil_score(
        (stats.dead_ends_1 * 121 + stats.dead_ends_2 * 100) as u64,
        stats.dead_ends_1,
        stats.solutions,
        anchor_min,
    );
    let diff = classify(stats.solutions, stats.dead_ends_1, triominos, anchor_min)
        .unwrap_or(arapuca_core::solver::Difficulty::Level1);

    let report = WasmSolveReport {
        hex: hex.to_string(),
        pieces_summary: format_inventory(&inv),
        solutions: stats.solutions,
        dead_ends_1: stats.dead_ends_1,
        dead_ends_2: stats.dead_ends_2,
        difficulty: diff.name().to_string(),
        difficulty_rank: diff.as_u8(),
        trap_index: (trap_index * 10.0).round() / 10.0,
        anchor_min,
        isotropy_mean: (isotropy_mean * 100.0).round() / 100.0,
        evil_score: (evil_score * 100.0).round() / 100.0,
    };

    serde_json::to_string(&report).map_err(|e| format!("Erro ao serializar relatório: {}", e))
}

/// Captura e renderiza visualmente a primeira solução encontrada para o inventário hex.
#[wasm_bindgen]
pub fn capture_solution_json(hex: &str) -> Result<String, String> {
    let inv = hex_to_inventory(hex).map_err(|e| format!("Erro ao decodificar hex: {:?}", e))?;

    let piece_defs = precompute_valid_masks();
    let solver = FastSolver::new(&piece_defs);

    let (_stats, sol) = solver.solve_and_capture(&inv);
    let capture = match sol {
        Some(s) => WasmSolutionCapture {
            found: true,
            hex: hex.to_string(),
            board: Some(s.render_merged()),
        },
        None => WasmSolutionCapture {
            found: false,
            hex: hex.to_string(),
            board: None,
        },
    };

    serde_json::to_string(&capture).map_err(|e| format!("Erro ao serializar solução: {}", e))
}
