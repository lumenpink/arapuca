# Especificação Técnica — Ticket #49

**Título:** fix(site): corrigir nomes das funções exportadas de Wasm no frontend  
**Status:** Em Implementação  
**Ticket:** #49  
**Contexto:** Diagnóstico e correção do travamento na tela "Carregando motor WebAssembly...": os nomes importados no `site/index.html` divergiam dos símbolos exportados por `arapuca_wasm.js`.

---

## 1. Causa Raiz do Travamento
No arquivo [site/index.html](file:///home/lumen/src/arapuca/site/index.html), os imports do módulo ES foram declarados como:
- `wasm_version` (em vez de `get_version`)
- `wasm_get_catalog_entry` (em vez de `get_catalog_entry_wasm`)
- `wasm_export_board_svg` (em vez de `export_board_svg_wasm`)
- `wasm_export_male_pin_stl` (em vez de `export_pin_stl_wasm`)
- `wasm_solve_hex` (em vez de `solve_hex`)

Como a importação de um identificador inexistente em ES Modules dispara `SyntaxError` / erro de link antes da execução do script, o bloco `bootstrap()` e a função `init()` nunca eram executados, mantendo o texto inicial estático.

## 2. Solução
1. Corrigir os identificadores importados no script do `index.html`.
2. Adicionar captura de erro global com exibição detalhada da mensagem no painel de status (`statusEl.textContent = "Erro: " + err`).
3. Recompilar o pacote `site/pkg/` com `wasm-pack`.
4. Atualizar o teste de integração [site_html_test.rs](file:///home/lumen/src/arapuca/crates/arapuca-cli/tests/site_html_test.rs) para verificar os símbolos corretos exportados.
