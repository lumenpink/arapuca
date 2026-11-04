# Especificação Técnica — Ticket #47

**Título:** feat(ci): esteira de CI/CD para verificação e deploy na Cloudflare  
**Status:** Em Implementação  
**Ticket:** #47  
**Contexto:** Automação contínua no Forgejo Actions (`.forgejo/workflows/ci.yml`) contemplando compilação do núcleo Rust, verificação estrita de conformidade GOST, build do pacote WebAssembly (`arapuca-wasm`) e deploy dos assets estáticos na Cloudflare via Wrangler.

---

## 1. Objetivos
- Estruturar a esteira de CI/CD em `.forgejo/workflows/ci.yml` com os seguintes passos:
  1. **Job `test` (Verificação e Qualidade):**
     - Checagem de formatação (`cargo fmt -- --check`).
     - Linter estrito com zero advertências (`cargo clippy --all-targets -- -D warnings`).
     - Execução de todos os testes unitários e de integração (`cargo test --all-targets`).
     - Verificação do target WebAssembly (`cargo check --target wasm32-unknown-unknown -p arapuca-wasm`).
     - Auditoria estrita GOST (`cccp check --strict`).
  2. **Job `deploy` (Deploy do WebAssembly na Cloudflare):**
     - Executado em push na branch `main` ou tags de release.
     - Compilação dos bindings WebAssembly com target `web` para `site/pkg/` usando `wasm-pack`.
     - Deploy do WebApp na Cloudflare via `npx wrangler deploy`.

## 2. Critérios de Aceite
1. Workflow YAML sintaticamente válido.
2. Script de build para `site/` ou regra no `Makefile` para automatizar o empacotamento web (`make build-wasm` / `make deploy-site`).
3. Auditoria GOST `cccp check --strict` passando com 100% de conformidade.
