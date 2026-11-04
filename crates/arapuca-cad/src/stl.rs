//! Gerador de malhas sólidas 3D em formato STL (ASCII) para manufatura FDM.

use crate::params::CadParams;
use arapuca_core::symbol::Symbol;
use std::f64::consts::PI;

/// Ponto no espaço euclidiano tridimensional (x, y, z).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Point3D {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

impl Point3D {
    pub const fn new(x: f64, y: f64, z: f64) -> Self {
        Self { x, y, z }
    }
}

/// Triângulo 3D orientado com vetor normal unitário.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Triangle {
    pub normal: Point3D,
    pub v1: Point3D,
    pub v2: Point3D,
    pub v3: Point3D,
}

impl Triangle {
    /// Constrói um triângulo e calcula o vetor normal pelo produto vetorial (regra da mão direita).
    pub fn new(v1: Point3D, v2: Point3D, v3: Point3D) -> Self {
        let ux = v2.x - v1.x;
        let uy = v2.y - v1.y;
        let uz = v2.z - v1.z;

        let vx = v3.x - v1.x;
        let vy = v3.y - v1.y;
        let vz = v3.z - v1.z;

        let nx = uy * vz - uz * vy;
        let ny = uz * vx - ux * vz;
        let nz = ux * vy - uy * vx;

        let len = (nx * nx + ny * ny + nz * nz).sqrt();
        let normal = if len > 1e-9 {
            Point3D::new(nx / len, ny / len, nz / len)
        } else {
            Point3D::new(0.0, 0.0, 1.0)
        };

        Self { normal, v1, v2, v3 }
    }
}

/// Malha tridimensional composta por triângulos (STL Mesh).
#[derive(Clone, Debug, PartialEq)]
pub struct StlMesh {
    pub name: String,
    pub triangles: Vec<Triangle>,
}

impl StlMesh {
    /// Serializa a malha para a representação textual canônica do formato ASCII STL.
    pub fn to_ascii_stl(&self) -> String {
        let mut out = String::with_capacity(self.triangles.len() * 128 + 64);
        out.push_str(&format!("solid {}\n", self.name));

        for tri in &self.triangles {
            out.push_str(&format!(
                "  facet normal {:.6} {:.6} {:.6}\n    outer loop\n      vertex {:.6} {:.6} {:.6}\n      vertex {:.6} {:.6} {:.6}\n      vertex {:.6} {:.6} {:.6}\n    endloop\n  endfacet\n",
                tri.normal.x, tri.normal.y, tri.normal.z,
                tri.v1.x, tri.v1.y, tri.v1.z,
                tri.v2.x, tri.v2.y, tri.v2.z,
                tri.v3.x, tri.v3.y, tri.v3.z,
            ));
        }

        out.push_str(&format!("endsolid {}\n", self.name));
        out
    }
}

/// Obtém os pontos do contorno 2D do símbolo para extrusão tridimensional.
fn get_symbol_contour_2d(symbol: Symbol, radius: f64) -> Vec<(f64, f64)> {
    match symbol {
        Symbol::Star => {
            let r_inner = radius * 0.382;
            let mut pts = Vec::with_capacity(8);
            for i in 0..8 {
                let angle = (i as f64) * PI / 4.0 + (PI / 4.0);
                let r = if i % 2 == 0 { radius } else { r_inner };
                pts.push((r * angle.cos(), r * angle.sin()));
            }
            pts
        }
        Symbol::Clover => {
            let r_inner = radius * 0.42;
            let mut pts = Vec::with_capacity(16);
            for i in 0..16 {
                let angle = (i as f64) * 2.0 * PI / 16.0;
                let factor = (4.0 * angle).cos();
                let r = r_inner + (radius - r_inner) * (0.5 + 0.5 * factor);
                pts.push((r * angle.cos(), r * angle.sin()));
            }
            pts
        }
        Symbol::Circle => {
            let mut pts = Vec::with_capacity(16);
            for i in 0..16 {
                let angle = (i as f64) * 2.0 * PI / 16.0;
                pts.push((radius * angle.cos(), radius * angle.sin()));
            }
            pts
        }
        Symbol::Diamond => vec![(0.0, -radius), (radius, 0.0), (0.0, radius), (-radius, 0.0)],
    }
}

/// Altura padrão do chanfro superior de alívio de encaixe em mm.
pub const DEFAULT_PIN_CHAMFER_MM: f64 = 0.6;

/// Gera a malha 3D de um pino tátil elevado com chanfro superior de acoplamento vertical.
pub fn generate_tactile_pin_stl(symbol: Symbol, params: &CadParams) -> StlMesh {
    let r = params.symbol_radius;
    let height = params.sheet_thickness;
    let chamfer = 0.6;
    let r_top = (r - chamfer).max(0.5);
    let z_chamfer = (height - chamfer).max(0.0);

    let base_pts = get_symbol_contour_2d(symbol, r);
    let top_pts = get_symbol_contour_2d(symbol, r_top);
    let n = base_pts.len();

    let mut triangles = Vec::with_capacity(n * 6);

    let center_bottom = Point3D::new(0.0, 0.0, 0.0);
    let center_top = Point3D::new(0.0, 0.0, height);

    for i in 0..n {
        let next = (i + 1) % n;

        // Vértices da base (z = 0)
        let b1 = Point3D::new(base_pts[i].0, base_pts[i].1, 0.0);
        let b2 = Point3D::new(base_pts[next].0, base_pts[next].1, 0.0);

        // Vértices do início do chanfro (z = z_chamfer)
        let c1 = Point3D::new(base_pts[i].0, base_pts[i].1, z_chamfer);
        let c2 = Point3D::new(base_pts[next].0, base_pts[next].1, z_chamfer);

        // Vértices do topo chanfrado (z = height)
        let t1 = Point3D::new(top_pts[i].0, top_pts[i].1, height);
        let t2 = Point3D::new(top_pts[next].0, top_pts[next].1, height);

        // Tampa inferior (z = 0) - voltada para baixo
        triangles.push(Triangle::new(center_bottom, b2, b1));

        // Paredes verticais (z = 0 a z_chamfer)
        triangles.push(Triangle::new(b1, b2, c2));
        triangles.push(Triangle::new(b1, c2, c1));

        // Chanfro superior (z = z_chamfer a height)
        triangles.push(Triangle::new(c1, c2, t2));
        triangles.push(Triangle::new(c1, t2, t1));

        // Tampa superior (z = height) - voltada para cima
        triangles.push(Triangle::new(center_top, t1, t2));
    }

    let name = format!("pin_{:?}", symbol);
    StlMesh { name, triangles }
}
