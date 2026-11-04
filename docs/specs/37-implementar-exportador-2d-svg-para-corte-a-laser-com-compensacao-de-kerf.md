# Spec: Implementar Exportador 2D SVG para Corte a Laser com Compensação de Kerf

- **Ticket:** #37
- **Status:** Em Especificação
- **Autor:** Antigravity / GOST DD-TDD

---

## 1. Contexto e Motivação

Conforme a Seção 8.1 de `SPEC.md`, o tabuleiro físico no modelo Macho é composto por uma base inferior de $3\text{ mm}$ com gravação das linhas de grade e colagem dos 32 pinos elevados dos símbolos (`E, T, C`) e dos 8 obstáculos (`XX`).
Para viabilizar corte a laser de alta precisão em MDF ou acrílico:
- O gerador SVG produz marcações vetoriais separadas por camadas / cores:
  - Vermelho (`#FF0000`): Corte passante externo e de contornos dos símbolos com compensação de kerf ($k = 0,15\text{ mm}$).
  - Azul (`#0000FF`): Linhas de guia de gravação e alinhamento de colagem.
- As dimensões do tabuleiro $8 \times 5$ com passo $P_{\text{cell}} = 20\text{ mm}$ geram uma área ativa de $160\text{ mm} \times 100\text{ mm}$, mais margem de moldura externa (ex: borda de $10\text{ mm}$, totalizando $180\text{ mm} \times 120\text{ mm}$).

## 2. Requisitos Técnicos

1. **Estrutura `LaserSvgExporter`:**
   - Suporta parametrização de kerf e margem da borda.
   - Gera SVG XML válido com `viewBox`, dimensões métricas (`width="...mm"`, `height="...mm"`).
2. **Métodos:**
   - `export_male_board_svg(board: &CanBoard, params: &CadParams) -> String`:
     Gera a placa de base com as guias de alinhamento e o layout dos 32 símbolos táteis e 8 blocos de obstáculos.
   - Aplica compensação de raio/offset por kerf nas geometrias de corte.
