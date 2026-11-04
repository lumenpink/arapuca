//! Sistema numérico misto (Mixed-Radix) para endereçamento bijetivo de parâmetros de universos.
//!
//! Na arquitetura do Arapuca 2.0 (Seção 5.3), decompõe o valor Feistel Y
//! no índice de topologia da LUT, semente de símbolos, semente de peças e flags morfológicas.

use serde::{Deserialize, Serialize};

use crate::feistel::FeistelPermutation;

/// Parâmetros fundamentais desempacotados que definem um universo procedural.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct UniverseParams {
    pub topology_index: usize,
    pub symbol_seed: u32,
    pub piece_seed: u32,
    pub filter_flags: u8,
}

/// Codificador/decodificador de sistema numérico misto (Mixed-Radix).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MixedRadixCodec {
    b_topo: usize,
    b_sym: u32,
    b_piece: u32,
    b_filter: u8,
}

impl MixedRadixCodec {
    /// Constrói um novo codec com as bases dimensionais de cada parâmetro.
    pub const fn new(b_topo: usize, b_sym: u32, b_piece: u32, b_filter: u8) -> Self {
        Self {
            b_topo,
            b_sym,
            b_piece,
            b_filter,
        }
    }

    /// Retorna o espaço combinatório total Omega = produto das bases mistas.
    pub const fn omega(&self) -> u64 {
        (self.b_topo as u64)
            * (self.b_sym as u64)
            * (self.b_piece as u64)
            * (self.b_filter as u64)
    }

    /// Codifica os parâmetros em um inteiro escalar Y no intervalo [0, Omega - 1].
    pub fn encode(&self, params: &UniverseParams) -> u64 {
        let topo = (params.topology_index % self.b_topo) as u64;
        let sym = (params.symbol_seed % self.b_sym) as u64;
        let piece = (params.piece_seed % self.b_piece) as u64;
        let filter = (params.filter_flags % self.b_filter) as u64;

        topo + (self.b_topo as u64) * (sym + (self.b_sym as u64) * (piece + (self.b_piece as u64) * filter))
    }

    /// Decompõe um inteiro escalar Y no intervalo [0, Omega - 1] nos parâmetros de universo.
    pub fn decode(&self, mut y: u64) -> UniverseParams {
        let topo = (y % (self.b_topo as u64)) as usize;
        y /= self.b_topo as u64;

        let sym = (y % (self.b_sym as u64)) as u32;
        y /= self.b_sym as u64;

        let piece = (y % (self.b_piece as u64)) as u32;
        y /= self.b_piece as u64;

        let filter = (y % (self.b_filter as u64)) as u8;

        UniverseParams {
            topology_index: topo,
            symbol_seed: sym,
            piece_seed: piece,
            filter_flags: filter,
        }
    }
}

/// Pipeline completo combinando a rede Feistel bijetiva e a decomposição Mixed-Radix.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UniverseCodec {
    mixed: MixedRadixCodec,
    feistel: FeistelPermutation,
}

impl UniverseCodec {
    /// Inicializa o pipeline a partir das bases mistas e de uma chave de dispersão Feistel.
    pub fn new(mixed: MixedRadixCodec, key: u64) -> Result<Self, &'static str> {
        let feistel = FeistelPermutation::new(mixed.omega(), key)?;
        Ok(Self { mixed, feistel })
    }

    /// Tamanho do domínio do universo Omega.
    pub const fn omega(&self) -> u64 {
        self.mixed.omega()
    }

    /// Mapeia deterministicamente um hash de entrada nos parâmetros do universo (X -> Y -> Params).
    pub fn hash_to_params(&self, hash: u64) -> UniverseParams {
        let y = self.feistel.permute(hash % self.omega());
        self.mixed.decode(y)
    }

    /// Inverte os parâmetros do universo de volta ao seu hash canônico original (Params -> Y -> X).
    pub fn params_to_hash(&self, params: &UniverseParams) -> u64 {
        let y = self.mixed.encode(params);
        self.feistel.invert(y)
    }
}
