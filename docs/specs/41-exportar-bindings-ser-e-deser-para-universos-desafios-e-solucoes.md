# Spec: Exportar Bindings Ser e Deser para Universos, Desafios e Soluções

- **Ticket:** #41
- **Status:** Em Especificação
- **Autor:** Antigravity / GOST DD-TDD

---

## 1. Contexto e Motivação

Para que Web Workers no frontend ou aplicações Node/Deno/Bun processem desafios e soluções de forma desacoplada e sem overhead de chamadas complexas de FFI:
- A crate `arapuca-wasm` expõe funções canônicas baseadas em strings e payloads JSON compactos.
- Permite resolver inventários por código hexadecimal (`solve_hex`) ou JSON (`solve_inventory_json`).
- Permite capturar e serializar a representação visual da solução (`capture_solution_json`).

## 2. Requisitos Técnicos

1. **Funções WASM:**
   - `solve_hex(hex: &str) -> Result<String, String>`
   - `solve_inventory_json(inventory_json: &str) -> Result<String, String>`
   - `capture_solution_json(hex: &str) -> Result<String, String>`
2. **Schema JSON de Saída:**
   - Contém: `hex`, `solutions`, `dead_ends_1`, `dead_ends_2`, `difficulty`, `trap_index`, `anchor_min`, `evil_score`.
   - Se nenhuma solução for encontrada, retorna `solutions: 0`.
