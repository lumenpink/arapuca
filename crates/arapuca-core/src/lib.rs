//! Crate principal do resolvedor do jogo Cilada (Estrela).
//!
//! Fornece estruturas de dados para o tabuleiro de 28 casas, inventário
//! das 24 peças físicas, combinatória de subconjuntos e algoritmo exato
//! de contagem de soluções e análise de ciladas (dead ends).

pub mod board;
pub mod can;
pub mod can_day;
pub mod catalog;
pub mod clone_symmetry;
pub mod face_partition;
pub mod feistel;
pub mod game_data;
pub mod gen_id;
pub mod hand;
pub mod inventory;
pub mod lut;
pub mod metrics;
pub mod mining;
pub mod mixed_radix;
pub mod mrv;
pub mod piece;
pub mod pruning;
pub mod shape;
pub mod solver;
pub mod stack_solver;
pub mod symbol;
pub mod symmetry;

pub use board::{
    BOARD, BOARD_CELLS, BOARD_COLS, BOARD_FULL_MASK, BOARD_FULL_MASK_U64, BOARD_ROWS,
    BoardTopology, render_board,
};
pub use can::{
    CAN_ACTIVE_CELLS, CAN_ACTIVE_MASK, CAN_CELLS, CAN_COLS, CAN_OBSTACLES, CAN_OBSTACLES_COORDS,
    CAN_OBSTACLES_MASK, CAN_PIECES, CAN_ROWS, CanBoard, CanPieceDef, CanShape, cell_idx,
};
pub use can_day::{CanDayError, can_day_id_from_date, days_since_epoch, resolve_can_day};
pub use catalog::{
    CatalogEntry, CatalogMetrics, build_canonical_catalog, build_catalog_entry,
    build_original_catalog, build_vin_catalog, get_original_challenge, load_original_challenges,
};
pub use clone_symmetry::CloneSymmetryBreaker;
pub use face_partition::{
    FaceAssignment, PieceFaceMasks, compute_piece_face_masks, find_valid_face_assignments,
};
pub use feistel::FeistelPermutation;
pub use game_data::{EMBEDDED_CILADA_JSON, load_game_json, resolve_game_data_path};
pub use gen_id::{GenIdentifier, GenParseError, generate_gen_id, parse_gen_id};
pub use hand::{
    HandSizeError, MAX_COGNITIVE_HAND, MIN_COGNITIVE_HAND, VIN_MAX_HAND, VIN_MIN_HAND,
    is_valid_hand_size, validate_hand_size,
};
pub use inventory::{
    Inventory, SeedError, find_valid_inventories, format_inventory, hex_to_inventory,
    inventory_to_hex,
};
pub use lut::{EMBEDDED_LUT_BYTES, LutError, TopologyLut, serialize_lut_binary};
pub use metrics::{
    GenomeClass, MonteCarloSampleResult, SearchMetrics, assign_percentile_difficulties,
    calculate_anchor_min, calculate_evil_score, classify_by_percentile, classify_genome,
    evaluate_monte_carlo_sample,
};
pub use mining::{PiecePermissiveness, compute_face_valid_masks, evaluate_piece_candidate};
pub use mixed_radix::{MixedRadixCodec, UniverseCodec, UniverseParams};
pub use mrv::{MrvChoice, select_mrv_cell};
pub use piece::{
    ChiralityMode, PIECE_CAPS, PIECE_IDS, PIECE_SIZES, PieceDef, PieceFace, PieceOrientation,
    PolyominoPiece, ShapeCount, piece_shape_counts, precompute_valid_masks,
};
pub use pruning::{
    is_residual_valid, not_col_last_mask, not_col0_mask, prune_placement_by_modular_flood_fill,
};
pub use shape::Shape;
pub use solver::{
    BoardSolution, Difficulty, FastSolver, PlacedPiece, PuzzleReport, SolveStats, classify,
};
pub use stack_solver::{
    MAX_HAND_PIECES, MAX_MASKS_PER_PIECE, StackExactCoverSolver, StackPieceMasks,
};
pub use symbol::{Symbol, SymbolCounts};
pub use symmetry::{SymmetryFilters, is_achiral, is_chiral, is_isotropic, is_straight};
