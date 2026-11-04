use std::fs;
use std::path::Path;

#[test]
fn test_site_html_contains_correct_wasm_exports() {
    let manifest_dir = env!("CARGO_MANIFEST_DIR");
    let workspace_root = Path::new(manifest_dir)
        .parent()
        .and_then(|p| p.parent())
        .expect("Raiz do workspace não encontrada");

    let html_path = workspace_root.join("site/index.html");
    let content = fs::read_to_string(&html_path).expect("Falha ao ler site/index.html");

    // Verifica que importa os nomes EXATOS gerados pelo wasm-bindgen
    assert!(content.contains("get_version"));
    assert!(content.contains("export_board_svg_wasm"));
    assert!(content.contains("export_pin_stl_wasm"));
    assert!(content.contains("solve_hex"));
    assert!(!content.contains("wasm_version"));
    assert!(!content.contains("wasm_export_board_svg"));
}
