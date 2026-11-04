//! Bindings WebAssembly (WASM) para Arapuca 2.0.
//!
//! Permite execução non-blocking do resolvedor, gerador procedural e exportadores CAD.

use wasm_bindgen::prelude::*;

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
