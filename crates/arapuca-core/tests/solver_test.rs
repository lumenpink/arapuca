use arapuca_core::board::{BOARD_FULL_MASK, index_to_pos, pos_to_index, render_board};
use arapuca_core::inventory::{
    SeedError, find_valid_inventories, hex_to_inventory, inventory_to_hex,
};
use arapuca_core::piece::{PIECE_CAPS, PIECE_SIZES, precompute_valid_masks};
use arapuca_core::shape::Shape;
use arapuca_core::solver::{
    BoardSolution, Difficulty, FastSolver, PlacedPiece, classify, compute_anchoring_metrics,
    compute_trap_index,
};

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

#[test]
fn test_shape_conversions() {
    assert_eq!(Shape::Circle.to_char(), 'b');
    assert_eq!(Shape::Cross.to_char(), 'c');
    assert_eq!(Shape::Square.to_char(), 'q');

    assert_eq!(Shape::from_char('B'), Some(Shape::Circle));
    assert_eq!(Shape::from_char('c'), Some(Shape::Cross));
    assert_eq!(Shape::from_char('Q'), Some(Shape::Square));
    assert_eq!(Shape::from_char('x'), None);
}

#[test]
fn test_board_coordinate_conversion() {
    for r in 0..4 {
        for c in 0..7 {
            let idx = pos_to_index(r, c);
            assert_eq!(index_to_pos(idx), (r, c));
        }
    }
}

#[test]
fn test_seed_errors() {
    assert_eq!(hex_to_inventory("ABC"), Err(SeedError::InvalidLength));
    assert_eq!(
        hex_to_inventory("ZZZZZZ"),
        Err(SeedError::InvalidHexCharacter)
    );
    assert_eq!(hex_to_inventory("1000000"), Err(SeedError::InvalidLength));
}

#[test]
fn test_solve_and_capture_solution() {
    let defs = precompute_valid_masks();
    let solver = FastSolver::new(&defs);

    let inv = hex_to_inventory("E847B1").expect("Seed valida");
    let (stats, solution_opt) = solver.solve_and_capture(&inv);

    assert_eq!(stats.solutions, 1);
    let solution = solution_opt.expect("Deveria capturar uma solucao valida");

    // Verifica se as peças cobrem exatamente as 28 casas do tabuleiro
    let mut combined_mask = 0u32;
    for placement in &solution.placements {
        assert_eq!(
            combined_mask & placement.mask,
            0,
            "Pecas nao devem se sobrepor"
        );
        combined_mask |= placement.mask;
    }
    assert_eq!(
        combined_mask, BOARD_FULL_MASK,
        "A solucao deve cobrir todas as 28 casas"
    );

    let rendered = solution.render_ascii();
    assert_eq!(
        rendered.lines().count(),
        4,
        "A grade ASCII deve ter 4 linhas"
    );
}

#[test]
fn test_unsolvable_inventory_capture() {
    let defs = precompute_valid_masks();
    let solver = FastSolver::new(&defs);

    // Inventário vazio não cobre o tabuleiro
    let empty_inv = [0u8; 14];
    let (stats, solution_opt) = solver.solve_and_capture(&empty_inv);

    assert_eq!(stats.solutions, 0);
    assert!(
        solution_opt.is_none(),
        "Inventario sem solucao nao deve gerar BoardSolution"
    );
}

#[test]
fn test_difficulty_classification_matrix() {
    assert_eq!(classify(0, 0, 0, 0), None);
    assert_eq!(classify(1, 15, 4, 4), Some(Difficulty::Level5));
    assert_eq!(classify(1, 14, 4, 4), Some(Difficulty::Level4));
    assert_eq!(classify(1, 5, 2, 3), Some(Difficulty::Level4));
    assert_eq!(classify(1, 4, 2, 3), Some(Difficulty::Level3));
    assert_eq!(classify(2, 0, 0, 5), Some(Difficulty::Level3));
    assert_eq!(classify(2, 0, 0, 3), Some(Difficulty::Level2));
    assert_eq!(classify(5, 3, 0, 3), Some(Difficulty::Level2));
    assert_eq!(classify(5, 1, 0, 3), Some(Difficulty::Level1));
    assert_eq!(classify(10, 0, 0, 3), Some(Difficulty::Level1));
}

