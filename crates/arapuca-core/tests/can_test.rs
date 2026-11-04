use arapuca_core::can::{
    CAN_ACTIVE_CELLS, CAN_ACTIVE_MASK, CAN_CELLS, CAN_COLS, CAN_OBSTACLES, CAN_OBSTACLES_MASK,
    CAN_PIECES, CAN_ROWS, CanBoard, CanShape,
};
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

    assert_eq!(
        e_count, 11,
        "Grade CAN deve conter exatamente 11 Estrelas (E)"
    );
    assert_eq!(
        t_count, 11,
        "Grade CAN deve conter exatamente 11 Trevos (T)"
    );
    assert_eq!(
        c_count, 10,
        "Grade CAN deve conter exatamente 10 Círculos (C)"
    );
}

#[test]
fn test_can_20_official_pieces() {
    assert_eq!(
        CAN_PIECES.len(),
        20,
        "Modo CAN deve ter exatamente 20 peças oficiais"
    );

    let expected_shapes = [
        ("L01", CanShape::L),
        ("L02", CanShape::L),
        ("L03", CanShape::L),
        ("L04", CanShape::L),
        ("L05", CanShape::L),
        ("L06", CanShape::L),
        ("Z01", CanShape::Z),
        ("Z02", CanShape::Z),
        ("Z03", CanShape::Z),
        ("Z04", CanShape::Z),
        ("T01", CanShape::T),
        ("T02", CanShape::T),
        ("T03", CanShape::T),
        ("T04", CanShape::T),
        ("I01", CanShape::I),
        ("I02", CanShape::I),
        ("I03", CanShape::I),
        ("O01", CanShape::O),
        ("O02", CanShape::O),
        ("O03", CanShape::O),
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
