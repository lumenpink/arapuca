use arapuca_core::symmetry::{
    SymmetryFilters, is_achiral, is_chiral, is_isotropic, is_straight,
};

#[test]
fn test_shape_symmetry_classifications() {
    let i2 = [(0, 0), (0, 1)];
    let i4 = [(0, 0), (0, 1), (0, 2), (0, 3)];
    let o4 = [(0, 0), (0, 1), (1, 0), (1, 1)];
    let t4 = [(0, 0), (0, 1), (0, 2), (1, 1)];
    let l4 = [(0, 0), (1, 0), (2, 0), (2, 1)];
    let z4 = [(0, 0), (0, 1), (1, 1), (1, 2)];

    // Straight: only s >= 3 lines
    assert!(!is_straight(&i2)); // I2 is preserved
    assert!(is_straight(&i4));
    assert!(!is_straight(&o4));
    assert!(!is_straight(&t4));
    assert!(!is_straight(&l4));
    assert!(!is_straight(&z4));

    // Isotropic: only O4 (D4 total symmetry)
    assert!(!is_isotropic(&i4));
    assert!(is_isotropic(&o4));
    assert!(!is_isotropic(&t4));
    assert!(!is_isotropic(&l4));
    assert!(!is_isotropic(&z4));

    // Chiral vs Achiral:
    // I4, O4, T4 are achiral (they have a reflection symmetry axis)
    assert!(is_achiral(&i4));
    assert!(!is_chiral(&i4));

    assert!(is_achiral(&o4));
    assert!(!is_chiral(&o4));

    assert!(is_achiral(&t4));
    assert!(!is_chiral(&t4));

    // L4 and Z4 are chiral (their reflection is not reachable by planar rotation)
    assert!(is_chiral(&l4));
    assert!(!is_achiral(&l4));

    assert!(is_chiral(&z4));
    assert!(!is_achiral(&z4));
}

#[test]
fn test_symmetry_filter_rules() {
    let i2 = [(0, 0), (0, 1)];
    let i4 = [(0, 0), (0, 1), (0, 2), (0, 3)];
    let o4 = [(0, 0), (0, 1), (1, 0), (1, 1)];
    let t4 = [(0, 0), (0, 1), (0, 2), (1, 1)];
    let l4 = [(0, 0), (1, 0), (2, 0), (2, 1)];
    let z4 = [(0, 0), (0, 1), (1, 1), (1, 2)];

    let filter_straight = SymmetryFilters {
        exclude_straight: true,
        ..Default::default()
    };
    assert!(filter_straight.allows(&i2));
    assert!(!filter_straight.allows(&i4));
    assert!(filter_straight.allows(&o4));
    assert!(filter_straight.allows(&l4));

    let filter_isotropic = SymmetryFilters {
        exclude_isotropic: true,
        ..Default::default()
    };
    assert!(filter_isotropic.allows(&i4));
    assert!(!filter_isotropic.allows(&o4));
    assert!(filter_isotropic.allows(&t4));

    let filter_chiral = SymmetryFilters {
        strict_chiral: true,
        ..Default::default()
    };
    assert!(!filter_chiral.allows(&i4));
    assert!(!filter_chiral.allows(&o4));
    assert!(!filter_chiral.allows(&t4));
    assert!(filter_chiral.allows(&l4));
    assert!(filter_chiral.allows(&z4));
}
