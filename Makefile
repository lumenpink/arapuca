# Arapuca — Makefile de compilação e instalação
# Configurações de diretório
PREFIX  ?= $(HOME)/.local
BINDIR  ?= $(PREFIX)/bin
DATADIR ?= $(PREFIX)/share/arapuca
CARGO   ?= cargo

.PHONY: all build install uninstall clean

all: build

# Compila o binário em modo release
build:
	$(CARGO) build --release -p arapuca-cli

# Instala o executável e dados no diretório de destino
install: build
	install -d $(DESTDIR)$(BINDIR)
	install -m 755 target/release/arapuca $(DESTDIR)$(BINDIR)/arapuca
	install -d $(DESTDIR)$(DATADIR)
	install -m 644 data/cilada.json $(DESTDIR)$(DATADIR)/cilada.json

# Remove o binário e dados instalados
uninstall:
	rm -f $(DESTDIR)$(BINDIR)/arapuca
	rm -f $(DESTDIR)$(DATADIR)/cilada.json

# Limpa artefatos de compilação
clean:
	$(CARGO) clean
