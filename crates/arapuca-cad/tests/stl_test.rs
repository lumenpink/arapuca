use arapuca_cad::params::CadParams;
use arapuca_cad::stl::generate_tactile_pin_stl;
use arapuca_core::symbol::Symbol;

#[test]
fn test_generate_tactile_pin_stl_syntax_and_bounds() {
    let params = CadParams::default();

    for sym in [Symbol::E, Symbol::T, Symbol::C, Symbol::L] {
        let mesh = generate_tactile_pin_stl(sym, &params);

        assert!(
            !mesh.triangles.is_empty(),
            "Malha 3D deve conter triângulos"
        );

        let stl_str = mesh.to_ascii_stl();
        assert!(
            stl_str.starts_with("solid "),
            "STL deve iniciar com 'solid '"
        );
        assert!(stl_str.contains("facet normal"), "STL deve conter facetas");
        assert!(stl_str.contains("outer loop"), "STL deve conter outer loop");
        assert!(stl_str.contains("vertex "), "STL deve conter vértices");
        assert!(
            stl_str.ends_with(&format!("endsolid {}\n", mesh.name))
                || stl_str.ends_with(&format!("endsolid {}", mesh.name))
        );

        // Verificação de altura máxima no eixo Z (espessura da chapa)
        for tri in &mesh.triangles {
            for v in [&tri.v1, &tri.v2, &tri.v3] {
                assert!(v.z >= 0.0 && v.z <= params.sheet_thickness + 0.001);
            }
        }
    }
}
