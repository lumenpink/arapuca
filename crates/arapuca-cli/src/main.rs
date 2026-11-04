//! Interface de Linha de Comando (CLI) para o Arapuca — Resolvedor do Jogo Cilada.

use clap::{Parser, Subcommand};
use std::process::ExitCode;
use std::time::Instant;

use arapuca_core::board::render_board;
use arapuca_core::catalog::{
    CatalogEntry, build_canonical_catalog, build_catalog_entry, build_original_catalog,
    get_original_challenge, load_original_challenges,
};
use arapuca_core::inventory::{
    find_valid_inventories, format_inventory, hex_to_inventory, inventory_to_hex,
};
use arapuca_core::piece::{PIECE_CAPS, PIECE_IDS, piece_shape_counts, precompute_valid_masks};
use arapuca_core::solver::{
    Difficulty, FastSolver, PuzzleReport, classify, compute_anchoring_metrics, compute_trap_index,
};

#[derive(Parser, Debug)]
#[command(
    name = "arapuca",
    author = "Lumen Pink <hi@lumen.pink>",
    version,
    about = "Resolvedor de problemas do jogo de tabuleiro Cilada da Estrela"
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// Resolve um quebra-cabeça específico a partir de sua hash hexadecimal, desafio original ou ID canônico
    Solve {
        /// Hash hexadecimal canônica do quebra-cabeça (ex: E847B1)
        #[arg(required_unless_present_any = ["challenge", "id"])]
        hex: Option<String>,

        /// Número do desafio histórico original do Cilada (1 a 50)
        #[arg(short = 'c', long)]
        challenge: Option<usize>,

        /// ID canônico no catálogo completo (1 a 508)
        #[arg(long)]
        id: Option<usize>,

        /// Renderiza graficamente a disposição das peças montadas (sem divisórias internas)
        #[arg(short, long)]
        render: bool,

        /// Renderiza a grade completa com divisórias entre todas as 28 casas
        #[arg(short, long)]
        grid: bool,

        /// Exibe estatísticas analíticas de ciladas (becos sem saída com 1 ou 2 peças restantes)
        #[arg(short, long)]
        stats: bool,

        /// Formato de saída: plain ou json
        #[arg(long, default_value = "plain")]
        format: String,
    },

    /// Varre o espaço combinatório do tabuleiro buscando quebra-cabeças viáveis
    Scan {
        /// Quantidade máxima de quebra-cabeças no ranking ordenado
        #[arg(short, long, default_value_t = 15)]
        sample: usize,

        /// Filtra exclusivamente quebra-cabeças com solução única (1 solução)
        #[arg(short, long)]
        unique_only: bool,

        /// Filtra por nível de dificuldade numérico (1 a 5) ou textual (ex: 5, "Genio", "Quase Impossivel")
        #[arg(short, long)]
        level: Option<String>,

        /// Filtra desafios com número mínimo de ciladas (dead ends com 1 peça restante)
        #[arg(short = 'c', long)]
        min_ciladas: Option<usize>,

        /// Campo para ordenação: solutions, ciladas, dead-ends-2, trap-index, anchor, isotropy, triominos, level, hex
        #[arg(long, default_value = "solutions")]
        sort_by: String,

        /// Inverte a ordem de classificação
        #[arg(long)]
        reverse: bool,

        /// Formato de saída: plain, markdown ou json
        #[arg(long, default_value = "plain")]
        format: String,
    },

    /// Lista e exporta o catálogo canônico completo (508 puzzles) ou histórico (50 originais)
    Catalog {
        /// Exibe exclusivamente os 50 desafios históricos originais
        #[arg(short, long)]
        original: bool,

        /// Campo para ordenação: id, solutions, dead-ends-1, dead-ends-2, trap-index, anchor, isotropy, triominos, level, hex
        #[arg(long, default_value = "id")]
        sort_by: String,

        /// Inverte a ordem de classificação
        #[arg(long)]
        reverse: bool,

        /// Formato de saída: plain, markdown ou json
        #[arg(long, default_value = "plain")]
        format: String,
    },

    /// Inspeciona as peças físicas e formas geométricas de um inventário/seed
    Inspect {
        /// Hash hexadecimal canônica do quebra-cabeça (ex: E847B1)
        hex: String,
    },

    /// Exibe a representação gráfica do tabuleiro vazio (vintage VIN 4x7 ou canônico CAN 8x5)
    Board {
        /// Namespace ou tipo do tabuleiro: "can", "vin"
        #[arg(default_value = "can")]
        namespace: String,
    },

    /// Lista as 14 peças do jogo com estatísticas de posições válidas e descartadas
    Pieces {
        /// Campo para ordenação: id, size, raw, invalid, valid, count
        #[arg(long, default_value = "id")]
        sort_by: String,

        /// Inverte a ordem de classificação
        #[arg(long)]
        reverse: bool,
    },

    /// Exporta artefatos de manufatura digital (SVG, DXF, STL)
    Export {
        #[command(subcommand)]
        target: ExportTarget,
    },

    /// Consulta, inspeciona e resolve o Desafio Diário Global CAN#DAY
    Day {
        /// Data específica no formato YYYY-MM-DD (default: data atual)
        #[arg(short, long)]
        date: Option<String>,

        /// Renderiza graficamente o tabuleiro do desafio diário
        #[arg(short, long)]
        render: bool,

        /// Formato de saída: plain ou json
        #[arg(long, default_value = "plain")]
        format: String,
    },
}

