use std::fs;

#[test]
fn test_cli_export_board_svg() {
    let out_file = std::env::temp_dir().join("test_arapuca_board.svg");
    let _ = fs::remove_file(&out_file);

    let status = std::process::Command::new(env!("CARGO_BIN_EXE_arapuca"))
        .args([
            "export",
            "board",
            "--format",
            "svg",
            "--out",
            out_file.to_str().unwrap(),
        ])
        .status()
        .expect("Falha ao executar arapuca export");

    assert!(status.success());
    assert!(out_file.exists());
    let content = fs::read_to_string(&out_file).unwrap();
    assert!(content.contains("<svg"));
    let _ = fs::remove_file(&out_file);
}
