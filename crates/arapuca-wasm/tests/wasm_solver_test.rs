use arapuca_core::catalog::get_original_challenge;
use arapuca_core::inventory::inventory_to_hex;
use arapuca_wasm::{capture_solution_json, solve_hex};

#[test]
fn test_wasm_solve_hex_known_challenge() {
    let ch1 = get_original_challenge(1, None).expect("Desafio 1 original");
    let hex = inventory_to_hex(&ch1.to_inventory());
    println!("ch1 hex: {}", hex);

    let json_res = solve_hex(&hex).expect("Resolução de hex válido");
    println!("solve_hex result: {}", json_res);
    assert!(
        json_res.contains("\"solutions\":"),
        "JSON deve conter solutions"
    );
    assert!(
        json_res.contains("\"difficulty\":"),
        "JSON deve conter difficulty"
    );
    assert!(
        json_res.contains("\"evil_score\":"),
        "JSON deve conter evil_score"
    );

    let sol_json = capture_solution_json(&hex).expect("Captura de solução válida");
    assert!(
        sol_json.contains("\"found\":true"),
        "Deve encontrar solução"
    );
    assert!(
        sol_json.contains("\"board\":"),
        "Deve conter renderização do tabuleiro"
    );
}

#[test]
fn test_wasm_solve_hex_invalid() {
    let res = solve_hex("ZZZZZZ");
    assert!(res.is_err(), "Hex inválido deve retornar erro");
}
