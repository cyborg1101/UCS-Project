use ums_db::TenantTx;

fn main() {
    let _access = |tx: &mut TenantTx| {
        let _ = &tx.inner;
        let _ = &tx.pool;
        let _ = &tx.release;
    };
}
