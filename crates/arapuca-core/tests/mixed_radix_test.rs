use arapuca_core::mixed_radix::{MixedRadixCodec, UniverseCodec, UniverseParams};

#[test]
fn test_mixed_radix_codec_roundtrip() {
    let codec = MixedRadixCodec::new(500, 100, 100, 8);
    assert_eq!(codec.omega(), 500 * 100 * 100 * 8);

    let test_cases = [
        UniverseParams {
            topology_index: 0,
            symbol_seed: 0,
            piece_seed: 0,
            filter_flags: 0,
        },
        UniverseParams {
            topology_index: 499,
            symbol_seed: 99,
            piece_seed: 99,
            filter_flags: 7,
        },
        UniverseParams {
            topology_index: 123,
            symbol_seed: 45,
            piece_seed: 67,
            filter_flags: 5,
        },
    ];

    for params in test_cases {
        let encoded = codec.encode(&params);
        assert!(encoded < codec.omega());
        let decoded = codec.decode(encoded);
        assert_eq!(decoded, params);
    }
}

#[test]
fn test_universe_codec_bijection_with_feistel() {
    let mixed = MixedRadixCodec::new(100, 50, 50, 8);
    let key = 0xDEAD_BEEF_CAFE_1234u64;
    let universe_codec = UniverseCodec::new(mixed, key).expect("valid codec");

    // Any hash in 0..omega must map bijectively to UniverseParams and back
    for hash in [0u64, 1, 42, 999, universe_codec.omega() - 1] {
        let params = universe_codec.hash_to_params(hash);
        let recovered_hash = universe_codec.params_to_hash(&params);
        assert_eq!(recovered_hash, hash);
    }
}
