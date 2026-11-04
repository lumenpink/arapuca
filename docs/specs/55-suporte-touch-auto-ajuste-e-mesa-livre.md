# Especificação Técnica — Ticket #55

**Título:** feat(site): suporte touch, auto-ajuste e mesa livre  
**Status:** Em Implementação  
**Ticket:** #55  
**Contexto:** Aperfeiçoamento da jogabilidade móvel e usabilidade tátil no tablet e smartphone, alinhando a experiência digital à física do jogo clássico (Cilada/Arapuca):
1. Desativação de menus de contexto nativos do navegador (`contextmenu`) no toque longo.
2. Unificação da cor física dos corpos das peças (estilo acrílico/madeira acetinada homogênea), preservando as cores e contrastes das figuras/símbolos (Estrela ouro, Trevo verde, Círculo azul).
3. Mecânica de Toque com Auto-Ajuste Inteligente (*Tap & Snap*): ao tocar na peça e tocar no tabuleiro, auto-rotacionar e inverter faces para encontrar o melhor encaixe geométrico e simbólico.
4. Mesa livre com persistência de peças: peças soltas no tabuleiro permanecem assentadas na posição mesmo se provisórias ou com conflito, sem frustração de retorno forçado à bandeja. A bandeja atua como área de armazenamento e devolução.
5. Controle de rotação ágil durante o manuseio (rodinha do mouse, duplo toque, teclado 'R'/'F').
6. Pointer Events universais para arrastar suavemente com o dedo no tablet e smartphone.

---

## 1. Objetivos Técnicos

1. **Supressão de Contextmenu e Gestos Nativos**:
   - `e.preventDefault()` em eventos `contextmenu` nos elementos interativos das peças e tabuleiro.
   - Aplicação de `user-select: none; -webkit-touch-callout: none; touch-action: none;` para prevenir comportamentos indesejados no iOS Safari e Android Chrome.

2. **Acabamento Físico Unificado**:
   - Fundo uniforme e elegante para todos os tetraminós (`#1e1f2b` com borda chanfrada `#3d3f54`), eliminando cores arbitrárias por formato de peça.
   - Destaque absoluto para os símbolos gravados e coloridos (Estrela amarela `#f9d423`, Trevo verde `#2ecc71`, Círculo azul `#3498db`).

3. **Mecanismo de Auto-Ajuste Inteligente (Tap & Auto-Snap)**:
   - Função `findBestOrientation(piece, anchorR, anchorC)` que testa as orientações ($0^\circ, 90^\circ, 180^\circ, 270^\circ$) e faces (A e B).
   - Prioriza a orientação atual se já for válida; caso contrário, busca a primeira rotação/face que encaixe sem colidir com obstáculos e que case o maior número de símbolos no grid.

4. **Persistência de Mesa Livre (Estilo Cilada)**:
   - Se a jogadora arrastar ou tocar em uma casa sem encaixe perfeito, a peça se acomoda na posição indicada como assentamento livre/experimental, permitindo ajustes posteriores.
   - Devolução facilitada: arrastar para a bandeja ou clicar em botão de guardar devolve a peça ao estoque.

5. **Giro Ágil e Suporte Touch Completo**:
   - Rotação via roda do mouse (*wheel*), atalhos de teclado (`R` / `F`) e toque duplo no tablet.
   - Suporte híbrido a `pointerdown`, `pointermove`, `pointerup` para arrastar com os dedos além do suporte a mouse.

---

## 2. Critérios de Aceite

1. Inibição de `contextmenu` em peças e tabuleiro.
2. Peças com cor de corpo unificada e figuras coloridas.
3. Função `findBestOrientation` ou auto-ajuste inteligente no clique/toque.
4. Suporte a Pointer Events e manipulação de rotação rápida.
5. Testes automatizados cobrindo a especificação e 100% no `cccp check --strict`.
