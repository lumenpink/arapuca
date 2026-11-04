use arapuca_cad::params::CadParams;
use arapuca_cad::symbol_path::render_symbol_svg_path;
use arapuca_core::symbol::Symbol;

#[test]
fn test_cad_params_defaults() {
    let params = CadParams::default();
    assert_eq!(params.cell_pitch, 20.0);
    assert_eq!(params.piece_clearance, 0.20);
    assert_eq!(params.symbol_radius, 6.5);
    assert_eq!(params.sheet_thickness, 3.0);
    assert_eq!(params.kerf, 0.15);
}

#[test]
fn test_render_symbol_svg_paths_closed_and_non_empty() {
    let symbols = [Symbol::E, Symbol::T, Symbol::C, Symbol::L];

    for sym in symbols {
        let path = render_symbol_svg_path(sym, 10.0, 10.0, 6.5);
        assert!(!path.is_empty(), "Path SVG não pode ser vazio");
        assert!(
            path.starts_with('M'),
            "Path deve iniciar com comando MoveTo (M)"
        );
        assert!(
            path.ends_with('Z') || path.ends_with("Z\""),
            "Path deve ser fechado com comando ClosePath (Z)"
        );
    }
}
