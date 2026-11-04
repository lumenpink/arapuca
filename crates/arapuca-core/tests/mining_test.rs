use arapuca_core::mining::PiecePermissiveness;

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
