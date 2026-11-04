# Especificação Técnica — Ticket #48

**Título:** feat(site): interface web interativa com arapuca-wasm  
**Status:** Em Implementação  
**Ticket:** #48  
**Contexto:** Interface SPA moderna servida em `site/` (Cloudflare Pages/Workers) carregando `arapuca_wasm.js` e `.wasm` para permitir a jogabilidade, visualização de desafios nos 3 namespaces (`CAN`, `VIN`, `GEN`), desafio diário (`CAN#DAY`), solução interativa e download de artefatos CAD (SVG/STL).

---

## 1. Objetivos
- Criar a página SPA [site/index.html](file:///home/lumen/src/arapuca/site/index.html) com:
  - Inicialização do módulo WebAssembly (`init()` de `arapuca_wasm.js`).
  - Painel de seleção de desafio:
    - Botão rápido "Desafio Diário Global" (`CAN#DAY`).
    - Seletor dos 508 desafios canônicos (`CAN#001` a `CAN#508`) e vintage (`VIN#001` a `VIN#508`).
    - Campo de input para o multiverso procedural `GEN-[CLASSE]-[HASH]#[ID]`.
  - Renderizador visual do tabuleiro com CSS Grid (células ativas com símbolos e células pretas/sólidas para obstáculos XX).
  - Painel de resolução automática com animação ou disposição das peças coloridas.
  - Botões para exportação direta de SVG (tabuleiro macho para laser) e STL (pino tátil 3D).

## 2. Critérios de Aceite
1. `site/index.html` carrega sem dependências externas complexas (Vanilla JS ES Modules).
2. Teste automatizado validando a estrutura e os elementos interativos do `site/index.html`.
3. Auditoria GOST `cccp check --strict` 100% conforme.
