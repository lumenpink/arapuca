use std::fs;
use std::path::Path;

#[test]
fn test_site_html_contains_svg_symbols_and_pieces_tray() {
    let manifest_dir = env!("CARGO_MANIFEST_DIR");
    let workspace_root = Path::new(manifest_dir)
        .parent()
        .and_then(|p| p.parent())
        .expect("Raiz do workspace não encontrada");

    let html_path = workspace_root.join("site/index.html");
    let content = fs::read_to_string(&html_path).expect("Falha ao ler site/index.html");

    // Verifica bandeja de peças
    assert!(content.contains("id=\"pieces-tray\""));
    // Verifica presença dos nomes de modo amigáveis com prefixo
    assert!(content.contains("Modo Canônico (CAN)"));
    assert!(content.contains("Modo Vintage (VIN)"));
    assert!(content.contains("Modo Genoma (GEN)"));
    // Verifica links das páginas de documentação
    assert!(content.contains("como-jogar.html"));
    assert!(content.contains("ciencia.html"));
}

#[test]
fn test_site_tetromino_shapes_drag_drop_and_victory() {
    let manifest_dir = env!("CARGO_MANIFEST_DIR");
    let workspace_root = Path::new(manifest_dir)
        .parent()
        .and_then(|p| p.parent())
        .expect("Raiz do workspace não encontrada");

    let html_path = workspace_root.join("site/index.html");
    let content = fs::read_to_string(&html_path).expect("Falha ao ler site/index.html");

    // Verifica anatomia geométrica dos tetraminós canônicos (I, O, L, Z, T)
    assert!(content.contains("TETROMINO_SHAPES"));
    assert!(content.contains("SHAPE_PALETTE"));
    // Verifica suporte a arrastar e soltar (drag and drop)
    assert!(
        content.contains("draggable")
            && (content.contains("dragstart") || content.contains("handleDragStart"))
    );
    assert!(content.contains("dragover") || content.contains("handleDragOver"));
    assert!(content.contains("drop") || content.contains("handleDrop"));
    // Verifica layout da mesa de jogo lado a lado
    assert!(content.contains("game-table-layout") || content.contains("game-workspace"));
    // Verifica celebração de vitória e confetes
    assert!(content.contains("celebrateVictory") || content.contains("triggerVictoryCelebration"));
    assert!(content.contains("confetti"));
}

#[test]
fn test_site_touch_auto_snap_and_unified_pieces() {
    let manifest_dir = env!("CARGO_MANIFEST_DIR");
    let workspace_root = Path::new(manifest_dir)
        .parent()
        .and_then(|p| p.parent())
        .expect("Raiz do workspace não encontrada");

    let html_path = workspace_root.join("site/index.html");
    let content = fs::read_to_string(&html_path).expect("Falha ao ler site/index.html");

    // Verifica inibição de contextmenu no touch
    assert!(content.contains("contextmenu"));
    // Verifica mecanismo de auto-ajuste inteligente de rotação/face
    assert!(content.contains("findBestOrientation") || content.contains("autoSnapPlacement"));
    // Verifica suporte a Pointer Events para toque móvel/tablet
    assert!(content.contains("pointerdown") || content.contains("touch-action"));
    // Verifica rotação rápida por atalho ou evento de roda/toque
    assert!(content.contains("keydown") || content.contains("wheel"));
    // Verifica mesa livre (persistência de colocação experimental de peças)
    assert!(content.contains("freePlacement") || content.contains("allowTentativePlacement"));
    assert!(content.contains("touch-ghost"));
}

#[test]
fn test_site_top_left_anchoring_and_dblclick_removal() {
    let manifest_dir = env!("CARGO_MANIFEST_DIR");
    let workspace_root = Path::new(manifest_dir)
        .parent()
        .and_then(|p| p.parent())
        .expect("Raiz do workspace não encontrada");

    let html_path = workspace_root.join("site/index.html");
    let content = fs::read_to_string(&html_path).expect("Falha ao ler site/index.html");

    // Verifica remoção com duplo clique / duplo toque
    assert!(content.contains("dblclick") || content.contains("doubleTap"));
    // Verifica cálculo de proximidade tolerante para área de drop
    assert!(content.contains("findNearestBoardCell") || content.contains("nearestCellSnap"));
    // Verifica toque longo para destravar fantasma
    assert!(content.contains("longPressTimer") || content.contains("pressTimeout"));
    // Verifica ancoragem determinística no bloco superior-esquerdo
    assert!(content.contains("anchorTopLeft") || content.contains("placePieceTopLeft"));
    assert!(content.contains("findNearestBoardCell"));
}

#[test]
fn test_site_ghost_scale_and_leftmost_anchoring() {
    let manifest_dir = env!("CARGO_MANIFEST_DIR");
    let workspace_root = Path::new(manifest_dir)
        .parent()
        .and_then(|p| p.parent())
        .expect("Raiz do workspace não encontrada");

    let html_path = workspace_root.join("site/index.html");
    let content = fs::read_to_string(&html_path).expect("Falha ao ler site/index.html");

    // Verifica cálculo de ancoragem com prioridade leftmost (coluna mínima) e topmost (linha mínima)
    assert!(content.contains("getLeftmostTopmostBlock") || content.contains("leftmostTopmost"));
    // Verifica ghost translúcido em escala de 58px compatível com tabuleiro
    assert!(content.contains("ghost") && content.contains("58px"));
    // Verifica seleção pela área de moldura da peça
    assert!(content.contains("piece-shape-wrapper"));
    assert!(content.contains("updateGhostView"));
}

#[test]
fn test_site_no_orphan_syntax_errors() {
    let manifest_dir = env!("CARGO_MANIFEST_DIR");
    let workspace_root = Path::new(manifest_dir)
        .parent()
        .and_then(|p| p.parent())
        .expect("Raiz do workspace não encontrada");

    let html_path = workspace_root.join("site/index.html");
    let content = fs::read_to_string(&html_path).expect("Falha ao ler site/index.html");

    // Garante que não há fechamento órfão ou código solto fora de função que cause SyntaxError no script
    let bad_orphan = "    }\n        statusEl.textContent = `Peça ${piece.id} assentada na mesa.";
    assert!(
        !content.contains(bad_orphan),
        "Fragmento sintático residual órfão detectado em site/index.html"
    );

    // Valida parsing do script JS inline
    let script_start = content
        .find("<script type=\"module\">")
        .expect("tag script module não encontrada");
    let script_end = content
        .find("</script>")
        .expect("tag de fechamento script não encontrada");
    let script_code = &content[script_start + "<script type=\"module\">".len()..script_end];

    // Testa via Node se disponível no path
    if let Ok(output) = std::process::Command::new("node")
        .arg("-e")
        .arg("const code = process.env.TEST_CODE.replace(/import[\\s\\S]*?from\\s+['\"][^'\"]+['\"];/, 'const init=()=>{},get_version=()=>\"\",solve_hex=()=>\"\",export_board_svg_wasm=()=>\"\",export_pin_stl_wasm=()=>\"\",export_piece_dxf_wasm=()=>\"\",resolve_challenge_identifier=()=>\"\";'); new Function(code);")
        .env("TEST_CODE", script_code)
        .output()
    {
        assert!(
            output.status.success(),
            "Node detectou erro de sintaxe no script do site/index.html: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
}
