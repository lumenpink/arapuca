use arapuca_core::stack_solver::{StackExactCoverSolver, StackPieceMasks};

#[test]
fn test_stack_piece_masks_fixed_capacity() {
    let mut masks = StackPieceMasks::new();
    assert_eq!(masks.len(), 0);
    assert!(masks.is_empty());

    masks.push(0b0011).unwrap();
    masks.push(0b1100).unwrap();
    assert_eq!(masks.len(), 2);
    assert_eq!(masks.as_slice(), &[0b0011, 0b1100]);
}

#[test]
fn test_stack_solver_solves_small_exact_cover() {
    // Tabuleiro de 4 células (0b1111)
    let target_mask = 0b1111u64;

    // Peça 0: cobre {0, 1} ou {2, 3}
    let mut p0 = StackPieceMasks::new();
    p0.push(0b0011).unwrap();
    p0.push(0b1100).unwrap();

    // Peça 1: cobre {0, 1} ou {2, 3}
    let mut p1 = StackPieceMasks::new();
    p1.push(0b0011).unwrap();
    p1.push(0b1100).unwrap();

    let hand = [p0, p1];
    let solver = StackExactCoverSolver::new(&hand, target_mask);

    let stats = solver.solve();
    // Duas peças de 2 células cada cobrindo o tabuleiro de 4 células:
    // P0=0b0011, P1=0b1100 OU P0=0b1100, P1=0b0011 -> 2 soluções!
    assert_eq!(stats.solutions, 2);
}

#[test]
fn test_stack_solver_unsolvable_reports_dead_ends() {
    // Tabuleiro de 4 células (0b1111)
    let target_mask = 0b1111u64;

    // Peça 0: cobre {0, 1}
    let mut p0 = StackPieceMasks::new();
    p0.push(0b0011).unwrap();

    // Peça 1: cobre {0, 2} (colide com {0, 1})
    let mut p1 = StackPieceMasks::new();
    p1.push(0b0101).unwrap();

    let hand = [p0, p1];
    let solver = StackExactCoverSolver::new(&hand, target_mask);

    let stats = solver.solve();
    assert_eq!(stats.solutions, 0);
    // Deve reportar pelo menos 1 dead end (falhou em cobrir)
    assert!(stats.dead_ends_1 > 0 || stats.dead_ends_2 > 0);
}
