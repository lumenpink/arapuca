//! Representação e geometria do tabuleiro do Arapuca.
//!
//! Suporta a topologia histórica de 28 casas do modo `VIN` e topologias
//! paramétricas com bitboards `u64` (até 50 células úteis/cegas) do Arapuca 2.0.

use serde::{Deserialize, Serialize};

use crate::shape::Shape;

pub const BOARD_ROWS: usize = 4;
pub const BOARD_COLS: usize = 7;
pub const BOARD_CELLS: usize = 28;

pub const BOARD_FULL_MASK: u32 = (1 << BOARD_CELLS) - 1;
pub const BOARD_FULL_MASK_U64: u64 = (1 << BOARD_CELLS) - 1;

/// Topologia paramétrica do tabuleiro com suporte a obstáculos cegos e bitboards u64.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct BoardTopology {
    width: u8,
    height: u8,
    blind_mask: u64,
}

impl BoardTopology {
    /// Cria uma nova topologia retangular com máscara de células cegas.
    pub fn new(width: u8, height: u8, blind_mask: u64) -> Result<Self, &'static str> {
        if width == 0 || height == 0 {
            return Err("Largura e altura devem ser estritamente positivas");
        }
        let total = width as usize * height as usize;
        if total > 64 {
            return Err("Grade excede a capacidade máxima de 64 células em u64");
        }
        let full = if total == 64 {
            !0u64
        } else {
            (1u64 << total) - 1
        };
        if (blind_mask & !full) != 0 {
            return Err("blind_mask contém bits fora dos limites da grade");
        }
        Ok(Self {
            width,
            height,
            blind_mask,
        })
    }

    /// Largura do grid em colunas.
    pub const fn width(&self) -> usize {
        self.width as usize
    }

    /// Altura do grid em linhas.
    pub const fn height(&self) -> usize {
        self.height as usize
    }

    /// Número total de células brutas (W * H).
    pub const fn total_cells(&self) -> usize {
        self.width as usize * self.height as usize
    }

    /// Máscara de 64 bits de todas as células delimitadas pelo retângulo.
    pub const fn full_mask(&self) -> u64 {
        let total = self.total_cells();
        if total == 64 {
            !0u64
        } else {
            (1u64 << total) - 1
        }
    }

    /// Máscara de 64 bits contendo as células cegas / obstáculos fixos (B).
    pub const fn blind_mask(&self) -> u64 {
        self.blind_mask
    }

    /// Quantidade de células cegas / obstáculos fixos (B = popcount(blind_mask)).
    pub const fn blind_count(&self) -> usize {
        self.blind_mask.count_ones() as usize
    }

    /// Máscara de 64 bits contendo apenas as células jogáveis livres G \ B.
    pub const fn playable_mask(&self) -> u64 {
        self.full_mask() & !self.blind_mask
    }

    /// Quantidade de células jogáveis (C = N - B).
    pub const fn playable_count(&self) -> usize {
        self.playable_mask().count_ones() as usize
    }

    /// Densidade de obstáculos rho_B = B / (W * H).
    pub fn obstacle_density(&self) -> f64 {
        self.blind_count() as f64 / self.total_cells() as f64
    }

    /// Verifica se a densidade de obstáculos está na janela áurea [0.15, 0.25] (ou B = 0).
    pub fn is_golden_density(&self) -> bool {
        if self.blind_count() == 0 {
            return true;
        }
        let density = self.obstacle_density();
        (0.15..=0.25).contains(&density)
    }

    /// Verifica a divisibilidade modular da área jogável: C = (W * H - B) = 0 (mod gcd(S)).
    pub fn satisfies_divisibility(&self, piece_sizes: &[usize]) -> bool {
        if piece_sizes.is_empty() {
            return true;
        }
        let g = piece_sizes.iter().copied().fold(piece_sizes[0], gcd_usize);
        if g == 0 {
            return false;
        }
        self.playable_count().is_multiple_of(g)
    }

    /// Validação do Teorema de Klarner para retângulos maciços (B = 0) com tetraminós completos (s = 4).
    pub fn satisfies_klarner(&self, piece_size: usize) -> bool {
        if self.blind_count() == 0 && piece_size == 4 {
            let min_dim = self.width().min(self.height());
            min_dim >= 4 && self.total_cells().is_multiple_of(4)
        } else {
            self.satisfies_divisibility(&[piece_size])
        }
    }

    /// Converte coordenadas (linha, coluna) em índice linear no bitboard.
    pub const fn pos_to_index(&self, row: usize, col: usize) -> usize {
        row * (self.width as usize) + col
    }

    /// Converte índice linear do bitboard em coordenadas (linha, coluna).
    pub const fn index_to_pos(&self, index: usize) -> (usize, usize) {
        let w = self.width as usize;
        (index / w, index % w)
    }

    /// Verifica se a célula na coordenada (linha, coluna) é um obstáculo cego.
    pub fn is_blind(&self, row: usize, col: usize) -> bool {
        let idx = self.pos_to_index(row, col);
        (self.blind_mask & (1u64 << idx)) != 0
    }

    /// Verifica se a célula na coordenada (linha, coluna) é jogável.
    pub fn is_playable(&self, row: usize, col: usize) -> bool {
        let idx = self.pos_to_index(row, col);
        (self.playable_mask() & (1u64 << idx)) != 0
    }

    /// Retorna a máscara de bits dos 4 vizinhos ortogonais (von Neumann) da célula.
    pub fn orthogonal_neighbors_mask(&self, index: usize) -> u64 {
        let (row, col) = self.index_to_pos(index);
        let mut neighbors = 0u64;
        if row > 0 {
            neighbors |= 1u64 << self.pos_to_index(row - 1, col);
        }
        if row + 1 < self.height() {
            neighbors |= 1u64 << self.pos_to_index(row + 1, col);
        }
        if col > 0 {
            neighbors |= 1u64 << self.pos_to_index(row, col - 1);
        }
        if col + 1 < self.width() {
            neighbors |= 1u64 << self.pos_to_index(row, col + 1);
        }
        neighbors
    }

    /// Executa flood fill sobre o conjunto de células disponíveis a partir do índice inicial.
    pub fn flood_fill_component(&self, start_idx: usize, available_mask: u64) -> u64 {
        if (available_mask & (1u64 << start_idx)) == 0 {
            return 0;
        }
        let mut component = 1u64 << start_idx;
        let mut frontier = component;
        while frontier != 0 {
            let mut next_frontier = 0u64;
            let mut current = frontier;
            while current != 0 {
                let cell = current.trailing_zeros() as usize;
                current &= current - 1;
                let neighbors = self.orthogonal_neighbors_mask(cell) & available_mask;
                let unvisited = neighbors & !component;
                next_frontier |= unvisited;
                component |= unvisited;
            }
            frontier = next_frontier;
        }
        component
    }

    /// Extrai todas as componentes conexas ortogonais presentes nas células jogáveis livres.
    pub fn connected_components(&self) -> Vec<u64> {
        let mut remaining = self.playable_mask();
        let mut components = Vec::new();
        while remaining != 0 {
            let start = remaining.trailing_zeros() as usize;
            let comp = self.flood_fill_component(start, remaining);
            components.push(comp);
            remaining &= !comp;
        }
        components
    }

    /// Retorna a quantidade de componentes conexas ortogonais das células jogáveis.
    pub fn connected_components_count(&self) -> usize {
        self.connected_components().len()
    }

    /// Invariante topológico beta_0(G \ B) = 1 (conectividade simples ortogonal).
    pub fn is_simply_connected(&self) -> bool {
        self.connected_components_count() == 1
    }

    /// Quantidade de células pretas na coloração bipartida de xadrez: (r + c) % 2 == 0.
    pub fn black_cells_count(&self) -> usize {
        let mut count = 0;
        let mut mask = self.playable_mask();
        while mask != 0 {
            let idx = mask.trailing_zeros() as usize;
            mask &= mask - 1;
            let (r, c) = self.index_to_pos(idx);
            if (r + c).is_multiple_of(2) {
                count += 1;
            }
        }
        count
    }

    /// Quantidade de células brancas na coloração bipartida de xadrez: (r + c) % 2 != 0.
    pub fn white_cells_count(&self) -> usize {
        self.playable_count() - self.black_cells_count()
    }

    /// Disparidade absoluta entre células pretas e brancas no grid jogável: |C_preto - C_branco|.
    pub fn bipartite_delta(&self) -> usize {
        let black = self.black_cells_count() as isize;
        let white = self.white_cells_count() as isize;
        (black - white).unsigned_abs()
    }

    /// Valida se a disparidade de xadrez do grid pode ser coberta por n tetraminós T4.
    pub fn satisfies_bipartite_parity(&self, t4_count: usize) -> bool {
        let delta = self.bipartite_delta();
        let max_absorbable = 2 * t4_count;
        delta <= max_absorbable && (delta % 4 == max_absorbable % 4)
    }
}

