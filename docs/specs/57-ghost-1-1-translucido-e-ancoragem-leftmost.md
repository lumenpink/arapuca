# Especificação Técnica — Ticket #57

**Título:** feat(site): ghost 1:1 translucido e ancoragem leftmost  
**Status:** Em Implementação  
**Ticket:** #57  
**Contexto:** Refinamento visual e cinemático do modo fantasma (*ghost*) e regra estrita de ancoragem geométrica para o clique:
1. Fantasma com células em escala 1:1 idênticas ao tabuleiro (58px com símbolos de 32px) e efeito translúcido (transparência elegante e realce de contorno).
2. O modo fantasma permanece ativo sobre o tabuleiro acompanhando o movimento até ser explicitamente solto ou recolhido.
3. Ancoragem determinística no clique: prioridade 1 para o bloco mais à esquerda ($\min(c)$); prioridade 2 (desempate) para o bloco mais alto ($\min(r)$).
4. Área de clique de seleção na bandeja correspondente a toda a moldura da peça, separada dos botões de controle.

---

## 1. Objetivos Técnicos

1. **Ghost Translúcido em Escala 1:1**:
   - Células do `#touch-ghost` com `width: 58px; height: 58px; gap: 6px;`.
   - Símbolos SVG com `width: 32px; height: 32px;`.
   - Opacidade calibrada em `0.65`, com bordas nítidas e sombra projetada, permitindo enxergar as casas do tabuleiro por baixo da peça enquanto ela paira.

2. **Persistência do Modo Fantasma sobre o Tabuleiro**:
   - O fantasma permanece visível e rastreando a proximidade sobre o tabuleiro mesmo em movimentos lentos ou pausas de toque, até o evento de soltura ou recolhimento.

3. **Cálculo da Ancoragem Leftmost-Topmost**:
   - Função `getLeftmostTopmostBlock(coords)`:
     ```javascript
     function getLeftmostTopmostBlock(coords) {
       let best = coords[0];
       for (let i = 1; i < coords.length; i++) {
         const pt = coords[i];
         if (pt[1] < best[1] || (pt[1] === best[1] && pt[0] < best[0])) {
           best = pt;
         }
       }
       return best; // [dr, dc]
     }
     ```
   - Ao clicar na casa $(R, C)$, a origem da peça é fixada em $(R - dr, C - dc)$, garantindo que o ponto mais à esquerda (e mais alto se houver mais de um) caia exatamente na casa clicada.

4. **Área de Toque/Seleção Expandida**:
   - Evento de seleção atrelado à área interna da peça (`.piece-shape-wrapper`), garantindo área de toque generosa e prevenindo acionamento indevido dos botões inferiores.

---

## 2. Critérios de Aceite

1. `#touch-ghost` possui células de 58px com transparência translúcida.
2. Função de ancoragem prioriza o bloco mais à esquerda e mais alto em empate.
3. Clique em `.piece-shape-wrapper` seleciona a peça.
4. Testes automatizados verdes e 100% de conformidade no `cccp check --strict`.
