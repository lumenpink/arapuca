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

/// Classe global de hostilidade combinatória de um genoma procedural.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum GenomeClass {
    /// Classe A (Harmônica): Dv >= 35%
    ClassA,
    /// Classe B (Estratégica): 20% <= Dv < 35%
    ClassB,
    /// Classe C (Labiríntica): 8% <= Dv < 20% ou taxa de solução única > 60%
    ClassC,
    /// Classe S (Maligna / Pesadelo): Dv < 8%
    ClassS,
}

impl GenomeClass {
    pub const A: Self = Self::ClassA;
    pub const B: Self = Self::ClassB;
    pub const C: Self = Self::ClassC;
    pub const S: Self = Self::ClassS;

    /// Retorna o caractere maiúsculo identificador da classe ('A', 'B', 'C', 'S').
    pub const fn as_char(self) -> char {
        match self {
            Self::ClassA => 'A',
            Self::ClassB => 'B',
            Self::ClassC => 'C',
            Self::ClassS => 'S',
        }
    }

    /// Converte um caractere ('A', 'B', 'C', 'S') na classe correspondente.
    pub fn from_char(c: char) -> Option<Self> {
        match c.to_ascii_uppercase() {
            'A' => Some(Self::ClassA),
            'B' => Some(Self::ClassB),
            'C' => Some(Self::ClassC),
            'S' => Some(Self::ClassS),
            _ => None,
        }
    }
}

impl GenomeClass {
    /// Retorna o caractere identificador da classe ('A', 'B', 'C', 'S').
    pub const fn code(self) -> char {
        match self {
            Self::ClassA => 'A',
            Self::ClassB => 'B',
            Self::ClassC => 'C',
            Self::ClassS => 'S',
        }
    }

    /// Retorna o título descritivo oficial da classe de genoma.
    pub const fn title(self) -> &'static str {
        match self {
            Self::ClassA => "Harmônica",
            Self::ClassB => "Estratégica",
            Self::ClassC => "Labiríntica",
            Self::ClassS => "Maligna",
        }
    }
}

/// Classifica o genoma a partir da taxa de viabilidade, taxa de solução única e mediana de S_M.
pub fn classify_genome(viability_rate: f64, unique_sol_rate: f64, _median_sm: f64) -> GenomeClass {
    if viability_rate >= 0.35 {
        GenomeClass::ClassA
    } else if viability_rate < 0.08 {
        GenomeClass::ClassS
    } else if unique_sol_rate > 0.60 || viability_rate < 0.20 {
        GenomeClass::ClassC
    } else {
        GenomeClass::ClassB
    }
}

/// Resultado consolidado da amostragem de Monte Carlo de um universo.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MonteCarloSampleResult {
    pub sample_count: usize,
    pub viable_count: usize,
    pub unique_solution_count: usize,
    pub median_evil_score: f64,
    pub viability_rate: f64,
    pub unique_solution_rate: f64,
    pub classification: GenomeClass,
}

/// Processa as métricas de busca da amostragem determinística gerando o sumário estatístico.
/// Amostra representativa para classificação rápida (< 20ms) de universos procedurais.
pub fn evaluate_monte_carlo_sample(
    results: &[SearchMetrics],
    evil_scores: &[f64],
) -> MonteCarloSampleResult {
    let sample_count = results.len();
    if sample_count == 0 {
        return MonteCarloSampleResult {
            sample_count: 0,
            viable_count: 0,
            unique_solution_count: 0,
            median_evil_score: 0.0,
            viability_rate: 0.0,
            unique_solution_rate: 0.0,
            classification: GenomeClass::ClassS,
        };
    }

    let mut viable_count = 0;
    let mut unique_solution_count = 0;
    let mut viable_scores = Vec::new();

    for (i, r) in results.iter().enumerate() {
        if r.solutions > 0 {
            viable_count += 1;
            if r.solutions == 1 {
                unique_solution_count += 1;
            }
            if let Some(&s) = evil_scores.get(i) {
                viable_scores.push(s);
            }
        }
    }

    let viability_rate = (viable_count as f64) / (sample_count as f64);
    let unique_solution_rate = if viable_count > 0 {
        (unique_solution_count as f64) / (viable_count as f64)
    } else {
        0.0
    };

    let median_evil_score = if viable_scores.is_empty() {
        0.0
    } else {
        viable_scores.sort_by(|a, b| a.partial_cmp(b).unwrap_or(core::cmp::Ordering::Equal));
        let mid = viable_scores.len() / 2;
        if viable_scores.len().is_multiple_of(2) {
            (viable_scores[mid - 1] + viable_scores[mid]) / 2.0
        } else {
            viable_scores[mid]
        }
    };

    let classification = classify_genome(viability_rate, unique_solution_rate, median_evil_score);

    MonteCarloSampleResult {
        sample_count,
        viable_count,
        unique_solution_count,
        median_evil_score,
        viability_rate,
        unique_solution_rate,
        classification,
    }
}
