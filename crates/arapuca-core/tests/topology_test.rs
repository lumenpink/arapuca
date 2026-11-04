use arapuca_core::board::BoardTopology;

#[test]
fn test_board_topology_canonical_8x5() {
    // 8x5 grid, 8 blind cells within the 40 cells (bits 0..39)
    let blind_mask: u64 = (1u64 << 1)
        | (1u64 << 6)
        | (1u64 << 9)
        | (1u64 << 14)
        | (1u64 << 21)
        | (1u64 << 26)
        | (1u64 << 33)
        | (1u64 << 38);
    assert_eq!(blind_mask.count_ones(), 8);

    let topo = BoardTopology::new(8, 5, blind_mask).expect("valid topology");
    assert_eq!(topo.width(), 8);
    assert_eq!(topo.height(), 5);
    assert_eq!(topo.total_cells(), 40);
    assert_eq!(topo.blind_count(), 8);
    assert_eq!(topo.playable_count(), 32);
    assert_eq!(topo.full_mask(), (1u64 << 40) - 1);
    assert_eq!(topo.playable_mask(), ((1u64 << 40) - 1) & !blind_mask);

    let density = topo.obstacle_density();
    assert!((density - 0.20).abs() < 1e-6);
    assert!(topo.is_golden_density());
    assert!(topo.satisfies_divisibility(&[4]));
}

#[test]
fn test_klarner_theorem_validation() {
    // 7x4 with B=0 (Vintage): min(7,4) = 4 >= 4 and 28 % 4 == 0 -> passes
    let vin_topo = BoardTopology::new(7, 4, 0).expect("valid topology");
    assert!(vin_topo.satisfies_klarner(4));

    // 6x2 with B=0: min(6,2) = 2 < 4 -> fails Klarner for tetrominoes
    let small_topo = BoardTopology::new(6, 2, 0).expect("valid topology");
    assert!(!small_topo.satisfies_klarner(4));

    // 5x5 with B=0: 25 % 4 != 0 -> fails Klarner
    let odd_topo = BoardTopology::new(5, 5, 0).expect("valid topology");
    assert!(!odd_topo.satisfies_klarner(4));
}

#[test]
fn test_coordinate_conversion_and_bounds() {
    let topo = BoardTopology::new(8, 5, 0).unwrap();
    assert_eq!(topo.pos_to_index(0, 0), 0);
    assert_eq!(topo.pos_to_index(4, 7), 39);
    assert_eq!(topo.index_to_pos(39), (4, 7));
    assert_eq!(topo.index_to_pos(8), (1, 0));
}
