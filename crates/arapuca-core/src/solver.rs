//! Motor de resolução exata (Exact Cover) e contagem de soluções e becos sem saída.

use crate::board::BOARD_FULL_MASK;
use crate::inventory::Inventory;
use crate::piece::PieceDef;

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
pub struct SolveStats {
    pub solutions: usize,
    pub dead_ends_1: usize, // Travou faltando 1 peça (25 ou 26 casas preenchidas)
    pub dead_ends_2: usize, // Travou faltando 2 peças (22 a 24 casas preenchidas)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PuzzleReport {
    pub hex: String,
    pub pieces_str: String,
    pub triominos: usize,
    pub solutions: usize,
    pub dead_ends_1: usize,
    pub dead_ends_2: usize,
    pub level: &'static str,
}

pub struct FastSolver<'a> {
    piece_defs: &'a [PieceDef],
}

impl<'a> FastSolver<'a> {
    pub fn new(piece_defs: &'a [PieceDef]) -> Self {
        Self { piece_defs }
    }

    /// Calcula a quantidade exata de soluções possíveis para o inventário fornecido.
    pub fn count_solutions(&self, inv: &Inventory) -> usize {
        let mut active_types: Vec<usize> = Vec::new();
        let mut counts = [0u8; 14];

        for (i, &c) in inv.iter().enumerate() {
            if c > 0 {
                active_types.push(i);
                counts[i] = c;
            }
        }

        let mut solutions = 0;
        self.search_solutions(0, &mut counts, &active_types, &mut solutions);
        solutions
    }

    /// Executa a busca completa calculando soluções e análise de ciladas (dead ends).
    pub fn solve(&self, inv: &Inventory) -> SolveStats {
        let mut active_types: Vec<usize> = Vec::new();
        let mut counts = [0u8; 14];
        let mut total_pieces = 0;

        for (i, &c) in inv.iter().enumerate() {
            if c > 0 {
                active_types.push(i);
                counts[i] = c;
                total_pieces += c as usize;
            }
        }

        let mut stats = SolveStats::default();
        self.search_exact_cover(0, 0, total_pieces, &mut counts, &active_types, &mut stats);
        stats
    }

    fn search_solutions(
        &self,
        board_mask: u32,
        counts: &mut [u8; 14],
        active_types: &[usize],
        solutions: &mut usize,
    ) {
        if board_mask == BOARD_FULL_MASK {
            *solutions += 1;
            return;
        }

        let free_cell = (!board_mask).trailing_zeros();
        let free_cell_mask = 1 << free_cell;

        for &p_idx in active_types {
            if counts[p_idx] == 0 {
                continue;
            }

            for &mask in &self.piece_defs[p_idx].valid_masks {
                if (mask & free_cell_mask) != 0 && (board_mask & mask) == 0 {
                    counts[p_idx] -= 1;
                    self.search_solutions(board_mask | mask, counts, active_types, solutions);
                    counts[p_idx] += 1;
                }
            }
        }
    }

    fn search_exact_cover(
        &self,
        board_mask: u32,
        placed_count: usize,
        total_pieces: usize,
        counts: &mut [u8; 14],
        active_types: &[usize],
        stats: &mut SolveStats,
    ) {
        if board_mask == BOARD_FULL_MASK {
            stats.solutions += 1;
            return;
        }

        let free_cell = (!board_mask).trailing_zeros();
        let free_cell_mask = 1 << free_cell;

        let mut branched = false;

        for &p_idx in active_types {
            if counts[p_idx] == 0 {
                continue;
            }

            for &mask in &self.piece_defs[p_idx].valid_masks {
                if (mask & free_cell_mask) != 0 && (board_mask & mask) == 0 {
                    branched = true;
                    counts[p_idx] -= 1;

                    self.search_exact_cover(
                        board_mask | mask,
                        placed_count + 1,
                        total_pieces,
                        counts,
                        active_types,
                        stats,
                    );

                    counts[p_idx] += 1;
                }
            }
        }

        if !branched {
            let remaining_pieces = total_pieces - placed_count;
            if remaining_pieces == 1 {
                stats.dead_ends_1 += 1;
            } else if remaining_pieces == 2 {
                stats.dead_ends_2 += 1;
            }
        }
    }
}

/// Classifica o nível de dificuldade do quebra-cabeça com base nas soluções e no índice de ciladas.
pub fn classify(solutions: usize, dead_ends_1: usize, triominos: usize) -> &'static str {
    match solutions {
        0 => "Sem Solucao",
        1 => {
            if dead_ends_1 >= 15 && triominos >= 4 {
                "Quase Impossivel"
            } else if dead_ends_1 >= 5 {
                "Genio"
            } else {
                "Fora da Curva"
            }
        }
        2..=3 => "Fora da Curva",
        4..=8 => "Na Maciota",
        _ => "Passeio no Parque",
    }
}
