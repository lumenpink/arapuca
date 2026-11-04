use arapuca_core::can_day::{CanDayError, can_day_id_from_date, days_since_epoch, resolve_can_day};

#[test]
fn test_days_since_epoch_calculation() {
    // 1970-01-01 -> 0
    assert_eq!(days_since_epoch(1970, 1, 1), 0);
    // 1970-01-02 -> 1
    assert_eq!(days_since_epoch(1970, 1, 2), 1);
    // 1971-01-01 -> 365 (1970 não é bissexto)
    assert_eq!(days_since_epoch(1971, 1, 1), 365);
    // 2000-01-01 -> 10957
    assert_eq!(days_since_epoch(2000, 1, 1), 10957);
}

#[test]
fn test_can_day_deterministic_and_bounded() {
    let total_puzzles = 4096;

    // Mesma data produz exatamente o mesmo resultado
    let id1 = can_day_id_from_date(2026, 11, 4, total_puzzles);
    let id2 = can_day_id_from_date(2026, 11, 4, total_puzzles);
    assert_eq!(id1, id2);
    assert!((1..=total_puzzles).contains(&id1));

    // Dias consecutivos produzem quebra-cabeças dispersos
    let id_next = can_day_id_from_date(2026, 11, 5, total_puzzles);
    assert_ne!(id1, id_next);
}

#[test]
fn test_resolve_can_day_identifier() {
    let total_puzzles = 1000;

    let id = resolve_can_day("CAN#DAY:2026-11-04", total_puzzles).expect("Data válida");
    assert_eq!(id, can_day_id_from_date(2026, 11, 4, total_puzzles));

    // CAN#DAY sem sufixo resolve a data atual do sistema
    let current_id = resolve_can_day("CAN#DAY", total_puzzles).expect("Data atual válida");
    assert!((1..=total_puzzles).contains(&current_id));

    // Erros de sintaxe ou valores fora de faixa
    assert!(matches!(
        resolve_can_day("CAN#DAY:invalido", total_puzzles),
        Err(CanDayError::InvalidFormat)
    ));
    assert!(matches!(
        resolve_can_day("CAN#DAY:2026-13-01", total_puzzles),
        Err(CanDayError::InvalidDate)
    ));
    assert!(matches!(
        resolve_can_day("CAN#DAY:2026-02-31", total_puzzles),
        Err(CanDayError::InvalidDate)
    ));
    assert!(matches!(
        resolve_can_day("VIN#001", total_puzzles),
        Err(CanDayError::InvalidPrefix)
    ));
}
