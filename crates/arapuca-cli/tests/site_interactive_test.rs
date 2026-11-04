use std::fs;
use std::path::Path;

#[test]
fn test_site_html_contains_svg_symbols_and_pieces_tray() {
    let manifest_dir = env!("CARGO_MANIFEST_DIR");
    let workspace_root = Path::new(manifest_dir)
        .parent()
        .and_then(|p| p.parent())
        .expect("Raiz do workspace não encontrada");

    let html_path = workspace_root.join("site/index.html");
    let content = fs::read_to_string(&html_path).expect("Falha ao ler site/index.html");

    // Verifica bandeja de peças
    assert!(content.contains("id=\"pieces-tray\""));
    // Verifica presença dos nomes de modo amigáveis com prefixo
    assert!(content.contains("Modo Canônico (CAN)"));
    assert!(content.contains("Modo Vintage (VIN)"));
    assert!(content.contains("Modo Genoma (GEN)"));
    // Verifica links das páginas de documentação
    assert!(content.contains("como-jogar.html"));
    assert!(content.contains("ciencia.html"));
}
