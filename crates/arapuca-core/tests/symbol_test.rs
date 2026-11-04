use arapuca_core::symbol::{Symbol, SymbolCounts};

#[test]
fn test_symbol_variants_and_chars() {
    assert_eq!(Symbol::Star.to_char(), 'E');
    assert_eq!(Symbol::Clover.to_char(), 'T');
    assert_eq!(Symbol::Circle.to_char(), 'C');
    assert_eq!(Symbol::Diamond.to_char(), 'L');

    assert_eq!(Symbol::from_char('E'), Some(Symbol::Star));
    assert_eq!(Symbol::from_char('e'), Some(Symbol::Star));
    assert_eq!(Symbol::from_char('T'), Some(Symbol::Clover));
    assert_eq!(Symbol::from_char('t'), Some(Symbol::Clover));
    assert_eq!(Symbol::from_char('C'), Some(Symbol::Circle));
    assert_eq!(Symbol::from_char('c'), Some(Symbol::Circle));
    assert_eq!(Symbol::from_char('L'), Some(Symbol::Diamond));
    assert_eq!(Symbol::from_char('l'), Some(Symbol::Diamond));

    // Legacy vintage mapping
    assert_eq!(Symbol::from_legacy_char('b'), Some(Symbol::Circle));
    assert_eq!(Symbol::from_legacy_char('c'), Some(Symbol::Clover));
    assert_eq!(Symbol::from_legacy_char('q'), Some(Symbol::Diamond));
}

#[test]
fn test_symbol_d4_symmetry() {
    for sym in [
        Symbol::Star,
        Symbol::Clover,
        Symbol::Circle,
        Symbol::Diamond,
    ] {
        assert!(sym.has_d4_symmetry());
        assert!(!sym.to_glyph().is_control());
    }
}

#[test]
fn test_symbol_counts_vector_arithmetic() {
    let mut c1 = SymbolCounts::new(1, 2, 3, 0);
    let c2 = SymbolCounts::new(2, 0, 1, 4);

    let sum = c1 + c2;
    assert_eq!(sum, SymbolCounts::new(3, 2, 4, 4));

    c1 += c2;
    assert_eq!(c1, sum);

    let sub = sum - SymbolCounts::new(1, 1, 1, 1);
    assert_eq!(sub, Some(SymbolCounts::new(2, 1, 3, 3)));

    // Subtracting more than available returns None (strict conservation)
    let underflow = SymbolCounts::new(1, 0, 0, 0) - SymbolCounts::new(2, 0, 0, 0);
    assert_eq!(underflow, None);
}

#[test]
fn test_symbol_parity_conservation() {
    let board_counts = SymbolCounts::new(11, 11, 10, 0); // CAN 8x5 standard: 11 E, 11 T, 10 C
    assert_eq!(board_counts.total(), 32);

    let hand_faces = [
        SymbolCounts::new(2, 1, 1, 0),
        SymbolCounts::new(1, 2, 1, 0),
        SymbolCounts::new(3, 1, 0, 0),
        SymbolCounts::new(1, 1, 2, 0),
        SymbolCounts::new(1, 2, 1, 0),
        SymbolCounts::new(1, 1, 2, 0),
        SymbolCounts::new(1, 2, 1, 0),
        SymbolCounts::new(1, 1, 2, 0),
    ];

    let total_hand: SymbolCounts = hand_faces.iter().copied().sum();
    assert_eq!(total_hand, board_counts);
    assert!(total_hand.matches(&board_counts));

    let incompatible_hand = SymbolCounts::new(10, 12, 10, 0);
    assert!(!incompatible_hand.matches(&board_counts));
}
