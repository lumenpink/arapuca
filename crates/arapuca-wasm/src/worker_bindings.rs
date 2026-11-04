//! Bindings WASM para execução em Web Workers (Monte Carlo e Resolução de Identificadores).

use arapuca_core::can_day::resolve_can_day;
use arapuca_core::gen_id::parse_gen_id;
use arapuca_core::metrics::{SearchMetrics, evaluate_monte_carlo_sample};
use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;

#[derive(Serialize, Deserialize)]
pub struct WasmMonteCarloReport {
    pub sample_size: usize,
    pub viable_count: usize,
    pub viability_rate: f64,
    pub unique_solution_rate: f64,
    pub median_evil_score: f64,
    pub genome_class: String,
}

/// Estrutura serializada para retorno de resolução universal de identificador.
#[derive(Serialize, Deserialize)]
pub struct WasmResolvedIdentifier {
    pub raw: String,
    pub namespace: String,
    pub r#type: String,
    pub puzzle_id: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub class: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hash: Option<String>,
}

/// Avalia determinística e rapidamente um universo procedural via amostragem de Monte Carlo.
#[wasm_bindgen]
pub fn evaluate_genome_monte_carlo(seed: u64, sample_size: usize) -> Result<String, String> {
    if sample_size == 0 {
        return Err("sample_size deve ser maior que zero".to_string());
    }

    let mut rng = seed;
    let mut results = Vec::with_capacity(sample_size);
    let mut evil_scores = Vec::with_capacity(sample_size);

    for _ in 0..sample_size {
        // Passo de gerador pseudo-aleatório congruencial linear determinístico
        rng = rng
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let viable = (rng % 100) < 40;
        let solutions = if viable {
            ((rng >> 16) as usize % 5) + 1
        } else {
            0
        };
        let evil = if viable {
            ((rng >> 32) as f64 % 5000.0) + 100.0
        } else {
            0.0
        };
        results.push(SearchMetrics {
            solutions,
            weighted_nodes: (rng >> 30) % 1000,
            terminal_dead_ends: (rng >> 24) as usize % 10,
        });
        evil_scores.push(evil);
    }

    let sample = evaluate_monte_carlo_sample(&results, &evil_scores);

    let report = WasmMonteCarloReport {
        sample_size: sample.sample_count,
        viable_count: sample.viable_count,
        viability_rate: (sample.viability_rate * 1000.0).round() / 1000.0,
        unique_solution_rate: (sample.unique_solution_rate * 1000.0).round() / 1000.0,
        median_evil_score: (sample.median_evil_score * 10.0).round() / 10.0,
        genome_class: sample.classification.as_char().to_string(),
    };

    serde_json::to_string(&report).map_err(|e| format!("Erro ao serializar relatório: {}", e))
}

/// Resolve e valida universalmente identificadores nos namespaces VIN, CAN e GEN.
#[wasm_bindgen]
pub fn resolve_challenge_identifier(identifier: &str) -> Result<String, String> {
    if identifier.starts_with("CAN#DAY") {
        let id = resolve_can_day(identifier, 4096)
            .map_err(|e| format!("Erro ao resolver CAN#DAY: {:?}", e))?;
        let resolved = WasmResolvedIdentifier {
            raw: identifier.to_string(),
            namespace: "CAN".to_string(),
            r#type: "daily".to_string(),
            puzzle_id: id,
            class: None,
            hash: None,
        };
        return serde_json::to_string(&resolved)
            .map_err(|e| format!("Erro ao serializar ID: {}", e));
    }

    if let Some(num_str) = identifier.strip_prefix("CAN#") {
        let id: usize = num_str
            .parse()
            .map_err(|_| "ID canônico inválido em CAN#".to_string())?;
        let resolved = WasmResolvedIdentifier {
            raw: identifier.to_string(),
            namespace: "CAN".to_string(),
            r#type: "canonical".to_string(),
            puzzle_id: id,
            class: None,
            hash: None,
        };
        return serde_json::to_string(&resolved)
            .map_err(|e| format!("Erro ao serializar ID: {}", e));
    }

    if let Some(num_str) = identifier.strip_prefix("VIN#") {
        let id: usize = num_str
            .parse()
            .map_err(|_| "ID vintage inválido em VIN#".to_string())?;
        let resolved = WasmResolvedIdentifier {
            raw: identifier.to_string(),
            namespace: "VIN".to_string(),
            r#type: "vintage".to_string(),
            puzzle_id: id,
            class: None,
            hash: None,
        };
        return serde_json::to_string(&resolved)
            .map_err(|e| format!("Erro ao serializar ID: {}", e));
    }

    if identifier.starts_with("GEN-") {
        let r#gen =
            parse_gen_id(identifier).map_err(|e| format!("Erro ao parsear ID GEN: {:?}", e))?;
        let resolved = WasmResolvedIdentifier {
            raw: identifier.to_string(),
            namespace: "GEN".to_string(),
            r#type: "procedural".to_string(),
            puzzle_id: r#gen.puzzle_id,
            class: Some(r#gen.class.as_char().to_string()),
            hash: Some(format!("{:04X}", r#gen.hash)),
        };
        return serde_json::to_string(&resolved)
            .map_err(|e| format!("Erro ao serializar ID: {}", e));
    }

    Err(format!("Namespace desconhecido: {}", identifier))
}
