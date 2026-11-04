use clap::{Parser, Subcommand};

#[derive(Parser, Debug)]
#[command(name = "arapuca-gen-lut")]
#[command(about = "Gerador offline e minerador de Rainbow Tables do Arapuca 2.0")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// Varre e gera estatísticas combinatórias preliminares para uma grade
    Scan {
        #[arg(short = 'w', long, default_value_t = 8)]
        width: u8,
        #[arg(short = 'H', long, default_value_t = 5)]
        height: u8,
        #[arg(short = 'b', long, default_value_t = 8)]
        blind: u8,
    },
}

fn main() {
    let cli = Cli::parse();
    match cli.command {
        Commands::Scan {
            width,
            height,
            blind,
        } => {
            let n = (width as u32) * (height as u32);
            let k = blind as u32;
            println!(
                "Escaneando combinatória para grade {}x{} (N={}, B={})...",
                width, height, n, k
            );
            let count = arapuca_gen_lut::comb_bits(n.min(20), k.min(4)).len();
            println!("Amostra combinatória calculada: {}", count);
        }
    }
}
