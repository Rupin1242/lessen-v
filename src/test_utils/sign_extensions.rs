use super::*;

#[test]
fn twelve_bit_values() {
    assert_eq!(sign_extend(0xFFD, IMM_BITS), -3);
    assert_eq!(sign_extend(0x7FF, IMM_BITS), 2047); // largest positive value
    assert_eq!(sign_extend(0x800, IMM_BITS), -2048); // smallest negative value
}

#[test]
#[should_panic(expected = "bits must be in 1..=32")]
fn zero_bits_panics() {
    let _ = sign_extend(0x1, 0);
}

#[test]
#[should_panic(expected = "bits must be in 1..=32")]
fn too_many_bits_panics() {
    let _ = sign_extend(0x1, 33);
}
