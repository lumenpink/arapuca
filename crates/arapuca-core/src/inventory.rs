//! Gestão de inventários de peças, busca combinatória e codificação/decodificação de seeds.

use crate::piece::{PIECE_CAPS, PIECE_IDS, PIECE_SIZES, ShapeCount, piece_shape_counts};

pub type Inventory = [u8; 14];

#[derive(Debug, PartialEq, Eq)]
pub enum SeedError {
    InvalidLength,
    InvalidHexCharacter,
    Overflow,
}

impl std::fmt::Display for SeedError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidLength => write!(f, "A seed hexadecimal deve ter exatamente 6 caracteres"),
            Self::InvalidHexCharacter => write!(f, "Caractere hexadecimal invalido na seed"),
            Self::Overflow => write!(f, "Valor da seed excede o limite de 24 bits"),
        }
    }
}

impl std::error::Error for SeedError {}

#[derive(Default, Clone, Copy)]
struct ShapeAccumulator {
    cells: u8,
    circles: u8,
    crosses: u8,
    squares: u8,
}

/// Busca combinatória de subconjuntos de peças que preenchem exatamente 28 células
/// e respeitam o somatório de formas do tabuleiro (10 bolinhas, 9 cruzes, 9 quadrados).
pub fn find_valid_inventories() -> Vec<Inventory> {
    let mut results = Vec::new();
    let shape_counts = piece_shape_counts();
    let mut current = [0u8; 14];

    fn search(
        idx: usize,
        acc: ShapeAccumulator,
        current: &mut Inventory,
        shape_counts: &[ShapeCount; 14],
        results: &mut Vec<Inventory>,
    ) {
        if idx == 14 {
            if acc.cells == 28 && acc.circles == 10 && acc.crosses == 9 && acc.squares == 9 {
                results.push(*current);
            }
            return;
        }

        let cap = PIECE_CAPS[idx];
        let sz = PIECE_SIZES[idx];
        let sc = shape_counts[idx];

        for count in 0..=cap {
            let next_acc = ShapeAccumulator {
                cells: acc.cells + count * sz,
                circles: acc.circles + count * sc.circles,
                crosses: acc.crosses + count * sc.crosses,
                squares: acc.squares + count * sc.squares,
            };

            if next_acc.cells <= 28
                && next_acc.circles <= 10
                && next_acc.crosses <= 9
                && next_acc.squares <= 9
            {
                current[idx] = count;
                search(idx + 1, next_acc, current, shape_counts, results);
                current[idx] = 0;
            }
        }
    }

    search(
        0,
        ShapeAccumulator::default(),
        &mut current,
        &shape_counts,
        &mut results,
    );
    results
}

/// Converte um inventário em uma hash canônica hexadecimal de 6 caracteres (24 bits).
pub fn inventory_to_hex(inv: &Inventory) -> String {
    let mut bitmask: u32 = 0;
    let mut bit_pos = 0;

    for (p_idx, &count) in inv.iter().enumerate() {
        let cap = PIECE_CAPS[p_idx];
        for i in 0..cap {
            if i < count {
                bitmask |= 1 << bit_pos;
            }
            bit_pos += 1;
        }
    }

    format!("{:06X}", bitmask)
}

/// Decodifica uma hash hexadecimal canônica de 6 caracteres em um inventário de peças.
pub fn hex_to_inventory(hex_str: &str) -> Result<Inventory, SeedError> {
    let trimmed = hex_str.trim();
    if trimmed.len() != 6 {
        return Err(SeedError::InvalidLength);
    }

    let bitmask = u32::from_str_radix(trimmed, 16).map_err(|_| SeedError::InvalidHexCharacter)?;
    if bitmask >= (1 << 24) {
        return Err(SeedError::Overflow);
    }

    let mut inv = [0u8; 14];
    let mut bit_pos = 0;

    for (p_idx, &cap) in PIECE_CAPS.iter().enumerate() {
        let mut count = 0;
        for _ in 0..cap {
            if (bitmask & (1 << bit_pos)) != 0 {
                count += 1;
            }
            bit_pos += 1;
        }
        inv[p_idx] = count;
    }

    Ok(inv)
}

/// Formata a composição de peças para exibição legível (ex: "4A 2B 1G").
pub fn format_inventory(inv: &Inventory) -> String {
    let mut parts = Vec::new();
    for (i, &c) in inv.iter().enumerate() {
        if c > 0 {
            parts.push(format!("{}{}", c, PIECE_IDS[i]));
        }
    }
    parts.join(" ")
}
