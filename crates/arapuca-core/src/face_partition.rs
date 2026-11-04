//! Particionamento de faces de poliminós em passes isolados por conservação de símbolos.

use crate::piece::{ChiralityMode, PieceFace, PolyominoPiece};
use crate::symbol::{Symbol, SymbolCounts};
use serde::{Deserialize, Serialize};

/// Atribuição binária de faces para uma mão de até 16 peças.
/// Bit `p = 0` indica Face A, `p = 1` indica Face B.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct FaceAssignment {
    pub bits: u16,
    pub len: u8,
}

impl FaceAssignment {
    /// Cria uma nova atribuição de faces com máscara binária e contagem de peças.
    pub const fn new(bits: u16, len: u8) -> Self {
        Self { bits, len }
    }

    /// Retorna se a peça de índice `piece_index` deve usar a Face B.
    pub const fn is_face_b(&self, piece_index: usize) -> bool {
        if piece_index >= 16 {
            false
        } else {
            (self.bits & (1 << piece_index)) != 0
        }
    }

    /// Retorna a variante `PieceFace` associada à peça indicada.
    pub const fn face(&self, piece_index: usize) -> PieceFace {
        if self.is_face_b(piece_index) {
            PieceFace::FaceB
        } else {
            PieceFace::FaceA
        }
    }
}

/// Encontra todas as atribuições válidas de face que conservam estritamente a soma vetorial de símbolos.
pub fn find_valid_face_assignments(
    hand: &[PolyominoPiece],
    target_symbols: SymbolCounts,
) -> Vec<FaceAssignment> {
    let k = hand.len();
    if k == 0 || k > 16 {
        return Vec::new();
    }

    let mut monoface_mask = 0u16;
    for (i, p) in hand.iter().enumerate() {
        if p.chirality == ChiralityMode::Mode0Monoface {
            monoface_mask |= 1 << i;
        }
    }

    let total = 1usize << k;
    let mut valid = Vec::new();

    for bits in 0..total {
        let bits_u16 = bits as u16;
        if (bits_u16 & monoface_mask) != 0 {
            continue;
        }

        let assignment = FaceAssignment::new(bits_u16, k as u8);
        let mut sum = SymbolCounts::default();
        for (i, p) in hand.iter().enumerate() {
            let f = assignment.face(i);
            sum = sum + p.symbol_counts(f);
        }

        if sum == target_symbols {
            valid.push(assignment);
        }
    }

    valid
}

/// Conjunto de máscaras de bitboard de 64 bits pré-calculadas e particionadas por face física.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PieceFaceMasks {
    pub piece_id: String,
    pub face_a: Vec<u64>,
    pub face_b: Vec<u64>,
}

impl PieceFaceMasks {
    /// Retorna a fatia de máscaras para a face solicitada.
    pub fn masks_for(&self, face: PieceFace) -> &[u64] {
        match face {
            PieceFace::FaceA => &self.face_a,
            PieceFace::FaceB => &self.face_b,
        }
    }
}

/// Pré-calcula as máscaras válidas no tabuleiro separadas estritamente por Face A e Face B.
pub fn compute_piece_face_masks(
    piece: &PolyominoPiece,
    grid_symbols: &[(usize, usize, Symbol)],
    width: usize,
    height: usize,
    board_mask: u64,
) -> PieceFaceMasks {
    let mut face_a = Vec::new();
    let mut face_b = Vec::new();

    let orientations = piece.generate_orientations();

    for ori in orientations {
        for r in 0..height {
            for c in 0..width {
                let mut fits = true;
                let mut mask = 0u64;

                for &(dr, dc, req_symbol) in &ori.cells {
                    let nr = r as isize + dr as isize;
                    let nc = c as isize + dc as isize;

                    if nr < 0 || nr >= height as isize || nc < 0 || nc >= width as isize {
                        fits = false;
                        break;
                    }

                    let cell_idx = (nr as usize) * width + (nc as usize);
                    let cell_bit = 1u64 << cell_idx;

                    if (board_mask & cell_bit) == 0 {
                        fits = false;
                        break;
                    }

                    // Verifica se o símbolo da célula coincide com a exigência da peça
                    let matched_symbol = grid_symbols
                        .iter()
                        .find(|&&(gr, gc, _)| gr == nr as usize && gc == nc as usize)
                        .map(|&(_, _, s)| s);

                    if matched_symbol != Some(req_symbol) {
                        fits = false;
                        break;
                    }

                    mask |= cell_bit;
                }

                if fits {
                    match ori.face {
                        PieceFace::FaceA => {
                            if !face_a.contains(&mask) {
                                face_a.push(mask);
                            }
                        }
                        PieceFace::FaceB => {
                            if !face_b.contains(&mask) {
                                face_b.push(mask);
                            }
                        }
                    }
                }
            }
        }
    }

    PieceFaceMasks {
        piece_id: piece.id.clone(),
        face_a,
        face_b,
    }
}
