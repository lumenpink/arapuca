use std::fs;
use std::path::Path;

#[test]
fn test_ci_workflow_has_test_and_deploy_jobs() {
    let manifest_dir = env!("CARGO_MANIFEST_DIR");
    let workspace_root = Path::new(manifest_dir)
        .parent()
        .and_then(|p| p.parent())
        .expect("Raiz do workspace não encontrada");

    let workflow_path = workspace_root.join(".forgejo/workflows/ci.yml");
    let content = fs::read_to_string(&workflow_path)
        .expect("Falha ao ler .forgejo/workflows/ci.yml");

    assert!(content.contains("jobs:"));
    assert!(content.contains("test:"));
    assert!(content.contains("deploy-cloudflare:") || content.contains("deploy:"));
    assert!(content.contains("wasm-pack build") || content.contains("wrangler deploy"));
}