#[derive(Subcommand, Debug)]
enum ExportTarget {
    /// Exporta o tabuleiro canônico
    Board {
        /// Formato do arquivo: svg, dxf
        #[arg(short, long, default_value = "svg")]
        format: String,

        /// Caminho do arquivo de saída
        #[arg(short, long)]
        out: String,
    },
    /// Exporta uma peça específica do modo CAN
    Piece {
        /// Identificador da peça (ex: L01, Z02, T01, I01, O01)
        id: String,

        /// Formato do arquivo: svg, dxf, stl
        #[arg(short, long, default_value = "stl")]
        format: String,

        /// Caminho do arquivo de saída
        #[arg(short, long)]
        out: String,
    },
    /// Exporta pino macho tátil 3D
    Pin {
        /// Símbolo do pino: E, T, C, L
        symbol: char,

        /// Caminho do arquivo de saída
        #[arg(short, long)]
        out: String,
    },
}

fn main() -> ExitCode {
    let cli = Cli::parse();

    match cli.command {
        Commands::Solve {
            hex,
            challenge,
            id,
            render,
            grid,
            stats,
            format,
        } => handle_solve(hex.as_deref(), challenge, id, render, grid, stats, &format),
        Commands::Scan {
            sample,
            unique_only,
            level,
            min_ciladas,
            sort_by,
            reverse,
            format,
        } => handle_scan(
            sample,
            unique_only,
            level.as_deref(),
            min_ciladas,
            &sort_by,
            reverse,
            &format,
        ),
        Commands::Catalog {
            original,
            sort_by,
            reverse,
            format,
        } => handle_catalog(original, &sort_by, reverse, &format),
        Commands::Inspect { hex } => handle_inspect(&hex),
        Commands::Board { namespace } => handle_board(&namespace),
        Commands::Pieces { sort_by, reverse } => handle_pieces(&sort_by, reverse),
        Commands::Export { target } => handle_export(target),
        Commands::Day {
            date,
            render,
            format,
        } => handle_day(date.as_deref(), render, &format),
    }
}

