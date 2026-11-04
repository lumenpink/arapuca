# Spec: Atualizar Comandos Solve, Scan, Inspect e Catalog para os Três Namespaces

- **Ticket:** #43
- **Status:** Em Especificação
- **Autor:** Antigravity / GOST DD-TDD

---

## 1. Contexto e Motivação

O motor Arapuca 2.0 unifica a inspeção, resolução, consulta de catálogo e exportação CAD através dos três namespaces de largura fixa (`VIN`, `CAN`, `GEN`):
- `VIN`: Catálogo histórico com 508 quebra-cabeças reclassificados por $S_M$.
- `CAN`: Topologia oficial $8 \times 5$, acervo de 20 tetraminós e atalho diário `CAN#DAY`.
- `GEN`: Multiverso procedural com amostragem de Monte Carlo.

Na crate `arapuca-wasm`, este ticket integra a exportação CAD (SVG, DXF e STL) e a consulta instantânea ao catálogo dos 3 namespaces.

## 2. Requisitos Técnicos

1. **Bindings WASM de Exportação CAD:**
   - `export_board_svg_wasm() -> String`: Exporta o tabuleiro canônico oficial em SVG com camadas de corte e gravação.
   - `export_piece_dxf_wasm(piece_id: &str, is_face_b: bool) -> Result<String, String>`: Exporta a lâmina (A ou B) de uma das 20 peças em DXF.
   - `export_pin_stl_wasm(symbol_char: char) -> Result<String, String>`: Exporta o pino tátil 3D correspondente ('E', 'T', 'C', 'L') em STL.
2. **Consulta Unificada de Catálogo:**
   - `get_catalog_entry_wasm(identifier: &str) -> Result<String, String>`:
     Retorna JSON com os dados e métricas do problema no namespace especificado.
