//! Inventário físico das 24 peças e cálculo de geometrias/máscaras de bitboard.

use crate::board::{BOARD, BOARD_CELLS, BOARD_COLS, BOARD_FULL_MASK, BOARD_ROWS};
use crate::shape::Shape;
use crate::symbol::{Symbol, SymbolCounts};
use serde::{Deserialize, Serialize};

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

/// Retorna a máscara de bits dos vizinhos ortogonais de uma célula.
pub const fn cell_neighbors_mask(idx: usize) -> u32 {
    let (r, c) = (idx / BOARD_COLS, idx % BOARD_COLS);
    let mut mask = 0u32;
    if r > 0 {
        mask |= 1 << ((r - 1) * BOARD_COLS + c);
    }
    if r + 1 < BOARD_ROWS {
        mask |= 1 << ((r + 1) * BOARD_COLS + c);
    }
    if c > 0 {
        mask |= 1 << (r * BOARD_COLS + (c - 1));
    }
    if c + 1 < BOARD_COLS {
        mask |= 1 << (r * BOARD_COLS + (c + 1));
    }
    mask
}

/// Verifica se o posicionamento não cria nenhuma casa livre órfã com grau de conectividade 0 (ilha de tamanho 1).
pub fn is_topologically_valid(mask: u32) -> bool {
    let free_cells = BOARD_FULL_MASK & !mask;
    for idx in 0..BOARD_CELLS {
        if (free_cells & (1 << idx)) != 0 && (free_cells & cell_neighbors_mask(idx)) == 0 {
            return false;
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

/// Modo de quiralidade espacial da peça (Arapuca 2.0).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ChiralityMode {
    /// Modo 0 (Monoface): Apenas 4 rotações planas em SO(2). Inversão proibida.
    Mode0Monoface = 0,
    /// Modo 1 (Dupla-Face Espelhada): Inversão permitida com símbolos espelhados idênticos.
    Mode1Mirrored = 1,
    /// Modo 2 (Dupla-Face Independente — Padrão CAN): Inversão com vetor sigma_B independente.
    Mode2Independent = 2,
}

/// Face física ativa da peça.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PieceFace {
    FaceA = 0,
    FaceB = 1,
}

/// Orientação planar única gerada após rotação e/ou reflexão da peça.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct PieceOrientation {
    pub face: PieceFace,
    pub cells: Vec<(i8, i8, Symbol)>,
}

/// Definição de poliminó do Arapuca 2.0 com suporte a quiralidade dupla-face.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PolyominoPiece {
    pub id: String,
    pub coords: Vec<(i8, i8)>,
    pub symbols_a: Vec<Symbol>,
    pub symbols_b: Option<Vec<Symbol>>,
    pub chirality: ChiralityMode,
}

impl PolyominoPiece {
    /// Cria uma nova peça poliminó validando a integridade dos símbolos e quiralidade.
    pub fn new(
        id: String,
        coords: Vec<(i8, i8)>,
        symbols_a: Vec<Symbol>,
        symbols_b: Option<Vec<Symbol>>,
        chirality: ChiralityMode,
    ) -> Result<Self, &'static str> {
        if coords.is_empty() {
            return Err("Peça não pode possuir área zero");
        }
        if coords.len() != symbols_a.len() {
            return Err("Vetor de coordenadas e símbolos da Face A possuem tamanhos divergentes");
        }
        if let Some(ref sb) = symbols_b {
            if coords.len() != sb.len() {
                return Err("Vetor de símbolos da Face B possui tamanho divergente");
            }
        } else if chirality != ChiralityMode::Mode0Monoface {
            return Err("Quiralidade dupla-face requer definição de símbolos para Face B");
        }

        Ok(Self {
            id,
            coords,
            symbols_a,
            symbols_b,
            chirality,
        })
    }

    /// Tamanho em blocos/células do poliminó.
    pub fn size(&self) -> usize {
        self.coords.len()
    }

    /// Vetor de contagem de símbolos para a face indicada.
    pub fn symbol_counts(&self, face: PieceFace) -> SymbolCounts {
        match face {
            PieceFace::FaceA => SymbolCounts::from_symbols(self.symbols_a.iter().copied()),
            PieceFace::FaceB => {
                let symbols = self.symbols_b.as_ref().unwrap_or(&self.symbols_a);
                SymbolCounts::from_symbols(symbols.iter().copied())
            }
        }
    }

    /// Gera todas as orientações únicas válidas no tabuleiro conforme o modo de quiralidade.
    pub fn generate_orientations(&self) -> Vec<PieceOrientation> {
        let mut orientations = Vec::new();

        // 1. Gera rotações planas para Face A
        let base_cells_a: Vec<(i8, i8, Symbol)> = self
            .coords
            .iter()
            .copied()
            .zip(self.symbols_a.iter().copied())
            .map(|((r, c), s)| (r, c, s))
            .collect();

        self.append_rotations(PieceFace::FaceA, &base_cells_a, &mut orientations);

        // 2. Se for dupla-face, gera reflexão no eixo Y e rotações para Face B
        if self.chirality != ChiralityMode::Mode0Monoface {
            let symbols_b = self.symbols_b.as_ref().unwrap_or(&self.symbols_a);
            // Reflexão no eixo Y: (r, c) -> (r, -c)
            let reflected_cells_b: Vec<(i8, i8, Symbol)> = self
                .coords
                .iter()
                .copied()
                .zip(symbols_b.iter().copied())
                .map(|((r, c), s)| (r, -c, s))
                .collect();

            self.append_rotations(PieceFace::FaceB, &reflected_cells_b, &mut orientations);
        }

        orientations
    }

    fn append_rotations(
        &self,
        face: PieceFace,
        base_cells: &[(i8, i8, Symbol)],
        out: &mut Vec<PieceOrientation>,
    ) {
        let mut face_orientations: Vec<Vec<(i8, i8, Symbol)>> = Vec::new();

        for rot in 0..4 {
            let mut rotated: Vec<(i8, i8, Symbol)> = base_cells
                .iter()
                .copied()
                .map(|(r, c, s)| {
                    let (nr, nc) = match rot {
                        0 => (r, c),
                        1 => (c, -r),
                        2 => (-r, -c),
                        3 => (-c, r),
                        _ => unreachable!(),
                    };
                    (nr, nc, s)
                })
                .collect();

            normalize_cells(&mut rotated);

            if !face_orientations.contains(&rotated) {
                face_orientations.push(rotated);
            }
        }

        for cells in face_orientations {
            out.push(PieceOrientation { face, cells });
        }
    }
}

fn normalize_cells(cells: &mut [(i8, i8, Symbol)]) {
    if cells.is_empty() {
        return;
    }
    let min_r = cells.iter().map(|(r, _, _)| *r).min().unwrap();
    let min_c = cells.iter().map(|(_, c, _)| *c).min().unwrap();
    for (r, c, _) in cells.iter_mut() {
        *r -= min_r;
        *c -= min_c;
    }
    cells.sort_by_key(|&(r, c, _)| (r, c));
}
