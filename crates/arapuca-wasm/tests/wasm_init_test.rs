use arapuca_wasm::{get_version, is_wasm};

#[test]
fn test_wasm_version_and_environment() {
    let version = get_version();
    assert!(
        !version.is_empty(),
        "Versão exposta via WASM não pode ser vazia"
    );

    // No teste nativo x86_64/aarch64, is_wasm deve retornar false
    assert!(
        !is_wasm(),
        "is_wasm() deve ser false em ambiente de teste de máquina host"
    );
}
