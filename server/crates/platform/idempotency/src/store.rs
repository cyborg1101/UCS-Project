//! Transaction-local idempotency operations (plan §5.9; SAD v3.2 §11.1, §12.3).
//!
//! The key row lives in `kernel.idempotency_key` inside the caller's
//! `tenant_tx` (P-07): a rollback removes the key with the rest of the work.
//! `purge_expired` calls the SECURITY DEFINER `kernel.purge_expired_idempotency`
//! function with an injected clock (IDM-06; scheduling is `KRN-09`).

use chrono::{DateTime, Utc};
use ums_db::{ModulePool, TenantTx, TxProfile};

use crate::{Claim, ClaimToken, IdemError, IdemKey, StoredResponse, DEFAULT_TTL_HOURS};

fn hex_encode(bytes: &[u8]) -> String {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        out.push(DIGITS[usize::from(byte >> 4)] as char);
        out.push(DIGITS[usize::from(byte & 0x0f)] as char);
    }
    out
}

fn hex_decode(text: &str) -> Result<Vec<u8>, IdemError> {
    if !text.len().is_multiple_of(2) {
        return Err(IdemError::Db(
            "stored response body is not valid hex".to_string(),
        ));
    }
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len() / 2);
    let mut index = 0;
    while index < bytes.len() {
        let high = hex_value(bytes[index])?;
        let low = hex_value(bytes[index + 1])?;
        out.push((high << 4) | low);
        index += 2;
    }
    Ok(out)
}

fn hex_value(byte: u8) -> Result<u8, IdemError> {
    match byte {
        b'0'..=b'9' => Ok(byte - b'0'),
        b'a'..=b'f' => Ok(byte - b'a' + 10),
        b'A'..=b'F' => Ok(byte - b'A' + 10),
        _ => Err(IdemError::Db(
            "stored response body is not valid hex".to_string(),
        )),
    }
}

/// Claim `key` for `req_hash` inside the caller's `tenant_tx`.
///
/// `INSERT ... ON CONFLICT DO NOTHING` returns no affected row when the key
/// already exists; the existing row is then locked with `SELECT ... FOR
/// UPDATE`, which waits for a concurrent transaction and sees its committed
/// result. Same hash and completed -> `Replay`; a different hash -> `Conflict`;
/// same hash still pending -> `Conflict`.
///
/// # Errors
/// Returns [`IdemError::Db`] when the database operation fails.
pub async fn claim(
    tx: &mut TenantTx,
    key: &IdemKey,
    req_hash: [u8; 32],
) -> Result<Claim, IdemError> {
    let tenant_id = tx.tenant_id().to_string();
    let hash_hex = hex_encode(&req_hash);
    let ttl_hours = DEFAULT_TTL_HOURS.to_string();
    let inserted = tx
        .execute_with(
            "INSERT INTO kernel.idempotency_key \
               (tenant_id, key, request_hash, status, created_at, expires_at) \
             VALUES ($1::uuid, $2, decode($3, 'hex'), 'pending', now(), \
                     now() + make_interval(hours => $4::int)) \
             ON CONFLICT (tenant_id, key) DO NOTHING",
            &[&tenant_id, key.as_str(), &hash_hex, &ttl_hours],
        )
        .await
        .map_err(|error| IdemError::Db(error.to_string()))?;
    if inserted > 0 {
        return Ok(Claim::Fresh(ClaimToken {
            key: key.clone(),
            request_hash: req_hash,
        }));
    }

    let row = tx
        .query_scalar_text_with(
            "SELECT encode(request_hash, 'hex') || ':' || status || ':' || \
                    coalesce(response_status::text, '') || ':' || \
                    coalesce(encode(response_body, 'hex'), '') \
               FROM kernel.idempotency_key \
              WHERE tenant_id = $1::uuid AND key = $2 \
              FOR UPDATE",
            &[&tenant_id, key.as_str()],
        )
        .await
        .map_err(|error| IdemError::Db(error.to_string()))?;
    let Some(row) = row else {
        return Err(IdemError::Db(
            "idempotency row disappeared after conflict".to_string(),
        ));
    };

    let mut parts = row.splitn(4, ':');
    let stored_hash = parts.next().unwrap_or_default();
    let status = parts.next().unwrap_or_default();
    let response_status = parts.next().unwrap_or_default();
    let response_body = parts.next().unwrap_or_default();

    if stored_hash != hash_hex {
        return Ok(Claim::Conflict);
    }
    if status != "completed" {
        // Same request still pending (an incomplete committed claim): treat as
        // a conflict so the caller retries with the same body later.
        return Ok(Claim::Conflict);
    }
    let status_code = response_status
        .parse::<u16>()
        .map_err(|_| IdemError::Db("stored response status is not a u16".to_string()))?;
    let body = hex_decode(response_body)?;
    Ok(Claim::Replay(StoredResponse {
        status: status_code,
        body,
    }))
}

/// Attach the stored `response` to a token returned by `claim`.
///
/// # Errors
/// Returns [`IdemError::Conflict`] when the token is no longer pending and
/// [`IdemError::Db`] when the update fails.
pub async fn complete(
    tx: &mut TenantTx,
    token: ClaimToken,
    response: &StoredResponse,
) -> Result<(), IdemError> {
    let tenant_id = tx.tenant_id().to_string();
    let status = response.status.to_string();
    let body_hex = hex_encode(&response.body);
    let hash_hex = hex_encode(&token.request_hash);
    let rows = tx
        .execute_with(
            "UPDATE kernel.idempotency_key \
                SET status = 'completed', response_status = $3::int, \
                    response_body = decode($4, 'hex') \
              WHERE tenant_id = $1::uuid AND key = $2 \
                AND request_hash = decode($5, 'hex') AND status = 'pending'",
            &[
                &tenant_id,
                token.key.as_str(),
                &status,
                &body_hex,
                &hash_hex,
            ],
        )
        .await
        .map_err(|error| IdemError::Db(error.to_string()))?;
    if rows == 0 {
        return Err(IdemError::Conflict(
            "claim token is not pending".to_string(),
        ));
    }
    Ok(())
}

/// Delete at most `batch` expired keys (`expires_at <= now`) using the
/// injected clock (`DEC-11`; scheduling is `KRN-09`).
///
/// # Errors
/// Returns [`IdemError::Db`] when the purge fails and
/// [`IdemError::InvalidKey`] when `batch` does not fit an `integer`.
pub async fn purge_expired(
    pool: &ModulePool,
    now: DateTime<Utc>,
    batch: usize,
) -> Result<usize, IdemError> {
    let batch = i32::try_from(batch)
        .map_err(|_| IdemError::InvalidKey("purge batch is too large".to_string()))?;
    let now_text = now.to_rfc3339();
    let batch_text = batch.to_string();
    let mut tx = pool
        .begin(TxProfile::Background)
        .await
        .map_err(|error| IdemError::Db(error.to_string()))?;
    let deleted = tx
        .query_scalar_i64_with(
            "SELECT kernel.purge_expired_idempotency($1::timestamptz, $2::int)::bigint",
            &[&now_text, &batch_text],
        )
        .await
        .map_err(|error| IdemError::Db(error.to_string()))?;
    tx.commit()
        .await
        .map_err(|error| IdemError::Db(error.to_string()))?;
    usize::try_from(deleted.max(0))
        .map_err(|_| IdemError::Db("purge returned a negative count".to_string()))
}
