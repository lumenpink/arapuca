# Arapuca — Makefile de compilação e instalação
# Configurações de diretório
PREFIX ?= $(HOME)/.local
BINDIR ?= $(PREFIX)/bin
CARGO  ?= cargo

.PHONY: all build install uninstall clean

all: build

# Compila o binário em modo release
build:
	$(CARGO) build --release -p arapuca-cli

# Instala o executável no diretório de binários
install: build
	install -d $(DESTDIR)$(BINDIR)
	install -m 755 target/release/arapuca $(DESTDIR)$(BINDIR)/arapuca

# Remove o binário instalado
uninstall:
	rm -f $(DESTDIR)$(BINDIR)/arapuca

# Limpa artefatos de compilação
clean:
	$(CARGO) clean