const fn gcd_usize(mut a: usize, mut b: usize) -> usize {
    while b != 0 {
        let t = b;
        b = a % b;
        a = t;
    }
    a
}

/// Tabuleiro oficial Cilada (4 linhas x 7 colunas = 28 casas)
/// Linha 0: b b c c c b q
/// Linha 1: b q q q c q c
/// Linha 2: q b c b b q b
/// Linha 3: q b c q c c b
pub const BOARD: [Shape; BOARD_CELLS] = [
    Shape::Circle,
    Shape::Circle,
    Shape::Cross,
    Shape::Cross,
    Shape::Cross,
    Shape::Circle,
    Shape::Square,
    Shape::Circle,
    Shape::Square,
    Shape::Square,
    Shape::Square,
    Shape::Cross,
    Shape::Square,
    Shape::Cross,
    Shape::Square,
    Shape::Circle,
    Shape::Cross,
    Shape::Circle,
    Shape::Circle,
    Shape::Square,
    Shape::Circle,
    Shape::Square,
    Shape::Circle,
    Shape::Cross,
    Shape::Square,
    Shape::Cross,
    Shape::Cross,
    Shape::Circle,
];

/// Converte coordenadas (linha, coluna) em índice linear `0..28`.
pub const fn pos_to_index(row: usize, col: usize) -> usize {
    row * BOARD_COLS + col
}

