//! Tabela estática de topologias pré-compiladas (Rainbow Table) do Arapuca 2.0.
//!
//! Fornece acesso indexado em O(1) diretamente na `.rodata` sem alocações
//! dinâmicas no heap, garantindo compatibilidade estrita com ambientes `no_std`.

use core::fmt;

/// Bytes brutos embarcados da Rainbow Table de topologias (`.rodata`).
pub const EMBEDDED_LUT_BYTES: &[u8] = include_bytes!("../../../data/arapuca_lut.bin");

const MAGIC: &[u8; 4] = b"ALUT";
const CURRENT_VERSION: u16 = 1;
const HEADER_SIZE: usize = 12; // 4 (magic) + 2 (version) + 2 (flags) + 4 (count)

/// Erros de decodificação da tabela binária de topologias.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LutError {
    /// Magic bytes divergentes de `ALUT`.
    InvalidMagic,
    /// Versão de formato binário não suportada.
    UnsupportedVersion,
    /// Fim prematuro de dados (arquivo truncado).
    UnexpectedEof,
}

impl fmt::Display for LutError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidMagic => write!(f, "Magic bytes inválidos (esperado b'ALUT')"),
            Self::UnsupportedVersion => write!(f, "Versão de LUT não suportada"),
            Self::UnexpectedEof => write!(f, "Tamanho binário truncado"),
        }
    }
}

impl std::error::Error for LutError {}

/// Tabela de consulta (LUT) de máscaras de obstáculos com acesso em O(1) sobre fatia de bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TopologyLut<'a> {
    bytes: &'a [u8],
    count: usize,
}

impl<'a> TopologyLut<'a> {
    /// Analisa e valida o cabeçalho binário da LUT a partir de uma fatia de bytes contígua.
    pub fn parse(bytes: &'a [u8]) -> Result<Self, LutError> {
        if bytes.len() < HEADER_SIZE {
            return Err(LutError::UnexpectedEof);
        }

        if &bytes[0..4] != MAGIC {
            return Err(LutError::InvalidMagic);
        }

        let version = u16::from_le_bytes([bytes[4], bytes[5]]);
        if version != CURRENT_VERSION {
            return Err(LutError::UnsupportedVersion);
        }

        let count = u32::from_le_bytes([bytes[8], bytes[9], bytes[10], bytes[11]]) as usize;
        let expected_total_len = HEADER_SIZE + count * 8;
        if bytes.len() < expected_total_len {
            return Err(LutError::UnexpectedEof);
        }

        Ok(Self { bytes, count })
    }

    /// Retorna a quantidade total de topologias registradas na tabela.
    pub const fn len(&self) -> usize {
        self.count
    }

    /// Verifica se a tabela não possui entradas.
    pub const fn is_empty(&self) -> bool {
        self.count == 0
    }

    /// Recupera a máscara de obstáculos de 64 bits no índice especificado em O(1).
    pub fn get(&self, index: usize) -> Option<u64> {
        if index >= self.count {
            return None;
        }
        let offset = HEADER_SIZE + index * 8;
        let chunk = &self.bytes[offset..offset + 8];
        let bytes: [u8; 8] = chunk.try_into().ok()?;
        Some(u64::from_le_bytes(bytes))
    }
}

/// Serializa um vetor de máscaras canônicas no formato binário canônico `ALUT`.
pub fn serialize_lut_binary(masks: &[u64]) -> Vec<u8> {
    let mut out = Vec::with_capacity(HEADER_SIZE + masks.len() * 8);
    out.extend_from_slice(MAGIC);
    out.extend_from_slice(&CURRENT_VERSION.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes()); // flags
    out.extend_from_slice(&(masks.len() as u32).to_le_bytes());

    for &mask in masks {
        out.extend_from_slice(&mask.to_le_bytes());
    }

    out
}
