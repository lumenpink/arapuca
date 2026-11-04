use std::fs;
use std::path::Path;

#[test]
fn test_como_jogar_page_structure() {
    let manifest_dir = env!("CARGO_MANIFEST_DIR");
    let workspace_root = Path::new(manifest_dir)
        .parent()
        .and_then(|p| p.parent())
        .expect("Raiz do workspace não encontrada");

    let page_path = workspace_root.join("site/como-jogar.html");
    let content = fs::read_to_string(&page_path)
        .expect("Falha ao ler site/como-jogar.html");

    assert!(content.contains("Como Jogar Arapuca"));
    assert!(content.contains("Regra de Ouro"));
    assert!(content.contains("Modo Canônico (CAN)"));
    assert!(content.contains("Modo Vintage (VIN)"));
    assert!(content.contains("Modo Genoma (GEN)"));
    assert!(content.contains("index.html"));
}
