# Especificação — Ticket #5: Makefile com Target Install

## 1. Objetivo
Disponibilizar um `Makefile` na raiz do repositório para compilação e instalação padronizada do executável `arapuca` no diretório de binários do usuário (`~/.local/bin`), permitindo uso direto na linha de comando.

## 2. Requisitos Técnicos
1. **Targets suportados**:
   - `all`: alias para o target `build`.
   - `build`: compila o pacote `arapuca-cli` em modo release via `cargo build --release -p arapuca-cli`.
   - `install`: depende de `build`, cria o diretório de destino (`$(DESTDIR)$(BINDIR)`) e instala o binário com permissões `755`.
   - `uninstall`: remove o binário do diretório de destino.
   - `clean`: limpa artefatos de compilação via `cargo clean`.
2. **Variáveis configuráveis**:
   - `PREFIX ?= $(HOME)/.local`
   - `BINDIR ?= $(PREFIX)/bin`
   - `CARGO ?= cargo`
   - `DESTDIR ?=`
3. **Compatibilidade**:
   - Utilização de `install -d` e `install -m 755` para portabilidade Unix/Linux.
   - Declaração `.PHONY` para todos os targets que não geram arquivos de mesmo nome.
