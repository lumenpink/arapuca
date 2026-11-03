//! Inventário físico das 24 peças e cálculo de geometrias/máscaras de bitboard.

use crate::board::{BOARD, BOARD_CELLS, BOARD_COLS, BOARD_FULL_MASK, BOARD_ROWS, pos_to_index};
use crate::shape::Shape;

pub const PIECE_IDS: [char; 14] = [
    'A', 'B', 'C', 'D', 'E', 'F', 'G', 'H', 'I', 'J', 'K', 'L', 'M', 'N',
];
pub const PIECE_CAPS: [u8; 14] = [4, 3, 3, 2, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1]; // Total = 24 peças físicas
pub const PIECE_SIZES: [u8; 14] = [2, 2, 2, 2, 2, 2, 3, 3, 3, 3, 3, 3, 3, 3];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ShapeCount {
    pub circles: u8,
    pub crosses: u8,
    pub squares: u8,
}

pub type OffsetShape = (i8, i8, Shape);
pub type Orientation = Vec<OffsetShape>;
pub type PieceSpec = (char, Vec<Orientation>);

pub fn piece_shape_counts() -> [ShapeCount; 14] {
    [
        ShapeCount {
            circles: 1,
            crosses: 1,
            squares: 0,
        }, // A: b-c
        ShapeCount {
            circles: 0,
            crosses: 1,
            squares: 1,
        }, // B: q-c
        ShapeCount {
            circles: 1,
            crosses: 0,
            squares: 1,
        }, // C: b-q
        ShapeCount {
            circles: 0,
            crosses: 2,
            squares: 0,
        }, // D: c-c
        ShapeCount {
            circles: 0,
            crosses: 0,
            squares: 2,
        }, // E: q-q
        ShapeCount {
            circles: 2,
            crosses: 0,
            squares: 0,
        }, // F: b-b
        ShapeCount {
            circles: 1,
            crosses: 0,
            squares: 2,
        }, // G: b-q-q
        ShapeCount {
            circles: 1,
            crosses: 1,
            squares: 1,
        }, // H: b-c-q
        ShapeCount {
            circles: 1,
            crosses: 1,
            squares: 1,
        }, // I: q-b-c
        ShapeCount {
            circles: 0,
            crosses: 2,
            squares: 1,
        }, // J: c-c-q
        ShapeCount {
            circles: 2,
            crosses: 0,
            squares: 1,
        }, // K: b-b-q
        ShapeCount {
            circles: 2,
            crosses: 0,
            squares: 1,
        }, // L: q-b-b
        ShapeCount {
            circles: 1,
            crosses: 1,
            squares: 1,
        }, // M: q-c-b
        ShapeCount {
            circles: 1,
            crosses: 1,
            squares: 1,
        }, // N: c-q-b
    ]
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PieceDef {
    pub id: char,
    pub raw_masks: Vec<u32>,
    pub valid_masks: Vec<u32>,
}

fn domino_orientations(s1: Shape, s2: Shape) -> Vec<Orientation> {
    let mut oris = Vec::with_capacity(4);
    oris.push(vec![(0, 0, s1), (0, 1, s2)]);
    if s1 != s2 {
        oris.push(vec![(0, 0, s2), (0, 1, s1)]);
    }
    oris.push(vec![(0, 0, s1), (1, 0, s2)]);
    if s1 != s2 {
        oris.push(vec![(0, 0, s2), (1, 0, s1)]);
    }
    oris
}

fn triomino_l_orientations(top: Shape, joint: Shape, right: Shape) -> Vec<Orientation> {
    let base = [(-1, 0, top), (0, 0, joint), (0, 1, right)];
    let mut oris = Vec::with_capacity(4);

    for rot in 0..4 {
        let rotated: Vec<OffsetShape> = base
            .iter()
            .map(|&(r, c, s)| match rot {
                0 => (r, c, s),
                1 => (c, -r, s),
                2 => (-r, -c, s),
                _ => (-c, r, s),
            })
            .collect();

        let min_r = rotated.iter().map(|p| p.0).min().unwrap_or(0);
        let min_c = rotated.iter().map(|p| p.1).min().unwrap_or(0);

        let normalized: Orientation = rotated
            .into_iter()
            .map(|(r, c, s)| (r - min_r, c - min_c, s))
            .collect();

        oris.push(normalized);
    }
    oris
}

/// Verifica se o posicionamento não cria nenhuma casa livre órfã com grau de conectividade 0 (ilha de tamanho 1).
pub fn is_topologically_valid(mask: u32) -> bool {
    let free_cells = BOARD_FULL_MASK & !mask;
    for r in 0..BOARD_ROWS {
        for c in 0..BOARD_COLS {
            let idx = pos_to_index(r, c);
            if (free_cells & (1 << idx)) != 0 {
                let mut degree = 0;
                if r > 0 && (free_cells & (1 << pos_to_index(r - 1, c))) != 0 {
                    degree += 1;
                }
                if r + 1 < BOARD_ROWS && (free_cells & (1 << pos_to_index(r + 1, c))) != 0 {
                    degree += 1;
                }
                if c > 0 && (free_cells & (1 << pos_to_index(r, c - 1))) != 0 {
                    degree += 1;
                }
                if c + 1 < BOARD_COLS && (free_cells & (1 << pos_to_index(r, c + 1))) != 0 {
                    degree += 1;
                }
                if degree == 0 {
                    return false;
                }
            }
        }
    }
    true
}

/// Pré-computa todas as máscaras válidas onde cada peça se encaixa respeitando os formatos das casas.
pub fn precompute_valid_masks() -> Vec<PieceDef> {
    use Shape::{Circle, Cross, Square};
    let mut defs = Vec::with_capacity(14);

    let raw_specs: [PieceSpec; 14] = [
        ('A', domino_orientations(Circle, Cross)),
        ('B', domino_orientations(Square, Cross)),
        ('C', domino_orientations(Circle, Square)),
        ('D', domino_orientations(Cross, Cross)),
        ('E', domino_orientations(Square, Square)),
        ('F', domino_orientations(Circle, Circle)),
        ('G', triomino_l_orientations(Circle, Square, Square)),
        ('H', triomino_l_orientations(Circle, Cross, Square)),
        ('I', triomino_l_orientations(Square, Circle, Cross)),
        ('J', triomino_l_orientations(Cross, Cross, Square)),
        ('K', triomino_l_orientations(Circle, Circle, Square)),
        ('L', triomino_l_orientations(Square, Circle, Circle)),
        ('M', triomino_l_orientations(Square, Cross, Circle)),
        ('N', triomino_l_orientations(Cross, Square, Circle)),
    ];

    for (id, orientations) in raw_specs {
        let mut raw_masks = Vec::new();
        let mut valid_masks = Vec::new();

        for ori in &orientations {
            for r in 0..BOARD_ROWS as i8 {
                for c in 0..BOARD_COLS as i8 {
                    let mut fits = true;
                    let mut mask: u32 = 0;

                    for &(dr, dc, req_shape) in ori {
                        let nr = r + dr;
                        let nc = c + dc;

                        if nr < 0 || nr >= BOARD_ROWS as i8 || nc < 0 || nc >= BOARD_COLS as i8 {
                            fits = false;
                            break;
                        }

                        let cell_idx = (nr as usize) * BOARD_COLS + (nc as usize);
                        if cell_idx >= BOARD_CELLS || BOARD[cell_idx] != req_shape {
                            fits = false;
                            break;
                        }

                        mask |= 1 << cell_idx;
                    }

                    if fits && !raw_masks.contains(&mask) {
                        raw_masks.push(mask);
                        if is_topologically_valid(mask) {
                            valid_masks.push(mask);
                        }
                    }
                }
            }
        }
        defs.push(PieceDef {
            id,
            raw_masks,
            valid_masks,
        });
    }
    defs
}
