use arapuca_core::gen_id::{GenIdentifier, GenParseError, generate_gen_id, parse_gen_id};
use arapuca_core::metrics::GenomeClass;
use std::str::FromStr;

#[test]
fn test_gen_id_format_and_parse_canonical_example() {
    let raw = "GEN-S-7F2A#042";
    let parsed = parse_gen_id(raw).expect("Formato canônico de SPEC.md");

    assert_eq!(parsed.class, GenomeClass::S);
    assert_eq!(parsed.hash, 0x7F2A);
    assert_eq!(parsed.puzzle_id, 42);

    let formatted = parsed.to_string();
    assert_eq!(formatted, raw);
}

#[test]
fn test_gen_id_all_classes() {
    let classes = [
        (GenomeClass::A, "GEN-A-1234#001"),
        (GenomeClass::B, "GEN-B-ABCD#099"),
        (GenomeClass::C, "GEN-C-00FF#500"),
        (GenomeClass::S, "GEN-S-FFFF#999"),
    ];

    for (class, expected_str) in classes {
        let generated = generate_gen_id(
            class,
            u16::from_str_radix(&expected_str[6..10], 16).unwrap(),
            expected_str[11..].parse().unwrap(),
        );
        assert_eq!(generated, expected_str);

        let parsed: GenIdentifier = expected_str.parse().unwrap();
        assert_eq!(parsed.class, class);
    }
}

#[test]
fn test_gen_id_parse_errors() {
    assert_eq!(
        GenIdentifier::from_str("VIN#001"),
        Err(GenParseError::InvalidPrefix)
    );
    assert_eq!(
        GenIdentifier::from_str("GEN-X-7F2A#042"),
        Err(GenParseError::InvalidClass)
    );
    assert_eq!(
        GenIdentifier::from_str("GEN-S-ZZZZ#042"),
        Err(GenParseError::InvalidHash)
    );
    assert_eq!(
        GenIdentifier::from_str("GEN-S-7F2A"),
        Err(GenParseError::MissingHashSeparator)
    );
    assert_eq!(
        GenIdentifier::from_str("GEN-S-7F2A#XYZ"),
        Err(GenParseError::InvalidPuzzleId)
    );
}
