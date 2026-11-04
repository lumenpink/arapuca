use arapuca_core::catalog::{
    CatalogEntry, build_canonical_catalog, build_vin_catalog, get_original_challenge,
    load_original_challenges,
};
use arapuca_core::inventory::inventory_to_hex;
use arapuca_core::piece::precompute_valid_masks;
use arapuca_core::solver::FastSolver;

#[test]
fn test_load_all_50_original_challenges() {
    let challenges = load_original_challenges(None);
    assert_eq!(
        challenges.len(),
        50,
        "Devem existir exatamente 50 desafios originais"
    );

    let ch1 = get_original_challenge(1, None).expect("Desafio 1 deve existir");
    assert_eq!(ch1.id, 1);
    assert_eq!(
        ch1.pieces,
        vec!["A", "A", "B", "C", "D", "D", "E", "F", "G", "I", "K", "N"]
    );

    let inv = ch1.to_inventory();
    let hex = inventory_to_hex(&inv);
    assert_eq!(hex.len(), 6);

    let piece_defs = precompute_valid_masks();
    let solver = FastSolver::new(&piece_defs);
    let stats = solver.solve(&inv);
    assert!(stats.solutions >= 1, "Desafio 1 original deve ter solucao");
}

#[test]
fn test_catalog_entry_json_schema() {
    let piece_defs = precompute_valid_masks();
    let catalog = build_canonical_catalog(&piece_defs, None);
    assert_eq!(
        catalog.len(),
        508,
        "O catalogo canonico completo deve conter exatamente 508 quebra-cabecas"
    );

    let entry = &catalog[0];
    assert_eq!(entry.id, 1);
    assert!(!entry.hex.is_empty());
    assert!(!entry.name.is_empty());
    assert!((1..=5).contains(&entry.difficulty_rank));
    assert_eq!(entry.inventory.len(), 14);

    let json_str =
        serde_json::to_string_pretty(entry).expect("Serializacao para JSON deve funcionar");
    assert!(json_str.contains("\"id\":"));
    assert!(json_str.contains("\"hex\":"));
    assert!(json_str.contains("\"difficulty_rank\":"));
    assert!(json_str.contains("\"trap_index\":"));
    assert!(json_str.contains("\"anchor_min\":"));
    assert!(json_str.contains("\"isotropy_mean\":"));

    let deserialized: CatalogEntry =
        serde_json::from_str(&json_str).expect("Desserializacao do JSON deve ser identica");
    assert_eq!(deserialized.id, entry.id);
    assert_eq!(deserialized.hex, entry.hex);
}

#[test]
fn test_all_50_original_challenges_present_in_canonical_catalog() {
    let piece_defs = precompute_valid_masks();
    let catalog = build_canonical_catalog(&piece_defs, None);
    let orig_challenges = load_original_challenges(None);

    for orig in &orig_challenges {
        let inv = orig.to_inventory();
        let hex = inventory_to_hex(&inv);
        let found = catalog.iter().find(|e| e.hex == hex);
        assert!(
            found.is_some(),
            "Desafio original #{} ({}) deve constar no catalogo canonico",
            orig.id,
            hex
        );
    }
}

#[test]
fn test_original_challenge_boundary_lookups() {
    assert!(get_original_challenge(0, None).is_none());
    assert!(get_original_challenge(51, None).is_none());
    assert!(get_original_challenge(100, None).is_none());
    assert!(get_original_challenge(50, None).is_some());
}

#[test]
fn test_canonical_catalog_strict_id_sequence() {
    let piece_defs = precompute_valid_masks();
    let catalog = build_canonical_catalog(&piece_defs, None);
    assert_eq!(catalog.len(), 508);
    for (i, entry) in catalog.iter().enumerate() {
        assert_eq!(entry.id, i + 1);
        assert_eq!(entry.name, format!("#{:03}", i + 1));
    }
}

#[test]
fn test_vin_catalog_monotonic_evil_scores() {
    let piece_defs = precompute_valid_masks();
    let catalog = build_vin_catalog(&piece_defs, None);
    assert_eq!(catalog.len(), 508);

    // Identificadores de VIN#001 a VIN#508 estritamente sequenciais
    for (i, entry) in catalog.iter().enumerate() {
        assert_eq!(entry.id, i + 1);
        assert_eq!(entry.vin_id(), format!("VIN#{:03}", i + 1));
    }

    // Os desafios originais do folheto histórico (49 inventários únicos devido a #21 e #25 serem clones)
    // ocupam as primeiras posições do catálogo.
    for entry in catalog.iter().take(49) {
        assert!(entry.original_challenge_id.is_some());
    }

    // Os desafios remanescentes são ordenados de forma monotônica crescente por S_M
    for i in 49..507 {
        assert!(
            catalog[i].metrics.evil_score <= catalog[i + 1].metrics.evil_score,
            "Inversão de S_M detectada entre VIN#{:03} ({}) e VIN#{:03} ({})",
            catalog[i].id,
            catalog[i].metrics.evil_score,
            catalog[i + 1].id,
            catalog[i + 1].metrics.evil_score
        );
    }
}
