use ums_config::{assert_zeroize_on_drop, Secret};

fn main() {
    assert_zeroize_on_drop::<Secret<Vec<u8>>>();
    assert_zeroize_on_drop::<Secret<String>>();
    assert_zeroize_on_drop::<Secret<[u8; 32]>>();
}
