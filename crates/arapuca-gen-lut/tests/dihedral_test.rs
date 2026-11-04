use arapuca_gen_lut::dihedral::{canonical_mask, dihedral_orbit, is_canonical_mask};

#[test]
fn test_rectangular_d2_reduction() {
    // 4x3 grid (W=4, H=3)
    // Cell (0, 3) -> index 3 -> mask = 1 << 3 = 8
    let mask_top_right = 1u64 << 3;
    let orbit = dihedral_orbit(mask_top_right, 4, 3);
    assert_eq!(orbit.len(), 4);

    // Orbit elements: (0,3)=8, (0,0)=1, (2,3)=2048, (2,0)=256
    assert!(orbit.contains(&1));
    assert!(orbit.contains(&8));
    assert!(orbit.contains(&256));
    assert!(orbit.contains(&2048));

    assert_eq!(canonical_mask(mask_top_right, 4, 3), 1);
    assert!(is_canonical_mask(1, 4, 3));
    assert!(!is_canonical_mask(8, 4, 3));
    assert!(!is_canonical_mask(256, 4, 3));
    assert!(!is_canonical_mask(2048, 4, 3));
}

#[test]
fn test_square_d4_reduction() {
    // 3x3 grid (W=3, H=3)
    // Cell (1, 2) -> index 1*3 + 2 = 5 -> mask = 1 << 5 = 32
    let mask = 1u64 << 5;
    let orbit = dihedral_orbit(mask, 3, 3);
    // 4 edge midpoints: (0,1)=2, (1,0)=8, (1,2)=32, (2,1)=128
    assert_eq!(orbit.len(), 4); // symmetric reflections coincide
    assert!(orbit.contains(&2));
    assert!(orbit.contains(&8));
    assert!(orbit.contains(&32));
    assert!(orbit.contains(&128));

    assert_eq!(canonical_mask(mask, 3, 3), 2);
    assert!(is_canonical_mask(2, 3, 3));
    assert!(!is_canonical_mask(32, 3, 3));
}
