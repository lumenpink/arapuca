# Spec: Particionar Atribuição de Faces em Passes Isolados por Símbolos

- **Ticket:** #22
- **Status:** Concluído (Fase 9)
- **Autor:** Antigravity / GOST DD-TDD

---

## 1. Contexto e Motivação

No Arapuca 2.0, as peças da caixa possuem suporte a quiralidade dupla-face:
- **Modo 0 (Monoface):** Apenas Face A permitida.
- **Modo 1 (Dupla-Face Espelhada):** Face B é reflexão de Face A com os mesmos símbolos espelhados.
- **Modo 2 (Dupla-Face Independente — Padrão `CAN`):** Face B possui reflexão espacial e um vetor de símbolos $\vec{\sigma}_B \neq \vec{\sigma}_A$ independente.

Quando um desafio é formulado com uma mão de $K$ peças ($K \le 16$), existem até $2^K$ atribuições possíveis de faces, codificadas por uma máscara de bits `face_bits: u16`, onde o bit $p \in [0, K-1]$ define se a peça $p$ expõe a Face A (`0`) ou a Face B (`1`).

### O Bug de Fusão de Máscaras
Em implementações ingênuas de busca exata, permitir que uma peça gere colocações de ambas as faces simultaneamente no mesmo espaço de busca sem travar a face escolhida conduz ao "bug de fusão de máscaras": peças poderiam ser aceitas em faces conflitantes com o balanço global de símbolos do tabuleiro, ou inflacionar o espaço de busca violando a conservação vetorial estrita:
$$\sum_{p=0}^{K-1} \text{symbol\_counts}(p, \text{face}_p) = \vec{C}_{\text{tabuleiro}}$$

## 2. Requisitos Técnicos e Arquitetura

1. **`FaceAssignment` e Enumeração de Partições:**
   - Para uma mão de $K$ peças (`PolyominoPiece`), iterar ou filtrar todas as $2^K$ atribuições de face possíveis.
   - Uma atribuição `face_bits: u16` é válida se e somente se:
     - Para toda peça com `ChiralityMode::Mode0Monoface`, o respectivo bit for estritamente `0` (Face A).
     - A soma vetorial dos símbolos de cada face selecionada igualar exatamente o `SymbolCounts` do tabuleiro.
2. **Isolamento de Máscaras por Face:**
   - Cada peça pré-calcula suas colocações válidas de bitboard `u64` separadamente por face:
     - `masks_a: Vec<u64>` (ou array estático)
     - `masks_b: Vec<u64>` (ou array estático, vazio se Monoface)
   - Durante a resolução de um `face_bits` específico, a busca exaustiva restringe a peça $p$ estritamente às máscaras da face indicada pelo bit $p$.
3. **Consolidação de Soluções:**
   - As soluções e métricas encontradas em cada partição de face válida são agregadas sem sobreposição espúria.
