use arapuca_core::board::BoardTopology;

#[test]
fn test_simply_connected_solid_grid() {
    let topo = BoardTopology::new(4, 4, 0).unwrap();
    assert!(topo.is_simply_connected());
    assert_eq!(topo.connected_components_count(), 1);
}

#[test]
fn test_disconnected_cut_grid() {
    // 4x4 grid. Cut row 1 completely: row 1 indices are 4, 5, 6, 7
    let cut_mask = (1u64 << 4) | (1u64 << 5) | (1u64 << 6) | (1u64 << 7);
    let topo = BoardTopology::new(4, 4, cut_mask).unwrap();
    assert!(!topo.is_simply_connected());
    assert_eq!(topo.connected_components_count(), 2);
}

#[test]
fn test_doughnut_and_isolated_islands() {
    // 3x3 grid with center cell (index 4) blocked: ring of 8 cells is connected
    let center_mask = 1u64 << 4;
    let topo_ring = BoardTopology::new(3, 3, center_mask).unwrap();
    assert!(topo_ring.is_simply_connected());
    assert_eq!(topo_ring.connected_components_count(), 1);

    // 3x3 grid with cross of 4 obstacles (indices 1, 3, 5, 7): separates the 4 corners (0, 2, 6, 8)
    let cross_mask = (1u64 << 1) | (1u64 << 3) | (1u64 << 5) | (1u64 << 7);
    let topo_corners = BoardTopology::new(3, 3, cross_mask).unwrap();
    assert!(!topo_corners.is_simply_connected());
    assert_eq!(topo_corners.connected_components_count(), 5); // 4 corners + center (index 4) = 5
}

#[test]
fn test_bipartite_parity_and_t4_constraint() {
    // Vintage 7x4 solid grid: 14 black, 14 white, delta = 0
    let vin = BoardTopology::new(7, 4, 0).unwrap();
    assert_eq!(vin.black_cells_count(), 14);
    assert_eq!(vin.white_cells_count(), 14);
    assert_eq!(vin.bipartite_delta(), 0);

    // In solid grid (delta=0), T4 count must be even
    assert!(vin.satisfies_bipartite_parity(0));
    assert!(!vin.satisfies_bipartite_parity(1));
    assert!(vin.satisfies_bipartite_parity(2));

    // CAN 8x5 grid with 8 obstacles:
    // Suppose 8 obstacles are chosen such that delta = 2
    // Row 0..5, Col 0..8
    // Cell (0, 0) is Black (0+0 % 2 == 0)
    // If we place an obstacle on White cell (0, 1), black cells remain the same, white count drops by 1
    // Let's create an asymmetrical mask with delta = 2
    let mut blind_mask = 0u64;
    // 5 white cells and 3 black cells as obstacles -> delta increases by 2
    let white_obstacles = [1, 3, 5, 7, 8]; // indices of white cells: (0,1), (0,3), (0,5), (0,7), (1,0)
    let black_obstacles = [0, 2, 4]; // indices of black cells: (0,0), (0,2), (0,4)
    for &idx in &white_obstacles {
        blind_mask |= 1u64 << idx;
    }
    for &idx in &black_obstacles {
        blind_mask |= 1u64 << idx;
    }
    let can = BoardTopology::new(8, 5, blind_mask).unwrap();
    assert_eq!(can.bipartite_delta(), 2);
    // With delta = 2, we need at least 1 T4 piece with matching sign
    assert!(!can.satisfies_bipartite_parity(0));
    assert!(can.satisfies_bipartite_parity(1));
    assert!(can.satisfies_bipartite_parity(3));
}
