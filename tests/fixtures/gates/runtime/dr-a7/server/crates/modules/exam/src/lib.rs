pub async fn bad() {
    let _tx = tenant_tx();
    tokio::spawn(async {});
}
