use std::process::Command;

fn arapuca_cmd() -> Command {
    Command::new(env!("CARGO_BIN_EXE_arapuca"))
}

#[test]
fn test_cli_pieces_subcommand() {
    let output = arapuca_cmd()
        .arg("pieces")
        .output()
        .expect("Falha ao executar arapuca pieces");

    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("Peça"));
    assert!(stdout.contains("Tipo"));
    assert!(stdout.contains("Válidas"));
    assert!(stdout.contains("Dominó"));
    assert!(stdout.contains("Triominó"));
    assert!(stdout.contains(" A "));
    assert!(stdout.contains(" N "));
}

#[test]
fn test_cli_scan_markdown_format_and_footer() {
    let output = arapuca_cmd()
        .args(&["scan", "--sample", "3", "--format", "markdown"])
        .output()
        .expect("Falha ao executar arapuca scan --format markdown");

    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("| Hash |"));
    assert!(stdout.contains("|:---|"));
    assert!(stdout.contains("### Glossário das Métricas"));
    assert!(stdout.contains("F_1"));
    assert!(stdout.contains("I_A"));
}
