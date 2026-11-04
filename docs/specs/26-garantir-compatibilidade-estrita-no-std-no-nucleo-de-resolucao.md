# Spec: Compatibilidade Estrita no_std no Núcleo de Resolução

- **Ticket:** #26
- **Status:** Concluído e Validado (Fase 9 - Aprovado)
- **Autor:** Antigravity / GOST DD-TDD

---

## 1. Contexto e Motivação

O motor do Arapuca 2.0 foi concebido para execução determinística em múltiplos ambientes:
- Binário nativo de alta performance (CLI).
- WebAssembly dentro de Web Workers non-blocking no navegador.
- Alvos embarcados ou microcontroladores sob restrição estrita de recursos (`no_std`).

Para eliminar latências de alocador dinâmico, fragmentação de memória e overhead de garbage collection / malloc, o núcleo de backtracking de *Exact Cover* deve operar com **zero alocações no heap** durante a travessia da árvore de busca, utilizando arrays de tamanho fixo alocados na pilha (*stack buffers*).

## 2. Requisitos Técnicos

1. **Estruturas de Dados de Capacidade Fixa:**
   - Como a mão de jogo é limitada por $K \le 16$, todos os estados de rastreamento cabem em arrays fixos de tamanho $16$:
     - `placed_masks: [Option<u64>; 16]`
     - `piece_used: [bool; 16]`
   - Máscaras válidas por peça acomodadas em `StackPieceMasks`: buffer estático `[u64; MAX_MASKS_PER_PIECE]` com contador `len: usize` (com `MAX_MASKS = 64`).
2. **Backtracking Zero-Heap:**
   - A recursão do solver não realiza nenhuma invocação a `Vec::new()`, `push()`, `clone()` dinâmico ou boxing.
   - Todo o estado de cada nível da árvore é mantido por passagem de referências mutáveis a buffers da pilha ou valores por cópia (`u64`, `usize`).
3. **Compatibilidade `core`:**
   - As funções centrais do algoritmo utilizam apenas tipos primitivos e módulos de `core` (`core::iter`, `core::ops`), sendo estritamente compatíveis com `#![no_std]`.
