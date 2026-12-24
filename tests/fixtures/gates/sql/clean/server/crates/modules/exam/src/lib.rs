//! Allowed constructs only; comments naming SET or LISTEN are ignored.
pub async fn allowed(conn: &mut sqlx::PgConnection) {
    // SET search_path = exam; LISTEN exam_events;
    let _ = sqlx::query("SELECT set_config('app.tenant_id', $1, true)")
        .execute(conn)
        .await;
    let _ = sqlx::query("SET LOCAL lock_timeout = '2s'")
        .execute(conn)
        .await;
    let _ = sqlx::query("UPDATE exam.exam_paper\nSET title = $1")
        .execute(conn)
        .await;
    let _ = sqlx::query("SELECT current_setting('app.tenant_id', true)")
        .execute(conn)
        .await;
}