fn handle_solve(
    hex_opt: Option<&str>,
    challenge_opt: Option<usize>,
    id_opt: Option<usize>,
    render: bool,
    grid: bool,
    show_stats: bool,
    format: &str,
) -> ExitCode {
    let defs = precompute_valid_masks();
    let solver = FastSolver::new(&defs);
    let orig_challenges = load_original_challenges(None);

    let (inv, hex, challenge_label) = if let Some(cid) = challenge_opt {
        match get_original_challenge(cid, None) {
            Some(ch) => {
                let i = ch.to_inventory();
                let h = inventory_to_hex(&i);
                (i, h, Some(format!("Desafio Original #{}", cid)))
            }
            None => {
                eprintln!(
                    "Desafio original #{} não encontrado (válidos: 1 a 50).",
                    cid
                );
                return ExitCode::FAILURE;
            }
        }
    } else if let Some(pid) = id_opt {
        let catalog = build_canonical_catalog(&defs, None);
        match catalog.into_iter().find(|e| e.id == pid) {
            Some(entry) => match hex_to_inventory(&entry.hex) {
                Ok(i) => (
                    i,
                    entry.hex.clone(),
                    Some(format!("Quebra-Cabeça Canônico #{}", pid)),
                ),
                Err(_) => {
                    eprintln!("Erro interno ao recuperar inventário do ID #{}.", pid);
                    return ExitCode::FAILURE;
                }
            },
            None => {
                eprintln!(
                    "Quebra-cabeça com ID #{} não encontrado no catálogo (válidos: 1 a 508).",
                    pid
                );
                return ExitCode::FAILURE;
            }
        }
    } else if let Some(hex_str) = hex_opt {
        match hex_to_inventory(hex_str) {
            Ok(i) => (i, hex_str.trim().to_uppercase(), None),
            Err(e) => {
                eprintln!("Erro ao decodificar seed '{}': {}", hex_str, e);
                return ExitCode::FAILURE;
            }
        }
    } else {
        eprintln!("Informe a hash hexadecimal, --challenge <N> ou --id <N>.");
        return ExitCode::FAILURE;
    };

    if format.eq_ignore_ascii_case("json") {
        if let Some(entry) = build_catalog_entry(0, &inv, &solver, &defs, &orig_challenges) {
            match serde_json::to_string_pretty(&entry) {
                Ok(json) => {
                    println!("{}", json);
                    return ExitCode::SUCCESS;
                }
                Err(e) => {
                    eprintln!("Erro ao gerar JSON: {}", e);
                    return ExitCode::FAILURE;
                }
            }
        } else {
            eprintln!("Quebra-cabeça não possui solução viável.");
            return ExitCode::FAILURE;
        }
    }

    if let Some(label) = challenge_label {
        println!(
            "=== Arapuca — Resolução do Quebra-Cabeça [{}] ({}) ===",
            hex, label
        );
    } else {
        println!("=== Arapuca — Resolução do Quebra-Cabeça [{}] ===", hex);
    }
    println!("Composição de Peças: {}", format_inventory(&inv));

    let start = Instant::now();
    let (stats, solution_opt) = solver.solve_and_capture(&inv);
    let elapsed = start.elapsed();

    let triominos: usize = inv[6..14].iter().map(|&c| c as usize).sum();
    let (anchor_min, isotropy_mean) = compute_anchoring_metrics(&defs, &inv);
    let trap_index = compute_trap_index(stats.dead_ends_1, stats.dead_ends_2);
    let difficulty_str = match classify(stats.solutions, stats.dead_ends_1, triominos, anchor_min) {
        Some(d) => format!("Nível {} — {}", d.as_u8(), d.name()),
        None => "Sem Solução".to_string(),
    };

    println!("Tempo de computação: {:?}", elapsed);
    println!("Soluções encontradas : {}", stats.solutions);
    println!("Classificação        : {}", difficulty_str);

    if show_stats {
        println!("Ciladas (1 peça restante): {}", stats.dead_ends_1);
        println!("Ciladas (2 peças restantes): {}", stats.dead_ends_2);
        println!("Índice de Arapuca (I_A)  : {:.1}", trap_index);
        println!("Fator Âncora (A_min)     : {}", anchor_min);
        println!("Isotropia Média (I_iso)  : {:.2}", isotropy_mean);
    }

    if stats.solutions == 0 {
        println!("\nEste conjunto de peças não possui nenhuma solução no tabuleiro.");
        return ExitCode::SUCCESS;
    }

    if let Some(solution) = &solution_opt {
        if grid {
            println!("\n--- Grade Completa do Tabuleiro (4x7) ---");
            println!("{}", solution.render_grid());
            println!("-----------------------------------------");
        } else if render {
            println!("\n--- Peças Montadas no Tabuleiro (4x7) ---");
            println!("{}", solution.render_merged());
            println!("-----------------------------------------");
        }
    }

    ExitCode::SUCCESS
}

