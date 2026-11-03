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
    },

    /// Inspeciona as peças físicas e formas geométricas de um inventário/seed
    Inspect {
        /// Hash hexadecimal canônica do quebra-cabeça (ex: E847B1)
        hex: String,
    },

    /// Exibe a representação gráfica do tabuleiro oficial vazio com suas formas (b, c, q)
    Board,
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
        } => handle_scan(sample, unique_only, level.as_deref(), min_ciladas),
        Commands::Inspect { hex } => handle_inspect(&hex),
        Commands::Board => handle_board(),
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

    println!("=== Arapuca — Varredura Combinatória ===");
    let start = Instant::now();

    let defs = precompute_valid_masks();
    let inventories = find_valid_inventories();
    println!(
        "Subconjuntos de peças compatíveis com as formas do tabuleiro: {}",
        inventories.len()
    );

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

    println!("Varredura concluída em {:?}.\n", start.elapsed());

    solvable.sort_by(|a, b| {
        a.solutions
            .cmp(&b.solutions)
            .then(b.dead_ends_1.cmp(&a.dead_ends_1))
    });

    println!(
        "Total de quebra-cabeças correspondentes: {}",
        solvable.len()
    );

    let count = sample.min(solvable.len());
    println!("\nTop {} quebra-cabeças selecionados:", count);
    println!(
        "{:<8} | {:<25} | {:<10} | {:<5} | {:<5} | {:<20}",
        "Hash", "Peças", "Triominós", "Sol.", "Ciladas", "Nível"
    );
    println!(
        "{:-<8}-|-{:-<25}-|-{:-<10}-|-{:-<5}-|-{:-<5}-|-{:-<20}",
        "", "", "", "", "", ""
    );

    for p in &solvable[..count] {
        println!(
            "{:<8} | {:<25} | {:<10} | {:<5} | {:<5} | {:<20}",
            p.hex,
            p.pieces_str,
            p.triominos,
            p.solutions,
            p.dead_ends_1,
            format!("[{}] {}", p.difficulty.as_u8(), p.difficulty.name())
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
