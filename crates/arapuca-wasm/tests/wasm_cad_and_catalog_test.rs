use arapuca_wasm::{
    export_board_svg_wasm, export_piece_dxf_wasm, export_pin_stl_wasm, get_catalog_entry_wasm,
};

#[test]
fn test_wasm_cad_exports() {
    // Tabuleiro SVG
    let svg = export_board_svg_wasm();
    assert!(svg.starts_with("<svg"));
    assert!(svg.contains("stroke=\"#FF0000\""));

    // Lâmina DXF
    let dxf = export_piece_dxf_wasm("L01", false).expect("L01-A DXF");
    assert!(dxf.contains("L01-A"));
    assert!(dxf.contains("CUT"));

    // Pino STL
    let stl = export_pin_stl_wasm('E').expect("Pino Estrela STL");
    assert!(stl.starts_with("solid "));
    assert!(stl.contains("facet normal"));
}

#[test]
fn test_wasm_catalog_entry_lookup() {
    let entry_json = get_catalog_entry_wasm("VIN#001").expect("VIN#001 deve existir");
    assert!(entry_json.contains("\"id\":1") || entry_json.contains("\"id\": 1"));
    assert!(entry_json.contains("VIN#001"));
}
