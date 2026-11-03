//! Motor de resolução exata (Exact Cover), contagem de soluções, análise de ciladas e reconstrução de tabuleiros.

use crate::board::{BOARD, BOARD_FULL_MASK, pos_to_index};
use crate::inventory::Inventory;
use crate::piece::{PIECE_IDS, PieceDef};

#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Difficulty {
    /// Nível 1: Passeio no Parque (9 ou mais soluções)
    Level1 = 1,
    /// Nível 2: Na Maciota (4 a 8 soluções)
    Level2 = 2,
    /// Nível 3: Fora da Curva (2 a 3 soluções ou 1 solução com poucas ciladas)
    Level3 = 3,
    /// Nível 4: Gênio (Solução única com ciladas moderadas)
    Level4 = 4,
    /// Nível 5: Quase Impossível (Solução única com 15+ ciladas e 4+ triominós)
    Level5 = 5,
}

impl Difficulty {
    /// Converte um inteiro numérico de 1 a 5 na variante de dificuldade correspondente.
    pub const fn from_u8(val: u8) -> Option<Self> {
        match val {
            1 => Some(Self::Level1),
            2 => Some(Self::Level2),
            3 => Some(Self::Level3),
            4 => Some(Self::Level4),
            5 => Some(Self::Level5),
            _ => None,
        }
    }

    /// Retorna o valor numérico (1 a 5).
    pub const fn as_u8(self) -> u8 {
        self as u8
    }

    /// Retorna o nome textual canônico da dificuldade.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Level1 => "Passeio no Parque",
            Self::Level2 => "Na Maciota",
            Self::Level3 => "Fora da Curva",
            Self::Level4 => "Genio",
            Self::Level5 => "Quase Impossivel",
        }
    }

    /// Faz o parsing flexível aceitando dígitos ("1".."5") ou nomes textuais case-insensitive.
    pub fn parse_flexible(s: &str) -> Option<Self> {
        let trimmed = s.trim();
        if let Ok(num) = trimmed.parse::<u8>() {
            return Self::from_u8(num);
        }
        let lower = trimmed.to_lowercase();
        match lower.as_str() {
            "1" | "passeio no parque" | "passeio" | "facil" | "fácil" => Some(Self::Level1),
            "2" | "na maciota" | "maciota" => Some(Self::Level2),
            "3" | "fora da curva" | "medio" | "médio" => Some(Self::Level3),
            "4" | "genio" | "gênio" | "dificil" | "difícil" => Some(Self::Level4),
            "5" | "quase impossivel" | "quase impossível" | "impossivel" | "impossível" => {
                Some(Self::Level5)
            }
            _ => None,
        }
    }
}

