# Especificação Técnica — Ticket #54

**Título:** feat(site): formas dos tetraminos, drag-drop e vitoria  
**Status:** Em Implementação  
**Ticket:** #54  
**Contexto:** Refinamento da interface web `site/index.html` para proporcionar experiência tátil e lúdica completa na resolução do Arapuca:
1. Formatos geométricos fiéis para cada tetraminó (`I`, `O`, `L`, `Z`, `T`) conforme coordenadas canônicas em vez de caixas uniformes quadradas.
2. Layout com a bandeja/rack de peças posicionado lateralmente ao lado do tabuleiro.
3. Suporte completo a arrastar e soltar (*Drag and Drop* via HTML5 e Pointer Events) com sombra de projeção (*ghost footprint*) e checagem de colisões/regras.
4. Detecção automática de tabuleiro completo e celebração com efeito de confetes e mensagem de vitória.

---

## 1. Objetivos

1. **Geometrias Poligonais dos Tetraminós**:
   - `I`: $1 \times 4$ células ortogonais alinhadas.
   - `O`: $2 \times 2$ quadrado homogêneo.
   - `L`: 3 blocos verticais com 1 perna na base (com reflexão horizontal correta na Face B).
   - `T`: 3 blocos horizontais com 1 bloco central inferior.
   - `Z`: 2 blocos superiores deslocados de 2 blocos inferiores (com reflexão horizontal na Face B).
   - Cada bloco exibe o respectivo símbolo SVG vetorial (Estrela, Trevo, Círculo) nas coordenadas da geometria.

2. **Mesa de Jogo com Layout Lado a Lado**:
   - Organização da área principal em 2 colunas no desktop: tabuleiro à esquerda e bandeja de peças à direita.
   - Design responsivo com transição graciosa para coluna única em telas estreitas.

3. **Mecânica de Arrastar e Encaixar (Drag and Drop)**:
   - Eventos de drag/drop permitindo arrastar uma peça do rack para qualquer casa do tabuleiro.
   - Projeção de contorno (*ghost preview*) indicando em tempo real se a posição é válida (verde) ou colide com obstáculo/peça/borda (vermelho).
   - Ao soltar, encaixar a peça no tabuleiro e marcá-la na bandeja; clique na peça encaixada permite removê-la de volta.
   - Preservar alternativa por clique para máxima acessibilidade.

4. **Celebração de Vitória (Festinha com Confetes)**:
   - Monitoramento contínuo das 32 casas ativas preenchidas.
   - Ao completar o tabuleiro respeitando as regras, disparar animação de confetes radiantes na tela, banner festivo de vitória e exibição de parabéns.

---

## 2. Critérios de Aceite

1. O HTML/JS renderiza tetraminós com malhas distintas por formato (`shape-I`, `shape-O`, `shape-L`, `shape-Z`, `shape-T`).
2. A bandeja `#pieces-tray` e o tabuleiro `#board` estão organizados em layout lado a lado.
3. Suporte a `draggable="true"`, eventos `dragstart`, `dragover`, `drop` e indicadores de arraste.
4. Função de verificação de vitória `checkVictory()` com gatilho de celebração festiva com confetes.
5. Testes automatizados cobrindo a especificação e conformidade integral no `cccp check --strict`.
