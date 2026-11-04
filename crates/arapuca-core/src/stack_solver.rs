//! Resolvedor de Exact Cover compatível com no_std e alocação exclusiva na pilha (zero heap).

use crate::solver::SolveStats;

pub const MAX_MASKS_PER_PIECE: usize = 64;
pub const MAX_HAND_PIECES: usize = 16;

/// Buffer estático de capacidade fixa para máscaras de bitboard de uma peça.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StackPieceMasks {
    masks: [u64; MAX_MASKS_PER_PIECE],
    len: usize,
}

impl Default for StackPieceMasks {
    fn default() -> Self {
        Self::new()
    }
}

impl StackPieceMasks {
    /// Inicializa um novo buffer vazio na pilha.
    pub const fn new() -> Self {
        Self {
            masks: [0; MAX_MASKS_PER_PIECE],
            len: 0,
        }
    }

    /// Quantidade de máscaras registradas no buffer.
    pub const fn len(&self) -> usize {
        self.len
    }

    /// Retorna se o buffer está vazio.
    pub const fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Insere uma nova máscara no buffer, retornando erro se a capacidade for excedida.
    pub fn push(&mut self, mask: u64) -> Result<(), &'static str> {
        if self.len >= MAX_MASKS_PER_PIECE {
            return Err("Capacidade máxima do buffer estático atingida");
        }
        self.masks[self.len] = mask;
        self.len += 1;
        Ok(())
    }

    /// Retorna uma fatia contígua contendo as máscaras armazenadas.
    pub fn as_slice(&self) -> &[u64] {
        &self.masks[..self.len]
    }
}

/// Resolvedor de Exact Cover operando sobre buffers estáticos na pilha sem dependência de alocador dinâmico.
pub struct StackExactCoverSolver<'a> {
    hand: &'a [StackPieceMasks],
    target_mask: u64,
}

impl<'a> StackExactCoverSolver<'a> {
    /// Cria uma nova instância do resolvedor zero-heap.
    pub fn new(hand: &'a [StackPieceMasks], target_mask: u64) -> Self {
        Self { hand, target_mask }
    }

    /// Executa a busca exaustiva retornando estatísticas de soluções e becos sem saída.
    pub fn solve(&self) -> SolveStats {
        let n = self.hand.len();
        if n > MAX_HAND_PIECES {
            return SolveStats::default();
        }

        let mut piece_used = [false; MAX_HAND_PIECES];
        let mut stats = SolveStats::default();

        self.search(0, 0, n, &mut piece_used, &mut stats);
        stats
    }

    fn search(
        &self,
        board_mask: u64,
        placed_count: usize,
        total_pieces: usize,
        piece_used: &mut [bool; MAX_HAND_PIECES],
        stats: &mut SolveStats,
    ) {
        if board_mask == self.target_mask {
            stats.solutions += 1;
            return;
        }

        let empty_mask = self.target_mask & !board_mask;
        if empty_mask == 0 {
            return;
        }

        let free_cell = empty_mask.trailing_zeros();
        let free_cell_bit = 1u64 << free_cell;

        let mut branched = false;

        for p_idx in 0..total_pieces {
            if piece_used[p_idx] {
                continue;
            }

            let masks = self.hand[p_idx].as_slice();
            for &mask in masks {
                if (mask & free_cell_bit) != 0 && (board_mask & mask) == 0 {
                    branched = true;
                    piece_used[p_idx] = true;

                    self.search(
                        board_mask | mask,
                        placed_count + 1,
                        total_pieces,
                        piece_used,
                        stats,
                    );

                    piece_used[p_idx] = false;
                }
            }
        }

        if !branched {
            let remaining = total_pieces.saturating_sub(placed_count);
            if remaining == 1 {
                stats.dead_ends_1 += 1;
            } else if remaining == 2 {
                stats.dead_ends_2 += 1;
            }
        }
    }
}
