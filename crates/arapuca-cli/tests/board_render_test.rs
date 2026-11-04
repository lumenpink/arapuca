use arapuca_cli::render::{render_canonical_board, render_topology_board};
use arapuca_core::canonical::{CANONICAL_BOARD, CAN_COLS, CAN_OBSTACLES, CAN_ROWS};

#[test]
fn test_render_canonical_board_with_obstacles() {
    let rendered = render_canonical_board();
    // Verifica que contém os indicadores de obstáculos XX
    assert!(rendered.contains("XX"));
    // Verifica que contém os símbolos táteis
    assert!(rendered.contains(" E ") || rendered.contains("│ E │"));
    assert!(rendered.contains(" T ") || rendered.contains("│ T │"));
    assert!(rendered.contains(" C ") || rendered.contains("│ C │"));
}