#[test]
fn test_difficulty_enum_methods() {
    assert_eq!(Difficulty::from_u8(1), Some(Difficulty::Level1));
    assert_eq!(Difficulty::from_u8(5), Some(Difficulty::Level5));
    assert_eq!(Difficulty::from_u8(0), None);
    assert_eq!(Difficulty::from_u8(6), None);

    assert_eq!(Difficulty::Level1.as_u8(), 1);
    assert_eq!(Difficulty::Level5.as_u8(), 5);

    assert_eq!(Difficulty::Level1.name(), "Passeio no Parque");
    assert_eq!(Difficulty::Level5.name(), "Quase Impossivel");

    assert_eq!(Difficulty::parse_flexible("1"), Some(Difficulty::Level1));
    assert_eq!(Difficulty::parse_flexible("5"), Some(Difficulty::Level5));
    assert_eq!(
        Difficulty::parse_flexible("genio"),
        Some(Difficulty::Level4)
    );
    assert_eq!(
        Difficulty::parse_flexible("gênio"),
        Some(Difficulty::Level4)
    );
    assert_eq!(
        Difficulty::parse_flexible("fácil"),
        Some(Difficulty::Level1)
    );
    assert_eq!(
        Difficulty::parse_flexible("médio"),
        Some(Difficulty::Level3)
    );
    assert_eq!(
        Difficulty::parse_flexible("Quase Impossivel"),
        Some(Difficulty::Level5)
    );
    assert_eq!(
        Difficulty::parse_flexible("Quase Impossível"),
        Some(Difficulty::Level5)
    );
    assert_eq!(Difficulty::parse_flexible("0"), None);
    assert_eq!(Difficulty::parse_flexible("99"), None);
    assert_eq!(Difficulty::parse_flexible("invalido"), None);

    assert_eq!(format!("{}", Difficulty::Level1), "[1] Passeio no Parque");
    assert_eq!(format!("{}", Difficulty::Level5), "[5] Quase Impossivel");
}

#[test]
fn test_board_solution_ascii_rendering() {
    let solution = BoardSolution {
        placements: vec![PlacedPiece {
            id: 'A',
            mask: 0b11,
        }],
    };
    let rendered = solution.render_ascii();
    let first_line = rendered.lines().next().unwrap();
    assert_eq!(&first_line[0..2], "AA");
    assert_eq!(&first_line[2..7], ".....");
}

#[test]
fn test_board_solution_render_grid() {
    let defs = precompute_valid_masks();
    let solver = FastSolver::new(&defs);
    let inv = hex_to_inventory("E847B1").unwrap();
    let (_, solution_opt) = solver.solve_and_capture(&inv);
    let solution = solution_opt.unwrap();

    let grid = solution.render_grid();
    assert_eq!(
        grid.lines().count(),
        17,
        "Grade deve ter 17 linhas de desenho (4 linhas x 3 de altura + 5 divisórias)"
    );
    assert!(
        grid.contains('┌'),
        "Deve conter caractere de borda superior"
    );
    assert!(
        grid.contains('┘'),
        "Deve conter caractere de borda inferior"
    );
    assert!(grid.contains('◯'), "Deve conter glifo de círculo");
    assert!(grid.contains('✕'), "Deve conter glifo de cruz");
    assert!(grid.contains('□'), "Deve conter glifo de quadrado");
}

