//! Interface de Linha de Comando (CLI) para o Arapuca — Resolvedor do Jogo Cilada.

use clap::{Parser, Subcommand};
use std::process::ExitCode;
use std::time::Instant;

use arapuca_core::board::render_board;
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
    /// Resolve um quebra-cabeça específico a partir de sua hash hexadecimal de 6 dígitos
    Solve {
        /// Hash hexadecimal canônica do quebra-cabeça (ex: E847B1)
        hex: String,

        /// Renderiza graficamente a disposição das peças montadas (sem divisórias internas)
        #[arg(short, long)]
        render: bool,

        /// Renderiza a grade completa com divisórias entre todas as 28 casas
        #[arg(short, long)]
        grid: bool,

        /// Exibe estatísticas analíticas de ciladas (becos sem saída com 1 ou 2 peças restantes)
        #[arg(short, long)]
        stats: bool,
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

        /// Formato de saída: plain ou markdown
        #[arg(long, default_value = "plain")]
        format: String,
    },

    /// Inspeciona as peças físicas e formas geométricas de um inventário/seed
    Inspect {
        /// Hash hexadecimal canônica do quebra-cabeça (ex: E847B1)
        hex: String,
    },

    /// Exibe a representação gráfica do tabuleiro oficial vazio com suas formas (◯, ✕, □)
    Board,

    /// Lista as 14 peças do jogo com estatísticas de posições válidas e descartadas
    Pieces {
        /// Campo para ordenação: id, size, raw, invalid, valid, count
        #[arg(long, default_value = "id")]
        sort_by: String,

        /// Inverte a ordem de classificação
        #[arg(long)]
        reverse: bool,
    },
}

fn main() -> ExitCode {
    let cli = Cli::parse();

    match cli.command {
        Commands::Solve {
            hex,
            render,
            grid,
            stats,
        } => handle_solve(&hex, render, grid, stats),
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
        Commands::Inspect { hex } => handle_inspect(&hex),
        Commands::Board => handle_board(),
        Commands::Pieces { sort_by, reverse } => handle_pieces(&sort_by, reverse),
    }
}

