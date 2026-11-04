//! Crate para engenharia de manufatura digital (CAD, SVG, DXF, STL) do Arapuca 2.0.
//!
//! Implementa arquitetura de Inversão Macho-Fêmea com Laminação Dupla-Placa,
//! geração de paths vetoriais $D_4$ e parametrização de tolerâncias.

pub mod board_svg;
pub mod dxf;
pub mod params;
pub mod stl;
pub mod symbol_path;

pub use board_svg::export_male_board_svg;
pub use dxf::{PieceFaceSide, export_piece_lamina_dxf, get_tetromino_coords};
pub use params::CadParams;
pub use stl::{Point3D, StlMesh, Triangle, generate_tactile_pin_stl};
pub use symbol_path::render_symbol_svg_path;
