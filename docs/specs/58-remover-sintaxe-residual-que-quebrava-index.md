# Especificação Técnica — Ticket #58

**Título:** fix(site): remover sintaxe residual que quebrava index  
**Status:** Em Implementação  
**Ticket:** #58  
**Contexto:** Correção crítica no frontend em `site/index.html`. A edição anterior deixou um bloco residual duplicado após a função `placePieceTopLeft`, resultando em `SyntaxError: Unexpected identifier 'renderBoard'` e impedindo a execução do script e inicialização da aplicação web.

---

## 1. Objetivos Técnicos

1. **Remoção de Código Órfão Duplicado**:
   - Remover as linhas residuais que continham fechamento de chaves e chamadas duplicadas fora de escopo de função.
2. **Validação Estrita de Sintaxe do Script**:
   - Adicionar teste automatizado em `crates/arapuca-cli/tests/site_interactive_test.rs` que valida a ausência de fragmentos sintáticos inválidos e integridade estrutural do script JS.

---

## 2. Critérios de Aceite

1. O arquivo `site/index.html` não contém blocos órfãos ou `SyntaxError`.
2. O teste automatizado passa em 100%, com verificação estrita via runner Node.js.
3. `cccp check --strict` aprovado com 100%.
