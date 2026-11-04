use arapuca_core::lut::{EMBEDDED_LUT_BYTES, LutError, TopologyLut, serialize_lut_binary};

#[test]
fn test_lut_binary_roundtrip_and_indexing() {
    let test_masks: Vec<u64> = vec![
        0x0000_0000_0000_0001,
        0x0000_0000_0000_00FF,
        0x0123_4567_89AB_CDEF,
        0xFEED_FACE_CAFE_BEEF,
    ];

    let bytes = serialize_lut_binary(&test_masks);
    assert!(bytes.len() >= 12);
    assert_eq!(&bytes[0..4], b"ALUT");

    let lut = TopologyLut::parse(&bytes).expect("valid parse");
    assert_eq!(lut.len(), 4);
    assert!(!lut.is_empty());
    assert_eq!(lut.get(0), Some(0x0000_0000_0000_0001));
    assert_eq!(lut.get(1), Some(0x0000_0000_0000_00FF));
    assert_eq!(lut.get(2), Some(0x0123_4567_89AB_CDEF));
    assert_eq!(lut.get(3), Some(0xFEED_FACE_CAFE_BEEF));
    assert_eq!(lut.get(4), None);
}

#[test]
fn test_lut_invalid_magic_and_truncation() {
    // Bad magic
    let mut bad_magic = serialize_lut_binary(&[1, 2, 3]);
    bad_magic[0] = b'X';
    assert_eq!(TopologyLut::parse(&bad_magic), Err(LutError::InvalidMagic));

    // Truncated payload
    let truncated = &serialize_lut_binary(&[1, 2, 3])[0..15]; // need 12 header + 24 payload = 36 bytes
    assert_eq!(TopologyLut::parse(truncated), Err(LutError::UnexpectedEof));
}

#[test]
fn test_embedded_lut_loads_and_has_entries() {
    let embedded_lut = TopologyLut::parse(EMBEDDED_LUT_BYTES).expect("embedded LUT must be valid");
    assert!(!embedded_lut.is_empty());
    assert_eq!(embedded_lut.len(), 1);
}
