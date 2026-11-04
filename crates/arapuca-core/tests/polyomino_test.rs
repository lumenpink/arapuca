use arapuca_core::piece::{ChiralityMode, PieceFace, PolyominoPiece};
use arapuca_core::symbol::{Symbol, SymbolCounts};

#[test]
fn test_mode0_monoface_l_tetromino() {
    // L-tetromino: 4 cells
    let coords = vec![(0, 0), (1, 0), (2, 0), (2, 1)];
    let symbols = vec![Symbol::Star, Symbol::Star, Symbol::Clover, Symbol::Circle];

    let piece = PolyominoPiece::new(
        "L01".to_string(),
        coords,
        symbols,
        None,
        ChiralityMode::Mode0Monoface,
    )
    .expect("valid piece");

    assert_eq!(piece.size(), 4);
    assert_eq!(
        piece.symbol_counts(PieceFace::FaceA),
        SymbolCounts::new(2, 1, 1, 0)
    );

    let orientations = piece.generate_orientations();
    // In Mode 0, an asymmetric L tetromino has exactly 4 planar rotations
    assert_eq!(orientations.len(), 4);
    for ori in &orientations {
        assert_eq!(ori.face, PieceFace::FaceA);
        assert_eq!(ori.cells.len(), 4);
    }
}

#[test]
fn test_mode1_mirrored_l_tetromino() {
    let coords = vec![(0, 0), (1, 0), (2, 0), (2, 1)];
    let symbols = vec![Symbol::Star, Symbol::Clover, Symbol::Circle, Symbol::Star];

    let piece = PolyominoPiece::new(
        "L01".to_string(),
        coords,
        symbols.clone(),
        Some(symbols),
        ChiralityMode::Mode1Mirrored,
    )
    .expect("valid piece");

    let orientations = piece.generate_orientations();
    // L tetromino has 4 planar + 4 mirrored (J-tetromino) = 8 unique orientations
    assert_eq!(orientations.len(), 8);

    let count_a = orientations
        .iter()
        .filter(|o| o.face == PieceFace::FaceA)
        .count();
    let count_b = orientations
        .iter()
        .filter(|o| o.face == PieceFace::FaceB)
        .count();
    assert_eq!(count_a, 4);
    assert_eq!(count_b, 4);
}

#[test]
fn test_mode2_independent_face_symbols() {
    let coords = vec![(0, 0), (1, 0), (2, 0), (2, 1)];
    let symbols_a = vec![Symbol::Star, Symbol::Star, Symbol::Clover, Symbol::Circle];
    let symbols_b = vec![
        Symbol::Clover,
        Symbol::Clover,
        Symbol::Circle,
        Symbol::Diamond,
    ];

    let piece = PolyominoPiece::new(
        "L01".to_string(),
        coords,
        symbols_a,
        Some(symbols_b),
        ChiralityMode::Mode2Independent,
    )
    .expect("valid piece");

    assert_eq!(
        piece.symbol_counts(PieceFace::FaceA),
        SymbolCounts::new(2, 1, 1, 0)
    );
    assert_eq!(
        piece.symbol_counts(PieceFace::FaceB),
        SymbolCounts::new(0, 2, 1, 1)
    );

    let orientations = piece.generate_orientations();
    assert_eq!(orientations.len(), 8);
}

#[test]
fn test_o_and_i_tetromino_symmetry_deduplication() {
    // O-tetromino (2x2): invariant under all 4 rotations and reflection
    let o_coords = vec![(0, 0), (0, 1), (1, 0), (1, 1)];
    let o_symbols = vec![Symbol::Circle; 4];
    let o_piece = PolyominoPiece::new(
        "O01".to_string(),
        o_coords,
        o_symbols.clone(),
        Some(o_symbols),
        ChiralityMode::Mode1Mirrored,
    )
    .unwrap();
    // Since all cells have the exact same symbol and 2x2 is isotropic, orientation count collapses to 1 per face
    assert_eq!(
        o_piece
            .generate_orientations()
            .iter()
            .filter(|o| o.face == PieceFace::FaceA)
            .count(),
        1
    );

    // I-tetromino (1x4 line): 2 orientations (horizontal and vertical)
    let i_coords = vec![(0, 0), (0, 1), (0, 2), (0, 3)];
    let i_symbols = vec![Symbol::Star; 4];
    let i_piece = PolyominoPiece::new(
        "I01".to_string(),
        i_coords,
        i_symbols,
        None,
        ChiralityMode::Mode0Monoface,
    )
    .unwrap();
    assert_eq!(i_piece.generate_orientations().len(), 2);
}
