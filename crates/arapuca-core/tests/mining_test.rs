use arapuca_core::board::BoardTopology;
use arapuca_core::mining::{PiecePermissiveness, evaluate_piece_candidate};
use arapuca_core::piece::{ChiralityMode, PolyominoPiece};
use arapuca_core::symbol::Symbol;

#[test]
fn test_permissiveness_criteria_validation() {
    // Case 1: Dead Face A (V(A) = 0)
    let p_dead = PiecePermissiveness::new(vec![], vec![1, 2, 4]);
    assert!(p_dead.has_dead_face());
    assert!(!p_dead.is_valid_candidate());

    // Case 2: Over-permissive Face A (V(A) = 7 > 6)
    let p_over = PiecePermissiveness::new(vec![1, 2, 3, 4, 5, 6, 7], vec![1, 2]);
    assert!(!p_over.has_dead_face());
    assert!(!p_over.is_valid_candidate());

    // Case 3: Total permissiveness too low (V(A) + V(B) = 2 < 3)
    let p_low = PiecePermissiveness::new(vec![1], vec![2]);
    assert_eq!(p_low.total_permissiveness(), 2);
    assert!(!p_low.is_valid_candidate());

    // Case 4: Total permissiveness too high (V(A) + V(B) = 10 > 9)
    let p_high = PiecePermissiveness::new(vec![1, 2, 3, 4, 5], vec![6, 7, 8, 9, 10]);
    assert_eq!(p_high.total_permissiveness(), 10);
    assert!(!p_high.is_valid_candidate());

    // Case 5: Identity asymmetry failure (Face A masks == Face B masks)
    let p_identical = PiecePermissiveness::new(vec![1, 2, 4], vec![1, 2, 4]);
    assert_eq!(p_identical.total_permissiveness(), 6);
    assert!(!p_identical.is_valid_candidate());

    // Case 6: Golden valid piece candidate
    let p_valid = PiecePermissiveness::new(vec![1, 2, 4], vec![1, 2, 8]);
    assert_eq!(p_valid.count_a(), 3);
    assert_eq!(p_valid.count_b(), 3);
    assert_eq!(p_valid.total_permissiveness(), 6);
    assert!(!p_valid.has_dead_face());
    assert!(p_valid.is_valid_candidate());
}

#[test]
fn test_evaluate_piece_candidate_on_board() {
    // 4x4 board with solid cells (16 cells)
    let topo = BoardTopology::new(4, 4, 0).unwrap();
    // Fill board with alternating Star and Clover
    let mut board_symbols = Vec::new();
    for i in 0..16 {
        if i % 2 == 0 {
            board_symbols.push(Some(Symbol::Star));
        } else {
            board_symbols.push(Some(Symbol::Clover));
        }
    }

    // 2x2 square O4 with all Star symbols
    let o_coords = vec![(0, 0), (0, 1), (1, 0), (1, 1)];
    let o_syms_a = vec![Symbol::Star; 4];
    let o_syms_b = vec![Symbol::Clover; 4];

    let piece = PolyominoPiece::new(
        "O01".to_string(),
        o_coords,
        o_syms_a,
        Some(o_syms_b),
        ChiralityMode::Mode2Independent,
    )
    .unwrap();

    // Since the board alternates (r, c), a 2x2 block always contains 2 Star and 2 Clover cells.
    // An all-Star piece will have 0 valid placements (dead face)!
    let eval = evaluate_piece_candidate(&piece, &topo, &board_symbols, &[4]);
    assert_eq!(eval.count_a(), 0);
    assert!(eval.has_dead_face());
    assert!(!eval.is_valid_candidate());
}
