use arapuca_cad::board_svg::export_male_board_svg;
use arapuca_cad::params::CadParams;
use arapuca_core::can::CanBoard;

#[test]
fn test_export_male_board_svg_valid_structure() {
    let board = CanBoard::official();
    let params = CadParams::default();

    let svg = export_male_board_svg(&board, &params);

    assert!(svg.starts_with("<svg"), "SVG deve iniciar com tag <svg>");
    assert!(
        svg.ends_with("</svg>\n") || svg.ends_with("</svg>"),
        "SVG deve fechar com </svg>"
    );

    // Validação de camadas de fabricação a laser
    assert!(
        svg.contains("stroke=\"#FF0000\""),
        "SVG deve conter camada de corte passante vermelho (#FF0000)"
    );
    assert!(
        svg.contains("stroke=\"#0000FF\""),
        "SVG deve conter camada de gravação/marcação azul (#0000FF)"
    );

    // Validação de dimensões da chapa
    assert!(svg.contains("width=\"180.0mm\""));
    assert!(svg.contains("height=\"120.0mm\""));
}