impl std::fmt::Display for Difficulty {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "[{}] {}", self.as_u8(), self.name())
    }
}

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
pub struct SolveStats {
    pub solutions: usize,
    pub dead_ends_1: usize, // Travou faltando 1 peça (25 ou 26 casas preenchidas)
    pub dead_ends_2: usize, // Travou faltando 2 peças (22 a 24 casas preenchidas)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlacedPiece {
    pub id: char,
    pub mask: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BoardSolution {
    pub placements: Vec<PlacedPiece>,
}

fn box_char(north: bool, south: bool, east: bool, west: bool) -> char {
    match (north, south, east, west) {
        (true, true, true, true) => '┼',
        (true, true, true, false) => '├',
        (true, true, false, true) => '┤',
        (false, true, true, true) => '┬',
        (true, false, true, true) => '┴',
        (false, true, true, false) => '┌',
        (false, true, false, true) => '┐',
        (true, false, true, false) => '└',
        (true, false, false, true) => '┘',
        (true, true, false, false) => '│',
        (false, false, true, true) => '─',
        (true, false, false, false) | (false, true, false, false) => '│',
        (false, false, true, false) | (false, false, false, true) => '─',
        (false, false, false, false) => ' ',
    }
}

impl BoardSolution {
    /// Renderização compacta do tabuleiro (4 linhas de 7 caracteres).
    pub fn render_ascii(&self) -> String {
        let mut grid = [['.'; 7]; 4];
        for placement in &self.placements {
            for cell_idx in 0..28 {
                if (placement.mask & (1 << cell_idx)) != 0 {
                    let r = cell_idx / 7;
                    let c = cell_idx % 7;
                    grid[r][c] = placement.id;
                }
            }
        }
        grid.iter()
            .map(|row| row.iter().collect::<String>())
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// Renderiza a grade completa espaçosa (largura 7 x altura 3) com moldura box-drawing
    /// e divisórias entre todas as 28 casas, com glifos vazados ('◯', '✕', '□').
    pub fn render_grid(&self) -> String {
        let mut piece_at = [[None; 7]; 4];
        let mut anchors = [None; 24];

        for (p_idx, placement) in self.placements.iter().enumerate() {
            let mut anchor_pos = None;
            for cell_idx in 0..28 {
                if (placement.mask & (1 << cell_idx)) != 0 {
                    let r = cell_idx / 7;
                    let c = cell_idx % 7;
                    piece_at[r][c] = Some((placement.id, p_idx));
                    if anchor_pos.is_none() {
                        anchor_pos = Some((r, c));
                    }
                }
            }
            if p_idx < 24 {
                anchors[p_idx] = anchor_pos;
            }
        }

        let mut out = String::new();
        out.push_str("┌───────┬───────┬───────┬───────┬───────┬───────┬───────┐\n");
        for (r, row) in piece_at.iter().enumerate() {
            // Linha 1: letra no cantinho
            out.push('│');
            for (c, cell) in row.iter().enumerate() {
                if let Some((id, p_idx)) = *cell {
                    if anchors[p_idx] == Some((r, c)) {
                        out.push(id);
                        out.push_str("      │");
                    } else {
                        out.push_str("       │");
                    }
                } else {
                    out.push_str("       │");
                }
            }
            out.push('\n');

            // Linha 2: glifo centralizado
            out.push('│');
            for c in 0..7 {
                let glyph = BOARD[pos_to_index(r, c)].to_glyph();
                out.push_str("   ");
                out.push(glyph);
                out.push_str("   │");
            }
            out.push('\n');

            // Linha 3: espaçamento
            out.push('│');
            for _ in 0..7 {
                out.push_str("       │");
            }
            out.push('\n');

            if r + 1 < 4 {
                out.push_str("├───────┼───────┼───────┼───────┼───────┼───────┼───────┤\n");
            }
        }
        out.push_str("└───────┴───────┴───────┴───────┴───────┴───────┴───────┘");
        out
    }

    /// Renderiza o tabuleiro espaçoso (largura 7 x altura 3) com peças montadas e contíguas,
    /// suprimindo linhas internas entre células da mesma peça, posicionando a letra no cantinho
    /// da peça uma única vez e centralizando matematicamente os glifos vazados ('◯', '✕', '□').
    pub fn render_merged(&self) -> String {
        let mut piece_at = [[None; 7]; 4];
        let mut anchors = [None; 24];

        for (p_idx, placement) in self.placements.iter().enumerate() {
            let mut anchor_pos = None;
            for cell_idx in 0..28 {
                if (placement.mask & (1 << cell_idx)) != 0 {
                    let r = cell_idx / 7;
                    let c = cell_idx % 7;
                    piece_at[r][c] = Some((placement.id, p_idx));
                    if anchor_pos.is_none() {
                        anchor_pos = Some((r, c));
                    }
                }
            }
            if p_idx < 24 {
                anchors[p_idx] = anchor_pos;
            }
        }

        // Paredes verticais: [r][c] para r in 0..4, c in 0..=7
        let mut v_wall = [[false; 8]; 4];
        for r in 0..4 {
            v_wall[r][0] = true;
            v_wall[r][7] = true;
            for c in 1..7 {
                let p1 = piece_at[r][c - 1].map(|p| p.1);
                let p2 = piece_at[r][c].map(|p| p.1);
                v_wall[r][c] = p1 != p2;
            }
        }

        // Paredes horizontais: [r][c] para r in 0..=4, c in 0..7
        let mut h_wall = [[false; 7]; 5];
        for c in 0..7 {
            h_wall[0][c] = true;
            h_wall[4][c] = true;
            for r in 1..4 {
                let p1 = piece_at[r - 1][c].map(|p| p.1);
                let p2 = piece_at[r][c].map(|p| p.1);
                h_wall[r][c] = p1 != p2;
            }
        }

        let mut out = String::new();

        for vr in 0..=4 {
            // Linha de junções e paredes horizontais
            for vc in 0..=7 {
                let north = if vr > 0 && vc < 8 {
                    v_wall[vr - 1][vc]
                } else {
                    false
                };
                let south = if vr < 4 && vc < 8 {
                    v_wall[vr][vc]
                } else {
                    false
                };
                let west = if vc > 0 && vr < 5 {
                    h_wall[vr][vc - 1]
                } else {
                    false
                };
                let east = if vc < 7 && vr < 5 {
                    h_wall[vr][vc]
                } else {
                    false
                };

                out.push(box_char(north, south, east, west));

                if vc < 7 {
                    if h_wall[vr][vc] {
                        out.push_str("───────");
                    } else {
                        out.push_str("       ");
                    }
                }
            }
            out.push('\n');

            // Linhas de conteúdo das células (3 linhas de altura por célula)
            if vr < 4 {
                // Linha 1: Letra da peça no cantinho (apenas se for o anchor da peça)
                for c in 0..7 {
                    if v_wall[vr][c] {
                        out.push('│');
                    } else {
                        out.push(' ');
                    }
                    if let Some((id, p_idx)) = piece_at[vr][c] {
                        if anchors[p_idx] == Some((vr, c)) {
                            out.push(id);
                            out.push_str("      ");
                        } else {
                            out.push_str("       ");
                        }
                    } else {
                        out.push_str("       ");
                    }
                }
                if v_wall[vr][7] {
                    out.push('│');
                } else {
                    out.push(' ');
                }
                out.push('\n');

                // Linha 2: Glifo da forma geométrica perfeitamente centralizado
                for c in 0..7 {
                    if v_wall[vr][c] {
                        out.push('│');
                    } else {
                        out.push(' ');
                    }
                    let glyph = BOARD[pos_to_index(vr, c)].to_glyph();
                    out.push_str("   ");
                    out.push(glyph);
                    out.push_str("   ");
                }
                if v_wall[vr][7] {
                    out.push('│');
                } else {
                    out.push(' ');
                }
                out.push('\n');

                // Linha 3: Espaçamento inferior para respiro visual
                for &wall in v_wall[vr].iter().take(7) {
                    if wall {
                        out.push('│');
                    } else {
                        out.push(' ');
                    }
                    out.push_str("       ");
                }
                if v_wall[vr][7] {
                    out.push('│');
                } else {
                    out.push(' ');
                }
                out.push('\n');
            }
        }

        if out.ends_with('\n') {
            out.pop();
        }

        out
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct PuzzleReport {
    pub hex: String,
    pub pieces_str: String,
    pub triominos: usize,
    pub solutions: usize,
    pub dead_ends_1: usize,
    pub dead_ends_2: usize,
    pub trap_index: f64,
    pub anchor_min: usize,
    pub isotropy_mean: f64,
    pub difficulty: Difficulty,
}

pub struct FastSolver<'a> {
    piece_defs: &'a [PieceDef],
}

impl<'a> FastSolver<'a> {
    pub fn new(piece_defs: &'a [PieceDef]) -> Self {
        Self { piece_defs }
    }

    /// Calcula a quantidade exata de soluções possíveis para o inventário fornecido.
    pub fn count_solutions(&self, inv: &Inventory) -> usize {
        let mut active_types: Vec<usize> = Vec::new();
        let mut counts = [0u8; 14];

        for (i, &c) in inv.iter().enumerate() {
            if c > 0 {
                active_types.push(i);
                counts[i] = c;
            }
        }

        let mut solutions = 0;
        self.search_solutions(0, &mut counts, &active_types, &mut solutions);
        solutions
    }

    /// Executa a busca completa calculando soluções e análise de ciladas (dead ends).
    pub fn solve(&self, inv: &Inventory) -> SolveStats {
        let mut active_types: Vec<usize> = Vec::new();
        let mut counts = [0u8; 14];
        let mut total_pieces = 0;

        for (i, &c) in inv.iter().enumerate() {
            if c > 0 {
                active_types.push(i);
                counts[i] = c;
                total_pieces += c as usize;
            }
        }

        let mut stats = SolveStats::default();
        self.search_exact_cover(0, 0, total_pieces, &mut counts, &active_types, &mut stats);
        stats
    }

    /// Executa a busca e captura a primeira solução válida encontrada com o posicionamento físico das peças.
    pub fn solve_and_capture(&self, inv: &Inventory) -> (SolveStats, Option<BoardSolution>) {
        let mut active_types: Vec<usize> = Vec::new();
        let mut counts = [0u8; 14];
        let mut total_pieces = 0;

        for (i, &c) in inv.iter().enumerate() {
            if c > 0 {
                active_types.push(i);
                counts[i] = c;
                total_pieces += c as usize;
            }
        }

        let mut stats = SolveStats::default();
        let mut current_placements = Vec::with_capacity(total_pieces);
        let mut captured_solution = None;

        self.search_exact_cover_capture(
            0,
            0,
            total_pieces,
            &mut counts,
            &active_types,
            &mut stats,
            &mut current_placements,
            &mut captured_solution,
        );

        (stats, captured_solution)
    }

    fn search_solutions(
        &self,
        board_mask: u32,
        counts: &mut [u8; 14],
        active_types: &[usize],
        solutions: &mut usize,
    ) {
        if board_mask == BOARD_FULL_MASK {
            *solutions += 1;
            return;
        }

        let free_cell = (!board_mask).trailing_zeros();
        let free_cell_mask = 1 << free_cell;

        for &p_idx in active_types {
            if counts[p_idx] == 0 {
                continue;
            }

            for &mask in &self.piece_defs[p_idx].valid_masks {
                if (mask & free_cell_mask) != 0 && (board_mask & mask) == 0 {
                    counts[p_idx] -= 1;
                    self.search_solutions(board_mask | mask, counts, active_types, solutions);
                    counts[p_idx] += 1;
                }
            }
        }
    }

    fn search_exact_cover(
        &self,
        board_mask: u32,
        placed_count: usize,
        total_pieces: usize,
        counts: &mut [u8; 14],
        active_types: &[usize],
        stats: &mut SolveStats,
    ) {
        if board_mask == BOARD_FULL_MASK {
            stats.solutions += 1;
            return;
        }

        let free_cell = (!board_mask).trailing_zeros();
        let free_cell_mask = 1 << free_cell;

        let mut branched = false;

        for &p_idx in active_types {
            if counts[p_idx] == 0 {
                continue;
            }

            for &mask in &self.piece_defs[p_idx].valid_masks {
                if (mask & free_cell_mask) != 0 && (board_mask & mask) == 0 {
                    branched = true;
                    counts[p_idx] -= 1;

                    self.search_exact_cover(
                        board_mask | mask,
                        placed_count + 1,
                        total_pieces,
                        counts,
                        active_types,
                        stats,
                    );

                    counts[p_idx] += 1;
                }
            }
        }

        if !branched {
            let remaining_pieces = total_pieces - placed_count;
            if remaining_pieces == 1 {
                stats.dead_ends_1 += 1;
            } else if remaining_pieces == 2 {
                stats.dead_ends_2 += 1;
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn search_exact_cover_capture(
        &self,
        board_mask: u32,
        placed_count: usize,
        total_pieces: usize,
        counts: &mut [u8; 14],
        active_types: &[usize],
        stats: &mut SolveStats,
        current_placements: &mut Vec<PlacedPiece>,
        captured_solution: &mut Option<BoardSolution>,
    ) {
        if board_mask == BOARD_FULL_MASK {
            stats.solutions += 1;
            if captured_solution.is_none() {
                *captured_solution = Some(BoardSolution {
                    placements: current_placements.clone(),
                });
            }
            return;
        }

        let free_cell = (!board_mask).trailing_zeros();
        let free_cell_mask = 1 << free_cell;

        let mut branched = false;

        for &p_idx in active_types {
            if counts[p_idx] == 0 {
                continue;
            }

            let piece_id = PIECE_IDS[p_idx];

            for &mask in &self.piece_defs[p_idx].valid_masks {
                if (mask & free_cell_mask) != 0 && (board_mask & mask) == 0 {
                    branched = true;
                    counts[p_idx] -= 1;
                    current_placements.push(PlacedPiece { id: piece_id, mask });

                    self.search_exact_cover_capture(
                        board_mask | mask,
                        placed_count + 1,
                        total_pieces,
                        counts,
                        active_types,
                        stats,
                        current_placements,
                        captured_solution,
                    );

                    current_placements.pop();
                    counts[p_idx] += 1;
                }
            }
        }

        if !branched {
            let remaining_pieces = total_pieces - placed_count;
            if remaining_pieces == 1 {
                stats.dead_ends_1 += 1;
            } else if remaining_pieces == 2 {
                stats.dead_ends_2 += 1;
            }
        }
    }
}

/// Calcula o fator âncora (mínimo de opções) e a isotropia média para o inventário ativo.
pub fn compute_anchoring_metrics(piece_defs: &[PieceDef], inv: &Inventory) -> (usize, f64) {
    let mut min_options = usize::MAX;
    let mut total_options = 0;
    let mut active_count = 0;

    for (p_idx, &count) in inv.iter().enumerate() {
        if count > 0 {
            let options = piece_defs[p_idx].valid_masks.len();
            if options < min_options {
                min_options = options;
            }
            total_options += options * (count as usize);
            active_count += count as usize;
        }
    }

    if active_count == 0 {
        (0, 0.0)
    } else {
        (min_options, total_options as f64 / active_count as f64)
    }
}

/// Calcula o Índice de Arapuca (I_A = F_1 + 0.3 * F_2).
pub fn compute_trap_index(dead_ends_1: usize, dead_ends_2: usize) -> f64 {
    dead_ends_1 as f64 + 0.3 * (dead_ends_2 as f64)
}

/// Classifica o nível de dificuldade do quebra-cabeça na régua calibrada de 5 níveis.
pub fn classify(
    solutions: usize,
    dead_ends_1: usize,
    triominos: usize,
    anchor_min: usize,
) -> Option<Difficulty> {
    if solutions == 0 {
        return None;
    }

    // Nível 1 — Passeio no Parque: N_sol >= 8 ou (N_sol >= 4 com F_1 <= 2 e T <= 2)
    if solutions >= 8 || (solutions >= 4 && dead_ends_1 <= 2 && triominos <= 2) {
        return Some(Difficulty::Level1);
    }

    // Nível 2 — Na Maciota: (N_sol in 4..=7 com F_1 <= 5) ou (N_sol in 2..=3 com A_min <= 4)
    if (solutions >= 4 && dead_ends_1 <= 5) || ((2..=3).contains(&solutions) && anchor_min <= 4) {
        return Some(Difficulty::Level2);
    }

    // Nível 3 — Fora da Curva: (N_sol in 2..=3 com A_min >= 5) ou (N_sol == 1 com F_1 < 5)
    if ((2..=3).contains(&solutions) && anchor_min >= 5) || (solutions == 1 && dead_ends_1 < 5) {
        return Some(Difficulty::Level3);
    }

    // Nível 5 — Quase Impossível: N_sol == 1, F_1 >= 15, T >= 4 e A_min >= 4 (sem super-âncoras)
    if solutions == 1 && dead_ends_1 >= 15 && triominos >= 4 && anchor_min >= 4 {
        return Some(Difficulty::Level5);
    }

    // Nível 4 — Gênio: N_sol == 1, F_1 in 5..=14, T >= 2 OU F_1 >= 3 com A_min >= 6
    if solutions == 1 && (dead_ends_1 >= 5 || (dead_ends_1 >= 3 && anchor_min >= 6)) {
        return Some(Difficulty::Level4);
    }

    // Fallbacks consistentes por severidade de ciladas
    if solutions == 1 {
        if dead_ends_1 >= 15 {
            Some(Difficulty::Level5)
        } else if dead_ends_1 >= 5 {
            Some(Difficulty::Level4)
        } else {
            Some(Difficulty::Level3)
        }
    } else if solutions <= 3 {
        Some(Difficulty::Level3)
    } else if solutions <= 7 {
        Some(Difficulty::Level2)
    } else {
        Some(Difficulty::Level1)
    }
}
