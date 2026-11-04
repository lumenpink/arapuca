//! Definições de símbolos táteis com simetria puntual D4 e contagem vetorial.
//!
//! Na especificação do Arapuca 2.0, os símbolos são polígonos simplesmente
//! conexos invariantes sob o grupo diédrico D4 (rotações ortogonais e reflexões axiais):
//! - `E` (Estrela de 4 pontas em 45°)
//! - `T` (Trevo de 4 folhas ortogonal)
//! - `C` (Círculo maciço)
//! - `L` (Losango / Quadrado reto para K_sym = 4)

use core::iter::Sum;
use core::ops::{Add, AddAssign, Sub};
use serde::{Deserialize, Serialize};

use crate::shape::Shape;

/// Símbolo tátil com simetria puntual ortogonal D4.
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Symbol {
    /// Estrela de 4 pontas com vértices agudos orientados nas diagonais (45°).
    Star = 0,
    /// Trevo de 4 folhas com lóbulos convexos orientados nos eixos ortogonais (0°/90°).
    Clover = 1,
    /// Círculo maciço de curvatura constante.
    Circle = 2,
    /// Losango ou quadrado reto (reservado para genomas com K_sym = 4).
    Diamond = 3,
}

impl Symbol {
    /// Alias para a Estrela (E).
    pub const E: Self = Self::Star;
    /// Alias para o Trevo (T).
    pub const T: Self = Self::Clover;
    /// Alias para o Círculo (C).
    pub const C: Self = Self::Circle;
    /// Alias para o Losango (L).
    pub const L: Self = Self::Diamond;

    /// Converte o símbolo para o caractere alfabético canônico maiúsculo ('E', 'T', 'C', 'L').
    pub const fn to_char(self) -> char {
        match self {
            Self::Star => 'E',
            Self::Clover => 'T',
            Self::Circle => 'C',
            Self::Diamond => 'L',
        }
    }

    /// Retorna o glifo gráfico de alta legibilidade para exibição rica em terminal.
    pub const fn to_glyph(self) -> char {
        match self {
            Self::Star => '✦',
            Self::Clover => '✤',
            Self::Circle => '●',
            Self::Diamond => '◆',
        }
    }

    /// Invariante morfológico do Arapuca 2.0: todo símbolo canônico possui simetria D4 completa.
    pub const fn has_d4_symmetry(self) -> bool {
        true
    }

    /// Identifica o símbolo a partir de caracteres canônicos maiúsculos ou minúsculos.
    pub fn from_char(c: char) -> Option<Self> {
        match c.to_ascii_uppercase() {
            'E' => Some(Self::Star),
            'T' => Some(Self::Clover),
            'C' => Some(Self::Circle),
            'L' => Some(Self::Diamond),
            _ => None,
        }
    }

    /// Reconhece símbolos legados do catálogo Cilada histórico ('b', 'c', 'q').
    pub fn from_legacy_char(c: char) -> Option<Self> {
        match c.to_ascii_lowercase() {
            'b' => Some(Self::Circle),
            'c' => Some(Self::Clover),
            'q' => Some(Self::Diamond),
            _ => None,
        }
    }

    /// Converte a partir do enum legado `Shape`.
    pub fn from_shape(shape: Shape) -> Self {
        match shape {
            Shape::Circle => Self::Circle,
            Shape::Cross => Self::Clover,
            Shape::Square => Self::Diamond,
        }
    }

    /// Mapeia para o tipo de compatibilidade legado `Shape` se possível.
    pub fn to_shape(self) -> Option<Shape> {
        match self {
            Self::Circle => Some(Shape::Circle),
            Self::Clover => Some(Shape::Cross),
            Self::Diamond => Some(Shape::Square),
            Self::Star => None,
        }
    }
}

/// Vetor de contagem de símbolos [n_E, n_T, n_C, n_L] para checagem rápida de paridade e conservação.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct SymbolCounts {
    pub star: u8,
    pub clover: u8,
    pub circle: u8,
    pub diamond: u8,
}

impl SymbolCounts {
    /// Cria um novo vetor de contagem com os valores especificados.
    pub const fn new(star: u8, clover: u8, circle: u8, diamond: u8) -> Self {
        Self {
            star,
            clover,
            circle,
            diamond,
        }
    }

    /// Constrói o vetor acumulando uma sequência iterável de símbolos.
    pub fn from_symbols<I>(symbols: I) -> Self
    where
        I: IntoIterator<Item = Symbol>,
    {
        let mut counts = Self::default();
        for s in symbols {
            match s {
                Symbol::Star => counts.star = counts.star.saturating_add(1),
                Symbol::Clover => counts.clover = counts.clover.saturating_add(1),
                Symbol::Circle => counts.circle = counts.circle.saturating_add(1),
                Symbol::Diamond => counts.diamond = counts.diamond.saturating_add(1),
            }
        }
        counts
    }

    /// Retorna o número total de células representadas pelo vetor.
    pub const fn total(&self) -> usize {
        self.star as usize + self.clover as usize + self.circle as usize + self.diamond as usize
    }

    /// Verifica se a contagem iguala exatamente a do tabuleiro alvo (conservação estrita).
    pub fn matches(&self, target: &Self) -> bool {
        self == target
    }

    /// Verifica se este vetor possui capacidade suficiente para cobrir os símbolos requisitados.
    pub fn can_satisfy(&self, target: &Self) -> bool {
        self.star >= target.star
            && self.clover >= target.clover
            && self.circle >= target.circle
            && self.diamond >= target.diamond
    }
}

impl Add for SymbolCounts {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        Self {
            star: self.star.saturating_add(rhs.star),
            clover: self.clover.saturating_add(rhs.clover),
            circle: self.circle.saturating_add(rhs.circle),
            diamond: self.diamond.saturating_add(rhs.diamond),
        }
    }
}

impl AddAssign for SymbolCounts {
    fn add_assign(&mut self, rhs: Self) {
        *self = *self + rhs;
    }
}

impl Sub for SymbolCounts {
    type Output = Option<Self>;

    fn sub(self, rhs: Self) -> Self::Output {
        if self.can_satisfy(&rhs) {
            Some(Self {
                star: self.star - rhs.star,
                clover: self.clover - rhs.clover,
                circle: self.circle - rhs.circle,
                diamond: self.diamond - rhs.diamond,
            })
        } else {
            None
        }
    }
}

impl Sum for SymbolCounts {
    fn sum<I: Iterator<Item = Self>>(iter: I) -> Self {
        iter.fold(Self::default(), |acc, item| acc + item)
    }
}
