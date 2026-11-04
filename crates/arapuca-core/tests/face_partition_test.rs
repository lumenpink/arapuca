use arapuca_core::face_partition::{
    compute_piece_face_masks, find_valid_face_assignments, FaceAssignment,
};
use arapuca_core::piece::{ChiralityMode, PieceFace, PolyominoPiece};
use arapuca_core::symbol::{Symbol, SymbolCounts};

#[test]
fn test_face_partition_monoface_only_allows_face_a() {
    let p1 = PolyominoPiece::new(
        "P1".to_string(),
        vec![(0, 0), (0, 1)],
        vec![Symbol::Star, Symbol::Clover],
        None,
        ChiralityMode::Mode0Monoface,
    )
    .unwrap();

    let target = SymbolCounts::new(1, 1, 0, 0);
    let assignments = find_valid_face_assignments(&[p1], target);
    assert_eq!(assignments.len(), 1);
    assert_eq!(assignments[0].face(0), PieceFace::FaceA);
    assert!(!assignments[0].is_face_b(0));
}

#[test]
fn test_face_partition_independent_faces_filter_by_symbol_sum() {
    // Peça P1 (Dupla-face independente):
    // Face A: Star, Clover (1 Star, 1 Clover)
    // Face B: Star, Circle (1 Star, 1 Circle)
    let p1 = PolyominoPiece::new(
        "P1".to_string(),
        vec![(0, 0), (0, 1)],
        vec![Symbol::Star, Symbol::Clover],
        Some(vec![Symbol::Star, Symbol::Circle]),
        ChiralityMode::Mode2Independent,
    )
    .unwrap();

    // Peça P2:
    // Face A: Circle, Circle (2 Circle)
    // Face B: Clover, Clover (2 Clover)
    let p2 = PolyominoPiece::new(
        "P2".to_string(),
        vec![(0, 0), (0, 1)],
        vec![Symbol::Circle, Symbol::Circle],
        Some(vec![Symbol::Clover, Symbol::Clover]),
        ChiralityMode::Mode2Independent,
    )
    .unwrap();

    let hand = vec![p1, p2];

    // Meta 1: 1 Star, 1 Clover, 2 Circle
    // P1 (Face A: 1 Star, 1 Clover) + P2 (Face A: 2 Circle) = 1 Star, 1 Clover, 2 Circle -> Combinação (A, A)
    // P1 (Face B: 1 Star, 1 Circle) + P2 (Face B: 2 Clover) = 1 Star, 2 Clover, 1 Circle != Meta
    let target1 = SymbolCounts::new(1, 1, 2, 0);
    let assignments1 = find_valid_face_assignments(&hand, target1);
    assert_eq!(assignments1.len(), 1);
    assert_eq!(assignments1[0].face(0), PieceFace::FaceA);
    assert_eq!(assignments1[0].face(1), PieceFace::FaceA);

    // Meta 2: 1 Star, 2 Clover, 1 Circle
    // (Face B, Face B)
    let target2 = SymbolCounts::new(1, 2, 1, 0);
    let assignments2 = find_valid_face_assignments(&hand, target2);
    assert_eq!(assignments2.len(), 1);
    assert_eq!(assignments2[0].face(0), PieceFace::FaceB);
    assert_eq!(assignments2[0].face(1), PieceFace::FaceB);

    // Meta impossível: 0 correspondências
    let target_imp = SymbolCounts::new(0, 0, 4, 0);
    let assignments_imp = find_valid_face_assignments(&hand, target_imp);
    assert!(assignments_imp.is_empty());
}

#[test]
fn test_piece_face_masks_isolated() {
    // Grade 2x2:
    // (0,0)=Star,   (0,1)=Clover
    // (1,0)=Circle, (1,1)=Circle
    let grid_symbols = [
        (0, 0, Symbol::Star),
        (0, 1, Symbol::Clover),
        (1, 0, Symbol::Circle),
        (1, 1, Symbol::Circle),
    ];

    // Peça horizontal:
    // Face A: Star, Clover
    // Face B: Circle, Circle
    let piece = PolyominoPiece::new(
        "H".to_string(),
        vec![(0, 0), (0, 1)],
        vec![Symbol::Star, Symbol::Clover],
        Some(vec![Symbol::Circle, Symbol::Circle]),
        ChiralityMode::Mode2Independent,
    )
    .unwrap();

    let masks = compute_piece_face_masks(&piece, &grid_symbols, 2, 2, 0b1111);

    // Face A deve caber apenas na linha 0: cells (0,0) e (0,1) -> bit 0 e 1 -> mask 0b0011 (3)
    assert!(masks.masks_for(PieceFace::FaceA).contains(&3));
    assert!(!masks.masks_for(PieceFace::FaceA).contains(&12));

    // Face B deve caber na linha 1: cells (1,0) e (1,1) -> bit 2 e 3 -> mask 0b1100 (12)
    assert!(masks.masks_for(PieceFace::FaceB).contains(&12));
    assert!(!masks.masks_for(PieceFace::FaceB).contains(&3));
}
