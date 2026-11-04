//! Algoritmo de poda de ramificações por análise de componentes conexas e flood fill modular.
//!
//! Descarta precocemente colocações que deixam bolsões residuais menores que min(S)
//! ou não divisíveis por gcd(S), eliminando ramos mortos na árvore de busca.

/// Gera a máscara de células que não pertencem à coluna 0 para evitar wrap-around horizontal.
#[inline]
pub fn not_col0_mask(width: usize, height: usize) -> u64 {
    let mut mask = 0u64;
    for r in 0..height {
        for c in 1..width {
            let idx = r * width + c;
            if idx < 64 {
                mask |= 1u64 << idx;
            }
        }
    }
    mask
}

/// Gera a máscara de células que não pertencem à última coluna (width - 1).
#[inline]
pub fn not_col_last_mask(width: usize, height: usize) -> u64 {
    let mut mask = 0u64;
    for r in 0..height {
        for c in 0..(width.saturating_sub(1)) {
            let idx = r * width + c;
            if idx < 64 {
                mask |= 1u64 << idx;
            }
        }
    }
    mask
}

/// Avalia se todas as componentes conexas ortogonais no resíduo satisfazem
/// o tamanho mínimo e a divisibilidade modular por gcd(S).
pub fn is_residual_valid(
    residual: u64,
    width: usize,
    height: usize,
    min_size: usize,
    gcd_size: usize,
) -> bool {
    if residual == 0 {
        return true;
    }
    if width == 0 || height == 0 || width * height > 64 {
        return false;
    }

    let not_col0 = not_col0_mask(width, height);
    let not_col_last = not_col_last_mask(width, height);

    let mut remaining = residual;

    while remaining != 0 {
        let seed_bit = 1u64 << remaining.trailing_zeros();
        let mut component = seed_bit;

        loop {
            let shifted_right = (component << 1) & not_col0;
            let shifted_left = (component >> 1) & not_col_last;
            let shifted_down = if width < 64 { component << width } else { 0 };
            let shifted_up = if width < 64 { component >> width } else { 0 };

            let expanded =
                (component | shifted_right | shifted_left | shifted_down | shifted_up) & remaining;

            if expanded == component {
                break;
            }
            component = expanded;
        }

        let size = component.count_ones() as usize;
        if size < min_size {
            return false;
        }
        if gcd_size > 0 && !size.is_multiple_of(gcd_size) {
            return false;
        }

        remaining &= !component;
    }

    true
}

/// Helper para testar se uma colocação específica de peça deve ser podada por inviabilidade do resíduo.
pub fn prune_placement_by_modular_flood_fill(
    placed: u64,
    piece: u64,
    playable: u64,
    width: usize,
    height: usize,
    min_size: usize,
    gcd_size: usize,
) -> bool {
    if (placed & piece) != 0 || (piece & !playable) != 0 {
        return true;
    }
    let combined = placed | piece;
    let residual = playable & !combined;
    !is_residual_valid(residual, width, height, min_size, gcd_size)
}
