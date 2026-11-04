use arapuca_core::metrics::SearchMetrics;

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
