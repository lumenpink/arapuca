# Especificação Técnica — Ticket #51

**Título:** feat(site): reformular interface com peças jogáveis e símbolos SVG  
**Status:** Em Implementação  
**Ticket:** #51  
**Contexto:** Modernização estética e de usabilidade do frontend em `site/index.html`. O tabuleiro passa a renderizar símbolos táteis em SVG vetorial de alto contraste, adiciona-se uma bandeja com as peças do desafio ativo prontas para manipulação/jogo, e os textos são simplificados para o usuário leigo mantendo a nomenclatura oficial dos modos:
- **Modo Canônico (CAN)**
- **Modo Vintage (VIN)**
- **Modo Genoma (GEN)**

---

## 1. Objetivos
1. **Design Vetorial dos Símbolos**:
   - Estrela (`E`): Asteroide côncavo em 45°.
   - Trevo (`T`): 4 lóbulos ortogonais suaves.
   - Círculo (`C`): Disco centralizado em relevo.
   - Obstáculo (`XX`): Reentrância fosca e chanfrada indicando área cega onde não se encaixa peça.
2. **Bandeja de Peças Jogáveis**:
   - Renderização das peças físicas poliminós atribuídas ao desafio selecionado.
   - Apresentação visual da geometria de cada tetraminó/triominó com indicação dos símbolos das faces A e B.
   - Controles de rotação (90°) e inversão de face (virar frente/verso).
3. **Linguagem Acessível e Clara**:
   - Nomenclatura explícita: "Modo Canônico (CAN)", "Modo Vintage (VIN)", "Modo Genoma (GEN)".
   - Botões intuitivos: "Desafio de Hoje (CAN#DAY)", "Resolver Desafio", "Limpar Tabuleiro", "Baixar para Laser (SVG)", "Baixar para Impressora 3D (STL)".
   - Links no rodapé e cabeçalho para as novas páginas explicativas (`como-jogar.html` e `ciencia.html`).

## 2. Critérios de Aceite
1. O tabuleiro renderiza elementos `<svg>` vetoriais inline para os símbolos e obstáculos.
2. A bandeja de peças exibe a lista de peças do inventário atual.
3. Teste automatizado validando a presença dos símbolos SVG e da bandeja de peças no HTML.
4. Auditoria estrita GOST com 100% de conformidade.
