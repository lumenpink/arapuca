//! Métricas de busca, custos ponderados de árvore e calibração contínua de dificuldade.

use serde::{Deserialize, Serialize};

use crate::solver::Difficulty;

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

    /// Calcula o Escore de Maldade (S_M) a partir das métricas coletadas e do fator âncora A_min.
    #[inline]
    pub fn evil_score(&self, anchor_min: usize) -> f64 {
        calculate_evil_score(
            self.weighted_nodes,
            self.terminal_dead_ends,
            self.solutions,
            anchor_min,
        )
    }
}

/// Calcula o menor número de colocações válidas entre as peças da mão (Fator Âncora A_min).
pub fn calculate_anchor_min(counts: &[usize]) -> usize {
    counts.iter().copied().min().unwrap_or(0)
}

/// Calcula a métrica analítica contínua do Escore de Maldade (S_M).
/// Formula: S_M = ((W_nodes + 25 * F_1) / N_sol^0.75) * ln(A_min + 1)
pub fn calculate_evil_score(
    weighted_nodes: u64,
    terminal_dead_ends: usize,
    n_sol: usize,
    anchor_min: usize,
) -> f64 {
    if n_sol == 0 {
        return 0.0;
    }

    let numerator = (weighted_nodes as f64) + 25.0 * (terminal_dead_ends as f64);
    let denominator = (n_sol as f64).powf(0.75);
    let anchor_factor = ((anchor_min as f64) + 1.0).ln();

    (numerator / denominator) * anchor_factor
}

/// Classifica o desafio em um dos 5 níveis comerciais com base em sua posição de rank relativo.
/// - P00..P25: Nível 1 (Passeio no Parque)
/// - P25..P60: Nível 2 (Na Maciota)
/// - P60..P85: Nível 3 (Fora da Curva)
/// - P85..P99: Nível 4 (Gênio)
/// - P99..P100: Nível 5 (Quase Impossível — Top 1%)
pub fn classify_by_percentile(rank: usize, total: usize) -> Difficulty {
    if total == 0 {
        return Difficulty::Level1;
    }
    let p = (rank as f64) / (total as f64);
    if p < 0.25 {
        Difficulty::Level1
    } else if p < 0.60 {
        Difficulty::Level2
    } else if p < 0.85 {
        Difficulty::Level3
    } else if p < 0.99 {
        Difficulty::Level4
    } else {
        Difficulty::Level5
    }
}

/// Atribui os níveis comerciais aos escores de maldade fornecidos preservando a ordem original.
/// Retorna um vetor de variantes `Difficulty` de tamanho idêntico ao array de entrada.
pub fn assign_percentile_difficulties(evil_scores: &[f64]) -> Vec<Difficulty> {
    let n = evil_scores.len();
    if n == 0 {
        return Vec::new();
    }

    let mut indexed: Vec<(usize, f64)> = evil_scores.iter().copied().enumerate().collect();
    indexed.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(core::cmp::Ordering::Equal));

    let mut result = vec![Difficulty::Level1; n];
    for (rank, &(orig_idx, _)) in indexed.iter().enumerate() {
        result[orig_idx] = classify_by_percentile(rank, n);
    }

    result
}
