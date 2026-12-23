use ums_crypto::Dek;

fn main() {
    let dek = Dek::from_bytes([0_u8; 32]);
    let _ = serde_json::to_string(&dek);
}
