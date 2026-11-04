# Spec: Implementar Exportador 2D DXF com Camadas de Corte Passante e Gravação

- **Ticket:** #38
- **Status:** Em Especificação
- **Autor:** Antigravity / GOST DD-TDD

---

## 1. Contexto e Motivação

Além do formato SVG para corte a laser web e CNC amadora, sistemas industriais de corte a laser e fresadoras CNC utilizam o formato **DXF (Drawing Exchange Format)**.
Este ticket introduz o gerador 2D DXF no módulo `arapuca-cad`:
- Estruturado em conformidade com o padrão ASCII DXF (AutoCAD R12/2000).
- Duas camadas canônicas padronizadas:
  - Camada `CUT` (Cor ACI 1 - Vermelho): contornos externos de peças e furos passantes para os símbolos (Lâminas A e B).
  - Camada `ENGRAVE` (Cor ACI 5 - Azul): marcações de identificadores das peças (ex: `L01-A`, `L01-B`) e linhas guia de alinhamento.

## 2. Requisitos Técnicos

1. **Estrutura `DxfWriter`:**
   - Emite seções canônicas de DXF: `HEADER`, `TABLES` (com camadas `CUT` e `ENGRAVE`), `ENTITIES` e `EOF`.
   - Primitivas suportadas: `LINE`, `CIRCLE`, `RECTANGLE` / `POLYLINE`, e `TEXT`.
2. **Exportação de Peças em Sanduíche Fêmea (Lâminas A e B):**
   - Função `export_piece_lamina_dxf(piece: &CanPieceDef, face: PieceFaceSide, params: &CadParams) -> String`.
   - Gera o contorno externo com a folga de encaixe (`piece_clearance`) e os furos vazados com os centros dos 4 blocos de cada tetraminó canônico.
