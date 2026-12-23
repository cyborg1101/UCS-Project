use ums_config::{assert_zeroize_on_drop, Secret};
use ums_crypto::Dek;

fn main() {
    assert_zeroize_on_drop::<Dek>();
    assert_zeroize_on_drop::<Secret<Vec<u8>>>();
    assert_zeroize_on_drop::<Secret<[u8; 32]>>();
}
