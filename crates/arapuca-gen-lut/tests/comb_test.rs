use arapuca_gen_lut::comb_bits;

#[test]
fn test_comb_bits_count_and_values() {
    // 4 choose 2 = 6
    let combs = comb_bits(4, 2);
    assert_eq!(combs.len(), 6);
    assert_eq!(combs, vec![0b0011, 0b0101, 0b0110, 0b1001, 0b1010, 0b1100]);

    // 5 choose 0 = 1 (mask 0)
    let c0 = comb_bits(5, 0);
    assert_eq!(c0, vec![0]);

    // 5 choose 5 = 1 (mask 0b11111 = 31)
    let c5 = comb_bits(5, 5);
    assert_eq!(c5, vec![31]);

    // 6 choose 3 = 20
    let c20 = comb_bits(6, 3);
    assert_eq!(c20.len(), 20);
    for mask in c20 {
        assert_eq!(mask.count_ones(), 3);
        assert!(mask < (1 << 6));
    }
}
