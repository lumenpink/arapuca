use arapuca_core::pruning::{is_residual_valid, prune_placement_by_modular_flood_fill};

#[test]
fn test_residual_valid_empty() {
    // Tabuleiro completamente preenchido (residual = 0) é sempre válido
    assert!(is_residual_valid(0, 8, 5, 4, 4));
}

#[test]
fn test_residual_valid_single_component_multiple_of_gcd() {
    // Componente de 4 células na primeira linha: bits 0, 1, 2, 3
    let residual = 0b1111;
    assert!(is_residual_valid(residual, 8, 5, 4, 4));

    // Componente de 8 células (2x4)
    let residual_8 = 0b00001111_00001111;
    assert!(is_residual_valid(residual_8, 8, 5, 4, 4));
}

#[test]
fn test_residual_invalid_pocket_smaller_than_min() {
    // Bolsão de 2 células isoladas em jogo de tetraminós (min=4, gcd=4)
    let residual = 0b0011;
    assert!(!is_residual_valid(residual, 8, 5, 4, 4));
}

#[test]
fn test_residual_invalid_component_not_multiple_of_gcd() {
    // Componente conexa de 5 células: bits 0, 1, 2, 3 e a célula abaixo do bit 0 (bit 8 em grade W=8)
    let residual = 0b1111 | (1u64 << 8);
    // 5 >= min(4), mas 5 % 4 != 0
    assert!(!is_residual_valid(residual, 8, 5, 4, 4));
}

#[test]
fn test_residual_no_horizontal_wrap_around() {
    // Bit 7 (linha 0, coluna 7) e bit 8 (linha 1, coluna 0).
    // Eles NÃO são vizinhos ortogonais (estão em extremidades opostas de linhas adjacentes).
    // Devem formar 2 componentes de 1 célula cada, ambas menores que min=2.
    let residual = (1u64 << 7) | (1u64 << 8);
    assert!(!is_residual_valid(residual, 8, 5, 2, 2));
}

#[test]
fn test_prune_placement_helper() {
    // Tabuleiro 4x4 (16 células)
    let playable = 0xFFFF;
    let placed = 0;
    // Colocar peça de 4 células que isola uma célula de canto (bit 0)
    // Célula 0 isolada por colocação em bit 1 e bit 4
    let piece = (1u64 << 1) | (1u64 << 4) | (1u64 << 5) | (1u64 << 2);
    // O resíduo terá o bit 0 isolado (tamanho 1 < min 4)
    let should_prune =
        prune_placement_by_modular_flood_fill(placed, piece, playable, 4, 4, 4, 4);
    assert!(should_prune);
}
