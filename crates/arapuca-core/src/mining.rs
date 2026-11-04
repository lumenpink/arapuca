//! Critérios de mineração de acervo de peças e permissividade de faces (Arapuca 2.0).
//!
//! No Modo 2 (Dupla-Face Independente), uma peça só é admitida se satisfizer:
//! 1. Ausência de Face Morta: 1 <= V(A) <= 6 e 1 <= V(B) <= 6
//! 2. Janela de Permissividade Total: 3 <= V(A) + V(B) <= 9
//! 3. Assimetria de Identidade: M(A) != M(B)

use serde::{Deserialize, Serialize};

use crate::board::BoardTopology;
use crate::piece::{PieceFace, PolyominoPiece};
use crate::symbol::Symbol;

/// Métricas de permissividade e máscaras válidas para as duas faces de uma peça.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PiecePermissiveness {
    pub valid_masks_a: Vec<u64>,
    pub valid_masks_b: Vec<u64>,
}

impl PiecePermissiveness {
    /// Cria uma nova estrutura ordenando e deduplicando as máscaras de cada face.
    pub fn new(mut valid_masks_a: Vec<u64>, mut valid_masks_b: Vec<u64>) -> Self {
        valid_masks_a.sort_unstable();
        valid_masks_a.dedup();
        valid_masks_b.sort_unstable();
        valid_masks_b.dedup();
        Self {
            valid_masks_a,
            valid_masks_b,
        }
    }

    /// Quantidade de encaixes válidos na Face A (V(P, A)).
    pub fn count_a(&self) -> usize {
        self.valid_masks_a.len()
    }

    /// Quantidade de encaixes válidos na Face B (V(P, B)).
    pub fn count_b(&self) -> usize {
        self.valid_masks_b.len()
    }

    /// Soma da permissividade combinada das duas faces: V(A) + V(B).
    pub fn total_permissiveness(&self) -> usize {
        self.count_a() + self.count_b()
    }

    /// Verifica se alguma das faces possui zero encaixes válidos (face morta).
    pub fn has_dead_face(&self) -> bool {
        self.count_a() == 0 || self.count_b() == 0
    }

    /// Valida os 3 critérios de mineração da Seção 4.3 da especificação:
    /// 1. 1 <= V(A) <= 6 e 1 <= V(B) <= 6
    /// 2. 3 <= V(A) + V(B) <= 9
    /// 3. M(A) != M(B)
    pub fn is_valid_candidate(&self) -> bool {
        let va = self.count_a();
        let vb = self.count_b();

        // 1. Ausência de Face Morta e teto de permissividade individual
        if !(1..=6).contains(&va) || !(1..=6).contains(&vb) {
            return false;
        }

        // 2. Janela de Permissividade Total
        let total = va + vb;
        if !(3..=9).contains(&total) {
            return false;
        }

        // 3. Assimetria de Identidade
        self.valid_masks_a != self.valid_masks_b
    }
}

/// Calcula todas as máscaras válidas de colocação de uma face sobre a topologia e símbolos do tabuleiro.
pub fn compute_face_valid_masks(
    piece: &PolyominoPiece,
    face: PieceFace,
    topo: &BoardTopology,
    board_symbols: &[Option<Symbol>],
    piece_sizes: &[usize],
) -> Vec<u64> {
    let mut valid_masks = Vec::new();
    let min_size = piece_sizes.iter().copied().min().unwrap_or(1);
    let gcd_size = piece_sizes
        .iter()
        .copied()
        .fold(piece_sizes.first().copied().unwrap_or(1), gcd_usize);

    let orientations: Vec<_> = piece
        .generate_orientations()
        .into_iter()
        .filter(|o| o.face == face)
        .collect();

    for ori in orientations {
        for r in 0..topo.height() as i8 {
            for c in 0..topo.width() as i8 {
                let mut fits = true;
                let mut mask = 0u64;

                for &(dr, dc, req_symbol) in &ori.cells {
                    let nr = r + dr;
                    let nc = c + dc;

                    if nr < 0 || nr >= topo.height() as i8 || nc < 0 || nc >= topo.width() as i8 {
                        fits = false;
                        break;
                    }

                    let cell_idx = topo.pos_to_index(nr as usize, nc as usize);
                    if !topo.is_playable(nr as usize, nc as usize) {
                        fits = false;
                        break;
                    }

                    if cell_idx >= board_symbols.len()
                        || board_symbols[cell_idx] != Some(req_symbol)
                    {
                        fits = false;
                        break;
                    }

                    mask |= 1u64 << cell_idx;
                }

                if fits && !valid_masks.contains(&mask) {
                    // Poda por Flood Fill Modular
                    let residual = topo.playable_mask() & !mask;
                    if is_residual_modular_valid(topo, residual, min_size, gcd_size) {
                        valid_masks.push(mask);
                    }
                }
            }
        }
    }

    valid_masks.sort_unstable();
    valid_masks
}

/// Avalia a permissividade completa de um candidato nos critérios do Modo 2.
pub fn evaluate_piece_candidate(
    piece: &PolyominoPiece,
    topo: &BoardTopology,
    board_symbols: &[Option<Symbol>],
    piece_sizes: &[usize],
) -> PiecePermissiveness {
    let masks_a =
        compute_face_valid_masks(piece, PieceFace::FaceA, topo, board_symbols, piece_sizes);
    let masks_b =
        compute_face_valid_masks(piece, PieceFace::FaceB, topo, board_symbols, piece_sizes);
    PiecePermissiveness::new(masks_a, masks_b)
}

fn is_residual_modular_valid(
    topo: &BoardTopology,
    residual: u64,
    min_size: usize,
    gcd_size: usize,
) -> bool {
    let mut remaining = residual;
    while remaining != 0 {
        let start = remaining.trailing_zeros() as usize;
        let comp = topo.flood_fill_component(start, remaining);
        let size = comp.count_ones() as usize;
        if size < min_size || !size.is_multiple_of(gcd_size) {
            return false;
        }
        remaining &= !comp;
    }
    true
}

const fn gcd_usize(mut a: usize, mut b: usize) -> usize {
    while b != 0 {
        let t = b;
        b = a % b;
        a = t;
    }
    a
}
