use arapuca_core::metrics::{
    SearchMetrics, assign_percentile_difficulties, calculate_anchor_min, calculate_evil_score,
    classify_by_percentile,
};
use arapuca_core::solver::Difficulty;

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
    let m = SearchMetrics {
        solutions: 1,
        weighted_nodes: 100,
        terminal_dead_ends: 2,
    };
    assert!((m.evil_score(3) - expected).abs() < 1e-5);
}

#[test]
fn test_classify_by_percentile_five_levels() {
    let total = 100;
    assert_eq!(classify_by_percentile(0, total), Difficulty::Level1);
    assert_eq!(classify_by_percentile(24, total), Difficulty::Level1);
    assert_eq!(classify_by_percentile(25, total), Difficulty::Level2);
    assert_eq!(classify_by_percentile(59, total), Difficulty::Level2);
    assert_eq!(classify_by_percentile(60, total), Difficulty::Level3);
    assert_eq!(classify_by_percentile(84, total), Difficulty::Level3);
    assert_eq!(classify_by_percentile(85, total), Difficulty::Level4);
    assert_eq!(classify_by_percentile(98, total), Difficulty::Level4);
    assert_eq!(classify_by_percentile(99, total), Difficulty::Level5);
}

#[test]
fn test_assign_percentile_difficulties_ordering() {
    // 100 valores arbitrários
    let scores: Vec<f64> = (1..=100).map(|x| x as f64 * 10.0).collect();
    let diffs = assign_percentile_difficulties(&scores);

    assert_eq!(diffs.len(), 100);
    assert_eq!(diffs[0], Difficulty::Level1);
    assert_eq!(diffs[24], Difficulty::Level1);
    assert_eq!(diffs[25], Difficulty::Level2);
    assert_eq!(diffs[59], Difficulty::Level2);
    assert_eq!(diffs[60], Difficulty::Level3);
    assert_eq!(diffs[84], Difficulty::Level3);
    assert_eq!(diffs[85], Difficulty::Level4);
    assert_eq!(diffs[98], Difficulty::Level4);
    assert_eq!(diffs[99], Difficulty::Level5);
}
