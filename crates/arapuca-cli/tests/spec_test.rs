use std::fs;
use std::path::Path;

#[test]
fn test_spec_canonical_master_deck_and_four_sizes() {
    let manifest_dir = env!("CARGO_MANIFEST_DIR");
    let workspace_root = Path::new(manifest_dir)
        .parent()
        .and_then(|p| p.parent())
        .expect("Raiz do workspace não encontrada");

    let spec_path = workspace_root.join("docs/SPEC.md");
    let content = fs::read_to_string(&spec_path).expect("Falha ao ler docs/SPEC.md");

    // Validações da nova especificação canônica do Arapuca 2.0
    assert!(
        content.contains("Símbolos do Grupo $\\mathbb{Z}_3$:"),
        "docs/SPEC.md deve conter os símbolos do grupo Z_3"
    );
    assert!(
        content.contains("O Baralho Mestre (v2: 30 Peças Ativas | v3: +12 Pentaminós)"),
        "docs/SPEC.md deve conter o Baralho Mestre de 30 peças ativas"
    );
    assert!(
        content.contains("Lei Interna de Peça"),
        "docs/SPEC.md deve conter a Lei Interna de Peça"
    );
    assert!(
        content.contains("Lei do Caminho Tricolor"),
        "docs/SPEC.md deve conter a Lei do Caminho Tricolor"
    );
    assert!(
        content.contains("Portes de Tabuleiro e Deltas de Compatibilidade"),
        "docs/SPEC.md deve conter os 4 portes de tabuleiro"
    );
    assert!(
        content.contains("Leis da Malha Quase-Cristalina"),
        "docs/SPEC.md deve conter as Leis da Malha Quase-Cristalina"
    );
    assert!(
        content.contains("Matriz de Modos de Jogo (16 Experiências Oficiais)"),
        "docs/SPEC.md deve conter a matriz de 16 experiências oficiais"
    );
    assert!(
        content.contains("Rainbow Table"),
        "docs/SPEC.md deve documentar a arquitetura da Rainbow Table estática"
    );
    assert!(
        content.contains("[MODO]-[PORTE][SEED_HEX]-[DESAFIO_HEX]"),
        "docs/SPEC.md deve conter a sintaxe canônica do Ticket"
    );
}
