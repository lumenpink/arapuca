# Spec: Criar Crate arapuca-cad com Modelo Paramétrico Macho-Fêmea

- **Ticket:** #36
- **Status:** Em Especificação
- **Autor:** Antigravity / GOST DD-TDD

---

## 1. Contexto e Motivação

Conforme a Seção 8 de `SPEC.md`, o módulo `arapuca-cad` implementa a engenharia de manufatura digital (CAD / Laser 2D / Impressão 3D) sob a arquitetura de **Inversão Macho-Fêmea com Laminação Dupla-Placa**.
Para tanto, cria-se a crate `arapuca-cad` no workspace, provendo:
- Configuração paramétrica de corte e impressão (`CadParams`): passo de célula $P_{\text{cell}} = 20,0\text{ mm}$, folga entre peças $-0,20\text{ mm}$, raio do símbolo $R = 6,5\text{ mm}$, espessura da chapa $3,0\text{ mm}$, e compensações de kerf/fit.
- Geração de paths vetoriais 2D (SVG) para os 4 símbolos táteis $D_4$ simplesmente conexos (`E`, `T`, `C`, `L`).

## 2. Requisitos Técnicos

1. **Parâmetros Dimensionais Canônicos (`CadParams`):**
   - `cell_pitch`: $20,0\text{ mm}$
   - `piece_clearance`: $0,20\text{ mm}$
   - `symbol_radius`: $6,5\text{ mm}$
   - `sheet_thickness`: $3,0\text{ mm}$
   - `kerf`: $0,15\text{ mm}$
   - `fdm_radial_tolerance`: $0,20\text{ mm}$
2. **Geometria dos Símbolos ($D_4$, polígonos simplesmente conexos):**
   - `E` (Estrela 4 pontas em 45°): asteroide com 4 pontas agudas nas diagonais.
   - `T` (Trevo 4 folhas ortogonal): 4 arcos semicirculares voltados para os eixos ortogonais ($0^\circ, 90^\circ, 180^\circ, 270^\circ$).
   - `C` (Círculo maciço): arco/círculo central de raio $R$.
   - `L` (Losango reto): quadrado rotacionado ou alinhado de raio circunscrito $R$.
3. **Exportação SVG dos Símbolos:**
   - Função `render_symbol_svg_path(symbol: Symbol, center_x: f64, center_y: f64, radius: f64) -> String`.
   - Paths fechados (`d="M ... Z"`), sem ilhas desconexas ($\beta_0 = 1, \beta_1 = 0$).
