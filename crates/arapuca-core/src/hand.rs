//! Trava de tamanho da mão cognitiva ($6 \le K \le 12$) para Arapuca 2.0.
//!
//! Preserva a ergonomia cognitiva na mesa e impede explosão combinatória na busca.
//! No modo vintage `VIN`, preserva a exceção histórica ($7 \le K \le 14$).

/// Piso de peças simultâneas na mão para modos modernos (`CAN` e `GEN`).
pub const MIN_COGNITIVE_HAND: usize = 6;

/// Teto de peças simultâneas na mão para modos modernos (`CAN` e `GEN`).
pub const MAX_COGNITIVE_HAND: usize = 12;

/// Piso histórico de peças na mão para modo vintage (`VIN`).
pub const VIN_MIN_HAND: usize = 7;

/// Teto histórico de peças na mão para modo vintage (`VIN`).
pub const VIN_MAX_HAND: usize = 14;

/// Erros decorrentes de violação da trava de tamanho da mão.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HandSizeError {
    /// Número de peças inferior ao piso ergonômico.
    TooSmall(usize),
    /// Número de peças superior ao teto cognitivo.
    TooLarge(usize),
}

/// Valida se o número de peças $K$ está estritamente dentro da faixa permitida.
///
/// Retorna `true` se $K$ pertencer ao intervalo ergonômico [6, 12] (ou [7, 14] no modo vintage).
pub const fn is_valid_hand_size(k: usize, is_vintage: bool) -> bool {
    let (min, max) = if is_vintage {
        (VIN_MIN_HAND, VIN_MAX_HAND)
    } else {
        (MIN_COGNITIVE_HAND, MAX_COGNITIVE_HAND)
    };
    k >= min && k <= max
}

/// Valida o tamanho da mão $K$ retornando `Result` com detalhes de erro se violado.
pub const fn validate_hand_size(k: usize, is_vintage: bool) -> Result<(), HandSizeError> {
    let (min, max) = if is_vintage {
        (VIN_MIN_HAND, VIN_MAX_HAND)
    } else {
        (MIN_COGNITIVE_HAND, MAX_COGNITIVE_HAND)
    };

    if k < min {
        Err(HandSizeError::TooSmall(k))
    } else if k > max {
        Err(HandSizeError::TooLarge(k))
    } else {
        Ok(())
    }
}
