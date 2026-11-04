//! Heurística MRV (Minimum Remaining Values) para seleção de células no backtracking.
//!
//! A cada passo de busca, seleciona a célula vazia com o menor número de colocações
//! válidas possíveis entre as peças disponíveis. Caso qualquer célula possua 0 colocações,
//! um beco sem saída estrito é detectado e o ramo sofre poda imediata (fail-fast).

/// Resultado da inspeção MRV sobre o conjunto de células vazias.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MrvChoice {
    /// Todas as células do tabuleiro útil já foram cobertas.
    AllCovered,
    /// Célula vazia identificada com zero colocações disponíveis (poda imediata).
    DeadEnd(usize),
    /// Célula ótima com o menor grau de liberdade (> 0) e contagem de candidatos.
    Cell {
        cell_idx: usize,
        candidate_count: usize,
    },
}

/// Inspeciona todas as células livres em `empty_mask` e seleciona a célula com menor
/// número de colocações disponíveis, podando imediatamente se encontrar contagem zero.
pub fn select_mrv_cell(empty_mask: u64, active_piece_masks: &[&[u64]]) -> MrvChoice {
    if empty_mask == 0 {
        return MrvChoice::AllCovered;
    }

    let mut best_cell = None;
    let mut min_count = usize::MAX;

    let mut remaining = empty_mask;
    while remaining != 0 {
        let cell_idx = remaining.trailing_zeros() as usize;
        let cell_bit = 1u64 << cell_idx;
        remaining &= !cell_bit;

        let mut count = 0;
        for &masks in active_piece_masks {
            for &m in masks {
                if (m & cell_bit) != 0 && (m & !empty_mask) == 0 {
                    count += 1;
                }
            }
        }

        if count == 0 {
            return MrvChoice::DeadEnd(cell_idx);
        }

        if count < min_count {
            min_count = count;
            best_cell = Some(cell_idx);
        }
    }

    match best_cell {
        Some(cell_idx) => MrvChoice::Cell {
            cell_idx,
            candidate_count: min_count,
        },
        None => MrvChoice::AllCovered,
    }
}
