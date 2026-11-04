use arapuca_wasm::{evaluate_genome_monte_carlo, resolve_challenge_identifier};

#[test]
fn test_wasm_monte_carlo_worker_evaluation() {
    let json_str = evaluate_genome_monte_carlo(12345, 50).expect("Amostragem Monte Carlo WASM");
    assert!(json_str.contains("\"viability_rate\":"));
    assert!(json_str.contains("\"genome_class\":"));
}

#[test]
fn test_wasm_resolve_challenge_identifier_all_namespaces() {
    // CAN#DAY
    let res_day = resolve_challenge_identifier("CAN#DAY:2026-11-04").expect("CAN#DAY");
    assert!(
        res_day.contains("\"namespace\": \"CAN\"") || res_day.contains("\"namespace\":\"CAN\"")
    );

    // VIN#001
    let res_vin = resolve_challenge_identifier("VIN#001").expect("VIN#001");
    assert!(
        res_vin.contains("\"namespace\": \"VIN\"") || res_vin.contains("\"namespace\":\"VIN\"")
    );

    // GEN-S-7F2A#042
    let res_gen = resolve_challenge_identifier("GEN-S-7F2A#042").expect("GEN");
    assert!(
        res_gen.contains("\"namespace\": \"GEN\"") || res_gen.contains("\"namespace\":\"GEN\"")
    );
    assert!(res_gen.contains("\"class\": \"S\"") || res_gen.contains("\"class\":\"S\""));
}
