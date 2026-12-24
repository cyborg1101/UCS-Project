pub async fn subscribe(conn: &mut sqlx::PgConnection) {
    let _ = sqlx::query("LISTEN exam_events").execute(conn).await;
}
