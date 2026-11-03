use std::process::Command;

#[test]
fn test_cli_solve_challenge_original() {
    let output = Command::new("cargo")
        .args([
            "run",
            "-q",
            "-p",
            "arapuca-cli",
            "--",
            "solve",
            "--challenge",
            "1",
        ])
        .output()
        .expect("Falha ao executar solve --challenge 1");

    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("Desafio Original #1"));
    assert!(stdout.contains("Soluções encontradas :"));
    assert!(stdout.contains("Classificação"));
}

#[test]
fn test_cli_solve_challenge_format_json() {
    let output = Command::new("cargo")
        .args([
            "run",
            "-q",
            "-p",
            "arapuca-cli",
            "--",
            "solve",
            "--challenge",
            "1",
            "--format",
            "json",
        ])
        .output()
        .expect("Falha ao executar solve --challenge 1 --format json");

    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    let json: serde_json::Value =
        serde_json::from_str(&stdout).expect("Saida deve ser um JSON valido de CatalogEntry");

    assert!(json.get("hex").is_some());
    assert!(json.get("metrics").is_some());
    assert_eq!(json["original_challenge_id"], 1);
}

#[test]
fn test_cli_scan_format_json() {
    let output = Command::new("cargo")
        .args([
            "run",
            "-q",
            "-p",
            "arapuca-cli",
            "--",
            "scan",
            "--sample",
            "3",
            "--format",
            "json",
        ])
        .output()
        .expect("Falha ao executar scan --format json");

    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    let list: Vec<serde_json::Value> =
        serde_json::from_str(&stdout).expect("Saida deve ser uma lista JSON");
    assert_eq!(list.len(), 3);
    assert!(list[0].get("id").is_some());
    assert!(list[0].get("hex").is_some());
    assert!(list[0].get("metrics").is_some());
}

#[test]
fn test_cli_catalog_original_subcommand() {
    let output = Command::new("cargo")
        .args([
            "run",
            "-q",
            "-p",
            "arapuca-cli",
            "--",
            "catalog",
            "--original",
        ])
        .output()
        .expect("Falha ao executar catalog --original");

    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("Catálogo dos 50 Desafios Históricos Originais do Cilada"));
    assert!(stdout.contains("Total de itens listados: 50"));
}

#[test]
fn test_cli_catalog_original_format_markdown() {
    let output = Command::new("cargo")
        .args([
            "run",
            "-q",
            "-p",
            "arapuca-cli",
            "--",
            "catalog",
            "--original",
            "--format",
            "markdown",
        ])
        .output()
        .expect("Falha ao executar catalog --original --format markdown");

    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("# Catálogo dos 50 Desafios Históricos Originais do Cilada"));
    assert!(stdout.contains("| ID | Orig. | Hash | Peças |"));
    assert!(stdout.contains("### Métricas Analíticas e Régua de Dificuldade"));
}