fn handle_scan(
    sample: usize,
    unique_only: bool,
    level_filter: Option<&str>,
    min_ciladas: Option<usize>,
    sort_by: &str,
    reverse: bool,
    format: &str,
) -> ExitCode {
    let target_diff = match level_filter {
        Some(s) => match Difficulty::parse_flexible(s) {
            Some(d) => Some(d),
            None => {
                eprintln!(
                    "Nível de dificuldade '{}' inválido. Use um número de 1 a 5 ou nome textual.",
                    s
                );
                return ExitCode::FAILURE;
            }
        },
        None => None,
    };

    let is_json = format.eq_ignore_ascii_case("json");
    let is_markdown = format.eq_ignore_ascii_case("markdown");

    if !is_markdown && !is_json {
        println!("=== Arapuca — Varredura Combinatória ===");
    }
    let start = Instant::now();

    let defs = precompute_valid_masks();
    let inventories = find_valid_inventories();
    if !is_markdown && !is_json {
        println!(
            "Subconjuntos de peças compatíveis com as formas do tabuleiro: {}",
            inventories.len()
        );
    }

    let solver = FastSolver::new(&defs);
    let orig_challenges = load_original_challenges(None);
    let mut solvable: Vec<PuzzleReport> = Vec::new();
    let mut raw_invs: Vec<arapuca_core::inventory::Inventory> = Vec::new();

    for inv in &inventories {
        let stats = solver.solve(inv);
        if stats.solutions == 0 {
            continue;
        }

        if unique_only && stats.solutions != 1 {
            continue;
        }

        if min_ciladas.is_some_and(|min_c| stats.dead_ends_1 < min_c) {
            continue;
        }

        let triominos: usize = inv[6..14].iter().map(|&c| c as usize).sum();
        let (anchor_min, isotropy_mean) = compute_anchoring_metrics(&defs, inv);
        let difficulty = match classify(stats.solutions, stats.dead_ends_1, triominos, anchor_min) {
            Some(d) => d,
            None => continue,
        };

        if target_diff.is_some_and(|expected| difficulty != expected) {
            continue;
        }

        let trap_index = compute_trap_index(stats.dead_ends_1, stats.dead_ends_2);

        solvable.push(PuzzleReport {
            hex: inventory_to_hex(inv),
            pieces_str: format_inventory(inv),
            triominos,
            solutions: stats.solutions,
            dead_ends_1: stats.dead_ends_1,
            dead_ends_2: stats.dead_ends_2,
            trap_index,
            anchor_min,
            isotropy_mean,
            difficulty,
        });
        raw_invs.push(*inv);
    }

    // Ordenação com sincronização entre solvable e raw_invs
    let mut indices: Vec<usize> = (0..solvable.len()).collect();
    match sort_by.to_lowercase().as_str() {
        "ciladas" | "dead-ends-1" | "f1" => {
            indices.sort_by_key(|&i| std::cmp::Reverse(solvable[i].dead_ends_1));
        }
        "dead-ends-2" | "f2" => {
            indices.sort_by_key(|&i| std::cmp::Reverse(solvable[i].dead_ends_2));
        }
        "trap-index" | "ia" => {
            indices.sort_by(|&a, &b| {
                solvable[b]
                    .trap_index
                    .partial_cmp(&solvable[a].trap_index)
                    .unwrap_or(std::cmp::Ordering::Equal)
            });
        }
        "anchor" | "anchor-min" | "amin" => {
            indices.sort_by_key(|&i| solvable[i].anchor_min);
        }
        "isotropy" | "isotropy-mean" | "iiso" => {
            indices.sort_by(|&a, &b| {
                solvable[a]
                    .isotropy_mean
                    .partial_cmp(&solvable[b].isotropy_mean)
                    .unwrap_or(std::cmp::Ordering::Equal)
            });
        }
        "triominos" | "t" => {
            indices.sort_by_key(|&i| std::cmp::Reverse(solvable[i].triominos));
        }
        "level" | "difficulty" => {
            indices.sort_by_key(|&i| std::cmp::Reverse(solvable[i].difficulty.as_u8()));
        }
        "hex" | "seed" => {
            indices.sort_by(|&a, &b| solvable[a].hex.cmp(&solvable[b].hex));
        }
        _ => {
            indices.sort_by_key(|&i| solvable[i].solutions);
        }
    }

    if reverse {
        indices.reverse();
    }

    let count = sample.min(indices.len());
    let selected_indices = &indices[..count];

    if is_json {
        let mut entries: Vec<CatalogEntry> = Vec::new();
        for (pos, &idx) in selected_indices.iter().enumerate() {
            let inv = &raw_invs[idx];
            if let Some(mut entry) =
                build_catalog_entry(pos + 1, inv, &solver, &defs, &orig_challenges)
            {
                entry.id = pos + 1;
                entry.name = format!("#{:03}", entry.id);
                entries.push(entry);
            }
        }
        match serde_json::to_string_pretty(&entries) {
            Ok(json) => println!("{}", json),
            Err(e) => {
                eprintln!("Erro ao serializar JSON: {}", e);
                return ExitCode::FAILURE;
            }
        }
        return ExitCode::SUCCESS;
    }

    let elapsed = start.elapsed();

    if is_markdown {
        println!("# Catálogo de Quebra-Cabeças Cilada (Arapuca)\n");
        println!(
            "**Total de Quebra-Cabeças Encontrados:** {} | **Amostra Exibida:** {}\n",
            solvable.len(),
            count
        );
        println!(
            "| Hash | Peças | Triominós | Soluções | Ciladas F1 | Ciladas F2 | Índice IA | Âncora | Nível |"
        );
        println!("|:---|:---|:---:|:---:|:---:|:---:|:---:|:---:|:---|");

        for &idx in selected_indices {
            let p = &solvable[idx];
            println!(
                "| `{}` | {} | {} | {} | {} | {} | {:.1} | {} | [{}] {} |",
                p.hex,
                p.pieces_str,
                p.triominos,
                p.solutions,
                p.dead_ends_1,
                p.dead_ends_2,
                p.trap_index,
                p.anchor_min,
                p.difficulty.as_u8(),
                p.difficulty.name()
            );
        }

        println!("\n---\n");
        println!("### Glossário das Métricas Analíticas e Régua de Dificuldade\n");
        println!(
            "* **Soluções ($N_{{sol}}$):** Quantidade exata de coberturas perfeitas possíveis."
        );
        println!(
            "* **Ciladas Críticas ($F_1$):** Becos sem saída onde o jogador trava faltando exatamente 1 peça (25 ou 26 casas preenchidas)."
        );
        println!(
            "* **Ciladas Profundas ($F_2$):** Becos sem saída onde o jogador trava faltando 2 peças (22 a 24 casas preenchidas)."
        );
        println!(
            "* **Índice de Arapuca ($I_A$):** Potencial de armadilha ponderado ($I_A = F_1 + 0.3 \\times F_2$)."
        );
        println!(
            "* **Fator Âncora ($A_{{\\min}}$):** Mínimo de posições válidas de qualquer peça no tabuleiro vazio. Peças com menor $A_{{\\min}}$ ancoram a dedução."
        );
        println!(
            "* **Níveis:** [1] Passeio no Parque, [2] Na Maciota, [3] Fora da Curva, [4] Gênio, [5] Quase Impossível."
        );
    } else {
        println!(
            "Quebra-cabeças viáveis encontrados : {} (em {:?})",
            solvable.len(),
            elapsed
        );

        let pieces_width = selected_indices
            .iter()
            .map(|&i| solvable[i].pieces_str.len())
            .max()
            .unwrap_or(24)
            .max("Peças".len());

        println!("\nTop {} quebra-cabeças selecionados:\n", count);
        println!(
            "{:<8} | {:<pw$} | {:<9} | {:<5} | {:<7} | {:<7} | {:<7} | {:<6} | {:<20}",
            "Hash",
            "Peças",
            "Triominós",
            "Sol.",
            "Cil. F1",
            "Cil. F2",
            "Índ. IA",
            "Âncora",
            "Nível",
            pw = pieces_width
        );
        println!(
            "{:-<8}-|-{:-<pw$}-|-{:-<9}-|-{:-<5}-|-{:-<7}-|-{:-<7}-|-{:-<7}-|-{:-<6}-|-{:-<20}",
            "",
            "",
            "",
            "",
            "",
            "",
            "",
            "",
            "",
            pw = pieces_width
        );

        for &idx in selected_indices {
            let p = &solvable[idx];
            println!(
                "{:<8} | {:<pw$} | {:<9} | {:<5} | {:<7} | {:<7} | {:<7.1} | {:<6} | {:<20}",
                p.hex,
                p.pieces_str,
                p.triominos,
                p.solutions,
                p.dead_ends_1,
                p.dead_ends_2,
                p.trap_index,
                p.anchor_min,
                format!("[{}] {}", p.difficulty.as_u8(), p.difficulty.name()),
                pw = pieces_width
            );
        }
    }

    ExitCode::SUCCESS
}

