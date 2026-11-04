use std::fs;
use std::path::Path;

#[test]
fn test_ciencia_page_structure() {
    let manifest_dir = env!("CARGO_MANIFEST_DIR");
    let workspace_root = Path::new(manifest_dir)
        .parent()
        .and_then(|p| p.parent())
        .expect("Raiz do workspace não encontrada");

    let page_path = workspace_root.join("site/ciencia.html");
    let content = fs::read_to_string(&page_path)
        .expect("Falha ao ler site/ciencia.html");

    assert!(content.contains("A Ciência da Arapuca"));
    assert!(content.contains("Exact Cover"));
    assert!(content.contains("Escore de Maldade"));
    assert!(content.contains("Feistel"));
    assert!(content.contains("D_4") || content.contains("D4"));
    assert!(content.contains("index.html"));
}
