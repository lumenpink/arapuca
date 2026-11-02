//! Crate principal do resolvedor do jogo Cilada (Estrela).
//!
//! Fornece estruturas de dados para o tabuleiro de 28 casas, inventário
//! das 24 peças físicas, combinatória de subconjuntos e algoritmo exato
//! de contagem de soluções e análise de ciladas (dead ends).

pub mod board;
pub mod inventory;
pub mod piece;
pub mod shape;
pub mod solver;

pub use board::{BOARD, BOARD_CELLS, BOARD_COLS, BOARD_FULL_MASK, BOARD_ROWS, render_board};
pub use inventory::{
    Inventory, SeedError, find_valid_inventories, format_inventory, hex_to_inventory,
    inventory_to_hex,
};
pub use piece::{
    PIECE_CAPS, PIECE_IDS, PIECE_SIZES, PieceDef, ShapeCount, piece_shape_counts,
    precompute_valid_masks,
};
pub use shape::Shape;
pub use solver::{
    BoardSolution, Difficulty, FastSolver, PlacedPiece, PuzzleReport, SolveStats, classify,
};
