# Especificação — Ticket #9: Desacoplamento em cilada.json, XDG e Makefile

## 1. Objetivo
Desacoplar os dados estáticos do jogo (tabuleiro, definições das 14 peças e os 50 desafios originais) do código-fonte para um arquivo de dados serializado em JSON (`data/cilada.json`), permitindo criação de variantes e customização sem recompilar o binário.

## 2. Requisitos Técnicos

### 2.1 Estrutura do Arquivo `data/cilada.json`
- `name`: "Cilada"
- `board`: dimensões $4 \times 7$ e matriz de formas (28 cavidades).
- `pieces`: as 14 peças físicas (`A` a `N`), seus tamanhos, contagens físicas e formas componentes.
- `original_challenges`: catálogo estruturado dos 50 desafios históricos da Estrela.

### 2.2 Ordem de Resolução de Caminhos (Local-First e XDG)
1. Argumento CLI `--game <PATH>` ou variável de ambiente `ARAPUCA_GAME_PATH`.
2. Diretório local: `./data/cilada.json` ou `./cilada.json`.
3. XDG Config: `$XDG_CONFIG_HOME/arapuca/cilada.json` ou `~/.config/arapuca/cilada.json`.
4. XDG Data: `$XDG_DATA_HOME/arapuca/cilada.json` ou `~/.local/share/arapuca/cilada.json` (e `/usr/share/arapuca/cilada.json`).
5. Fallback resiliente embutido compilado no binário via `include_str!`.

### 2.3 Suporte no `Makefile`
- Adicionar variável `DATADIR ?= $(PREFIX)/share/arapuca`.
- Alvo `install` instala `data/cilada.json` em `$(DESTDIR)$(DATADIR)/cilada.json` com permissão 644.
- Alvo `uninstall` remove `$(DESTDIR)$(DATADIR)/cilada.json`.
