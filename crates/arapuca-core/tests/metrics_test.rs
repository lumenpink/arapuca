use arapuca_core::metrics::{calculate_anchor_min, calculate_evil_score, SearchMetrics};

#[test]
fn test_search_metrics_recording() {
    let mut metrics = SearchMetrics::default();
    assert_eq!(metrics.solutions, 0);
    assert_eq!(metrics.weighted_nodes, 0);
    assert_eq!(metrics.terminal_dead_ends, 0);

    metrics.record_solution();
    assert_eq!(metrics.solutions, 1);

    // Falha em profundidade d = 2 com total K = 8:
    // ponderação d^2 = 4, não é terminal (2 != 8-1)
    metrics.record_failure(2, 8);
    assert_eq!(metrics.weighted_nodes, 4);
    assert_eq!(metrics.terminal_dead_ends, 0);

    // Falha em profundidade d = 7 com total K = 8:
    // ponderação d^2 = 49, é terminal F_1 (7 == 8-1)
    metrics.record_failure(7, 8);
    assert_eq!(metrics.weighted_nodes, 4 + 49);
    assert_eq!(metrics.terminal_dead_ends, 1);
}

#[test]
fn test_anchor_min_calculation() {
    assert_eq!(calculate_anchor_min(&[12, 4, 18, 5]), 4);
    assert_eq!(calculate_anchor_min(&[]), 0);
}

#[test]
fn test_evil_score_formula() {
    // W_nodes = 100, F_1 = 2, N_sol = 1, A_min = 3
    // Numerador: 100 + 25 * 2 = 150
    // Denominador: 1^0.75 = 1
    // Fator âncora: ln(3 + 1) = ln(4) ~= 1.38629436
    // S_M = 150 * ln(4) ~= 207.944154
    let score = calculate_evil_score(100, 2, 1, 3);
    let expected = 150.0 * 4.0f64.ln();
    assert!((score - expected).abs() < 1e-5);

    // Desafio sem soluções: S_M = 0.0
    assert_eq!(calculate_evil_score(100, 2, 0, 3), 0.0);

    // Método evil_score no SearchMetrics
    let mut m = SearchMetrics::default();
    m.solutions = 1;
    m.weighted_nodes = 100;
    m.terminal_dead_ends = 2;
    assert!((m.evil_score(3) - expected).abs() < 1e-5);
}

