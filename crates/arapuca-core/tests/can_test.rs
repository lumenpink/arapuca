use arapuca_core::can::{
    CAN_ACTIVE_CELLS, CAN_ACTIVE_MASK, CAN_CELLS, CAN_COLS, CAN_OBSTACLES, CAN_OBSTACLES_MASK,
    CAN_PIECES, CAN_ROWS, CanBoard,
};
use arapuca_core::shape::Shape;
use arapuca_core::symbol::Symbol;

#[test]
fn test_can_board_dimensions_and_counts() {
    assert_eq!(CAN_ROWS, 5);
    assert_eq!(CAN_COLS, 8);
    assert_eq!(CAN_CELLS, 40);
    assert_eq!(CAN_ACTIVE_CELLS, 32);
    assert_eq!(CAN_OBSTACLES, 8);

    assert_eq!(CAN_ACTIVE_MASK.count_ones(), 32);
    assert_eq!(CAN_OBSTACLES_MASK.count_ones(), 8);
    assert_eq!(CAN_ACTIVE_MASK & CAN_OBSTACLES_MASK, 0);
    assert_eq!(CAN_ACTIVE_MASK | CAN_OBSTACLES_MASK, (1u64 << 40) - 1);
}

#[test]
fn test_can_board_symbol_distribution() {
    let board = CanBoard::default();
    let mut e_count = 0;
    let mut t_count = 0;
    let mut c_count = 0;

    for r in 0..CAN_ROWS {
        for c in 0..CAN_COLS {
            match board.get(r, c) {
                Some(Symbol::E) => e_count += 1,
                Some(Symbol::T) => t_count += 1,
                Some(Symbol::C) => c_count += 1,
                None => {
                    let idx = r * CAN_COLS + c;
                    assert!(
                        (CAN_OBSTACLES_MASK & (1u64 << idx)) != 0,
                        "Célula ({}, {}) sem símbolo deve ser obstáculo",
                        r,
                        c
                    );
                }
                _ => panic!("Símbolo inesperado na grade CAN"),
            }
        }
    }

    assert_eq!(e_count, 11, "Grade CAN deve conter exatamente 11 Estrelas (E)");
    assert_eq!(t_count, 11, "Grade CAN deve conter exatamente 11 Trevos (T)");
    assert_eq!(c_count, 10, "Grade CAN deve conter exatamente 10 Círculos (C)");
}

#[test]
fn test_can_20_official_pieces() {
    assert_eq!(CAN_PIECES.len(), 20, "Modo CAN deve ter exatamente 20 peças oficiais");

    let expected_shapes = [
        ("L01", Shape::L),
        ("L02", Shape::L),
        ("L03", Shape::L),
        ("L04", Shape::L),
        ("L05", Shape::L),
        ("L06", Shape::L),
        ("Z01", Shape::Z),
        ("Z02", Shape::Z),
        ("Z03", Shape::Z),
        ("Z04", Shape::Z),
        ("T01", Shape::T),
        ("T02", Shape::T),
        ("T03", Shape::T),
        ("T04", Shape::T),
        ("I01", Shape::I),
        ("I02", Shape::I),
        ("I03", Shape::I),
        ("O01", Shape::O),
        ("O02", Shape::O),
        ("O03", Shape::O),
    ];

    for (i, piece) in CAN_PIECES.iter().enumerate() {
        assert_eq!(piece.id, expected_shapes[i].0);
        assert_eq!(piece.shape, expected_shapes[i].1);
        assert_eq!(piece.face_a.len(), 4);
        assert_eq!(piece.face_b.len(), 4);
    }

    // Validação amostral de assinaturas de face
    let l01 = &CAN_PIECES[0];
    assert_eq!(l01.face_a, [Symbol::E, Symbol::C, Symbol::T, Symbol::T]);
    assert_eq!(l01.face_b, [Symbol::C, Symbol::T, Symbol::T, Symbol::E]);

    let o03 = &CAN_PIECES[19];
    assert_eq!(o03.face_a, [Symbol::E, Symbol::T, Symbol::C, Symbol::E]);
    assert_eq!(o03.face_b, [Symbol::T, Symbol::C, Symbol::E, Symbol::C]);
}
