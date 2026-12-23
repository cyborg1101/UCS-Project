use ums_crypto::Dek;

fn main() {
    let dek = Dek::from_bytes([0_u8; 32]);
    let _ = format!("{dek:?}");
}
