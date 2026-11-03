# Especificação — Ticket #10: Catalogar Desafios Originais 1 a 50 e 508 Canônicos com Exportação JSON

## 1. Objetivo
Formalizar e expor o catálogo dos 50 desafios históricos originais da Estrela (#001 a #050) e a base canônica dos 508 quebra-cabeças viáveis, provendo exportação estruturada em JSON (conforme o Schema Canônico da Seção 9 da Especificação Técnica), consulta por ID original (`--challenge <N>`) ou canônico (`--id <N>`) e documentação consolidada de todas as flags e opções da CLI.

## 2. Requisitos Técnicos

### 2.1 Modelo de Dados e Serialização Canônica (`arapuca-core`)
- Estruturas `CatalogEntry` e `CatalogMetrics` com atributos:
  - `id`: identificador canônico sequencial (1 a 508).
  - `hex`: semente hexadecimal de 6 dígitos (ex.: `"5B802E"`).
  - `name`: rótulo formatado (ex.: `"#001"` ou `"#084"`).
  - `level`: nome textual canônico do nível (ex.: `"Quase Impossível"`, `"Passeio no Parque"`).
  - `difficulty_rank`: classificação numérica de 1 a 5.
  - `pieces_summary`: resumo compacto das peças (ex.: `"3A 2B 2C 1D 1G 1H 1I 1N"`).
  - `inventory`: mapa `BTreeMap<char, usize>` contendo as contagens de `'A'` a `'N'`.
  - `metrics`:
    - `total_pieces`: quantidade total de peças utilizadas.
    - `triominos`: quantidade de triominós no conjunto.
    - `solutions`: número exato de soluções ($N_{sol}$).
    - `dead_ends_1`: ciladas críticas ($F_1$, travamento faltando 1 peça).
    - `dead_ends_2`: ciladas profundas ($F_2$, travamento faltando 2 peças).
    - `trap_index`: índice $I_A = F_1 + 0.3 \cdot F_2$.
    - `anchor_min`: fator âncora mínimo $A_{\min}$.
    - `isotropy_mean`: isotropia média $I_{iso}$.
  - `original_challenge_id`: número do desafio histórico (1 a 50) se pertencente ao conjunto original.
- Módulo ou métodos para carregar e consultar os 50 desafios históricos a partir dos dados do jogo (`cilada.json`), mapeando peças em inventário e seed hexadecimal correspondente.

### 2.2 CLI: Resolução por Desafio, Catálogo e Formato JSON (`arapuca-cli`)
1. **Subcomando `arapuca solve`**:
   - Aceita argumento posicional `[HEX]` opcional se `-c, --challenge <N>` ou `--id <N>` for fornecido.
   - Adiciona `--format <plain|json>` (padrão: `plain`). Quando `json`, emite o registro `CatalogEntry` estruturado.
2. **Subcomando `arapuca scan`**:
   - Adiciona opção `json` ao parâmetro `--format <plain|markdown|json>`, emitindo um array JSON válido dos puzzles selecionados/filtrados.
3. **Subcomando `arapuca catalog`**:
   - Subcomando dedicado para listar e exportar o catálogo completo (508 puzzles) ou o subconjunto histórico (`--original`), suportando `--format <plain|markdown|json>` e ordenação via `--sort-by` e `--reverse`.

### 2.3 Atualização da Especificação Técnica (`docs/especificacao-tecnica.md`)
- Atualizar a Seção 7 com todas as opções, subcomandos e formatos de saída do software (`pieces`, `catalog`, `solve --challenge`, `scan --format json/markdown`, ordenações).
- Incluir a Seção 10: Tabela analítica completa dos 50 desafios originais (#001 a #050) com hex, soluções, ciladas $F_1/F_2$, $I_A$, $A_{\min}$, $I_{iso}$ e nível de dificuldade formal.
