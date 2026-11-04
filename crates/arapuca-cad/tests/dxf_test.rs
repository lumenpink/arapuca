use arapuca_cad::dxf::{PieceFaceSide, export_piece_lamina_dxf};
use arapuca_cad::params::CadParams;
use arapuca_core::can::CAN_PIECES;

#[test]
fn test_export_piece_lamina_dxf_valid_syntax() {
    let piece = &CAN_PIECES[0]; // L01
    let params = CadParams::default();

    let dxf_a = export_piece_lamina_dxf(piece, PieceFaceSide::FaceA, &params);
    let dxf_b = export_piece_lamina_dxf(piece, PieceFaceSide::FaceB, &params);

    for dxf in [&dxf_a, &dxf_b] {
        // Validação das seções canônicas de DXF
        assert!(
            dxf.contains("SECTION\n  2\nHEADER"),
            "DXF deve conter seção HEADER"
        );
        assert!(
            dxf.contains("SECTION\n  2\nTABLES"),
            "DXF deve conter seção TABLES"
        );
        assert!(
            dxf.contains("SECTION\n  2\nENTITIES"),
            "DXF deve conter seção ENTITIES"
        );
        assert!(
            dxf.ends_with("0\nEOF\n") || dxf.ends_with("0\nEOF"),
            "DXF deve finalizar com 0\\nEOF"
        );

        // Camadas canônicas de fabricação
        assert!(dxf.contains("CUT"), "DXF deve conter camada CUT");
        assert!(dxf.contains("ENGRAVE"), "DXF deve conter camada ENGRAVE");
    }

    // Identificadores de lâmina gravados
    assert!(dxf_a.contains("L01-A"));
    assert!(dxf_b.contains("L01-B"));
}
