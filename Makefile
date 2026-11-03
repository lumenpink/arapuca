PREFIX ?= $(HOME)/.local
BINDIR ?= $(PREFIX)/bin
CARGO  ?= cargo

.PHONY: all build install uninstall clean

all: build

build:
	$(CARGO) build --release -p arapuca-cli

install: build
	install -d $(DESTDIR)$(BINDIR)
	install -m 755 target/release/arapuca $(DESTDIR)$(BINDIR)/arapuca

uninstall:
	rm -f $(DESTDIR)$(BINDIR)/arapuca

clean:
	$(CARGO) clean
