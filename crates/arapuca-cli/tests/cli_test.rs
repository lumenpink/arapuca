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
fn test_cli_pieces_sorting_and_reverse() {
    let output = arapuca_cmd()
        .args(&["pieces", "--sort-by", "valid", "--reverse"])
        .output()
        .expect("Falha ao executar arapuca pieces com ordenacao");

    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    // Na ordenação reversa por válidas, C (12 válidas) deve aparecer antes de H (3 válidas)
    let pos_c = stdout.find(" C ").expect("Peça C deve estar na listagem");
    let pos_h = stdout.find(" H ").expect("Peça H deve estar na listagem");
    assert!(
        pos_c < pos_h,
        "C deve anteceder H na ordenação decrescente por válidas"
    );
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

#[test]
fn test_cli_scan_sorting_by_trap_index() {
    let output = arapuca_cmd()
        .args(&["scan", "--sample", "2", "--sort-by", "trap-index"])
        .output()
        .expect("Falha ao executar arapuca scan por trap-index");

    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("Top 2 quebra-cabeças"));
    assert!(stdout.contains("Índ. IA"));
}
