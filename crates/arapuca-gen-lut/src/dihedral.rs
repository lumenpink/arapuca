//! Redução diédrica D2 (retângulos) e D4 (quadrados) para determinação de canonicidade de máscaras.

/// Aplica uma bijeção de coordenadas `(r, c) -> (r', c')` a uma máscara de bits `u64` em uma grade W x H.
pub fn transform_mask(
    mask: u64,
    width: usize,
    _height: usize,
    f: impl Fn(usize, usize) -> (usize, usize),
) -> u64 {
    let mut result = 0u64;
    let mut remaining = mask;
    while remaining != 0 {
        let idx = remaining.trailing_zeros() as usize;
        remaining &= remaining - 1;
        let r = idx / width;
        let c = idx % width;
        let (nr, nc) = f(r, c);
        let nidx = nr * width + nc;
        result |= 1u64 << nidx;
    }
    result
}

/// Gera todos os membros únicos da órbita sob o grupo de simetria do grid:
/// D2 (4 elementos) se `width != height`, ou D4 (8 elementos) se `width == height`.
pub fn dihedral_orbit(mask: u64, width: usize, height: usize) -> Vec<u64> {
    let mut orbit = Vec::with_capacity(8);

    // 1. Identidade: (r, c) -> (r, c)
    let m0 = mask;
    if !orbit.contains(&m0) {
        orbit.push(m0);
    }

    // 2. Reflexão horizontal: (r, c) -> (r, W - 1 - c)
    let m_h = transform_mask(mask, width, height, |r, c| (r, width - 1 - c));
    if !orbit.contains(&m_h) {
        orbit.push(m_h);
    }

    // 3. Reflexão vertical: (r, c) -> (H - 1 - r, c)
    let m_v = transform_mask(mask, width, height, |r, c| (height - 1 - r, c));
    if !orbit.contains(&m_v) {
        orbit.push(m_v);
    }

    // 4. Rotação 180° / Reflexão pontual: (r, c) -> (H - 1 - r, W - 1 - c)
    let m_180 = transform_mask(mask, width, height, |r, c| (height - 1 - r, width - 1 - c));
    if !orbit.contains(&m_180) {
        orbit.push(m_180);
    }

    // Se for quadrado (W == H), adiciona rotações 90°, 270° e reflexões diagonais
    if width == height {
        // 90° horário: (r, c) -> (c, W - 1 - r)
        let m_90 = transform_mask(mask, width, height, |r, c| (c, width - 1 - r));
        if !orbit.contains(&m_90) {
            orbit.push(m_90);
        }

        // 270° horário: (r, c) -> (W - 1 - c, r)
        let m_270 = transform_mask(mask, width, height, |r, c| (width - 1 - c, r));
        if !orbit.contains(&m_270) {
            orbit.push(m_270);
        }

        // Diagonal principal: (r, c) -> (c, r)
        let m_diag = transform_mask(mask, width, height, |r, c| (c, r));
        if !orbit.contains(&m_diag) {
            orbit.push(m_diag);
        }

        // Anti-diagonal: (r, c) -> (W - 1 - c, W - 1 - r)
        let m_antidiag = transform_mask(mask, width, height, |r, c| {
            (width - 1 - c, width - 1 - r)
        });
        if !orbit.contains(&m_antidiag) {
            orbit.push(m_antidiag);
        }
    }

    orbit.sort_unstable();
    orbit
}

/// Retorna o representante canônico de menor valor inteiro u64 da órbita.
pub fn canonical_mask(mask: u64, width: usize, height: usize) -> u64 {
    dihedral_orbit(mask, width, height)[0]
}

/// Verifica se a máscara é o representante canônico estrito de menor valor u64 de sua órbita.
pub fn is_canonical_mask(mask: u64, width: usize, height: usize) -> bool {
    canonical_mask(mask, width, height) == mask
}
