# Spec: Criar Crate arapuca-wasm Compilável para wasm32-unknown-unknown

- **Ticket:** #40
- **Status:** Em Especificação
- **Autor:** Antigravity / GOST DD-TDD

---

## 1. Contexto e Motivação

Conforme a Seção 1 de `SPEC.md`, o Arapuca 2.0 tem como arquitetura-alvo a compilação WebAssembly (`wasm32-unknown-unknown`), permitindo que a interface gráfica e web workers executem o resolvedor exato, o classificador determinístico e os exportadores CAD no navegador sem depender de backend.

Para viabilizar este ecossistema:
- Criar a crate `arapuca-wasm` com suporte a `cdylib` e `rlib`.
- Integrar `wasm-bindgen` para interoperação idiomática com JavaScript e TypeScript.
- Garantir inicialização limpa e exportação de metadados de versão e ambiente.

## 2. Requisitos Técnicos

1. **Configuração de Cargo:**
   - Adicionar `crates/arapuca-wasm` aos membros do workspace.
   - `[lib]` com `crate-type = ["cdylib", "rlib"]`.
   - Dependências de `arapuca-core`, `serde`, `serde_json` e `wasm-bindgen`.
2. **Módulo Principal:**
   - Funções expostas com `#[wasm_bindgen]`:
     - `get_version() -> String`
     - `is_wasm() -> bool`
3. **Validação de Testes:**
   - Teste unitário e de integração nativo validando a API exposta.
