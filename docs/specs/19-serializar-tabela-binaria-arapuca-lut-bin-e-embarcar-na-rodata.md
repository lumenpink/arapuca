# Especificação Técnica — Ticket #19
## feat(lut): serializar tabela binaria arapuca_lut.bin e embarcar na rodata

### 1. Contexto e Motivação
Na especificação do Arapuca 2.0 (Seção 5.2), as máscaras canônicas pré-mineradas offline devem ser armazenadas em um arquivo estático binário de alta densidade (`data/arapuca_lut.bin`, $\approx 80\text{–}150\text{ KB}$), embarcado diretamente na seção `.rodata` do binário compilado via `include_bytes!`.

Essa abordagem garante:
1. **Zero alocação no heap (`no_std` compatível):** consulta direta de qualquer índice de topologia em tempo $O(1)$.
2. **Imutabilidade e determinismo:** integridade criptográfica verificada por magic bytes `ALUT` e checksum/versão de cabeçalho.
3. **Desacoplamento e compacidade:** representação compacta de 8 bytes por máscara canônica `u64`.

### 2. Definição Estrutural
1. **Formato Binário de `arapuca_lut.bin`:**
   - `Magic`: `[u8; 4] = b"ALUT"`
   - `Version`: `u16` (formato 1)
   - `Flags`: `u16` (reservado)
   - `Count`: `u32` (quantidade $M$ de máscaras `u64` na tabela)
   - `Payload`: vetor contíguo de $M \times 8$ bytes (`u64` little-endian)
2. **Módulo `lut` em `arapuca-core`:**
   - Constante `EMBEDDED_LUT_BYTES: &[u8] = include_bytes!("../../../data/arapuca_lut.bin")`
   - Estrutura `TopologyLut<'a>`:
     - `pub fn parse(bytes: &'a [u8]) -> Result<Self, LutError>`
     - `pub fn get(&self, index: usize) -> Option<u64>` (acesso $O(1)$)
     - `pub fn len(&self) -> usize`
     - `pub fn is_empty(&self) -> bool`
3. **Módulo de Serialização em `arapuca-gen-lut`:**
   - `pub fn serialize_lut_binary(masks: &[u64]) -> Vec<u8>`
   - `pub fn deserialize_lut_binary(bytes: &[u8]) -> Result<Vec<u64>, LutError>`

### 3. Critérios de Aceite
- Serializador e parser de `arapuca_lut.bin` com validação de magic bytes e contagem.
- Acesso indexado em $O(1)$ sem alocação dinâmica.
- Arquivo `data/arapuca_lut.bin` gerado e embarcado na `.rodata`.
- Testes unitários com roundtrip de serialização e consulta em $O(1)$.

### 4. Laudo de Resolução (Fase 9)
- **Status:** Concluído com sucesso.
- **Implementações:** Formato `ALUT` com `serialize_lut_binary`, `TopologyLut` com lookup em $O(1)$ sem alocação, e arquivo `data/arapuca_lut.bin` gerado e embarcado na `.rodata` via `include_bytes!`.
- **Validações:** Suíte `tests/lut_test.rs` executada com 100% de sucesso validando roundtrip, truncamento, magic bytes e carregamento embutido; clippy e formatação aprovados.

