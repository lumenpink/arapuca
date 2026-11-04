//! Bindings WebAssembly (WASM) para Arapuca 2.0.
//!
//! Permite execução non-blocking do resolvedor, gerador procedural e exportadores CAD.

pub mod cad_bindings;
pub mod solver_bindings;
pub mod worker_bindings;

use wasm_bindgen::prelude::*;

pub use cad_bindings::{
    export_board_svg_wasm, export_piece_dxf_wasm, export_pin_stl_wasm, get_catalog_entry_wasm,
};
pub use solver_bindings::{WasmSolutionCapture, WasmSolveReport, capture_solution_json, solve_hex};
pub use worker_bindings::{
    WasmMonteCarloReport, WasmResolvedIdentifier, evaluate_genome_monte_carlo,
    resolve_challenge_identifier,
};

/// Retorna a versão canônica do motor Arapuca compilado em WebAssembly.
#[wasm_bindgen]
pub fn get_version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}

/// Retorna se o runtime atual é WebAssembly (wasm32).
#[wasm_bindgen]
pub fn is_wasm() -> bool {
    cfg!(target_arch = "wasm32")
}
