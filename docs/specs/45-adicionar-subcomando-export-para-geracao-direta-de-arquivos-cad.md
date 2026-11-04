# Especificação Técnica — Ticket #45

**Título:** feat(cli): adicionar subcomando export para geração direta de arquivos CAD  
**Status:** Em Implementação  
**Ticket:** #45  
**Contexto:** Subcomando CLI `arapuca export` para gerar arquivos de manufatura digital (SVG para laser, DXF para fresa CNC/CAD e STL 3D para impressão FDM).

---

## 1. Objetivos
- Adicionar à CLI `arapuca` o subcomando `export`:
  - `arapuca export board --format <svg|dxf> --out <path>`
  - `arapuca export piece <id> --format <svg|dxf|stl> --out <path>`
  - `arapuca export pin <symbol> --format stl --out <path>`
- Integrar com a crate `arapuca-cad` já implementada no Épico 6.

## 2. Critérios de Aceite
1. Subcomando `export` disponível no CLI `arapuca`.
2. Geração de arquivos válidos e escrita em disco.
3. Teste de integração cobrindo a exportação via CLI.