#[test]
fn test_board_solution_render_merged() {
    let defs = precompute_valid_masks();
    let solver = FastSolver::new(&defs);
    let inv = hex_to_inventory("E847B1").unwrap();
    let (_, solution_opt) = solver.solve_and_capture(&inv);
    let solution = solution_opt.unwrap();

    let merged = solution.render_merged();
    assert_eq!(
        merged.lines().count(),
        17,
        "Grade montada deve ter 17 linhas (4 linhas x 3 de altura + 5 divisórias)"
    );
    // Linha 1 tem a letra da peça no canto do anchor
    let line1 = merged.lines().nth(1).unwrap();
    assert!(
        line1.contains('L') || line1.contains('A') || line1.contains('E'),
        "Linha superior das células deve conter letra de ancoragem da peça"
    );
    // Linha 2 tem os glifos centralizados sem parede vertical entre células contíguas da mesma peça
    let line2 = merged.lines().nth(2).unwrap();
    assert!(
        line2.contains("   ")
            && (line2.contains('◯') || line2.contains('✕') || line2.contains('□')),
        "Linha central deve conter glifos geométricos com espaçamento regular"
    );
}

#[test]
fn test_render_board_empty() {
    let empty_rendered = render_board();
    assert_eq!(empty_rendered.lines().count(), 17);
    assert!(empty_rendered.contains('◯'));
    assert!(empty_rendered.contains('✕'));
    assert!(empty_rendered.contains('□'));
}

#[test]
fn test_render_merged_corners_and_walls() {
    // Monta duas peças: um dominó horizontal A em (0,0)-(0,1) e dominó vertical B em (1,0)-(2,0)
    let solution = BoardSolution {
        placements: vec![
            PlacedPiece {
                id: 'A',
                mask: 0b11,
            },
            PlacedPiece {
                id: 'B',
                mask: (1 << 7) | (1 << 14),
            },
        ],
    };
    let rendered = solution.render_merged();
    assert_eq!(rendered.lines().count(), 17);
    // Linha 1 deve conter anchor A no canto esquerdo e sem parede interna para a célula vizinha
    let line1 = rendered.lines().nth(1).unwrap();
    assert!(line1.starts_with("│A      "));
    // Linha 2 tem os glifos geométricos de (0,0) e (0,1) sem parede vertical interna
    let line2 = rendered.lines().nth(2).unwrap();
    assert!(
        !line2.starts_with("│   │"),
        "Não deve haver parede entre células unidas da mesma peça"
    );
}

#[test]
fn test_topological_island_pruning() {
    let defs = precompute_valid_masks();
    let get_piece = |id: char| defs.iter().find(|d| d.id == id).unwrap();

    // Peça K: possui 4 encaixes brutos no tabuleiro oficial, mas 1 cria ilha unitária e é podado (3 válidos)
    let k = get_piece('K');
    assert_eq!(k.raw_masks.len(), 4, "Peça K deve ter 4 encaixes brutos");
    assert_eq!(
        k.valid_masks.len(),
        3,
        "Peça K deve ter 3 posições válidas após poda topológica"
    );

    // Todas as peças devem ter valid_masks <= raw_masks
    for d in &defs {
        assert!(d.valid_masks.len() <= d.raw_masks.len());
    }
}

#[test]
fn test_anchor_and_isotropy_metrics() {
    let defs = precompute_valid_masks();
    let inv = hex_to_inventory("E847B1").unwrap();
    let (anchor_min, isotropy_mean) = compute_anchoring_metrics(&defs, &inv);

    assert!(anchor_min > 0, "anchor_min deve ser positivo");
    assert!(isotropy_mean >= anchor_min as f64);
}

#[test]
fn test_cell_neighbors_mask_corners() {
    use arapuca_core::piece::cell_neighbors_mask;

    // Quinas devem ter exatamente 2 vizinhos ortogonais
    assert_eq!(cell_neighbors_mask(0).count_ones(), 2);
    assert_eq!(cell_neighbors_mask(6).count_ones(), 2);
    assert_eq!(cell_neighbors_mask(21).count_ones(), 2);
    assert_eq!(cell_neighbors_mask(27).count_ones(), 2);

    // Célula central deve ter 4 vizinhos
    assert_eq!(cell_neighbors_mask(8).count_ones(), 4);
}

#[test]
fn test_trap_index_calculation() {
    let ia = compute_trap_index(18, 52);
    assert!(
        (ia - 33.6).abs() < 1e-4,
        "Trap index deve ser 18 + 0.3 * 52 = 33.6"
    );
}
