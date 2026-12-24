use ums_db::ModulePool;

fn main() {
    let _access = |pool: &ModulePool| {
        let _ = &pool.pool;
    };
}
