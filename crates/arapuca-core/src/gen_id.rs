//! Parser e gerador de identificadores do multiverso procedural `GEN-[CLASSE]-[HASH]#[ID]`.
//!
//! Exemplo canônico: `GEN-S-7F2A#042`.

use core::fmt;
use core::str::FromStr;

use crate::metrics::GenomeClass;

/// Erros de sintaxe ou estrutura durante o parsing de um ID do multiverso GEN.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GenParseError {
    InvalidPrefix,
    InvalidClass,
    InvalidHash,
    MissingHashSeparator,
    InvalidPuzzleId,
}

/// Identificador estruturado de um quebra-cabeça no multiverso procedural GEN.
///
/// Endereça bijetivamente universos exploratórios a partir de classe, hash e ID sequencial.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct GenIdentifier {
    /// Classe de hostilidade do universo derivada de Monte Carlo (A, B, C, S).
    pub class: GenomeClass,
    /// Hash de 16 bits dos parâmetros e topologia do universo.
    pub hash: u16,
    /// Identificador sequencial do quebra-cabeça dentro deste universo.
    pub puzzle_id: usize,
}

impl fmt::Display for GenIdentifier {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "GEN-{}-{:04X}#{:03}",
            self.class.as_char(),
            self.hash,
            self.puzzle_id
        )
    }
}

impl FromStr for GenIdentifier {
    type Err = GenParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let remainder = s.strip_prefix("GEN-").ok_or(GenParseError::InvalidPrefix)?;

        let (universe_part, puzzle_part) = remainder
            .split_once('#')
            .ok_or(GenParseError::MissingHashSeparator)?;

        let (class_part, hash_part) = universe_part
            .split_once('-')
            .ok_or(GenParseError::InvalidClass)?;

        if class_part.len() != 1 {
            return Err(GenParseError::InvalidClass);
        }

        let class_char = class_part
            .chars()
            .next()
            .ok_or(GenParseError::InvalidClass)?;
        let class = GenomeClass::from_char(class_char).ok_or(GenParseError::InvalidClass)?;

        if hash_part.is_empty() {
            return Err(GenParseError::InvalidHash);
        }

        let hash = u16::from_str_radix(hash_part, 16).map_err(|_| GenParseError::InvalidHash)?;

        let puzzle_id: usize = puzzle_part
            .parse()
            .map_err(|_| GenParseError::InvalidPuzzleId)?;

        if puzzle_id == 0 {
            return Err(GenParseError::InvalidPuzzleId);
        }

        Ok(Self {
            class,
            hash,
            puzzle_id,
        })
    }
}

/// Helper para converter string de identificador GEN em `GenIdentifier`.
pub fn parse_gen_id(s: &str) -> Result<GenIdentifier, GenParseError> {
    s.parse()
}

/// Helper para formatar parâmetros do multiverso em string canônica `GEN-[CLASSE]-[HASH]#[ID]`.
pub fn generate_gen_id(class: GenomeClass, hash: u16, puzzle_id: usize) -> String {
    GenIdentifier {
        class,
        hash,
        puzzle_id,
    }
    .to_string()
}
