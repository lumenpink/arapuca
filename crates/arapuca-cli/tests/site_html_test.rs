use std::fs;
use std::path::Path;

#[test]
fn test_site_html_contains_wasm_loader_and_board_grid() {
    let manifest_dir = env!("CARGO_MANIFEST_DIR");
    let workspace_root = Path::new(manifest_dir)
        .parent()
        .and_then(|p| p.parent())
        .expect("Raiz do workspace não encontrada");

    let html_path = workspace_root.join("site/index.html");
    let content = fs::read_to_string(&html_path)
        .expect("Falha ao ler site/index.html");

    // Verifica integração com o módulo Wasm
    assert!(content.contains("./pkg/arapuca_wasm.js"));
    // Verifica elementos fundamentais da interface
    assert!(content.contains("id=\"board-container\"") || content.contains("id=\"board\""));
    assert!(content.contains("CAN#DAY"));
    assert!(content.contains("btn-solve") || content.contains("id=\"solve-btn\""));
}