fn handle_catalog(original: bool, sort_by: &str, reverse: bool, format: &str) -> ExitCode {
    let defs = precompute_valid_masks();
    let mut catalog = if original {
        build_original_catalog(&defs, None)
    } else {
        build_canonical_catalog(&defs, None)
    };

    match sort_by.to_lowercase().as_str() {
        "solutions" | "sol" => catalog.sort_by_key(|e| e.metrics.solutions),
        "dead-ends-1" | "f1" | "ciladas" => {
            catalog.sort_by_key(|e| std::cmp::Reverse(e.metrics.dead_ends_1))
        }
        "dead-ends-2" | "f2" => catalog.sort_by_key(|e| std::cmp::Reverse(e.metrics.dead_ends_2)),
        "trap-index" | "ia" => catalog.sort_by(|a, b| {
            b.metrics
                .trap_index
                .partial_cmp(&a.metrics.trap_index)
                .unwrap_or(std::cmp::Ordering::Equal)
        }),
        "anchor" | "anchor-min" | "amin" => catalog.sort_by_key(|e| e.metrics.anchor_min),
        "isotropy" | "iiso" => catalog.sort_by(|a, b| {
            a.metrics
                .isotropy_mean
                .partial_cmp(&b.metrics.isotropy_mean)
                .unwrap_or(std::cmp::Ordering::Equal)
        }),
        "triominos" | "t" => catalog.sort_by_key(|e| std::cmp::Reverse(e.metrics.triominos)),
        "level" | "difficulty" => catalog.sort_by_key(|e| std::cmp::Reverse(e.difficulty_rank)),
        "hex" | "seed" => catalog.sort_by(|a, b| a.hex.cmp(&b.hex)),
        _ => {
            if original {
                catalog.sort_by_key(|e| e.original_challenge_id.unwrap_or(usize::MAX));
            } else {
                catalog.sort_by_key(|e| e.id);
            }
        }
    }

    if reverse {
        catalog.reverse();
    }

    if format.eq_ignore_ascii_case("json") {
        match serde_json::to_string_pretty(&catalog) {
            Ok(json) => {
                println!("{}", json);
                return ExitCode::SUCCESS;
            }
            Err(e) => {
                eprintln!("Erro ao serializar JSON: {}", e);
                return ExitCode::FAILURE;
            }
        }
    }

    let title = if original {
        "Catálogo dos 50 Desafios Históricos Originais do Cilada"
    } else {
        "Catálogo Canônico dos 508 Quebra-Cabeças Cilada"
    };

    if format.eq_ignore_ascii_case("markdown") {
        println!("# {}\n", title);
        println!(
            "| ID | Orig. | Hash | Peças | Triominós | Soluções | Ciladas F1 | Ciladas F2 | Índice IA | Âncora | Nível |"
        );
        println!(
            "| :---: | :---: | :--- | :--- | :---: | :---: | :---: | :---: | :---: | :---: | :--- |"
        );

        for e in &catalog {
            let orig_str = e
                .original_challenge_id
                .map(|id| format!("#{:02}", id))
                .unwrap_or_else(|| "-".to_string());
            println!(
                "| {} | {} | `{}` | {} | {} | {} | {} | {} | {:.1} | {} | [{}] {} |",
                e.name,
                orig_str,
                e.hex,
                e.pieces_summary,
                e.metrics.triominos,
                e.metrics.solutions,
                e.metrics.dead_ends_1,
                e.metrics.dead_ends_2,
                e.metrics.trap_index,
                e.metrics.anchor_min,
                e.difficulty_rank,
                e.level
            );
        }

        println!("\n---\n");
        println!("### Métricas Analíticas e Régua de Dificuldade\n");
        println!(
            "* **Soluções ($N_{{sol}}$):** Quantidade exata de coberturas perfeitas possíveis."
        );
        println!(
            "* **Ciladas Críticas ($F_1$):** Becos sem saída onde o jogador trava faltando exatamente 1 peça (25 ou 26 casas preenchidas)."
        );
        println!(
            "* **Ciladas Profundas ($F_2$):** Becos sem saída onde o jogador trava faltando 2 peças (22 a 24 casas preenchidas)."
        );
        println!(
            "* **Índice de Arapuca ($I_A$):** Potencial de armadilha ponderado ($I_A = F_1 + 0.3 \\times F_2$)."
        );
        println!(
            "* **Fator Âncora ($A_{{\\min}}$):** Mínimo de posições válidas de qualquer peça no tabuleiro vazio."
        );
        println!(
            "* **Níveis:** [1] Passeio no Parque, [2] Na Maciota, [3] Fora da Curva, [4] Gênio, [5] Quase Impossível."
        );
    } else {
        println!("=== {} ===", title);
        println!("Total de itens listados: {}\n", catalog.len());

        let pieces_width = catalog
            .iter()
            .map(|e| e.pieces_summary.len())
            .max()
            .unwrap_or(24)
            .max("Peças".len());

        println!(
            "{:<5} | {:<5} | {:<8} | {:<pw$} | {:<9} | {:<5} | {:<7} | {:<7} | {:<7} | {:<6} | {:<20}",
            "ID",
            "Orig.",
            "Hash",
            "Peças",
            "Triominós",
            "Sol.",
            "Cil. F1",
            "Cil. F2",
            "Índ. IA",
            "Âncora",
            "Nível",
            pw = pieces_width
        );
        println!(
            "{:-<5}-|-{:-<5}-|-{:-<8}-|-{:-<pw$}-|-{:-<9}-|-{:-<5}-|-{:-<7}-|-{:-<7}-|-{:-<7}-|-{:-<6}-|-{:-<20}",
            "",
            "",
            "",
            "",
            "",
            "",
            "",
            "",
            "",
            "",
            "",
            pw = pieces_width
        );

        for e in &catalog {
            let orig_str = e
                .original_challenge_id
                .map(|id| format!("#{:02}", id))
                .unwrap_or_else(|| "-".to_string());
            println!(
                "{:<5} | {:<5} | {:<8} | {:<pw$} | {:<9} | {:<5} | {:<7} | {:<7} | {:<7.1} | {:<6} | {:<20}",
                e.name,
                orig_str,
                e.hex,
                e.pieces_summary,
                e.metrics.triominos,
                e.metrics.solutions,
                e.metrics.dead_ends_1,
                e.metrics.dead_ends_2,
                e.metrics.trap_index,
                e.metrics.anchor_min,
                format!("[{}] {}", e.difficulty_rank, e.level),
                pw = pieces_width
            );
        }
    }

    ExitCode::SUCCESS
}

