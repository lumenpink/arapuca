//! Rede Feistel de domínio finito com Cycle-Walking para permutação bijetiva (Format-Preserving Encryption).
//!
//! Na arquitetura do Arapuca 2.0 (Seção 5.3), esta rede garante mapeamento 1-para-1
//! sem colisões e com reversibilidade exata entre índices inteiros e chaves de universos.

const DEFAULT_ROUNDS: u8 = 6;

/// Permutador bijetivo de domínio finito baseado em rede Feistel não-linear.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FeistelPermutation {
    domain_size: u64,
    key: u64,
    a: u64,
    b: u64,
    rounds: u8,
}

impl FeistelPermutation {
    /// Constrói um novo permutador bijetivo para um domínio de tamanho `domain_size`.
    pub fn new(domain_size: u64, key: u64) -> Result<Self, &'static str> {
        if domain_size == 0 {
            return Err("Tamanho de domínio não pode ser zero");
        }

        if domain_size == 1 {
            return Ok(Self {
                domain_size: 1,
                key,
                a: 1,
                b: 1,
                rounds: DEFAULT_ROUNDS,
            });
        }

        let a = ((domain_size as f64).sqrt().ceil() as u64).max(2);
        let b = domain_size.div_ceil(a).max(1);

        Ok(Self {
            domain_size,
            key,
            a,
            b,
            rounds: DEFAULT_ROUNDS,
        })
    }

    /// Executa a permutação direta X -> Y em [0, domain_size - 1].
    pub fn permute(&self, x: u64) -> u64 {
        if self.domain_size <= 1 {
            return 0;
        }

        let mut val = x;
        loop {
            val = self.feistel_forward(val);
            if val < self.domain_size {
                return val;
            }
        }
    }

    /// Executa a inversão estrita Y -> X em [0, domain_size - 1].
    pub fn invert(&self, y: u64) -> u64 {
        if self.domain_size <= 1 {
            return 0;
        }

        let mut val = y;
        loop {
            val = self.feistel_backward(val);
            if val < self.domain_size {
                return val;
            }
        }
    }

    fn feistel_forward(&self, x: u64) -> u64 {
        let mut l = x / self.b;
        let mut r = x % self.b;

        for round in 0..self.rounds {
            let f = round_function(r, self.key, round);
            if round.is_multiple_of(2) {
                // Rodada par: L' = R in [0, b-1], R' = (L + F) % a in [0, a-1]
                let new_r = (l.wrapping_add(f)) % self.a;
                l = r;
                r = new_r;
            } else {
                // Rodada ímpar: L' = R in [0, a-1], R' = (L + F) % b in [0, b-1]
                let new_r = (l.wrapping_add(f)) % self.b;
                l = r;
                r = new_r;
            }
        }

        l * self.b + r
    }

    fn feistel_backward(&self, y: u64) -> u64 {
        let mut l = y / self.b;
        let mut r = y % self.b;

        for round in (0..self.rounds).rev() {
            if round.is_multiple_of(2) {
                // Inverso de rodada par
                let prev_r = l;
                let f = round_function(prev_r, self.key, round);
                let f_mod = f % self.a;
                let prev_l = if r >= f_mod {
                    r - f_mod
                } else {
                    self.a - (f_mod - r)
                };
                l = prev_l;
                r = prev_r;
            } else {
                // Inverso de rodada ímpar
                let prev_r = l;
                let f = round_function(prev_r, self.key, round);
                let f_mod = f % self.b;
                let prev_l = if r >= f_mod {
                    r - f_mod
                } else {
                    self.b - (f_mod - r)
                };
                l = prev_l;
                r = prev_r;
            }
        }

        l * self.b + r
    }
}

fn round_function(val: u64, key: u64, round: u8) -> u64 {
    let mut z = val
        .wrapping_add(key)
        .wrapping_add((round as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15));
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}