/// Converte índice linear `0..28` em coordenadas `(linha, coluna)`.
pub const fn index_to_pos(index: usize) -> (usize, usize) {
    (index / BOARD_COLS, index % BOARD_COLS)
}

/// Renderiza o tabuleiro oficial vazio em formato box-drawing espaçoso exibindo os glifos vazados ('◯', '✕', '□').
pub fn render_board() -> String {
    let mut out = String::new();
    out.push_str("┌───────┬───────┬───────┬───────┬───────┬───────┬───────┐\n");
    for r in 0..BOARD_ROWS {
        // Linha 1: espaçamento
        out.push('│');
        for _ in 0..BOARD_COLS {
            out.push_str("       │");
        }
        out.push('\n');

        // Linha 2: glifo centralizado
        out.push('│');
        for c in 0..BOARD_COLS {
            let shape = BOARD[pos_to_index(r, c)];
            out.push_str("   ");
            out.push(shape.to_glyph());
            out.push_str("   │");
        }
        out.push('\n');

        // Linha 3: espaçamento
        out.push('│');
        for _ in 0..BOARD_COLS {
            out.push_str("       │");
        }
        out.push('\n');

        if r + 1 < BOARD_ROWS {
            out.push_str("├───────┼───────┼───────┼───────┼───────┼───────┼───────┤\n");
        }
    }
    out.push_str("└───────┴───────┴───────┴───────┴───────┴───────┴───────┘");
    out
}
