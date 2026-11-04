# Spec: Implementar Parser e Gerador do Multiverso GEN-[CLASSE]-[HASH]#[ID]

- **Ticket:** #34
- **Status:** Em Especificação
- **Autor:** Antigravity / GOST DD-TDD

---

## 1. Contexto e Motivação

O namespace `GEN` (Modo Genoma / Multiverso Procedural) endereça de forma bijetiva e sem colisões qualquer quebra-cabeça gerado proceduralmente no motor Arapuca 2.0.
O identificador universal segue a morfologia canônica:
`GEN-[CLASSE]-[HASH]#[PUZZLE_ID]` (ex: `GEN-S-7F2A#042`).

- `[CLASSE]`: Classe de hostilidade do genoma (`A`, `B`, `C` ou `S`), derivada da amostragem de Monte Carlo.
- `[HASH]`: Hash hexadecimal compacto (mínimo de 4 dígitos hexadecimais, ex: `7F2A`) que identifica univocamente a semente / parâmetros do universo.
- `#[PUZZLE_ID]`: Identificador do quebra-cabeça dentro daquele universo (número decimal com preenchimento de zeros à esquerda, ex: `042`).

## 2. Requisitos Técnicos

1. **Estrutura `GenIdentifier`:**
   - Campos:
     - `class: GenomeClass`
     - `hash: u16` (ou `u32` formatado em hex maiúsculo)
     - `puzzle_id: usize`
   - Métodos:
     - `parse(s: &str) -> Result<GenIdentifier, GenParseError>`
     - `format(&self) -> String`
     - Implementação de `Display` e `FromStr`.
2. **Erros de Parse `GenParseError`:**
   - `InvalidPrefix`: string não inicia com `GEN-`.
   - `InvalidClass`: classe não é `A`, `B`, `C` ou `S`.
   - `InvalidHash`: hash ausente ou não hexadecimal.
   - `MissingHashSeparator`: ausência de `#`.
   - `InvalidPuzzleId`: ID de puzzle não numérico ou zero.
3. **Gerador Determinístico:**
   - `generate_gen_id(class: GenomeClass, hash: u16, puzzle_id: usize) -> String`
