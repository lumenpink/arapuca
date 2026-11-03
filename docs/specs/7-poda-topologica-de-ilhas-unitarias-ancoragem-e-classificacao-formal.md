# Especificação — Ticket #7: Poda Topológica, Ancoragem e Classificação Formal

## 1. Objetivo
Implementar no núcleo (`arapuca-core`) os algoritmos formais de:
1. Poda topológica preventiva de ilhas de tamanho 1 em `precompute_valid_masks`.
2. Extração de métricas de ancoragem inicial ($A_{\min}$) e coeficiente de isotropia ($I_{iso}$) para qualquer inventário.
3. Cálculo do Índice de Arapuca ($I_A = F_1 + 0.3 \cdot F_2$).
4. Nova régua de classificação formal de 5 níveis calibrada segundo a Seção 5 da especificação técnica.

## 2. Requisitos Técnicos

### 2.1 Poda Topológica de Ilhas Unitárias
Para cada máscara de posicionamento $M$ candidata de uma peça:
- Calcular o conjunto residual $R = \text{BOARD\_FULL\_MASK} \setminus M$.
- Para cada bit ativo $c \in R$:
  - Contar quantos vizinhos ortogonais de $c$ (acima, abaixo, esquerda, direita) também pertencem a $R$.
  - Se $\text{deg}_R(c) == 0$, $M$ é descartada por criar uma casa órfã inalcançável por dominós ou triominós.

### 2.2 Métricas de Ancoragem e Isotropia
- Para um inventário ativo com peças $S = \{p \in \text{Inventory} \mid \text{count}[p] > 0\}$:
  - $A_{\min} = \min_{p \in S} |\text{valid\_masks}[p]|$
  - $I_{iso} = \frac{1}{|S|} \sum_{p \in S} |\text{valid\_masks}[p]|$

### 2.3 Índice de Arapuca
- $I_A = F_1 + 0.3 \cdot F_2$, onde $F_1 = \text{dead\_ends\_1}$ e $F_2 = \text{dead\_ends\_2}$.

### 2.4 Régua de Dificuldade Calibrada (5 Níveis)
A assinatura da função `classify` passa a receber os parâmetros analíticos:
`pub fn classify(solutions: usize, dead_ends_1: usize, triominos: usize, anchor_min: usize) -> Option<Difficulty>`
Aplicando a tabela de decisão formal da Seção 5.
