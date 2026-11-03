use std::path::Path;

#[test]
fn test_makefile_exists_and_contains_targets() {
    let manifest_dir = env!("CARGO_MANIFEST_DIR");
    let repo_root = Path::new(manifest_dir)
        .parent()
        .and_then(|p| p.parent())
        .expect("Raiz do repositório deve existir");

    let makefile_path = repo_root.join("Makefile");
    assert!(
        makefile_path.exists(),
        "Makefile deve existir na raiz do repositório"
    );

    let content = std::fs::read_to_string(&makefile_path).expect("Falha ao ler Makefile");
    assert!(content.contains(".PHONY:"), "Makefile deve declarar .PHONY");
    assert!(
        content.contains("build:"),
        "Makefile deve conter target build"
    );
    assert!(
        content.contains("install:"),
        "Makefile deve conter target install"
    );
    assert!(
        content.contains("uninstall:"),
        "Makefile deve conter target uninstall"
    );
    assert!(
        content.contains("clean:"),
        "Makefile deve conter target clean"
    );
    assert!(
        content.contains("BINDIR"),
        "Makefile deve configurar BINDIR"
    );
    assert!(
        content.contains("$(HOME)/.local"),
        "Makefile deve ter como padrão $(HOME)/.local"
    );
    assert!(
        content.contains("$(PREFIX)/bin"),
        "Makefile deve definir BINDIR como $(PREFIX)/bin"
    );
}

#[test]
fn test_makefile_dry_run_syntax() {
    let manifest_dir = env!("CARGO_MANIFEST_DIR");
    let repo_root = Path::new(manifest_dir)
        .parent()
        .and_then(|p| p.parent())
        .expect("Raiz do repositório deve existir");

    let output = std::process::Command::new("make")
        .arg("-n")
        .arg("install")
        .current_dir(repo_root)
        .output()
        .expect("Falha ao invocar make em modo dry-run");

    assert!(
        output.status.success(),
        "make -n install deve executar com sucesso"
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("cargo build --release -p arapuca-cli"));
    assert!(stdout.contains("install -m 755"));
}

#[test]
fn test_makefile_uninstall_and_clean_dry_run() {
    let manifest_dir = env!("CARGO_MANIFEST_DIR");
    let repo_root = Path::new(manifest_dir)
        .parent()
        .and_then(|p| p.parent())
        .expect("Raiz do repositório deve existir");

    let uninst = std::process::Command::new("make")
        .arg("-n")
        .arg("uninstall")
        .current_dir(repo_root)
        .output()
        .expect("Falha ao invocar make -n uninstall");
    assert!(uninst.status.success());
    let uninst_out = String::from_utf8_lossy(&uninst.stdout);
    assert!(uninst_out.contains("rm -f"));

    let clean = std::process::Command::new("make")
        .arg("-n")
        .arg("clean")
        .current_dir(repo_root)
        .output()
        .expect("Falha ao invocar make -n clean");
    assert!(clean.status.success());
    let clean_out = String::from_utf8_lossy(&clean.stdout);
    assert!(clean_out.contains("cargo clean"));
}

#[test]
fn test_makefile_custom_prefix_override() {
    let manifest_dir = env!("CARGO_MANIFEST_DIR");
    let repo_root = Path::new(manifest_dir)
        .parent()
        .and_then(|p| p.parent())
        .expect("Raiz do repositório deve existir");

    let output = std::process::Command::new("make")
        .arg("-n")
        .arg("install")
        .arg("PREFIX=/opt/custom")
        .current_dir(repo_root)
        .output()
        .expect("Falha ao invocar make com PREFIX customizado");

    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("/opt/custom/bin/arapuca"));
}
