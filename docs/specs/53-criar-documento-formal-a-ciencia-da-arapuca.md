# Especificação Técnica — Ticket #53

**Título:** docs(site): criar documento formal a ciência da arapuca  
**Status:** Em Implementação  
**Ticket:** #53  
**Contexto:** Criação da página `site/ciencia.html`, contendo todo o rigor matemático, formalismo algébrico e fundamentos teóricos do Arapuca 2.0.

---

## 1. Conteúdo da Página
1. **Formulação do Problema**:
   - Modelagem de ladrilhamento exato como problema NP-completo de Cobertura Exata (*Exact Cover*).
   - Matriz esparsa de incidência $M \in \{0, 1\}^{m \times n}$.
2. **Topologia e Grupos Diedrais**:
   - Simetria pontual $D_4$ dos glifos para invariância sob rotações ortogonais e reflexões axiais.
   - Conectividade $\beta_0 = 1$ e $\beta_1 = 0$ (simplesmente conexo).
   - Quiralidade dupla-face e redução diédrica $D_2/D_4$.
3. **Poda e Heurísticas de Backtracking**:
   - MRV (*Minimum Remaining Values* / Fail-First Principle).
   - Invariante de Paridade e Coloração de Xadrez (Teorema de Klarner generalizado).
   - Poda por Flood Fill modular de componentes conexos ($|C| \bmod 4 = 0$).
   - Quebra lexicográfica de simetria de clones.
4. **Permutação Bijetiva e Rainbow Table**:
   - Rede Feistel de domínio finito sobre o espaço combinatório $\binom{20}{8} = 125.970$.
   - Mixed-radix para decodificação compacta sem colisões em $O(1)$.
5. **Métrica de Dificuldade e Escore de Maldade ($S_M$)**:
   - Nós de árvore ponderados por profundidade $w(d) = 2^{D - d}$.
   - Fator âncora $A_{\min} = \min_{p \in I} |\text{ValidPlacements}(p)|$.
   - Escore de Maldade analítico $S_M = \alpha \cdot F_1 + \beta \cdot F_2 + \gamma \cdot \frac{1}{A_{\min}}$.

## 2. Critérios de Aceite
1. Arquivo `site/ciencia.html` completo com equações em notação matemática elegante.
2. Teste automatizado validando a estrutura do documento.
3. Auditoria GOST 100% aprovada.
