//! Biblioteca de geração e mineração combinatória para o Arapuca 2.0.

pub mod dihedral;

/// Gera todas as combinações de `k` bits ativos em um universo de `n` bits em ordem lexicográfica.
pub fn comb_bits(n: u32, k: u32) -> Vec<u64> {
    if k == 0 {
        return vec![0];
    }
    if k > n || n > 64 {
        return Vec::new();
    }
    let mut results = Vec::new();
    let mut current = (1u64 << k) - 1;
    let limit = if n == 64 { !0u64 } else { 1u64 << n };

    while current < limit {
        results.push(current);
        // Gosper's hack para próximo bitset com k bits
        let c = current & (!current + 1);
        let r = current + c;
        if r == 0 || c == 0 {
            break;
        }
        current = (((r ^ current) >> 2) / c) | r;
    }

    results
}
