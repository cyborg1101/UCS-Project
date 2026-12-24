use ums_db::{assert_outside_tx, ModulePool, TxProfile};

fn main() {
    assert_outside_tx("test");
    let _ = std::mem::size_of::<ModulePool>();
    let _ = TxProfile::Interactive;
}
