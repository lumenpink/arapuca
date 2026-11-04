//! Parâmetros dimensionais e tolerâncias canônicas de manufatura digital.

/// Parâmetros dimensionais de manufatura CAD (Laser 2D e Impressão 3D FDM).
///
/// Define a geometria canônica de 20 mm por célula e compensações de corte passante.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CadParams {
    /// Passo da grade ($P_{\text{cell}}$) em milímetros (padrão 20.0 mm).
    pub cell_pitch: f64,
    /// Folga externa entre peças adjacentes em mm (padrão 0.20 mm por borda).
    pub piece_clearance: f64,
    /// Raio inscrito máximo do símbolo tátil em mm (padrão 6.5 mm).
    pub symbol_radius: f64,
    /// Espessura da chapa de material em mm (padrão 3.0 mm).
    pub sheet_thickness: f64,
    /// Compensação de corte a laser (kerf) em mm (padrão 0.15 mm).
    pub kerf: f64,
    /// Folga radial de encaixe pino-cavidade para impressão FDM em mm (padrão 0.20 mm).
    pub fdm_radial_tolerance: f64,
}

impl Default for CadParams {
    fn default() -> Self {
        Self {
            cell_pitch: 20.0,
            piece_clearance: 0.20,
            symbol_radius: 6.5,
            sheet_thickness: 3.0,
            kerf: 0.15,
            fdm_radial_tolerance: 0.20,
        }
    }
}
