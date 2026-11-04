# Especificação Técnica — Ticket #56

**Título:** feat(site): ancoragem top-left, duplo clique e ghost  
**Status:** Em Implementação  
**Ticket:** #56  
**Contexto:** Refinamento ergonômico da interação com o tabuleiro e peças físicas no site `site/index.html`:
1. Fim de qualquer seleção indesejada ao clicar em casas vazias do tabuleiro.
2. Ancoragem rigorosa no bloco superior-esquerdo (origem local `(0, 0)`) da peça na sua rotação e face ativas, eliminando ambiguidades de encaixe.
3. Remoção de peças no tabuleiro via duplo clique / duplo toque rápido, devolvendo a peça à bandeja com sua rotação e face preservadas.
4. Ativação do modo fantasma (*ghost*) por toque longo (segurar ~250ms), aplicável tanto na bandeja quanto em peças já posicionadas no tabuleiro.
5. Manipulação do fantasma: 1 toque gira $90^\circ$, 2 toques viram a face ($A \leftrightarrow B$).
6. Tolerância ampla no drop (*generous snap radius*), permitindo encaixar confortavelmente sem exigir mira exata.

---

## 1. Objetivos Técnicos

1. **Ancoragem Superior-Esquerda Determinística**:
   - Uma peça com coordenadas locais normalizadas $\min(r)=0, \min(c)=0$ sempre tem seu bloco inicial alinhado à célula do tabuleiro clicada $(R, C)$.
   - Cada bloco $i$ da peça é mapeado em $(R + dr_i, C + dc_i)$.
   - Se não houver peça selecionada na bandeja, o clique em uma casa do tabuleiro é nulo (não causa seleções confusas).

2. **Remoção por Duplo Clique / Toque Duplo**:
   - Tratamento de evento `dblclick` (e detecção de toque duplo com limiar de 300ms) nas células ocupadas por peças no tabuleiro.
   - A peça é desassentada do tabuleiro e retorna à bandeja mantendo seu `rotation` e `activeFace`.

3. **Toque Longo para Deslocamento Fantasma**:
   - Temporizador de pressão (~250-300ms) via `pointerdown`.
   - Se mantido pressionado sobre uma peça na bandeja ou no tabuleiro, ativa o elemento flutuante `#touch-ghost` e retira a peça do tabuleiro temporariamente para reposicionamento.

4. **Transformações do Fantasma por Toque**:
   - Durante a manipulação da peça selecionada/fantasma:
     - Toque único rápido: avança rotação em $90^\circ$.
     - Toque duplo rápido: inverte face ativa ($A \leftrightarrow B$).

5. **Área de Drop com Tolerância (Nearest Cell Snap)**:
   - Função `findNearestBoardCell(clientX, clientY)` que calcula a distância euclidiana para o centro das casas do tabuleiro, com raio de captura tolerante de até 80px.

---

## 2. Critérios de Aceite

1. Ancoragem de peças no clique respeita o bloco superior-esquerdo da peça.
2. Células do tabuleiro não acionam estado de seleção próprio quando vazias.
3. Duplo clique em peça no tabuleiro a remove de volta para a bandeja.
4. Suporte a toque longo para modo fantasma e raio ampliado de drop.
5. Testes automatizados verdes e 100% no `cccp check --strict`.
