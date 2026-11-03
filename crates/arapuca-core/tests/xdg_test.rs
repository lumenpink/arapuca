use std::path::Path;

#[test]
fn test_cilada_json_file_exists_and_parses() {
    let manifest_dir = env!("CARGO_MANIFEST_DIR");
    let repo_root = Path::new(manifest_dir)
        .parent()
        .and_then(|p| p.parent())
        .expect("Raiz do repositório deve existir");

    let json_path = repo_root.join("data").join("cilada.json");
    assert!(
        json_path.exists(),
        "data/cilada.json deve existir na raiz do projeto"
    );

    let content = std::fs::read_to_string(&json_path).expect("Falha ao ler data/cilada.json");
    assert!(content.contains("\"name\": \"Cilada\""));
    assert!(content.contains("\"original_challenges\""));
    assert!(content.contains("\"pieces\""));
    assert!(content.contains("\"board\""));
}

#[test]
fn test_makefile_installs_cilada_json() {
    let manifest_dir = env!("CARGO_MANIFEST_DIR");
    let repo_root = Path::new(manifest_dir)
        .parent()
        .and_then(|p| p.parent())
        .expect("Raiz do repositório deve existir");

    let makefile_path = repo_root.join("Makefile");
    let content = std::fs::read_to_string(&makefile_path).expect("Falha ao ler Makefile");
    assert!(content.contains("DATADIR"));
    assert!(content.contains("cilada.json"));
}

#[test]
fn test_game_json_fallback_and_embedded_content() {
    use arapuca_core::game_data::{EMBEDDED_CILADA_JSON, load_game_json};

    assert!(EMBEDDED_CILADA_JSON.contains("\"name\": \"Cilada\""));
    let loaded = load_game_json(None);
    assert!(loaded.contains("\"original_challenges\""));
    assert!(loaded.contains("\"id\": 50"));
}

#[test]
fn test_custom_game_path_resolution() {
    use arapuca_core::game_data::resolve_game_data_path;

    let manifest_dir = env!("CARGO_MANIFEST_DIR");
    let repo_root = Path::new(manifest_dir)
        .parent()
        .and_then(|p| p.parent())
        .expect("Raiz do repositório deve existir");
    let target = repo_root.join("data").join("cilada.json");

    let valid = resolve_game_data_path(Some(&target));
    assert!(valid.is_some());

    let invalid =
        resolve_game_data_path(Some(Path::new("caminho_totalmente_inexistente_12345.json")));
    assert!(invalid.is_none());
}
