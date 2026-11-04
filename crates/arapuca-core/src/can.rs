//! Topologia e acervo oficial de peças do Modo Canônico (`CAN`) do Arapuca 2.0.
//!
//! O modo `CAN` é a edição física de referência:
//! - Grade $8 \times 5 = 40$ células com 8 obstáculos fixos ($C = 32$ células úteis).
//! - Distribuição canônica de símbolos: 11 Estrelas (`E`), 11 Trevos (`T`) e 10 Círculos (`C`).
//! - 20 peças oficiais tetraminós dupla-face (`L01..L06`, `Z01..Z04`, `T01..T04`, `I01..I03`, `O01..O03`).

use crate::symbol::Symbol;

pub const CAN_ROWS: usize = 5;
pub const CAN_COLS: usize = 8;
pub const CAN_CELLS: usize = 40;
pub const CAN_ACTIVE_CELLS: usize = 32;
pub const CAN_OBSTACLES: usize = 8;

/// Coordenadas dos 8 obstáculos fixos assimétricos:
/// (0,0), (0,7), (1,2), (2,4), (2,5), (2,7), (3,6), (4,0).
pub const CAN_OBSTACLES_COORDS: [(usize, usize); 8] = [
    (0, 0),
    (0, 7),
    (1, 2),
    (2, 4),
    (2, 5),
    (2, 7),
    (3, 6),
    (4, 0),
];

/// Converte coordenada (linha, coluna) em índice linear de bitboard.
pub const fn cell_idx(row: usize, col: usize) -> usize {
    row * CAN_COLS + col
}

pub const CAN_OBSTACLES_MASK: u64 = (1u64 << cell_idx(0, 0))
    | (1u64 << cell_idx(0, 7))
    | (1u64 << cell_idx(1, 2))
    | (1u64 << cell_idx(2, 4))
    | (1u64 << cell_idx(2, 5))
    | (1u64 << cell_idx(2, 7))
    | (1u64 << cell_idx(3, 6))
    | (1u64 << cell_idx(4, 0));

pub const CAN_ACTIVE_MASK: u64 = ((1u64 << CAN_CELLS) - 1) ^ CAN_OBSTACLES_MASK;

/// Forma do tetraminó canônico.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CanShape {
    L,
    Z,
    T,
    I,
    O,
}

pub use CanShape as Shape;

/// Definição estática de uma peça oficial do modo CAN.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CanPieceDef {
    pub id: &'static str,
    pub shape: CanShape,
    pub face_a: [Symbol; 4],
    pub face_b: [Symbol; 4],
}

/// Acervo oficial das 20 peças tetraminós dupla-face do modo CAN.
pub const CAN_PIECES: [CanPieceDef; 20] = [
    CanPieceDef {
        id: "L01",
        shape: CanShape::L,
        face_a: [Symbol::E, Symbol::C, Symbol::T, Symbol::T],
        face_b: [Symbol::C, Symbol::T, Symbol::T, Symbol::E],
    },
    CanPieceDef {
        id: "L02",
        shape: CanShape::L,
        face_a: [Symbol::C, Symbol::T, Symbol::C, Symbol::T],
        face_b: [Symbol::E, Symbol::T, Symbol::C, Symbol::E],
    },
    CanPieceDef {
        id: "L03",
        shape: CanShape::L,
        face_a: [Symbol::T, Symbol::E, Symbol::T, Symbol::E],
        face_b: [Symbol::T, Symbol::C, Symbol::E, Symbol::C],
    },
    CanPieceDef {
        id: "L04",
        shape: CanShape::L,
        face_a: [Symbol::E, Symbol::E, Symbol::C, Symbol::C],
        face_b: [Symbol::T, Symbol::E, Symbol::E, Symbol::T],
    },
    CanPieceDef {
        id: "L05",
        shape: CanShape::L,
        face_a: [Symbol::C, Symbol::C, Symbol::E, Symbol::T],
        face_b: [Symbol::T, Symbol::C, Symbol::C, Symbol::E],
    },
    CanPieceDef {
        id: "L06",
        shape: CanShape::L,
        face_a: [Symbol::T, Symbol::C, Symbol::E, Symbol::T],
        face_b: [Symbol::C, Symbol::E, Symbol::T, Symbol::C],
    },
    CanPieceDef {
        id: "Z01",
        shape: CanShape::Z,
        face_a: [Symbol::C, Symbol::E, Symbol::T, Symbol::E],
        face_b: [Symbol::E, Symbol::C, Symbol::T, Symbol::C],
    },
    CanPieceDef {
        id: "Z02",
        shape: CanShape::Z,
        face_a: [Symbol::T, Symbol::E, Symbol::T, Symbol::C],
        face_b: [Symbol::C, Symbol::T, Symbol::C, Symbol::E],
    },
    CanPieceDef {
        id: "Z03",
        shape: CanShape::Z,
        face_a: [Symbol::E, Symbol::T, Symbol::C, Symbol::T],
        face_b: [Symbol::C, Symbol::E, Symbol::E, Symbol::T],
    },
    CanPieceDef {
        id: "Z04",
        shape: CanShape::Z,
        face_a: [Symbol::T, Symbol::C, Symbol::E, Symbol::C],
        face_b: [Symbol::E, Symbol::T, Symbol::E, Symbol::C],
    },
    CanPieceDef {
        id: "T01",
        shape: CanShape::T,
        face_a: [Symbol::C, Symbol::T, Symbol::E, Symbol::T],
        face_b: [Symbol::T, Symbol::C, Symbol::E, Symbol::C],
    },
    CanPieceDef {
        id: "T02",
        shape: CanShape::T,
        face_a: [Symbol::E, Symbol::C, Symbol::T, Symbol::E],
        face_b: [Symbol::C, Symbol::E, Symbol::T, Symbol::T],
    },
    CanPieceDef {
        id: "T03",
        shape: CanShape::T,
        face_a: [Symbol::T, Symbol::E, Symbol::C, Symbol::T],
        face_b: [Symbol::E, Symbol::T, Symbol::C, Symbol::E],
    },
    CanPieceDef {
        id: "T04",
        shape: CanShape::T,
        face_a: [Symbol::E, Symbol::T, Symbol::E, Symbol::C],
        face_b: [Symbol::T, Symbol::C, Symbol::T, Symbol::E],
    },
    CanPieceDef {
        id: "I01",
        shape: CanShape::I,
        face_a: [Symbol::C, Symbol::T, Symbol::E, Symbol::C],
        face_b: [Symbol::T, Symbol::E, Symbol::C, Symbol::T],
    },
    CanPieceDef {
        id: "I02",
        shape: CanShape::I,
        face_a: [Symbol::E, Symbol::C, Symbol::E, Symbol::T],
        face_b: [Symbol::C, Symbol::T, Symbol::E, Symbol::E],
    },
    CanPieceDef {
        id: "I03",
        shape: CanShape::I,
        face_a: [Symbol::T, Symbol::E, Symbol::C, Symbol::E],
        face_b: [Symbol::E, Symbol::C, Symbol::T, Symbol::C],
    },
    CanPieceDef {
        id: "O01",
        shape: CanShape::O,
        face_a: [Symbol::C, Symbol::E, Symbol::T, Symbol::C],
        face_b: [Symbol::E, Symbol::T, Symbol::C, Symbol::T],
    },
    CanPieceDef {
        id: "O02",
        shape: CanShape::O,
        face_a: [Symbol::T, Symbol::C, Symbol::E, Symbol::T],
        face_b: [Symbol::C, Symbol::E, Symbol::T, Symbol::E],
    },
    CanPieceDef {
        id: "O03",
        shape: CanShape::O,
        face_a: [Symbol::E, Symbol::T, Symbol::C, Symbol::E],
        face_b: [Symbol::T, Symbol::C, Symbol::E, Symbol::C],
    },
];

