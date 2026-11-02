# Especificação Técnica: Escala Numérica de Dificuldade de 1 a 5 (Ticket #3)

## 1. Visão Geral
Esta especificação introduz uma escala padronizada de dificuldade numérica de 1 a 5 no domínio `arapuca-core` e na interface `arapuca-cli`, onde 1 representa o nível mais fácil e 5 o nível mais desafiador.

## 2. Mapeamento da Escala de Dificuldade (`Difficulty`)

| Nível Numérico | Denominação Textual | Critério Algorítmico |
|:---:|:---|:---|
| **1** | `Passeio no Parque` | Soluções >= 9 |
| **2** | `Na Maciota` | Soluções entre 4 e 8 |
| **3** | `Fora da Curva` | Soluções entre 2 e 3, ou solução única com ciladas < 5 |
| **4** | `Gênio` | Solução única com ciladas >= 5 e triominós < 4 (ou ciladas entre 5 e 14) |
| **5** | `Quase Impossível` | Solução única com ciladas >= 15 e triominós >= 4 |

*Nota:* Quebra-cabeças com 0 soluções são categorizados como inválidos (`Sem Solução`) e não possuem nível na escala de 1 a 5.

## 3. Tipos e Métodos no Domínio (`arapuca-core`)

### 3.1 Enum `Difficulty`
```rust
#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Difficulty {
    Level1 = 1,
    Level2 = 2,
    Level3 = 3,
    Level4 = 4,
    Level5 = 5,
}
```

### 3.2 Funções de Conversão e Parsing
- `Difficulty::from_u8(val: u8) -> Option<Difficulty>`
- `Difficulty::as_u8(self) -> u8`
- `Difficulty::name(self) -> &'static str`
- `Difficulty::parse_flexible(s: &str) -> Option<Difficulty>`: aceita tanto o dígito numérico (`"1"`, `"5"`) quanto o nome textual case-insensitive.
- `classify(solutions: usize, dead_ends_1: usize, triominos: usize) -> Option<Difficulty>`

## 4. Integração na Interface CLI (`arapuca-cli`)

- **Subcomando `solve`:** Exibe a classificação formatada como `Nível X — Nome` (ex: `Nível 5 — Quase Impossível`).
- **Subcomando `scan`:**
  - A flag `--level` aceita número (`1..=5`) ou nome textual.
  - A tabela analítica exibe a coluna `Nível` formatada como `[X] Nome`.
