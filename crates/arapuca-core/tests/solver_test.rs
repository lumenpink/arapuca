use arapuca_core::board::BOARD_FULL_MASK;
use arapuca_core::inventory::{find_valid_inventories, hex_to_inventory, inventory_to_hex};
use arapuca_core::piece::{PIECE_CAPS, PIECE_SIZES, precompute_valid_masks};
use arapuca_core::solver::FastSolver;

#[test]
fn test_piece_inventory_totals() {
    let total_pieces: u8 = PIECE_CAPS.iter().sum();
    assert_eq!(
        total_pieces, 24,
        "O jogo fisico Cilada possui exatamente 24 pecas"
    );

    let total_cells: u8 = PIECE_CAPS
        .iter()
        .zip(PIECE_SIZES.iter())
        .map(|(&c, &s)| c * s)
        .sum();
    assert_eq!(
        total_cells, 56,
        "O conjunto total de pecas cobre 56 celulas"
    );
}

#[test]
fn test_precomputed_masks_validity() {
    let defs = precompute_valid_masks();
    assert_eq!(
        defs.len(),
        14,
        "Devem existir definicoes para 14 tipos de pecas (A-N)"
    );

    for piece_def in &defs {
        assert!(
            !piece_def.valid_masks.is_empty(),
            "Peca {} deve ter ao menos um encaixe valido no tabuleiro",
            piece_def.id
        );
        for &mask in &piece_def.valid_masks {
            assert_eq!(
                mask & !BOARD_FULL_MASK,
                0,
                "Mascara da peca {} transborda os limites do tabuleiro",
                piece_def.id
            );
            assert!(
                mask.count_ones() == 2 || mask.count_ones() == 3,
                "Tamanho de mascara invalido"
            );
        }
    }
}

#[test]
fn test_inventory_hex_roundtrip() {
    let inventories = find_valid_inventories();
    assert!(
        !inventories.is_empty(),
        "Devem existir subconjuntos compativeis com 28 celulas"
    );

    let sample_inv = inventories[0];
    let hex = inventory_to_hex(&sample_inv);
    assert_eq!(hex.len(), 6, "Seed hexadecimal deve ter 6 caracteres");

    let decoded = hex_to_inventory(&hex).expect("Decodificacao da seed hex deve ter sucesso");
    assert_eq!(
        sample_inv, decoded,
        "Inventario decodificado deve ser identico ao original"
    );
}

#[test]
fn test_count_solutions_known_puzzle() {
    let defs = precompute_valid_masks();
    let solver = FastSolver::new(&defs);

    // Quebra-cabeça desafiador conhecido: seed E847B1
    let inv = hex_to_inventory("E847B1").expect("Seed valida");
    let count = solver.count_solutions(&inv);
    let stats = solver.solve(&inv);

    assert_eq!(count, 1, "Quebra-cabeca E847B1 deve ter solucao unica");
    assert_eq!(stats.solutions, 1);
    assert_eq!(
        stats.dead_ends_1, 53,
        "E847B1 deve possuir 53 ciladas com 1 peca restante"
    );
}
