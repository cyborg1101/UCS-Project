pub async fn leak(conn: &mut sqlx::PgConnection) {
    let _ = sqlx::query("SET search_path = exam").execute(conn).await;
}
