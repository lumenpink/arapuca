//! Quebra de simetria lexicográfica para peças idênticas (clones).
//!
//! Evita a exploração redundante de N! permutações de peças idênticas na mão
//! impondo a ordenação estrita `trailing_zeros(mask_i) < trailing_zeros(mask_j)`
//! para qualquer par de peças clones $i < j$.

/// Gerenciador de restrições de simetria lexicográfica entre peças clones.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CloneSymmetryBreaker {
    groups: Vec<Vec<usize>>,
    piece_to_group: Vec<usize>,
}

impl CloneSymmetryBreaker {
    /// Detecta e agrupa automaticamente peças com conjuntos idênticos de máscaras válidas.
    pub fn from_piece_masks(piece_masks: &[&[u64]]) -> Self {
        let n = piece_masks.len();
        let mut piece_to_group = vec![usize::MAX; n];
        let mut groups: Vec<Vec<usize>> = Vec::new();

        for i in 0..n {
            if piece_to_group[i] != usize::MAX {
                continue;
            }
            let group_idx = groups.len();
            let mut current_group = vec![i];
            piece_to_group[i] = group_idx;

            for j in (i + 1)..n {
                if piece_to_group[j] == usize::MAX && piece_masks[i] == piece_masks[j] {
                    piece_to_group[j] = group_idx;
                    current_group.push(j);
                }
            }
            groups.push(current_group);
        }

        Self {
            groups,
            piece_to_group,
        }
    }

    /// Retorna a lista de grupos de índices de peças clones.
    pub fn clone_groups(&self) -> &[Vec<usize>] {
        &self.groups
    }

    /// Retorna o índice do grupo de clones ao qual a peça pertence.
    pub fn group_of(&self, piece_idx: usize) -> usize {
        self.piece_to_group[piece_idx]
    }

    /// Valida se a colocação de `piece_idx` com `mask` respeita a ordem lexicográfica
    /// em relação aos outros clones do mesmo grupo já colocados.
    pub fn is_valid_placement(
        &self,
        piece_idx: usize,
        mask: u64,
        placed_masks: &[Option<u64>],
    ) -> bool {
        let tz = mask.trailing_zeros();
        let group_idx = self.piece_to_group[piece_idx];
        let group = &self.groups[group_idx];

        for &other_idx in group {
            if other_idx == piece_idx {
                continue;
            }
            if other_idx < placed_masks.len() {
                if let Some(other_mask) = placed_masks[other_idx] {
                    let other_tz = other_mask.trailing_zeros();
                    if other_idx < piece_idx {
                        if other_tz >= tz {
                            return false;
                        }
                    } else if tz >= other_tz {
                        return false;
                    }
                }
            }
        }

        true
    }
}
