use std::path::Path;

#[test]
fn test_technical_specification_file_integrity() {
    let manifest_dir = env!("CARGO_MANIFEST_DIR");
    let repo_root = Path::new(manifest_dir)
        .parent()
        .and_then(|p| p.parent())
        .expect("Raiz do repositório deve existir");

    let doc_path = repo_root.join("docs").join("especificacao-tecnica.md");
    assert!(
        doc_path.exists(),
        "O arquivo docs/especificacao-tecnica.md deve existir"
    );

    let content =
        std::fs::read_to_string(&doc_path).expect("Falha ao ler docs/especificacao-tecnica.md");

    assert!(content.contains("# Arapuca: Especificação Técnica e Modelo de Classificação"));
    assert!(content.contains("## 1. Topologia e Inventário Físico"));
    assert!(content.contains("## 2. Poda Topológica e Filtragem de Ilhas Unitárias"));
    assert!(content.contains("## 3. Modelo de Isotropia e Peças-Âncora"));
    assert!(content.contains("## 4. O Índice de Arapuca"));
    assert!(content.contains("## 5. Régua de Dificuldade Calibrada (5 Níveis)"));
    assert!(content.contains("## 6. Catálogo dos 50 Desafios Originais da Estrela"));
    assert!(content.contains("## 7. Interface de Linha de Comando (CLI)"));
    assert!(content.contains("## 8. Configuração Externa, Portabilidade XDG e Variantes"));
    assert!(content.contains("## 9. Schema Canônico de Exportação (JSON)"));

    // Valida presença do primeiro e do último desafio original
    assert!(content.contains("**#001**"));
    assert!(content.contains("**#050**"));

    // Valida seções de CLI e subcomandos
    assert!(content.contains("arapuca solve"));
    assert!(content.contains("arapuca scan"));
    assert!(content.contains("arapuca inspect"));
    assert!(content.contains("arapuca board"));
    assert!(content.contains("arapuca pieces"));

    // Valida que o tamanho do documento é substantivo (> 5000 bytes)
    assert!(
        content.len() > 5000,
        "Documento de especificação deve ser detalhado e completo"
    );
}