fn handle_pieces(sort_by: &str, reverse: bool) -> ExitCode {
    let defs = precompute_valid_masks();

    struct PieceRow {
        id: char,
        kind: &'static str,
        size: usize,
        shapes: &'static str,
        raw: usize,
        invalid: usize,
        valid: usize,
        count: u8,
    }

    let shape_strs = [
        "◯ - ✕",         // A
        "□ - ✕",         // B
        "◯ - □",         // C
        "✕ - ✕",         // D
        "□ - □",         // E
        "◯ - ◯",         // F
        "◯ - □ - □ (L)", // G
        "◯ - ✕ - □ (L)", // H
        "□ - ◯ - ✕ (L)", // I
        "✕ - ✕ - □ (L)", // J
        "◯ - ◯ - □ (L)", // K
        "□ - ◯ - ◯ (L)", // L
        "□ - ✕ - ◯ (L)", // M
        "✕ - □ - ◯ (L)", // N
    ];

    let mut rows: Vec<PieceRow> = defs
        .iter()
        .enumerate()
        .map(|(i, d)| {
            let id = PIECE_IDS[i];
            let size = if i < 6 { 2 } else { 3 };
            let kind = if i < 6 {
                "Dominó (2)"
            } else {
                "Triominó (3)"
            };
            let raw = d.raw_masks.len();
            let valid = d.valid_masks.len();
            let invalid = raw.saturating_sub(valid);
            let count = PIECE_CAPS[i];
            PieceRow {
                id,
                kind,
                size,
                shapes: shape_strs[i],
                raw,
                invalid,
                valid,
                count,
            }
        })
        .collect();

    match sort_by.to_lowercase().as_str() {
        "size" => rows.sort_by_key(|r| r.size),
        "raw" => rows.sort_by_key(|r| r.raw),
        "invalid" => rows.sort_by_key(|r| r.invalid),
        "valid" => rows.sort_by_key(|r| r.valid),
        "count" => rows.sort_by_key(|r| r.count),
        _ => rows.sort_by_key(|r| r.id),
    }

    if reverse {
        rows.reverse();
    }

    println!("=== Inventário Físico e Topológico das Peças Cilada (24 peças) ===");
    println!(
        "{:<4} | {:<14} | {:<16} | {:<8} | {:<12} | {:<8} | {:<5}",
        "Peça", "Tipo", "Formas", "Brutas", "Ilhas Órfãs", "Válidas", "Qtd."
    );
    println!(
        "{:-<4}-|-{:-<14}-|-{:-<16}-|-{:-<8}-|-{:-<12}-|-{:-<8}-|-{:-<5}",
        "", "", "", "", "", "", ""
    );

    for r in &rows {
        println!(
            " {:<3} | {:<14} | {:<16} | {:<8} | {:<12} | {:<8} | {:<5}",
            r.id, r.kind, r.shapes, r.raw, r.invalid, r.valid, r.count
        );
    }

    ExitCode::SUCCESS
}

