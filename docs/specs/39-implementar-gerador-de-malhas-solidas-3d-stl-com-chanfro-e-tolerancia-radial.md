# Spec: Implementar Gerador de Malhas Sólidas 3D STL com Chanfro e Tolerância Radial

- **Ticket:** #39
- **Status:** Em Especificação
- **Autor:** Antigravity / GOST DD-TDD

---

## 1. Contexto e Motivação

Conforme a Seção 8 de `SPEC.md`, a impressão 3D FDM sem suportes exige malhas tridimensionais (formato STL) com parametrização de chanfros de alívio e folgas de acoplamento vertical:
- Tolerância radial pino-cavidade: $+0,20\text{ mm}$ radial na cavidade.
- Chanfro de entrada: $0,6\text{ mm} \times 45^\circ$ na base inferior da peça ou topo do pino para facilitar o encaixe vertical às cegas.
- Formato STL ASCII exportável e compatível com fatiadores (PrusaSlicer, Cura, Bambu Studio).

## 2. Requisitos Técnicos

1. **Estruturas de Dados 3D:**
   - `Point3D { x: f64, y: f64, z: f64 }`
   - `Triangle { normal: Point3D, v1: Point3D, v2: Point3D, v3: Point3D }`
   - `StlMesh { name: String, triangles: Vec<Triangle> }`
2. **Serializador ASCII STL:**
   - `to_ascii_stl(&self) -> String`
   - Emite blocos `solid <name> ... facet normal ... endfacet ... endsolid <name>`.
3. **Gerador Paramétrico de Pino 3D com Chanfro:**
   - `generate_tactile_pin_stl(symbol: Symbol, params: &CadParams) -> StlMesh`
   - Aplica extrusão vertical na altura `sheet_thickness` ($3,0\text{ mm}$) e chanfro de $0,6\text{ mm}$ no topo.
