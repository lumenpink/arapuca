//! Catálogo canônico de quebra-cabeças e desafios históricos originais do Cilada.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path;

use crate::game_data::load_game_json;
use crate::inventory::{Inventory, find_valid_inventories, format_inventory, inventory_to_hex};
use crate::metrics::calculate_evil_score;
use crate::piece::{PIECE_IDS, PieceDef};
use crate::solver::{
    Difficulty, FastSolver, classify, compute_anchoring_metrics, compute_trap_index,
};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct OriginalChallenge {
    pub id: usize,
    pub pieces: Vec<String>,
}

impl OriginalChallenge {
    pub fn to_inventory(&self) -> Inventory {
        let mut inv = [0u8; 14];
        for p in &self.pieces {
            if let Some(ch) = p.chars().next()
                && let Some(idx) = PIECE_IDS.iter().position(|&c| c == ch)
            {
                inv[idx] += 1;
            }
        }
        inv
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CatalogMetrics {
    pub total_pieces: usize,
    pub triominos: usize,
    pub solutions: usize,
    pub dead_ends_1: usize,
    pub dead_ends_2: usize,
    pub trap_index: f64,
    pub anchor_min: usize,
    pub isotropy_mean: f64,
    #[serde(default)]
    pub evil_score: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CatalogEntry {
    pub id: usize,
    pub hex: String,
    pub name: String,
    pub level: String,
    pub difficulty_rank: u8,
    pub pieces_summary: String,
    pub inventory: BTreeMap<char, usize>,
    pub metrics: CatalogMetrics,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub original_challenge_id: Option<usize>,
}

impl CatalogEntry {
    /// Identificador no namespace VIN (formato VIN#{:03}).
    pub fn vin_id(&self) -> String {
        format!("VIN#{:03}", self.id)
    }
}

#[derive(Deserialize)]
struct CiladaJsonRoot {
    #[serde(default)]
    original_challenges: Vec<OriginalChallenge>,
}

/// Carrega a lista dos 50 desafios históricos originais.
pub fn load_original_challenges(custom_path: Option<&Path>) -> Vec<OriginalChallenge> {
    let raw = load_game_json(custom_path);
    if let Ok(root) = serde_json::from_str::<CiladaJsonRoot>(&raw) {
        root.original_challenges
    } else {
        Vec::new()
    }
}

/// Obtém um desafio original pelo seu número (1 a 50).
pub fn get_original_challenge(id: usize, custom_path: Option<&Path>) -> Option<OriginalChallenge> {
    load_original_challenges(custom_path)
        .into_iter()
        .find(|c| c.id == id)
}

/// Constrói a entrada do catálogo canônico para um dado inventário.
pub fn build_catalog_entry(
    id: usize,
    inv: &Inventory,
    solver: &FastSolver,
    piece_defs: &[PieceDef],
    orig_challenges: &[OriginalChallenge],
) -> Option<CatalogEntry> {
    let stats = solver.solve(inv);
    if stats.solutions == 0 {
        return None;
    }

    let hex = inventory_to_hex(inv);
    let mut total_pieces = 0;
    let mut triominos = 0;
    let mut inv_map = BTreeMap::new();

    for (idx, &count) in inv.iter().enumerate() {
        let ch = PIECE_IDS[idx];
        inv_map.insert(ch, count as usize);
        total_pieces += count as usize;
        if idx >= 6 {
            triominos += count as usize;
        }
    }

    let (anchor_min, isotropy_mean) = compute_anchoring_metrics(piece_defs, inv);
    let trap_index = compute_trap_index(stats.dead_ends_1, stats.dead_ends_2);
    let evil_score = calculate_evil_score(
        (stats.dead_ends_1 * 121 + stats.dead_ends_2 * 100) as u64,
        stats.dead_ends_1,
        stats.solutions,
        anchor_min,
    );
    let diff = classify(stats.solutions, stats.dead_ends_1, triominos, anchor_min)
        .unwrap_or(Difficulty::Level1);

    let original_challenge_id = orig_challenges
        .iter()
        .find(|c| c.to_inventory() == *inv)
        .map(|c| c.id);

    let name = format!("#{:03}", id);

    Some(CatalogEntry {
        id,
        hex,
        name,
        level: diff.name().to_string(),
        difficulty_rank: diff.as_u8(),
        pieces_summary: format_inventory(inv),
        inventory: inv_map,
        metrics: CatalogMetrics {
            total_pieces,
            triominos,
            solutions: stats.solutions,
            dead_ends_1: stats.dead_ends_1,
            dead_ends_2: stats.dead_ends_2,
            trap_index: (trap_index * 10.0).round() / 10.0,
            anchor_min,
            isotropy_mean: (isotropy_mean * 100.0).round() / 100.0,
            evil_score: (evil_score * 100.0).round() / 100.0,
        },
        original_challenge_id,
    })
}

/// Constrói a lista dos 50 desafios históricos originais com suas métricas analíticas.
pub fn build_original_catalog(
    piece_defs: &[PieceDef],
    custom_path: Option<&Path>,
) -> Vec<CatalogEntry> {
    let orig_challenges = load_original_challenges(custom_path);
    let solver = FastSolver::new(piece_defs);

    let mut entries = Vec::new();
    for ch in &orig_challenges {
        let inv = ch.to_inventory();
        if let Some(mut entry) =
            build_catalog_entry(ch.id, &inv, &solver, piece_defs, &orig_challenges)
        {
            entry.id = ch.id;
            entry.name = format!("#{:03}", ch.id);
            entry.original_challenge_id = Some(ch.id);
            entries.push(entry);
        }
    }
    entries
}

/// Constrói o catálogo canônico completo contendo os 508 quebra-cabeças viáveis.
pub fn build_canonical_catalog(
    piece_defs: &[PieceDef],
    custom_path: Option<&Path>,
) -> Vec<CatalogEntry> {
    let orig_challenges = load_original_challenges(custom_path);
    let inventories = find_valid_inventories();
    let solver = FastSolver::new(piece_defs);

    let mut entries = Vec::new();
    for inv in &inventories {
        if let Some(entry) = build_catalog_entry(0, inv, &solver, piece_defs, &orig_challenges) {
            entries.push(entry);
        }
    }

    // Ordenação canônica determinística:
    // Puzzles originais têm prioridade (#001 a #050 por ID original),
    // seguidos pelos demais por soluções ascendente, trap_index descendente, e hex ascendente.
    entries.sort_by(
        |a, b| match (a.original_challenge_id, b.original_challenge_id) {
            (Some(id_a), Some(id_b)) => id_a.cmp(&id_b),
            (Some(_), None) => std::cmp::Ordering::Less,
            (None, Some(_)) => std::cmp::Ordering::Greater,
            (None, None) => a
                .metrics
                .solutions
                .cmp(&b.metrics.solutions)
                .then_with(|| {
                    b.metrics
                        .trap_index
                        .partial_cmp(&a.metrics.trap_index)
                        .unwrap_or(std::cmp::Ordering::Equal)
                })
                .then_with(|| a.hex.cmp(&b.hex)),
        },
    );

    for (idx, entry) in entries.iter_mut().enumerate() {
        entry.id = idx + 1;
        entry.name = format!("#{:03}", entry.id);
    }

    entries
}

/// Constrói o catálogo oficial do namespace VIN (Modo Vintage / Clássico).
/// - VIN#001 a VIN#049: Desafios originais pela ordem histórica de publicação (1..=50, excluindo clone #25).
/// - VIN#050 a VIN#508: Desafios remanescentes ordenados monotonicamente por S_M crescente.
pub fn build_vin_catalog(piece_defs: &[PieceDef], custom_path: Option<&Path>) -> Vec<CatalogEntry> {
    let orig_challenges = load_original_challenges(custom_path);
    let inventories = find_valid_inventories();
    let solver = FastSolver::new(piece_defs);

    let mut entries = Vec::new();
    for inv in &inventories {
        if let Some(entry) = build_catalog_entry(0, inv, &solver, piece_defs, &orig_challenges) {
            entries.push(entry);
        }
    }

    entries.sort_by(
        |a, b| match (a.original_challenge_id, b.original_challenge_id) {
            (Some(id_a), Some(id_b)) => id_a.cmp(&id_b),
            (Some(_), None) => std::cmp::Ordering::Less,
            (None, Some(_)) => std::cmp::Ordering::Greater,
            (None, None) => a
                .metrics
                .evil_score
                .partial_cmp(&b.metrics.evil_score)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| b.metrics.solutions.cmp(&a.metrics.solutions))
                .then_with(|| a.hex.cmp(&b.hex)),
        },
    );

    for (idx, entry) in entries.iter_mut().enumerate() {
        entry.id = idx + 1;
        entry.name = format!("VIN#{:03}", entry.id);
    }

    entries
}
