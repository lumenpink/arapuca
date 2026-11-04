use arapuca_cli::render::render_canonical_board;

#[test]
fn test_render_canonical_board_with_obstacles() {
    let rendered = render_canonical_board();
    // Verifica que contém os indicadores de obstáculos XX
    assert!(rendered.contains("XX"));
    // Verifica que contém os símbolos táteis
    assert!(rendered.contains(" E "));
    assert!(rendered.contains(" T "));
    assert!(rendered.contains(" C "));
}
