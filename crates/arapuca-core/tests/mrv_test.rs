use arapuca_core::mrv::{select_mrv_cell, MrvChoice};

#[test]
fn test_mrv_all_covered() {
    let empty_mask = 0u64;
    let piece_masks: [&[u64]; 0] = [];
    assert_eq!(
        select_mrv_cell(empty_mask, &piece_masks),
        MrvChoice::AllCovered
    );
}

#[test]
fn test_mrv_dead_end_zero_degree() {
    // Duas células vazias: bit 0 e bit 1
    let empty_mask = 0b0011u64;
    // Peça 0 só pode cobrir a célula 0 (bit 0): mask 0b01
    let p0_masks = [0b01u64];
    let piece_masks = [&p0_masks[..]];

    // A célula 1 (bit 1) não é coberta por nenhuma máscara disponível -> deg(1) = 0!
    // MRV deve detectar DeadEnd na célula 1 imediatamente.
    let choice = select_mrv_cell(empty_mask, &piece_masks);
    assert_eq!(choice, MrvChoice::DeadEnd(1));
}

#[test]
fn test_mrv_selects_minimum_remaining_values() {
    // Três células vazias: bit 0, bit 1, bit 2
    let empty_mask = 0b0111u64;

    // Peça 0: cobre {0, 1} ou {0, 2}
    let p0_masks = [0b011u64, 0b101u64];
    // Peça 1: cobre {0, 1}
    let p1_masks = [0b011u64];

    // Célula 0 é coberta por p0(0b011), p0(0b101), p1(0b011) -> deg(0) = 3
    // Célula 1 é coberta por p0(0b011), p1(0b011) -> deg(1) = 2
    // Célula 2 é coberta apenas por p0(0b101) -> deg(2) = 1
    // Portanto, MRV deve selecionar a célula 2 com contagem 1!
    let piece_masks = [&p0_masks[..], &p1_masks[..]];
    let choice = select_mrv_cell(empty_mask, &piece_masks);

    assert_eq!(
        choice,
        MrvChoice::Cell {
            cell_idx: 2,
            candidate_count: 1,
        }
    );
}
