use ums_config::Secret;

fn main() {
    let secret = Secret::new(vec![1_u8, 2, 3]);
    let _ = format!("{secret:?}");
}
