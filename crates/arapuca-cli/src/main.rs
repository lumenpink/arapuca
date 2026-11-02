//! Interface de Linha de Comando (CLI) para o Arapuca — Resolvedor do Jogo Cilada.

use clap::Parser;
use std::time::Instant;

use arapuca_core::inventory::{find_valid_inventories, format_inventory, inventory_to_hex};
use arapuca_core::piece::precompute_valid_masks;
use arapuca_core::solver::{FastSolver, PuzzleReport, classify};

#[derive(Parser, Debug)]
#[command(
    name = "arapuca",
    author = "Lumen Pink <hi@lumen.pink>",
    version,
    about = "Resolvedor de problemas do jogo de tabuleiro Cilada da Estrela"
)]
struct Cli {
    /// Quantidade de quebra-cabecas de amostra para exibir no ranking
    #[arg(short, long, default_value_t = 15)]
    sample: usize,
}

fn main() {
    let cli = Cli::parse();

    println!("=== Arapuca — Cilada Solver & Analyzer ===");
    let start = Instant::now();

    let defs = precompute_valid_masks();
    println!("Pre-computacao concluida em {:?}", start.elapsed());

    let inventories = find_valid_inventories();
    println!(
        "Subconjuntos de pecas compativeis com o tabuleiro: {}",
        inventories.len()
    );

    let solver = FastSolver::new(&defs);
    let mut solvable: Vec<PuzzleReport> = Vec::new();

    for inv in &inventories {
        let stats = solver.solve(inv);
        if stats.solutions == 0 {
            continue;
        }

        let triominos: usize = inv[6..14].iter().map(|&c| c as usize).sum();
        let level = classify(stats.solutions, stats.dead_ends_1, triominos);

        solvable.push(PuzzleReport {
            hex: inventory_to_hex(inv),
            pieces_str: format_inventory(inv),
            triominos,
            solutions: stats.solutions,
            dead_ends_1: stats.dead_ends_1,
            dead_ends_2: stats.dead_ends_2,
            level,
        });
    }

    println!("Varredura finalizada em {:?}.\n", start.elapsed());

    solvable.sort_by(|a, b| {
        a.solutions
            .cmp(&b.solutions)
            .then(b.dead_ends_1.cmp(&a.dead_ends_1))
    });

    println!(
        "Total de quebra-cabecas viaveis encontrados: {}",
        solvable.len()
    );

    let sample_count = cli.sample.min(solvable.len());
    println!(
        "\nTop {} quebra-cabecas mais desafiadores (Solucao Unica com maior indice de ciladas):",
        sample_count
    );
    println!(
        "{:<8} | {:<25} | {:<10} | {:<5} | {:<5} | {:<16}",
        "Hash", "Pecas", "Triominos", "Sol.", "Ciladas", "Nivel"
    );
    println!(
        "{:-<8}-|-{:-<25}-|-{:-<10}-|-{:-<5}-|-{:-<5}-|-{:-<16}",
        "", "", "", "", "", ""
    );

    for p in &solvable[..sample_count] {
        println!(
            "{:<8} | {:<25} | {:<10} | {:<5} | {:<5} | {:<16}",
            p.hex, p.pieces_str, p.triominos, p.solutions, p.dead_ends_1, p.level
        );
    }
}
