use arapuca_core::hand::{
    HandSizeError, MAX_COGNITIVE_HAND, MIN_COGNITIVE_HAND, VIN_MAX_HAND, VIN_MIN_HAND,
    is_valid_hand_size, validate_hand_size,
};

#[test]
fn test_cognitive_hand_size_constants() {
    assert_eq!(MIN_COGNITIVE_HAND, 6);
    assert_eq!(MAX_COGNITIVE_HAND, 12);
    assert_eq!(VIN_MIN_HAND, 7);
    assert_eq!(VIN_MAX_HAND, 14);
}

#[test]
fn test_modern_hand_size_validation() {
    // Valores válidos: [6, 12]
    for k in 6..=12 {
        assert!(is_valid_hand_size(k, false));
        assert_eq!(validate_hand_size(k, false), Ok(()));
    }

    // CAN mode usa K = 8
    assert!(is_valid_hand_size(8, false));

    // Menor que 6
    assert!(!is_valid_hand_size(5, false));
    assert_eq!(
        validate_hand_size(5, false),
        Err(HandSizeError::TooSmall(5))
    );
    assert_eq!(
        validate_hand_size(0, false),
        Err(HandSizeError::TooSmall(0))
    );

    // Maior que 12
    assert!(!is_valid_hand_size(13, false));
    assert_eq!(
        validate_hand_size(13, false),
        Err(HandSizeError::TooLarge(13))
    );
    assert_eq!(
        validate_hand_size(20, false),
        Err(HandSizeError::TooLarge(20))
    );
}

#[test]
fn test_vintage_hand_size_validation() {
    // Exceção histórica: [7, 14]
    for k in 7..=14 {
        assert!(is_valid_hand_size(k, true));
        assert_eq!(validate_hand_size(k, true), Ok(()));
    }

    assert!(!is_valid_hand_size(6, true));
    assert_eq!(validate_hand_size(6, true), Err(HandSizeError::TooSmall(6)));

    assert!(!is_valid_hand_size(15, true));
    assert_eq!(
        validate_hand_size(15, true),
        Err(HandSizeError::TooLarge(15))
    );
}
