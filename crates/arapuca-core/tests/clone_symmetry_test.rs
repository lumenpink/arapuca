use arapuca_core::clone_symmetry::CloneSymmetryBreaker;

#[test]
fn test_clone_groups_detection() {
    let m_a = [0b0011u64, 0b1100u64];
    let m_b = [0b0011u64, 0b1100u64];
    let m_c = [0b1010u64];

    let piece_masks = [&m_a[..], &m_b[..], &m_c[..]];
    let breaker = CloneSymmetryBreaker::from_piece_masks(&piece_masks);

    // Peças 0 e 1 são clones idênticos
    assert_eq!(breaker.clone_groups().len(), 2);
    assert_eq!(breaker.group_of(0), breaker.group_of(1));
    assert_ne!(breaker.group_of(0), breaker.group_of(2));
}

#[test]
fn test_clone_lexicographic_ordering() {
    let m_a = [0b0011u64, 0b1100u64];
    let m_b = [0b0011u64, 0b1100u64];

    let piece_masks = [&m_a[..], &m_b[..]];
    let breaker = CloneSymmetryBreaker::from_piece_masks(&piece_masks);

    let mut placed = [None, None];

    // Coloca peça 0 na máscara 0b0011 (trailing_zeros = 0)
    placed[0] = Some(0b0011);

    // Peça 1 na máscara 0b1100 (trailing_zeros = 2) -> 0 < 2 -> Válido
    assert!(breaker.is_valid_placement(1, 0b1100, &placed));

    // Peça 1 na máscara 0b0011 (trailing_zeros = 0) -> 0 < 0 é falso -> Inválido
    assert!(!breaker.is_valid_placement(1, 0b0011, &placed));

    // Inversão: Se peça 1 foi colocada primeiro em 0b1100 (tz = 2),
    // peça 0 só pode ser colocada em posição com tz < 2 (ex.: 0b0011 com tz = 0)
    let mut placed_rev = [None, Some(0b1100)];
    assert!(breaker.is_valid_placement(0, 0b0011, &placed_rev));
    assert!(!breaker.is_valid_placement(0, 0b1100_0000, &placed_rev)); // tz = 6 > 2 -> Inválido
}