fn handle_inspect(hex: &str) -> ExitCode {
    let inv = match hex_to_inventory(hex) {
        Ok(i) => i,
        Err(e) => {
            eprintln!("Erro ao decodificar seed '{}': {}", hex, e);
            return ExitCode::FAILURE;
        }
    };

    let shape_counts = piece_shape_counts();
    let mut total_pieces = 0;
    let mut total_cells = 0;
    let mut total_b = 0;
    let mut total_c = 0;
    let mut total_q = 0;

    let domino_count: usize = inv[0..6].iter().map(|&c| c as usize).sum();
    let triomino_count: usize = inv[6..14].iter().map(|&c| c as usize).sum();

    for (i, &count) in inv.iter().enumerate() {
        let c = count as usize;
        total_pieces += c;
        let sz = if i < 6 { 2 } else { 3 };
        total_cells += c * sz;
        total_b += c * (shape_counts[i].circles as usize);
        total_c += c * (shape_counts[i].crosses as usize);
        total_q += c * (shape_counts[i].squares as usize);
    }

    println!("=== Inspeção do Inventário [{}] ===", hex);
    println!("Composição de Peças   : {}", format_inventory(&inv));
    println!("Total de Peças Usadas : {} de 24 físicas", total_pieces);
    println!(
        "Distribuição          : {} Dominós (2 casas), {} Triominós (3 casas)",
        domino_count, triomino_count
    );
    println!("Células Cobertas      : {} de 28 casas", total_cells);
    println!(
        "Balanço de Formas     : {} Bolinhas (alvo: 10), {} Cruzes (alvo: 9), {} Quadrados (alvo: 9)",
        total_b, total_c, total_q
    );

    println!("\nDetalhamento por Peça:");
    println!(
        "{:<4} | {:<5} | {:<12} | {:<5}",
        "Tipo", "Qtd", "Disponíveis", "Tam."
    );
    println!("{:-<4}-|-{:-<5}-|-{:-<12}-|-{:-<5}", "", "", "", "");
    for i in 0..14 {
        if inv[i] > 0 {
            let sz = if i < 6 { 2 } else { 3 };
            println!(
                "{:<4} | {:<5} | {:<12} | {:<5}",
                PIECE_IDS[i], inv[i], PIECE_CAPS[i], sz
            );
        }
    }

    ExitCode::SUCCESS
}

fn handle_board(namespace: &str) -> ExitCode {
    match namespace.to_ascii_lowercase().as_str() {
        "vin" | "vintage" => {
            println!("=== Tabuleiro Oficial Vintage Cilada (Estrela) 4x7 ===");
            println!("Formas: b = Bolinha (10) | c = Cruz (9) | q = Quadrado (9)\n");
            println!("{}", render_board());
        }
        _ => {
            println!("=== Tabuleiro Oficial Canônico Arapuca 2.0 (CAN) 8x5 ===");
            println!("Símbolos: E = Estrela | T = Trevo | C = Círculo | XX = Obstáculo Fixo\n");
            println!("{}", arapuca_cli::render::render_canonical_board());
        }
    }
    ExitCode::SUCCESS
}

