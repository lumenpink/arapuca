#[test]
fn test_cli_day_command_json() {
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_arapuca"))
        .args(["day", "--format", "json"])
        .output()
        .expect("Falha ao executar arapuca day");

    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("\"identifier\":\"CAN#DAY\"") || stdout.contains("CAN#DAY"));
}
