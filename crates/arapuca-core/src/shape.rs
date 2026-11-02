//! Formatos geométricos presentes nas casas e nas peças do jogo Cilada.

#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Shape {
    Circle = 0, // Bolinha (B)
    Cross = 1,  // Cruz (C)
    Square = 2, // Quadrado (Q)
}

impl Shape {
    /// Converte a forma para o caractere de representação textual ('b', 'c', 'q').
    pub const fn to_char(self) -> char {
        match self {
            Self::Circle => 'b',
            Self::Cross => 'c',
            Self::Square => 'q',
        }
    }

    /// Retorna o glifo gráfico vazado para exibição destacada no tabuleiro ('◯', '✕', '□').
    pub const fn to_glyph(self) -> char {
        match self {
            Self::Circle => '◯',
            Self::Cross => '✕',
            Self::Square => '□',
        }
    }

    /// Cria uma forma a partir de um caractere ('b', 'c', 'q').
    pub fn from_char(c: char) -> Option<Self> {
        match c.to_ascii_lowercase() {
            'b' => Some(Self::Circle),
            'c' => Some(Self::Cross),
            'q' => Some(Self::Square),
            _ => None,
        }
    }
}
