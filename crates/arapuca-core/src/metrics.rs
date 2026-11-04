//! Métricas de busca, custos ponderados de árvore e calibração contínua de dificuldade.

use serde::{Deserialize, Serialize};

/// Métricas coletadas durante a busca exaustiva de soluções.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SearchMetrics {
    /// Número total de soluções válidas distintas encontradas (N_sol).
    pub solutions: usize,
    /// Custo ponderado da árvore de busca de Knuth: W_nodes = sum(d^2).
    pub weighted_nodes: u64,
    /// Becos sem saída terminais na profundidade K - 1 (F_1).
    pub terminal_dead_ends: usize,
}

impl SearchMetrics {
    /// Registra uma solução encontrada no nó folha.
    #[inline]
    pub fn record_solution(&mut self) {
        self.solutions += 1;
    }

    /// Registra uma falha ou poda na profundidade `depth` (com total de peças `total_pieces`).
    #[inline]
    pub fn record_failure(&mut self, depth: usize, total_pieces: usize) {
        let d = depth as u64;
        self.weighted_nodes = self.weighted_nodes.saturating_add(d * d);

        if total_pieces > 0 && depth == total_pieces - 1 {
            self.terminal_dead_ends += 1;
        }
    }
}