fn handle_solve(hex: &str, render: bool, grid: bool, show_stats: bool) -> ExitCode {
    let inv = match hex_to_inventory(hex) {
        Ok(i) => i,
        Err(e) => {
            eprintln!("Erro ao decodificar seed '{}': {}", hex, e);
            return ExitCode::FAILURE;
        }
    };

    println!("=== Arapuca — Resolução do Quebra-Cabeça [{}] ===", hex);
    println!("Composição de Peças: {}", format_inventory(&inv));

    let start = Instant::now();
    let defs = precompute_valid_masks();
    let solver = FastSolver::new(&defs);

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

    if !format.eq_ignore_ascii_case("markdown") {
        println!("=== Arapuca — Varredura Combinatória ===");
    }
    let start = Instant::now();

    let defs = precompute_valid_masks();
    let inventories = find_valid_inventories();
    if !format.eq_ignore_ascii_case("markdown") {
        println!(
            "Subconjuntos de peças compatíveis com as formas do tabuleiro: {}",
            inventories.len()
        );
    }

    let solver = FastSolver::new(&defs);
    let mut solvable: Vec<PuzzleReport> = Vec::new();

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
    }

    match sort_by.to_lowercase().as_str() {
        "ciladas" | "dead-ends-1" | "f1" => {
            solvable.sort_by(|a, b| b.dead_ends_1.cmp(&a.dead_ends_1));
        }
        "dead-ends-2" | "f2" => {
            solvable.sort_by(|a, b| b.dead_ends_2.cmp(&a.dead_ends_2));
        }
        "trap-index" | "ia" => {
            solvable.sort_by(|a, b| {
                b.trap_index
                    .partial_cmp(&a.trap_index)
                    .unwrap_or(std::cmp::Ordering::Equal)
            });
        }
        "anchor" | "anchor-min" | "amin" => {
            solvable.sort_by_key(|a| a.anchor_min);
        }
        "isotropy" | "iiso" => {
            solvable.sort_by(|a, b| {
                b.isotropy_mean
                    .partial_cmp(&a.isotropy_mean)
                    .unwrap_or(std::cmp::Ordering::Equal)
            });
        }
        "triominos" => {
            solvable.sort_by_key(|a| a.triominos);
        }
        "level" => {
            solvable.sort_by_key(|a| a.difficulty.as_u8());
        }
        "hex" => {
            solvable.sort_by(|a, b| a.hex.cmp(&b.hex));
        }
        _ => {
            solvable.sort_by(|a, b| {
                a.solutions
                    .cmp(&b.solutions)
                    .then(b.dead_ends_1.cmp(&a.dead_ends_1))
            });
        }
    }

    if reverse {
        solvable.reverse();
    }

    let count = sample.min(solvable.len());

    if format.eq_ignore_ascii_case("markdown") {
        println!("### Arapuca — Varredura Combinatória");
        println!(
            "Total de quebra-cabeças viáveis encontrados: {} (amostra de {})\n",
            solvable.len(),
            count
        );
        println!(
            "| Hash | Peças | Triominós | Sol. | Ciladas ($F_1$) | Ciladas ($F_2$) | Índice Arapuca ($I_A$) | Âncora ($A_{{\\min}}$) | Isotropia ($I_{{iso}}$) | Nível |"
        );
        println!("|:---|:---|:---:|:---:|:---:|:---:|:---:|:---:|:---:|:---|");

        for p in &solvable[..count] {
            println!(
                "| `{}` | {} | {} | {} | {} | {} | {:.1} | {} | {:.2} | [{}] {} |",
                p.hex,
                p.pieces_str,
                p.triominos,
                p.solutions,
                p.dead_ends_1,
                p.dead_ends_2,
                p.trap_index,
                p.anchor_min,
                p.isotropy_mean,
                p.difficulty.as_u8(),
                p.difficulty.name()
            );
        }

        println!("\n### Glossário das Métricas Analíticas");
        println!(
            "- **Sol. ($N_{{sol}}$)**: Quantidade de soluções completas válidas no tabuleiro."
        );
        println!(
            "- **Ciladas Críticas ($F_1$)**: Estados onde faltava apenas 1 peça (25–26 casas preenchidas) sem saída."
        );
        println!(
            "- **Ciladas Profundas ($F_2$)**: Estados onde faltavam 2 peças (22–24 casas preenchidas) sem saída."
        );
        println!(
            "- **Índice Arapuca ($I_A$)**: Ponderação combinatória de frustração ($I_A = F_1 + 0.3 \\cdot F_2$)."
        );
        println!(
            "- **Fator Âncora ($A_{{\\min}}$)**: Menor quantidade de posições de qualquer peça no tabuleiro vazio ($A_{{\\min}} \\le 3$: super-âncora; $A_{{\\min}} \\ge 7$: isotropia total)."
        );
        println!(
            "- **Isotropia Média ($I_{{iso}}$)**: Média de opções de posicionamento entre as peças do conjunto."
        );
        println!("\n### Régua de Dificuldade Calibrada (5 Níveis)");
        println!(
            "- **[1] Passeio no Parque**: $N_{{sol}} \\ge 8$ ou ($N_{{sol}} \\ge 4 \\land F_1 \\le 2 \\land T \\le 2$)"
        );
        println!(
            "- **[2] Na Maciota**: ($N_{{sol}} \\in [4, 7] \\land F_1 \\le 5$) ou ($N_{{sol}} \\in [2, 3] \\land A_{{\\min}} \\le 4$)"
        );
        println!(
            "- **[3] Fora da Curva**: ($N_{{sol}} \\in [2, 3] \\land A_{{\\min}} \\ge 5$) ou ($N_{{sol}} = 1 \\land F_1 < 5$)"
        );
        println!(
            "- **[4] Gênio**: $N_{{sol}} = 1$, $F_1 \\in [5, 14]$, $T \\ge 2$, ou ($F_1 \\ge 3 \\land A_{{\\min}} \\ge 6$)"
        );
        println!(
            "- **[5] Quase Impossível**: $N_{{sol}} = 1$, $F_1 \\ge 15$, $T \\ge 4$ e $A_{{\\min}} \\ge 4$"
        );
    } else {
        println!("Varredura concluída em {:?}.\n", start.elapsed());
        println!(
            "Total de quebra-cabeças correspondentes: {}",
            solvable.len()
        );

        let pieces_width = solvable[..count]
            .iter()
            .map(|p| p.pieces_str.len())
            .max()
            .unwrap_or(25)
            .max(5);

        println!("\nTop {} quebra-cabeças selecionados:", count);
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

        for p in &solvable[..count] {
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

fn handle_board() -> ExitCode {
    println!("=== Tabuleiro Oficial Cilada (Estrela) 4x7 ===");
    println!("Formas: b = Bolinha (10) | c = Cruz (9) | q = Quadrado (9)\n");
    println!("{}", render_board());
    ExitCode::SUCCESS
}
