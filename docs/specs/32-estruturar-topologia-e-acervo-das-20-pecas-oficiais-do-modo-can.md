# Spec: Estruturar Topologia e Acervo das 20 Peças Oficiais do Modo CAN

- **Ticket:** #32
- **Status:** Em Especificação
- **Autor:** Antigravity / GOST DD-TDD

---

## 1. Contexto e Motivação

O modo canônico `CAN` (Arapuca 2.0) é a edição física oficial de referência do projeto.
Ele define uma topologia $8 \times 5 = 40$ células com $B = 8$ obstáculos fixos assimétricos ($C = 32$ células úteis) e uma tríade de símbolos:
- 11 Estrelas (`E`)
- 11 Trevos (`T`)
- 10 Círculos (`C`)
Totalizando exatamente 32 células válidas.

O acervo físico é composto por 20 peças oficiais tetraminós dupla-face com assinaturas de faces independentes:
- 6 peças `L` (`L01` a `L06`)
- 4 peças `Z` (`Z01` a `Z04`)
- 4 peças `T` (`T01` a `T04`)
- 3 peças `I` (`I01` a `I03`)
- 3 peças `O` (`O01` a `O03`)

Cada quebra-cabeça do modo CAN utiliza um subconjunto de 8 peças dentre as 20 ($\binom{20}{8} = 125.970$), preenchendo exatamente as 32 células úteis ($8 \times 4 = 32$).

## 2. Requisitos Técnicos

1. **Estrutura e Constantes do Tabuleiro Canônico:**
   - Módulo `crates/arapuca-core/src/canonical.rs` ou `can.rs`.
   - Constantes de dimensões: `CAN_ROWS = 5`, `CAN_COLS = 8`, `CAN_CELLS = 40`, `CAN_ACTIVE_CELLS = 32`, `CAN_OBSTACLES = 8`.
   - Máscara de bitboard de obstáculos e células ativas (`u64`).
   - Mapa de células para símbolos (`Symbol::E`, `Symbol::T`, `Symbol::C`, `Symbol::None` para obstáculos).
2. **Definição das 20 Peças Canônicas:**
   - Estrutura `CanPieceDef` com ID (`&'static str`), forma (`Shape`), assinaturas da Face A e Face B (`[Symbol; 4]`), e permissividade calculada.
   - Catálogo estático `CAN_PIECES: [CanPieceDef; 20]`.
3. **Verificações e Testes de Integridade:**
   - Validar contagem de símbolos da topologia: exatamente 11 E, 11 T e 10 C.
   - Validar obstáculos conforme a Seção 7.1 da especificação: `(0,0), (0,7), (1,2), (2,4), (2,5), (2,7), (3,6), (4,0)`.
   - Validar as 20 peças, seus shapes canônicos e assinaturas Face A e Face B.
