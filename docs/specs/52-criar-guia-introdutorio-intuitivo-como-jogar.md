# Especificação Técnica — Ticket #52

**Título:** docs(site): criar guia introdutório intuitivo como jogar  
**Status:** Em Implementação  
**Ticket:** #52  
**Contexto:** Criação da página `site/como-jogar.html`, um manual ilustrado e direto para o público em geral aprender a jogar Arapuca sem recorrer a fórmulas matemáticas ou jargões técnicos.

---

## 1. Conteúdo da Página
1. **O que é o Arapuca?**
   - Apresentação como um jogo de quebra-cabeça mecânico tátil, derivado da rica tradição de jogos de encaixe de blocos.
2. **O Tabuleiro e os Símbolos**:
   - Explicação das casas com pinos: Estrela, Trevo e Círculo.
   - Os blocos escuros com `XX`: são obstáculos fixos que bloqueiam o caminho e não podem ser ocupados por peças.
3. **As Peças e o Encaixe Perfeito**:
   - Cada peça é formada por bloquinhos unidos (como pecinhas de Tetris) com furinhos no centro.
   - A regra sagrada: furo de Estrela só entra em pino de Estrela, Trevo em Trevo, e Círculo em Círculo.
4. **O Segredo das Duas Faces**:
   - Cada peça tem dois lados (Lado A e Lado B) com desenhos diferentes.
   - Você pode girar a peça na mesa ou virá-la de cabeça para baixo para encontrar a combinação de símbolos que precisa!
5. **O Que é Uma "Cilada"?**:
   - Quando você preenche o tabuleiro e sem perceber deixa um espaço vazio no formato de uma peça que você já gastou, ou com símbolos que nenhuma peça restante tem.
6. **Os Modos de Jogo**:
   - **Modo Canônico (CAN)**: O tabuleiro moderno oficial de 8x5 com obstáculos e peças dupla-face.
   - **Modo Vintage (VIN)**: O formato clássico dos anos 1980 com 28 casas e desafios históricos.
   - **Modo Genoma (GEN)**: Criação procedural de infinitos desafios.

## 2. Critérios de Aceite
1. Arquivo `site/como-jogar.html` completo, responsivo e estilizado com o mesmo padrão visual escuro/elegante.
2. Teste automatizado validando a existência do arquivo e de suas seções essenciais.
3. Auditoria GOST 100% conforme.
