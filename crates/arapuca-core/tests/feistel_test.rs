use arapuca_core::feistel::FeistelPermutation;
use std::collections::HashSet;

#[test]
fn test_feistel_bijection_small_domain_exhaustion() {
    let omega = 100u64;
    let key = 0xCAFE_BABE_DEAD_BEEFu64;
    let feistel = FeistelPermutation::new(omega, key).expect("valid permutation");

    let mut seen = HashSet::new();

    for x in 0..omega {
        let y = feistel.permute(x);
        assert!(
            y < omega,
            "y ({}) must be strictly within domain [0, {})",
            y,
            omega
        );
        assert!(
            seen.insert(y),
            "collision detected at y = {} for x = {}",
            y,
            x
        );

        let recovered = feistel.invert(y);
        assert_eq!(
            recovered, x,
            "inversion failed: got {}, expected {}",
            recovered, x
        );
    }

    assert_eq!(seen.len(), omega as usize);
}

#[test]
fn test_feistel_avalanche_and_decorrelation() {
    let omega = 1_000_000u64;
    let key = 0x1234_5678_9ABC_DEF0u64;
    let feistel = FeistelPermutation::new(omega, key).unwrap();

    let y1 = feistel.permute(1);
    let y2 = feistel.permute(2);
    let y3 = feistel.permute(3);

    // Adjacent inputs must produce widely separated outputs
    assert!((y1 as i64 - y2 as i64).abs() > 1000);
    assert!((y2 as i64 - y3 as i64).abs() > 1000);

    assert_eq!(feistel.invert(y1), 1);
    assert_eq!(feistel.invert(y2), 2);
    assert_eq!(feistel.invert(y3), 3);
}

#[test]
fn test_feistel_edge_domains() {
    // Domain size 1
    let f1 = FeistelPermutation::new(1, 42).unwrap();
    assert_eq!(f1.permute(0), 0);
    assert_eq!(f1.invert(0), 0);

    // Domain size 2
    let f2 = FeistelPermutation::new(2, 42).unwrap();
    assert!(f2.permute(0) < 2);
    assert!(f2.permute(1) < 2);
    assert_ne!(f2.permute(0), f2.permute(1));
    assert_eq!(f2.invert(f2.permute(0)), 0);
    assert_eq!(f2.invert(f2.permute(1)), 1);
}
