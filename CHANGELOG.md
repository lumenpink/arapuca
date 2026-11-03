# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [1.0.0] - 2026-11-03

### Features
- catalogar desafios e exportacao json (closes #10 - ph9)
- casos de borda e ordenacao do catalogo (ref #10 - ph7)
- refatorar clippy formatacao e tabela de desafios (ref #10 - ph6)
- implementar catalogo canonico e exportacao json (ref #10 - ph5)
- testes para catalogo e serializacao json (ref #10 - ph4)
- especificar catalogo e exportacao json (ref #10 - ph3)
- desacoplar cilada.json e resolucao xdg (closes #9 - ph9)
- portao de qualidade aprovado em game_data (ref #9 - ph8)
- validar resolucao de caminhos customizados (ref #9 - ph7)
- refatorar testes de fallback e json (ref #9 - ph6)
- desacoplar cilada.json com resolucao xdg (ref #9 - ph5)
- testes para cilada.json e makefile xdg (ref #9 - ph4)
- especificar desacoplamento json e xdg (ref #9 - ph3)
- pieces e saida dinamica e markdown no scan (closes #8 - ph9)
- validar ordenacao por trap-index no scan (ref #8 - ph7)
- refatorar testes de ordenacao de pieces (ref #8 - ph6)
- implementar pieces e saida markdown no scan (ref #8 - ph5)
- testes para pieces e markdown no scan (ref #8 - ph4)
- especificar pieces e markdown no scan (ref #8 - ph3)
- poda topologica e classificacao formal (closes #7 - ph9)
- validar mascaras de vizinhanca e quinas (ref #7 - ph7)
- otimizar mascara de vizinhos ortogonais (ref #7 - ph6)
- implementar poda topologica e ancoragem (ref #7 - ph5)
- testes de poda topologica e ancoragem (ref #7 - ph4)
- especificar poda topologica e ancoragem (ref #7 - ph3)
- adicionar Makefile e target install (closes #5 - ph9)
- validar quality gate e dependencias (ref #5 - ph8)
- validar customizacao de PREFIX no Makefile (ref #5 - ph7)
- adicionar comentarios explicativos no Makefile (ref #5 - ph6)
- implementar Makefile e target install (ref #5 - ph5)
- testar presenca e targets do Makefile (ref #5 - ph4)
- especificar Makefile com target install (ref #5 - ph3)
- apresentar representacao grafica rica em ascii (closes #4 - ph9)
- layout 7x3 e glifos vazados (ref #4 - ph8)
- **cli:** implementar render_grid e render_merged (ref #4 - ph5)
- suportar escala numerica de dificuldade de 1 a 5 (closes #3 - ph9)
- **core:** implementar enum Difficulty e escala 1 a 5 (ref #3 - ph5)
- implementar subcomandos solve scan inspect (closes #2 - ph9)
- **cli:** implementar subcomandos solve scan inspect (ref #2 - ph5)
- estruturar workspace e calcular solucoes (closes #1 - ph9)
- **core:** implementar workspace modular e solver (ref #1 - ph5)

### Refactoring
- **core:** otimizar iteracao em render_grid (ref #4 - ph6)
- **core:** documentar niveis e variantes do enum (ref #3 - ph6)
- **cli:** simplificar condicionais com is_some_and (ref #2 - ph6)
- **core:** otimizar tipos e conformidade clippy (ref #1 - ph6)

### Documentation
- consolidar especificacao tecnica completa (closes #6 - ph9)
- validar formulas e tabelas na especificacao (ref #6 - ph7)
- refatorar testes de integridade da documentacao (ref #6 - ph6)
- incorporar especificacao tecnica completa (ref #6 - ph5)
- testar integridade do arquivo de especificacao (ref #6 - ph4)
- consolidar especificacao tecnica completa (ref #6 - ph3)
- **cli:** especificar renderizacao grafica do tabuleiro (ref #4 - ph3)
- **core:** especificar escala numerica de dificuldade (ref #3 - ph3)
- **cli:** especificar subcomandos solve scan e inspect (ref #2 - ph3)
- **core:** especificar workspace e engine do solver (ref #1 - ph3)

### Testing
- **core:** validar mutacoes em paredes contiguas (ref #4 - ph7)
- **cli:** testes para render_grid e render_merged (ref #4 - ph4)
- **core:** validar mutacoes em acentos e limites (ref #3 - ph7)
- **core:** adicionar testes para escala de dificuldade (ref #3 - ph4)
- **core:** eliminar mutantes em render e matriz niveis (ref #2 - ph7)
- **core:** adicionar testes para captura de solucao (ref #2 - ph4)
- **core:** validar cobertura de mutacao e erros (ref #1 - ph7)
- **core:** adicionar testes de calculo e inventario (ref #1 - ph4)

## [0.2.0] - 2026-11-03

### Features
- casos de borda e ordenacao do catalogo (ref #10 - ph7)
- refatorar clippy formatacao e tabela de desafios (ref #10 - ph6)
- implementar catalogo canonico e exportacao json (ref #10 - ph5)
- testes para catalogo e serializacao json (ref #10 - ph4)
- especificar catalogo e exportacao json (ref #10 - ph3)
- desacoplar cilada.json e resolucao xdg (closes #9 - ph9)
- portao de qualidade aprovado em game_data (ref #9 - ph8)
- validar resolucao de caminhos customizados (ref #9 - ph7)
- refatorar testes de fallback e json (ref #9 - ph6)
- desacoplar cilada.json com resolucao xdg (ref #9 - ph5)
- testes para cilada.json e makefile xdg (ref #9 - ph4)
- especificar desacoplamento json e xdg (ref #9 - ph3)
- pieces e saida dinamica e markdown no scan (closes #8 - ph9)
- validar ordenacao por trap-index no scan (ref #8 - ph7)
- refatorar testes de ordenacao de pieces (ref #8 - ph6)
- implementar pieces e saida markdown no scan (ref #8 - ph5)
- testes para pieces e markdown no scan (ref #8 - ph4)
- especificar pieces e markdown no scan (ref #8 - ph3)
- poda topologica e classificacao formal (closes #7 - ph9)
- validar mascaras de vizinhanca e quinas (ref #7 - ph7)
- otimizar mascara de vizinhos ortogonais (ref #7 - ph6)
- implementar poda topologica e ancoragem (ref #7 - ph5)
- testes de poda topologica e ancoragem (ref #7 - ph4)
- especificar poda topologica e ancoragem (ref #7 - ph3)
- adicionar Makefile e target install (closes #5 - ph9)
- validar quality gate e dependencias (ref #5 - ph8)
- validar customizacao de PREFIX no Makefile (ref #5 - ph7)
- adicionar comentarios explicativos no Makefile (ref #5 - ph6)
- implementar Makefile e target install (ref #5 - ph5)
- testar presenca e targets do Makefile (ref #5 - ph4)
- especificar Makefile com target install (ref #5 - ph3)
- apresentar representacao grafica rica em ascii (closes #4 - ph9)
- layout 7x3 e glifos vazados (ref #4 - ph8)
- **cli:** implementar render_grid e render_merged (ref #4 - ph5)
- suportar escala numerica de dificuldade de 1 a 5 (closes #3 - ph9)
- **core:** implementar enum Difficulty e escala 1 a 5 (ref #3 - ph5)
- implementar subcomandos solve scan inspect (closes #2 - ph9)
- **cli:** implementar subcomandos solve scan inspect (ref #2 - ph5)
- estruturar workspace e calcular solucoes (closes #1 - ph9)
- **core:** implementar workspace modular e solver (ref #1 - ph5)

### Refactoring
- **core:** otimizar iteracao em render_grid (ref #4 - ph6)
- **core:** documentar niveis e variantes do enum (ref #3 - ph6)
- **cli:** simplificar condicionais com is_some_and (ref #2 - ph6)
- **core:** otimizar tipos e conformidade clippy (ref #1 - ph6)

### Documentation
- consolidar especificacao tecnica completa (closes #6 - ph9)
- validar formulas e tabelas na especificacao (ref #6 - ph7)
- refatorar testes de integridade da documentacao (ref #6 - ph6)
- incorporar especificacao tecnica completa (ref #6 - ph5)
- testar integridade do arquivo de especificacao (ref #6 - ph4)
- consolidar especificacao tecnica completa (ref #6 - ph3)
- **cli:** especificar renderizacao grafica do tabuleiro (ref #4 - ph3)
- **core:** especificar escala numerica de dificuldade (ref #3 - ph3)
- **cli:** especificar subcomandos solve scan e inspect (ref #2 - ph3)
- **core:** especificar workspace e engine do solver (ref #1 - ph3)

### Testing
- **core:** validar mutacoes em paredes contiguas (ref #4 - ph7)
- **cli:** testes para render_grid e render_merged (ref #4 - ph4)
- **core:** validar mutacoes em acentos e limites (ref #3 - ph7)
- **core:** adicionar testes para escala de dificuldade (ref #3 - ph4)
- **core:** eliminar mutantes em render e matriz niveis (ref #2 - ph7)
- **core:** adicionar testes para captura de solucao (ref #2 - ph4)
- **core:** validar cobertura de mutacao e erros (ref #1 - ph7)
- **core:** adicionar testes de calculo e inventario (ref #1 - ph4)

## [0.2.0] - 2026-11-03

### Features
- portao de qualidade aprovado em game_data (ref #9 - ph8)
- validar resolucao de caminhos customizados (ref #9 - ph7)
- refatorar testes de fallback e json (ref #9 - ph6)
- desacoplar cilada.json com resolucao xdg (ref #9 - ph5)
- testes para cilada.json e makefile xdg (ref #9 - ph4)
- especificar desacoplamento json e xdg (ref #9 - ph3)
- pieces e saida dinamica e markdown no scan (closes #8 - ph9)
- validar ordenacao por trap-index no scan (ref #8 - ph7)
- refatorar testes de ordenacao de pieces (ref #8 - ph6)
- implementar pieces e saida markdown no scan (ref #8 - ph5)
- testes para pieces e markdown no scan (ref #8 - ph4)
- especificar pieces e markdown no scan (ref #8 - ph3)
- poda topologica e classificacao formal (closes #7 - ph9)
- validar mascaras de vizinhanca e quinas (ref #7 - ph7)
- otimizar mascara de vizinhos ortogonais (ref #7 - ph6)
- implementar poda topologica e ancoragem (ref #7 - ph5)
- testes de poda topologica e ancoragem (ref #7 - ph4)
- especificar poda topologica e ancoragem (ref #7 - ph3)
- adicionar Makefile e target install (closes #5 - ph9)
- validar quality gate e dependencias (ref #5 - ph8)
- validar customizacao de PREFIX no Makefile (ref #5 - ph7)
- adicionar comentarios explicativos no Makefile (ref #5 - ph6)
- implementar Makefile e target install (ref #5 - ph5)
- testar presenca e targets do Makefile (ref #5 - ph4)
- especificar Makefile com target install (ref #5 - ph3)
- apresentar representacao grafica rica em ascii (closes #4 - ph9)
- layout 7x3 e glifos vazados (ref #4 - ph8)
- **cli:** implementar render_grid e render_merged (ref #4 - ph5)
- suportar escala numerica de dificuldade de 1 a 5 (closes #3 - ph9)
- **core:** implementar enum Difficulty e escala 1 a 5 (ref #3 - ph5)
- implementar subcomandos solve scan inspect (closes #2 - ph9)
- **cli:** implementar subcomandos solve scan inspect (ref #2 - ph5)
- estruturar workspace e calcular solucoes (closes #1 - ph9)
- **core:** implementar workspace modular e solver (ref #1 - ph5)

### Refactoring
- **core:** otimizar iteracao em render_grid (ref #4 - ph6)
- **core:** documentar niveis e variantes do enum (ref #3 - ph6)
- **cli:** simplificar condicionais com is_some_and (ref #2 - ph6)
- **core:** otimizar tipos e conformidade clippy (ref #1 - ph6)

### Documentation
- consolidar especificacao tecnica completa (closes #6 - ph9)
- validar formulas e tabelas na especificacao (ref #6 - ph7)
- refatorar testes de integridade da documentacao (ref #6 - ph6)
- incorporar especificacao tecnica completa (ref #6 - ph5)
- testar integridade do arquivo de especificacao (ref #6 - ph4)
- consolidar especificacao tecnica completa (ref #6 - ph3)
- **cli:** especificar renderizacao grafica do tabuleiro (ref #4 - ph3)
- **core:** especificar escala numerica de dificuldade (ref #3 - ph3)
- **cli:** especificar subcomandos solve scan e inspect (ref #2 - ph3)
- **core:** especificar workspace e engine do solver (ref #1 - ph3)

### Testing
- **core:** validar mutacoes em paredes contiguas (ref #4 - ph7)
- **cli:** testes para render_grid e render_merged (ref #4 - ph4)
- **core:** validar mutacoes em acentos e limites (ref #3 - ph7)
- **core:** adicionar testes para escala de dificuldade (ref #3 - ph4)
- **core:** eliminar mutantes em render e matriz niveis (ref #2 - ph7)
- **core:** adicionar testes para captura de solucao (ref #2 - ph4)
- **core:** validar cobertura de mutacao e erros (ref #1 - ph7)
- **core:** adicionar testes de calculo e inventario (ref #1 - ph4)

## [0.2.0] - 2026-11-03

### Features
- validar ordenacao por trap-index no scan (ref #8 - ph7)
- refatorar testes de ordenacao de pieces (ref #8 - ph6)
- implementar pieces e saida markdown no scan (ref #8 - ph5)
- testes para pieces e markdown no scan (ref #8 - ph4)
- especificar pieces e markdown no scan (ref #8 - ph3)
- poda topologica e classificacao formal (closes #7 - ph9)
- validar mascaras de vizinhanca e quinas (ref #7 - ph7)
- otimizar mascara de vizinhos ortogonais (ref #7 - ph6)
- implementar poda topologica e ancoragem (ref #7 - ph5)
- testes de poda topologica e ancoragem (ref #7 - ph4)
- especificar poda topologica e ancoragem (ref #7 - ph3)
- adicionar Makefile e target install (closes #5 - ph9)
- validar quality gate e dependencias (ref #5 - ph8)
- validar customizacao de PREFIX no Makefile (ref #5 - ph7)
- adicionar comentarios explicativos no Makefile (ref #5 - ph6)
- implementar Makefile e target install (ref #5 - ph5)
- testar presenca e targets do Makefile (ref #5 - ph4)
- especificar Makefile com target install (ref #5 - ph3)
- apresentar representacao grafica rica em ascii (closes #4 - ph9)
- layout 7x3 e glifos vazados (ref #4 - ph8)
- **cli:** implementar render_grid e render_merged (ref #4 - ph5)
- suportar escala numerica de dificuldade de 1 a 5 (closes #3 - ph9)
- **core:** implementar enum Difficulty e escala 1 a 5 (ref #3 - ph5)
- implementar subcomandos solve scan inspect (closes #2 - ph9)
- **cli:** implementar subcomandos solve scan inspect (ref #2 - ph5)
- estruturar workspace e calcular solucoes (closes #1 - ph9)
- **core:** implementar workspace modular e solver (ref #1 - ph5)

### Refactoring
- **core:** otimizar iteracao em render_grid (ref #4 - ph6)
- **core:** documentar niveis e variantes do enum (ref #3 - ph6)
- **cli:** simplificar condicionais com is_some_and (ref #2 - ph6)
- **core:** otimizar tipos e conformidade clippy (ref #1 - ph6)

### Documentation
- consolidar especificacao tecnica completa (closes #6 - ph9)
- validar formulas e tabelas na especificacao (ref #6 - ph7)
- refatorar testes de integridade da documentacao (ref #6 - ph6)
- incorporar especificacao tecnica completa (ref #6 - ph5)
- testar integridade do arquivo de especificacao (ref #6 - ph4)
- consolidar especificacao tecnica completa (ref #6 - ph3)
- **cli:** especificar renderizacao grafica do tabuleiro (ref #4 - ph3)
- **core:** especificar escala numerica de dificuldade (ref #3 - ph3)
- **cli:** especificar subcomandos solve scan e inspect (ref #2 - ph3)
- **core:** especificar workspace e engine do solver (ref #1 - ph3)

### Testing
- **core:** validar mutacoes em paredes contiguas (ref #4 - ph7)
- **cli:** testes para render_grid e render_merged (ref #4 - ph4)
- **core:** validar mutacoes em acentos e limites (ref #3 - ph7)
- **core:** adicionar testes para escala de dificuldade (ref #3 - ph4)
- **core:** eliminar mutantes em render e matriz niveis (ref #2 - ph7)
- **core:** adicionar testes para captura de solucao (ref #2 - ph4)
- **core:** validar cobertura de mutacao e erros (ref #1 - ph7)
- **core:** adicionar testes de calculo e inventario (ref #1 - ph4)

## [0.2.0] - 2026-11-03

### Features
- validar mascaras de vizinhanca e quinas (ref #7 - ph7)
- otimizar mascara de vizinhos ortogonais (ref #7 - ph6)
- implementar poda topologica e ancoragem (ref #7 - ph5)
- testes de poda topologica e ancoragem (ref #7 - ph4)
- especificar poda topologica e ancoragem (ref #7 - ph3)
- adicionar Makefile e target install (closes #5 - ph9)
- validar quality gate e dependencias (ref #5 - ph8)
- validar customizacao de PREFIX no Makefile (ref #5 - ph7)
- adicionar comentarios explicativos no Makefile (ref #5 - ph6)
- implementar Makefile e target install (ref #5 - ph5)
- testar presenca e targets do Makefile (ref #5 - ph4)
- especificar Makefile com target install (ref #5 - ph3)
- apresentar representacao grafica rica em ascii (closes #4 - ph9)
- layout 7x3 e glifos vazados (ref #4 - ph8)
- **cli:** implementar render_grid e render_merged (ref #4 - ph5)
- suportar escala numerica de dificuldade de 1 a 5 (closes #3 - ph9)
- **core:** implementar enum Difficulty e escala 1 a 5 (ref #3 - ph5)
- implementar subcomandos solve scan inspect (closes #2 - ph9)
- **cli:** implementar subcomandos solve scan inspect (ref #2 - ph5)
- estruturar workspace e calcular solucoes (closes #1 - ph9)
- **core:** implementar workspace modular e solver (ref #1 - ph5)

### Refactoring
- **core:** otimizar iteracao em render_grid (ref #4 - ph6)
- **core:** documentar niveis e variantes do enum (ref #3 - ph6)
- **cli:** simplificar condicionais com is_some_and (ref #2 - ph6)
- **core:** otimizar tipos e conformidade clippy (ref #1 - ph6)

### Documentation
- consolidar especificacao tecnica completa (closes #6 - ph9)
- validar formulas e tabelas na especificacao (ref #6 - ph7)
- refatorar testes de integridade da documentacao (ref #6 - ph6)
- incorporar especificacao tecnica completa (ref #6 - ph5)
- testar integridade do arquivo de especificacao (ref #6 - ph4)
- consolidar especificacao tecnica completa (ref #6 - ph3)
- **cli:** especificar renderizacao grafica do tabuleiro (ref #4 - ph3)
- **core:** especificar escala numerica de dificuldade (ref #3 - ph3)
- **cli:** especificar subcomandos solve scan e inspect (ref #2 - ph3)
- **core:** especificar workspace e engine do solver (ref #1 - ph3)

### Testing
- **core:** validar mutacoes em paredes contiguas (ref #4 - ph7)
- **cli:** testes para render_grid e render_merged (ref #4 - ph4)
- **core:** validar mutacoes em acentos e limites (ref #3 - ph7)
- **core:** adicionar testes para escala de dificuldade (ref #3 - ph4)
- **core:** eliminar mutantes em render e matriz niveis (ref #2 - ph7)
- **core:** adicionar testes para captura de solucao (ref #2 - ph4)
- **core:** validar cobertura de mutacao e erros (ref #1 - ph7)
- **core:** adicionar testes de calculo e inventario (ref #1 - ph4)

## [0.2.0] - 2026-11-03

### Features
- adicionar Makefile e target install (closes #5 - ph9)
- validar quality gate e dependencias (ref #5 - ph8)
- validar customizacao de PREFIX no Makefile (ref #5 - ph7)
- adicionar comentarios explicativos no Makefile (ref #5 - ph6)
- implementar Makefile e target install (ref #5 - ph5)
- testar presenca e targets do Makefile (ref #5 - ph4)
- especificar Makefile com target install (ref #5 - ph3)
- apresentar representacao grafica rica em ascii (closes #4 - ph9)
- layout 7x3 e glifos vazados (ref #4 - ph8)
- **cli:** implementar render_grid e render_merged (ref #4 - ph5)
- suportar escala numerica de dificuldade de 1 a 5 (closes #3 - ph9)
- **core:** implementar enum Difficulty e escala 1 a 5 (ref #3 - ph5)
- implementar subcomandos solve scan inspect (closes #2 - ph9)
- **cli:** implementar subcomandos solve scan inspect (ref #2 - ph5)
- estruturar workspace e calcular solucoes (closes #1 - ph9)
- **core:** implementar workspace modular e solver (ref #1 - ph5)

### Refactoring
- **core:** otimizar iteracao em render_grid (ref #4 - ph6)
- **core:** documentar niveis e variantes do enum (ref #3 - ph6)
- **cli:** simplificar condicionais com is_some_and (ref #2 - ph6)
- **core:** otimizar tipos e conformidade clippy (ref #1 - ph6)

### Documentation
- validar formulas e tabelas na especificacao (ref #6 - ph7)
- refatorar testes de integridade da documentacao (ref #6 - ph6)
- incorporar especificacao tecnica completa (ref #6 - ph5)
- testar integridade do arquivo de especificacao (ref #6 - ph4)
- consolidar especificacao tecnica completa (ref #6 - ph3)
- **cli:** especificar renderizacao grafica do tabuleiro (ref #4 - ph3)
- **core:** especificar escala numerica de dificuldade (ref #3 - ph3)
- **cli:** especificar subcomandos solve scan e inspect (ref #2 - ph3)
- **core:** especificar workspace e engine do solver (ref #1 - ph3)

### Testing
- **core:** validar mutacoes em paredes contiguas (ref #4 - ph7)
- **cli:** testes para render_grid e render_merged (ref #4 - ph4)
- **core:** validar mutacoes em acentos e limites (ref #3 - ph7)
- **core:** adicionar testes para escala de dificuldade (ref #3 - ph4)
- **core:** eliminar mutantes em render e matriz niveis (ref #2 - ph7)
- **core:** adicionar testes para captura de solucao (ref #2 - ph4)
- **core:** validar cobertura de mutacao e erros (ref #1 - ph7)
- **core:** adicionar testes de calculo e inventario (ref #1 - ph4)

## [0.2.0] - 2026-11-02

### Features
- validar quality gate e dependencias (ref #5 - ph8)
- validar customizacao de PREFIX no Makefile (ref #5 - ph7)
- adicionar comentarios explicativos no Makefile (ref #5 - ph6)
- implementar Makefile e target install (ref #5 - ph5)
- testar presenca e targets do Makefile (ref #5 - ph4)
- especificar Makefile com target install (ref #5 - ph3)
- apresentar representacao grafica rica em ascii (closes #4 - ph9)
- layout 7x3 e glifos vazados (ref #4 - ph8)
- **cli:** implementar render_grid e render_merged (ref #4 - ph5)
- suportar escala numerica de dificuldade de 1 a 5 (closes #3 - ph9)
- **core:** implementar enum Difficulty e escala 1 a 5 (ref #3 - ph5)
- implementar subcomandos solve scan inspect (closes #2 - ph9)
- **cli:** implementar subcomandos solve scan inspect (ref #2 - ph5)
- estruturar workspace e calcular solucoes (closes #1 - ph9)
- **core:** implementar workspace modular e solver (ref #1 - ph5)

### Refactoring
- **core:** otimizar iteracao em render_grid (ref #4 - ph6)
- **core:** documentar niveis e variantes do enum (ref #3 - ph6)
- **cli:** simplificar condicionais com is_some_and (ref #2 - ph6)
- **core:** otimizar tipos e conformidade clippy (ref #1 - ph6)

### Documentation
- **cli:** especificar renderizacao grafica do tabuleiro (ref #4 - ph3)
- **core:** especificar escala numerica de dificuldade (ref #3 - ph3)
- **cli:** especificar subcomandos solve scan e inspect (ref #2 - ph3)
- **core:** especificar workspace e engine do solver (ref #1 - ph3)

### Testing
- **core:** validar mutacoes em paredes contiguas (ref #4 - ph7)
- **cli:** testes para render_grid e render_merged (ref #4 - ph4)
- **core:** validar mutacoes em acentos e limites (ref #3 - ph7)
- **core:** adicionar testes para escala de dificuldade (ref #3 - ph4)
- **core:** eliminar mutantes em render e matriz niveis (ref #2 - ph7)
- **core:** adicionar testes para captura de solucao (ref #2 - ph4)
- **core:** validar cobertura de mutacao e erros (ref #1 - ph7)
- **core:** adicionar testes de calculo e inventario (ref #1 - ph4)

## [0.2.0] - 2026-11-02

### Features
- layout 7x3 e glifos vazados (ref #4 - ph8)
- **cli:** implementar render_grid e render_merged (ref #4 - ph5)
- suportar escala numerica de dificuldade de 1 a 5 (closes #3 - ph9)
- **core:** implementar enum Difficulty e escala 1 a 5 (ref #3 - ph5)
- implementar subcomandos solve scan inspect (closes #2 - ph9)
- **cli:** implementar subcomandos solve scan inspect (ref #2 - ph5)
- estruturar workspace e calcular solucoes (closes #1 - ph9)
- **core:** implementar workspace modular e solver (ref #1 - ph5)

### Refactoring
- **core:** otimizar iteracao em render_grid (ref #4 - ph6)
- **core:** documentar niveis e variantes do enum (ref #3 - ph6)
- **cli:** simplificar condicionais com is_some_and (ref #2 - ph6)
- **core:** otimizar tipos e conformidade clippy (ref #1 - ph6)

### Documentation
- **cli:** especificar renderizacao grafica do tabuleiro (ref #4 - ph3)
- **core:** especificar escala numerica de dificuldade (ref #3 - ph3)
- **cli:** especificar subcomandos solve scan e inspect (ref #2 - ph3)
- **core:** especificar workspace e engine do solver (ref #1 - ph3)

### Testing
- **core:** validar mutacoes em paredes contiguas (ref #4 - ph7)
- **cli:** testes para render_grid e render_merged (ref #4 - ph4)
- **core:** validar mutacoes em acentos e limites (ref #3 - ph7)
- **core:** adicionar testes para escala de dificuldade (ref #3 - ph4)
- **core:** eliminar mutantes em render e matriz niveis (ref #2 - ph7)
- **core:** adicionar testes para captura de solucao (ref #2 - ph4)
- **core:** validar cobertura de mutacao e erros (ref #1 - ph7)
- **core:** adicionar testes de calculo e inventario (ref #1 - ph4)

## [0.2.0] - 2026-11-02

### Features
- **core:** implementar enum Difficulty e escala 1 a 5 (ref #3 - ph5)
- implementar subcomandos solve scan inspect (closes #2 - ph9)
- **cli:** implementar subcomandos solve scan inspect (ref #2 - ph5)
- estruturar workspace e calcular solucoes (closes #1 - ph9)
- **core:** implementar workspace modular e solver (ref #1 - ph5)

### Refactoring
- **core:** documentar niveis e variantes do enum (ref #3 - ph6)
- **cli:** simplificar condicionais com is_some_and (ref #2 - ph6)
- **core:** otimizar tipos e conformidade clippy (ref #1 - ph6)

### Documentation
- **core:** especificar escala numerica de dificuldade (ref #3 - ph3)
- **cli:** especificar subcomandos solve scan e inspect (ref #2 - ph3)
- **core:** especificar workspace e engine do solver (ref #1 - ph3)

### Testing
- **core:** validar mutacoes em acentos e limites (ref #3 - ph7)
- **core:** adicionar testes para escala de dificuldade (ref #3 - ph4)
- **core:** eliminar mutantes em render e matriz niveis (ref #2 - ph7)
- **core:** adicionar testes para captura de solucao (ref #2 - ph4)
- **core:** validar cobertura de mutacao e erros (ref #1 - ph7)
- **core:** adicionar testes de calculo e inventario (ref #1 - ph4)

## [0.2.0] - 2026-11-02

### Features
- **cli:** implementar subcomandos solve scan inspect (ref #2 - ph5)
- estruturar workspace e calcular solucoes (closes #1 - ph9)
- **core:** implementar workspace modular e solver (ref #1 - ph5)

### Refactoring
- **cli:** simplificar condicionais com is_some_and (ref #2 - ph6)
- **core:** otimizar tipos e conformidade clippy (ref #1 - ph6)

### Documentation
- **cli:** especificar subcomandos solve scan e inspect (ref #2 - ph3)
- **core:** especificar workspace e engine do solver (ref #1 - ph3)

### Testing
- **core:** eliminar mutantes em render e matriz niveis (ref #2 - ph7)
- **core:** adicionar testes para captura de solucao (ref #2 - ph4)
- **core:** validar cobertura de mutacao e erros (ref #1 - ph7)
- **core:** adicionar testes de calculo e inventario (ref #1 - ph4)

## [0.2.0] - 2026-11-02

### Features
- **core:** implementar workspace modular e solver (ref #1 - ph5)

### Refactoring
- **core:** otimizar tipos e conformidade clippy (ref #1 - ph6)

### Documentation
- **core:** especificar workspace e engine do solver (ref #1 - ph3)

### Testing
- **core:** validar cobertura de mutacao e erros (ref #1 - ph7)
- **core:** adicionar testes de calculo e inventario (ref #1 - ph4)

## [Unreleased]

### Added
- Inicialização do repositório em conformidade com o padrão GOST.
