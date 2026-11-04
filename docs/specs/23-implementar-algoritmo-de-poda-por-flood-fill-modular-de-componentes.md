# Spec: Algoritmo de Poda por Flood Fill Modular de Componentes

- **Ticket:** #23
- **Status:** Concluído e Validado (Fase 9)
- **Autor:** Antigravity / GOST DD-TDD

---

## 1. Contexto e Motivação

Durante o backtracking de *Exact Cover*, colocar uma peça sobre o tabuleiro particiona as células restantes em componentes conexas residuais $R_i$.
Se uma dessas componentes conexas $R_i$ possuir uma área que não possa ser preenchida por nenhuma combinação das peças restantes na caixa, o ramo de busca é um beco sem saída imediato (*dead end*).

Na versão preliminar do Arapuca 1.0, testavam-se apenas células isoladas com grau zero ($\deg(c) = 0$). Esse teste falhava ao permitir a continuidade da busca em bolsões mortos de 2 ou 3 células em jogos onde todas as peças são tetraminós ($s = 4$).

## 2. Critério Matemático de Poda

Uma colocação de peça com máscara `piece_mask` sobre um estado `placed_mask` é descartada imediatamente se o espaço livre residual:
$$R = \text{playable\_mask} \setminus (\text{placed\_mask} \cup \text{piece\_mask})$$
contiver qualquer componente conexa residual $R_i$ tal que:
$$|R_i| < \min(S) \quad \lor \quad |R_i| \not\equiv 0 \pmod{\gcd(S)}$$

onde:
- $\min(S)$ é o tamanho mínimo das peças no jogo (ex.: $4$ no modo `CAN`).
- $\gcd(S)$ é o máximo divisor comum dos tamanhos das peças (ex.: $4$ no modo `CAN`).

## 3. Implementação e Algoritmo Bitboard

1. **Dilatação Morfológica de Bitboard (`u64`):**
   - Dada uma semente $C_0$ no bit de menor ordem de $R$, expandir a componente por dilatação ortogonal de 4 vizinhos:
     $$C_{k+1} = \left( C_k \cup (C_k \ll 1 \ \& \ \text{not\_col}_0) \cup (C_k \gg 1 \ \& \ \text{not\_col}_{W-1}) \cup (C_k \ll W) \cup (C_k \gg W) \right) \cap R$$
   - Repetir até ponto fixo $C_{k+1} = C_k$.
2. **Avaliação da Componente:**
   - Contar $|C_k| = \text{count\_ones}()$.
   - Se $|C_k| < \min(S)$ ou $|C_k| \not\equiv 0 \pmod{\gcd(S)}$, podar imediatamente (`return false`).
   - Subtrair $R \leftarrow R \setminus C_k$.
3. **Ponto de Sucesso:**
   - Se todas as componentes conexas satisfizerem as condições modulares, retornar `true`.