/// Tabuleiro oficial do modo CAN ($8 \times 5$, $B=8$, $C=32$).
#[derive(Clone, Copy, Debug)]
pub struct CanBoard {
    grid: [Option<Symbol>; CAN_CELLS],
}

impl Default for CanBoard {
    fn default() -> Self {
        Self::official()
    }
}

impl CanBoard {
    /// Constrói o tabuleiro oficial de referência da Seção 7.1 de SPEC.md.
    pub const fn official() -> Self {
        let mut grid = [None; CAN_CELLS];

        // L0: XX, E, T, C, E, T, C, XX
        grid[cell_idx(0, 1)] = Some(Symbol::E);
        grid[cell_idx(0, 2)] = Some(Symbol::T);
        grid[cell_idx(0, 3)] = Some(Symbol::C);
        grid[cell_idx(0, 4)] = Some(Symbol::E);
        grid[cell_idx(0, 5)] = Some(Symbol::T);
        grid[cell_idx(0, 6)] = Some(Symbol::C);

        // L1: C, T, XX, E, C, E, T, E
        grid[cell_idx(1, 0)] = Some(Symbol::C);
        grid[cell_idx(1, 1)] = Some(Symbol::T);
        grid[cell_idx(1, 3)] = Some(Symbol::E);
        grid[cell_idx(1, 4)] = Some(Symbol::C);
        grid[cell_idx(1, 5)] = Some(Symbol::E);
        grid[cell_idx(1, 6)] = Some(Symbol::T);
        grid[cell_idx(1, 7)] = Some(Symbol::E);

        // L2: E, C, T, C, XX, XX, E, XX
        grid[cell_idx(2, 0)] = Some(Symbol::E);
        grid[cell_idx(2, 1)] = Some(Symbol::C);
        grid[cell_idx(2, 2)] = Some(Symbol::T);
        grid[cell_idx(2, 3)] = Some(Symbol::C);
        grid[cell_idx(2, 6)] = Some(Symbol::E);

        // L3: T, E, C, T, E, C, XX, T
        grid[cell_idx(3, 0)] = Some(Symbol::T);
        grid[cell_idx(3, 1)] = Some(Symbol::E);
        grid[cell_idx(3, 2)] = Some(Symbol::C);
        grid[cell_idx(3, 3)] = Some(Symbol::T);
        grid[cell_idx(3, 4)] = Some(Symbol::E);
        grid[cell_idx(3, 5)] = Some(Symbol::C);
        grid[cell_idx(3, 7)] = Some(Symbol::T);

        // L4: XX, T, E, C, T, E, C, T
        grid[cell_idx(4, 1)] = Some(Symbol::T);
        grid[cell_idx(4, 2)] = Some(Symbol::E);
        grid[cell_idx(4, 3)] = Some(Symbol::C);
        grid[cell_idx(4, 4)] = Some(Symbol::T);
        grid[cell_idx(4, 5)] = Some(Symbol::E);
        grid[cell_idx(4, 6)] = Some(Symbol::C);
        grid[cell_idx(4, 7)] = Some(Symbol::T);

        Self { grid }
    }

    /// Retorna o símbolo na posição (linha, coluna), ou `None` se for obstáculo ou fora dos limites.
    pub const fn get(&self, row: usize, col: usize) -> Option<Symbol> {
        if row < CAN_ROWS && col < CAN_COLS {
            self.grid[row * CAN_COLS + col]
        } else {
            None
        }
    }
}