fn handle_export(target: ExportTarget) -> ExitCode {
    use arapuca_cad::CadParams;
    use arapuca_cad::PieceFaceSide;
    use arapuca_cad::export_male_board_svg;
    use arapuca_cad::export_piece_lamina_dxf;
    use arapuca_cad::generate_tactile_pin_stl;
    use arapuca_core::can::{CAN_PIECES, CanBoard};
    use arapuca_core::symbol::Symbol;
    use std::fs;

    let params = CadParams::default();

    match target {
        ExportTarget::Board { format, out } => {
            let board = CanBoard::official();
            match format.to_ascii_lowercase().as_str() {
                "svg" => {
                    let svg = export_male_board_svg(&board, &params);
                    if let Err(e) = fs::write(&out, svg) {
                        eprintln!("Erro ao gravar arquivo SVG '{}': {}", out, e);
                        return ExitCode::FAILURE;
                    }
                    println!("Tabuleiro exportado com sucesso em SVG: {}", out);
                }
                other => {
                    eprintln!(
                        "Formato não suportado para tabuleiro: '{}' (esperado: svg)",
                        other
                    );
                    return ExitCode::FAILURE;
                }
            }
        }
        ExportTarget::Piece { id, format, out } => {
            let piece_def = match CAN_PIECES.iter().find(|p| p.id.eq_ignore_ascii_case(&id)) {
                Some(p) => *p,
                None => {
                    eprintln!("Peça '{}' não encontrada no acervo CAN.", id);
                    return ExitCode::FAILURE;
                }
            };

            match format.to_ascii_lowercase().as_str() {
                "dxf" => {
                    let dxf = export_piece_lamina_dxf(&piece_def, PieceFaceSide::FaceA, &params);
                    if let Err(e) = fs::write(&out, dxf) {
                        eprintln!("Erro ao gravar arquivo DXF '{}': {}", out, e);
                        return ExitCode::FAILURE;
                    }
                    println!("Peça {} exportada com sucesso em DXF: {}", id, out);
                }
                other => {
                    eprintln!(
                        "Formato não suportado para peça: '{}' (esperado: dxf)",
                        other
                    );
                    return ExitCode::FAILURE;
                }
            }
        }
        ExportTarget::Pin { symbol, out } => {
            let sym = match symbol.to_ascii_uppercase() {
                'E' => Symbol::E,
                'T' => Symbol::T,
                'C' => Symbol::C,
                'L' => Symbol::L,
                other => {
                    eprintln!("Símbolo inválido '{}' (esperado: E, T, C, L)", other);
                    return ExitCode::FAILURE;
                }
            };

            let mesh = generate_tactile_pin_stl(sym, &params);
            let stl = mesh.to_ascii_stl();
            if let Err(e) = fs::write(&out, stl) {
                eprintln!("Erro ao gravar arquivo STL '{}': {}", out, e);
                return ExitCode::FAILURE;
            }
            println!(
                "Pino macho {} exportado com sucesso em STL: {}",
                symbol, out
            );
        }
    }

    ExitCode::SUCCESS
}

fn handle_day(date_opt: Option<&str>, render: bool, format: &str) -> ExitCode {
    use arapuca_core::can_day::resolve_can_day;
    use serde_json::json;

    let target_input = match date_opt {
        Some(d) => format!("CAN#DAY:{}", d),
        None => "CAN#DAY".to_string(),
    };

    let total_can_puzzles = 4096;
    let puzzle_id = match resolve_can_day(&target_input, total_can_puzzles) {
        Ok(id) => id,
        Err(e) => {
            eprintln!(
                "Erro ao resolver desafio diário '{}': {:?}",
                target_input, e
            );
            return ExitCode::FAILURE;
        }
    };

    let identifier = format!("CAN#{:03}", puzzle_id);

    if format == "json" {
        let out = json!({
            "identifier": "CAN#DAY",
            "date": date_opt,
            "canonical_target": identifier,
            "puzzle_id": puzzle_id,
        });
        println!("{}", serde_json::to_string_pretty(&out).unwrap_or_default());
    } else {
        println!("=== Desafio Diário Global Arapuca 2.0 (CAN#DAY) ===");
        if let Some(d) = date_opt {
            println!("Data: {}", d);
        } else {
            println!("Data: Hoje (UTC)");
        }
        println!("Desafio Canônico Associado: {}", identifier);
        if render {
            println!("\n{}", arapuca_cli::render::render_canonical_board());
        }
    }

    ExitCode::SUCCESS
}
