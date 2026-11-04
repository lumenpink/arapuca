//! Filtros morfológicos e classificação algébrica por grupo de simetria puntual.
//!
//! Na especificação do Arapuca 2.0 (Seção 4.1), o genoma expõe três filtros:
//! - `exclude_straight`: remove formas de dimensão 1 x s para s >= 3 (preserva dominós).
//! - `exclude_isotropic`: remove formas com simetria completa D4 (O4, X5).
//! - `strict_chiral`: remove formas aquirais com simetria de reflexão, retendo apenas peças quirais.

use serde::{Deserialize, Serialize};

/// Filtros morfológicos configuráveis para geração ou seleção de poliminós.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct SymmetryFilters {
    /// Remove formas 1 x s para s >= 3.
    pub exclude_straight: bool,
    /// Remove formas invariantes sob todo o grupo D4 (ex: quadrado 2x2 O4).
    pub exclude_isotropic: bool,
    /// Exige estritamente quiralidade 2D (formas sem plano de simetria reflexiva).
    pub strict_chiral: bool,
}

impl SymmetryFilters {
    /// Nenhum filtro ativado (permite qualquer morfologia válida).
    pub const fn none() -> Self {
        Self {
            exclude_straight: false,
            exclude_isotropic: false,
            strict_chiral: false,
        }
    }

    /// Cria um novo conjunto de filtros de simetria.
    pub const fn new(exclude_straight: bool, exclude_isotropic: bool, strict_chiral: bool) -> Self {
        Self {
            exclude_straight,
            exclude_isotropic,
            strict_chiral,
        }
    }

    /// Avalia se as coordenadas do poliminó satisfazem os critérios morfológicos ativos.
    pub fn allows(&self, coords: &[(i8, i8)]) -> bool {
        if self.exclude_straight && is_straight(coords) {
            return false;
        }
        if self.exclude_isotropic && is_isotropic(coords) {
            return false;
        }
        if self.strict_chiral && !is_chiral(coords) {
            return false;
        }
        true
    }
}

/// Normaliza um conjunto de coordenadas para que min(r) = 0 e min(c) = 0 e ordena as células.
pub fn normalize_coords(coords: &[(i8, i8)]) -> Vec<(i8, i8)> {
    if coords.is_empty() {
        return Vec::new();
    }
    let min_r = coords.iter().map(|(r, _)| *r).min().unwrap();
    let min_c = coords.iter().map(|(_, c)| *c).min().unwrap();
    let mut normalized: Vec<(i8, i8)> = coords
        .iter()
        .map(|&(r, c)| (r - min_r, c - min_c))
        .collect();
    normalized.sort_unstable();
    normalized
}

/// Rotaciona um conjunto de coordenadas por k passos de 90 graus no sentido horário.
pub fn rotate_coords(coords: &[(i8, i8)], steps: usize) -> Vec<(i8, i8)> {
    let rotated: Vec<(i8, i8)> = coords
        .iter()
        .map(|&(r, c)| match steps % 4 {
            0 => (r, c),
            1 => (c, -r),
            2 => (-r, -c),
            3 => (-c, r),
            _ => unreachable!(),
        })
        .collect();
    normalize_coords(&rotated)
}

/// Reflete um conjunto de coordenadas no eixo Y: (r, c) -> (r, -c).
pub fn reflect_coords(coords: &[(i8, i8)]) -> Vec<(i8, i8)> {
    let reflected: Vec<(i8, i8)> = coords.iter().map(|&(r, c)| (r, -c)).collect();
    normalize_coords(&reflected)
}

/// Gera as rotações planas únicas SO(2) do poliminó.
pub fn distinct_planar_rotations(coords: &[(i8, i8)]) -> Vec<Vec<(i8, i8)>> {
    let mut rotations = Vec::with_capacity(4);
    for step in 0..4 {
        let rot = rotate_coords(coords, step);
        if !rotations.contains(&rot) {
            rotations.push(rot);
        }
    }
    rotations
}

/// Identifica se o poliminó é uma linha reta 1 x s para s >= 3 (preserva dominós s = 2).
pub fn is_straight(coords: &[(i8, i8)]) -> bool {
    if coords.len() < 3 {
        return false;
    }
    let norm = normalize_coords(coords);
    let max_r = norm.iter().map(|(r, _)| *r).max().unwrap_or(0);
    let max_c = norm.iter().map(|(_, c)| *c).max().unwrap_or(0);
    max_r == 0 || max_c == 0
}

/// Identifica se o poliminó possui simetria diédrica total D4 (ex: quadrado 2x2 O4).
pub fn is_isotropic(coords: &[(i8, i8)]) -> bool {
    let rots = distinct_planar_rotations(coords);
    if rots.len() != 1 {
        return false;
    }
    let reflected = reflect_coords(coords);
    rots[0] == reflected
}

/// Identifica se o poliminó é estritamente quiral (sua reflexão não é congruente a nenhuma rotação plana).
pub fn is_chiral(coords: &[(i8, i8)]) -> bool {
    let rots = distinct_planar_rotations(coords);
    let reflected = reflect_coords(coords);
    !rots.contains(&reflected)
}

/// Identifica se o poliminó é aquiral (possui pelo menos um eixo de reflexão no plano).
pub fn is_achiral(coords: &[(i8, i8)]) -> bool {
    !is_chiral(coords)
}
