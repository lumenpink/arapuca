# Spec: Consolidar Namespace VIN com 508 Problemas Reclassificados

- **Ticket:** #31
- **Status:** Em Especificação
- **Autor:** Antigravity / GOST DD-TDD

---

## 1. Contexto e Motivação

O namespace `VIN` (Modo Vintage / Clássico) preserva o acervo histórico de 24 peças mistas sobre a grade $7 \times 4 = 28$ células ($B = 0$).
Existem exatamente 508 subconjuntos viáveis matematicamente solúveis.

Na especificação do Arapuca 2.0:
- Os identificadores adotam o formato canônico de 3 bytes `VIN#{:03}` (`VIN#001` a `VIN#508`).
- `VIN#001` a `VIN#050` contêm os 50 desafios originais na ordem exata de publicação original, reclassificados pela régua analítica $S_M$.
- `VIN#051` a `VIN#508` contêm as 458 combinações restantes, ordenadas de forma estritamente monotônica crescente pelo Escore de Maldade ($S_M$).

## 2. Requisitos Técnicos

1. **Ordenação Canônica de `VIN`:**
   - Desafios originais preservam os IDs 1 a 50 (`VIN#001` a `VIN#050`).
   - Desafios restantes (IDs 51 a 508, `VIN#051` a `VIN#508`) são ordenados por $S_M$ crescente, com desempate determinístico por $N_{\text{sol}}$ decrescente e hex ascendente.
2. **Atributos de Entrada:**
   - Cada entrada expõe `vin_id(&self) -> String` retornando `VIN#{:03}`.
   - O campo `evil_score` é integrado em `CatalogMetrics`.
3. **Função Construtora do Catálogo VIN:**
   - `build_vin_catalog(piece_defs: &[PieceDef], custom_path: Option<&Path>) -> Vec<CatalogEntry>`.
