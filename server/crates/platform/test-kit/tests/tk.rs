//! Acceptance tests for `PF-T02` (`TK-01`, `TK-02`, `TK-03`, `TK-04`, `TK-06`)
//! plus the tenant fixtures and the test-environment boot-time reference.
//!
//! The container-backed tests require a Docker daemon (`DEC-17`: Linux GitHub
//! Actions `ubuntu-latest`). A host without Docker reports them BLOCKED.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Instant;

use base64::Engine as _;
use serde_json::{json, Value};

use ums_test_kit::db::TestDb;
use ums_test_kit::environment::TestEnvironment;
use ums_test_kit::issuer::TestIssuer;
use ums_test_kit::openbao::{CountingOpenBao, OpenBaoCall, OpenBaoClient, SealedOpenBao};
use ums_test_kit::tenants::Tenants;
use ums_test_kit::TestKitResult;

/// Container tests in this file are serialized so the runner never starts all
/// six containers twice over while two tests race for the same Docker daemon.
static CONTAINER_LOCK: Mutex<()> = Mutex::new(());

fn container_guard() -> MutexGuard<'static, ()> {
    CONTAINER_LOCK
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
}

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../..")
        .to_path_buf()
}

fn target_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../target")
        .to_path_buf()
}

fn b64url_json(value: &Value) -> TestKitResult<String> {
    let bytes = serde_json::to_vec(value)?;
    Ok(base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(bytes))
}

/// Verify payloads with the independent Node `jose` reference (`DEC-PF-01`).
///
/// `jose` is installed into `server/target/tk-jose-reference` once and cached;
/// the checked-in script is `tests/reference/verify.mjs`.
fn node_jose_reference(input: &Value) -> TestKitResult<Value> {
    let cache = target_dir().join("tk-jose-reference");
    std::fs::create_dir_all(&cache)?;
    let node_modules = cache.join("node_modules").join("jose");
    if !node_modules.is_dir() {
        let npm = if cfg!(windows) { "npm.cmd" } else { "npm" };
        let status = Command::new(npm)
            .args([
                "install",
                "--prefix",
                &cache.to_string_lossy(),
                "--no-save",
                "--no-audit",
                "--no-fund",
                "jose@6.3.1",
            ])
            .status()?;
        if !status.success() {
            return Err(format!("npm install jose@6.3.1 failed with {status}").into());
        }
    }
    let script_source = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/reference/verify.mjs");
    let script = cache.join("verify.mjs");
    std::fs::copy(&script_source, &script)?;

    let mut child = Command::new("node")
        .arg(&script)
        .current_dir(&cache)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    {
        let stdin = child
            .stdin
            .as_mut()
            .ok_or("node reference: stdin was not piped")?;
        serde_json::to_writer(stdin, input)?;
    }
    let output = child.wait_with_output()?;
    if !output.status.success() {
        return Err(format!(
            "node jose reference failed with {}: {}",
            output.status,
            String::from_utf8_lossy(&output.stderr)
        )
        .into());
    }
    Ok(serde_json::from_slice(&output.stdout)?)
}

// trace: PF-T02, TK-01, SAD-12.9, SAD-22.1
#[test]
fn tk_01_fresh_db_has_chain_checksum_applied() -> TestKitResult<()> {
    let _serial = container_guard();
    let db = TestDb::fresh()?;
    let root = db.root().to_path_buf();

    let migrations = ums_migrate::discover(&root.join("db/migrations"), &root).map_err(
        |issues| -> Box<dyn std::error::Error + Send + Sync> {
            issues
                .iter()
                .map(|issue| format!("{}: {}", issue.rule, issue.message))
                .collect::<Vec<_>>()
                .join("; ")
                .into()
        },
    )?;

    let mut client = db.client_as("migrator")?;
    let rows = client.query(
        "SELECT key, checksum FROM platform.schema_migration ORDER BY key",
        &[],
    )?;
    let mut recorded: BTreeMap<String, String> = BTreeMap::new();
    for row in &rows {
        recorded.insert(row.get(0), row.get(1));
    }
    assert_eq!(
        recorded.len(),
        migrations.len(),
        "every migration must be recorded in platform.schema_migration"
    );
    for migration in &migrations {
        assert_eq!(
            recorded.get(&migration.key),
            Some(&migration.checksum),
            "chain checksum mismatch for {}",
            migration.key
        );
    }

    // Real roles from db/bootstrap: an application role must connect.
    let mut app = db.client_as("app_tenancy")?;
    let one: i32 = app.query_one("SELECT 1", &[])?.get(0);
    assert_eq!(one, 1, "app_tenancy must connect to the fresh database");

    // The development seed applies on the fresh chain and yields AA and BB.
    db.seed_dev()?;
    let mut superuser = db.client_as("postgres")?;
    let tenants: i64 = superuser
        .query_one("SELECT count(*) FROM tenancy.tenant", &[])?
        .get(0);
    assert_eq!(
        tenants, 2,
        "db/seeds/dev must create exactly the two development tenants"
    );
    Ok(())
}

// trace: PF-T02, TK-02, SAD-13.1, SAD-22.1
#[test]
fn tk_02_pgbouncer_app_kernel_succeeds_unknown_role_fails() -> TestKitResult<()> {
    let _serial = container_guard();
    let db = TestDb::fresh_with_pgbouncer()?;
    let port = db
        .pgbouncer_port()
        .ok_or("TestDb::fresh_with_pgbouncer returned no PgBouncer port")?;
    assert_ne!(port, 0, "PgBouncer port must be mapped");

    let url = db
        .pgbouncer_url("app_kernel")
        .ok_or("PgBouncer URL for app_kernel missing")?;
    let mut client = postgres::Client::connect(&url, postgres::NoTls)?;
    let who: String = client.query_one("SELECT current_user", &[])?.get(0);
    assert_eq!(
        who, "app_kernel",
        "must connect through PgBouncer as app_kernel"
    );

    let bad_url = db
        .pgbouncer_url("ucs_no_such_role")
        .ok_or("PgBouncer URL template missing")?;
    let bad = postgres::Client::connect(&bad_url, postgres::NoTls);
    assert!(
        bad.is_err(),
        "a nonexistent role must not connect through PgBouncer"
    );
    Ok(())
}

// trace: PF-T02, TK-03, SAD-15.4, SAD-22.1
#[test]
fn tk_03_sealed_openbao_unseals_with_three_of_five_shares() -> TestKitResult<()> {
    let _serial = container_guard();
    let bao = SealedOpenBao::start()?;

    let initial = bao.seal_status()?;
    assert!(initial.sealed, "OpenBao must start sealed (not dev mode)");

    let init = bao.init(5, 3)?;
    assert_eq!(init.keys_b64.len(), 5, "init must return five shares");
    assert!(!init.root_token.is_empty(), "init must return a root token");

    // Re-seal so the unseal path is exercised from a sealed server.
    bao.seal(&init.root_token)?;
    let sealed = bao.seal_status()?;
    assert!(sealed.sealed, "the server must be sealed before unsealing");
    assert_eq!(sealed.shares, 5, "five shares must be configured");
    assert_eq!(sealed.threshold, 3, "threshold must be three");

    let after_one = bao.unseal(&init.keys_b64[0])?;
    assert!(after_one.sealed, "one share must not unseal");
    assert_eq!(after_one.progress, 1, "one share must be counted");

    let after_two = bao.unseal(&init.keys_b64[1])?;
    assert!(after_two.sealed, "two of five shares must not unseal");
    assert_eq!(after_two.progress, 2, "two shares must be counted");

    let after_three = bao.unseal(&init.keys_b64[2])?;
    assert!(
        !after_three.sealed,
        "three of five shares must unseal the server"
    );
    assert_eq!(after_three.progress, 0, "progress resets after unsealing");
    Ok(())
}

// trace: PF-T02, TK-04, SAD-22.1, DEC-PF-01
#[test]
fn tk_04_test_issuer_verifies_with_independent_jose_reference() -> TestKitResult<()> {
    let issuer = TestIssuer::new("ucs-test-kid");
    let jwk = issuer.public_jwk();
    let jkt = issuer.jkt();
    assert!(!jkt.is_empty(), "jkt must be derived from the public JWK");

    let claims = json!({
        "iss": "ucs-test",
        "aud": "ucs-test",
        "sub": "user-0001",
        "tenant_id": "00000000-0000-7000-8000-0000000000aa",
        "iat": 1_700_000_000_i64,
        "exp": 4_102_444_800_i64,
        "cnf": { "jkt": jkt },
    });
    let token = issuer.sign_jwt(&claims)?;
    let dpop = issuer.sign_dpop(
        "POST",
        "https://api.ucs.test/api/v1/exams",
        1_700_000_000,
        "ucs-jti-1",
        Some("ucs-nonce-1"),
    )?;
    let tampered_signature = TestIssuer::tamper_signature(&token)?;
    let tampered_payload = TestIssuer::tamper_payload(&token, |payload| {
        payload["sub"] = Value::String("attacker".to_string());
    })?;
    let tampered_dpop = TestIssuer::tamper_signature(&dpop)?;
    let unsigned = format!(
        "{}.{}.",
        b64url_json(&json!({"alg":"none","typ":"JWT"}))?,
        b64url_json(&claims)?
    );

    let reference = node_jose_reference(&json!({
        "jwk": jwk,
        "jwk_thumbprint": true,
        "token": token,
        "dpop": dpop,
        "unsigned": unsigned,
        "tampered": {
            "signature": tampered_signature,
            "payload": tampered_payload,
        },
        "dpop_tampered": {
            "signature": tampered_dpop,
        },
    }))?;

    assert_eq!(
        reference.pointer("/jkt/ok"),
        Some(&Value::Bool(true)),
        "the reference must compute the thumbprint: {reference}"
    );
    let reference_jkt = reference
        .pointer("/jkt/value")
        .and_then(Value::as_str)
        .ok_or("node reference returned no jkt value")?;
    assert_eq!(
        reference_jkt, jkt,
        "RFC 7638 thumbprint must match the independent reference"
    );

    assert_eq!(
        reference.pointer("/token/ok"),
        Some(&Value::Bool(true)),
        "jose must verify the TestIssuer token: {reference}"
    );
    assert_eq!(
        reference.pointer("/token/protectedHeader/alg"),
        Some(&json!("ES256"))
    );
    assert_eq!(
        reference.pointer("/token/protectedHeader/kid"),
        Some(&json!("ucs-test-kid"))
    );
    assert_eq!(
        reference.pointer("/token/payload/sub"),
        Some(&json!("user-0001"))
    );
    assert_eq!(
        reference.pointer("/token/payload/cnf/jkt"),
        Some(&json!(jkt))
    );

    assert_eq!(
        reference.pointer("/dpop/ok"),
        Some(&Value::Bool(true)),
        "jose must verify the DPoP proof: {reference}"
    );
    assert_eq!(
        reference.pointer("/dpop/protectedHeader/typ"),
        Some(&json!("dpop+jwt"))
    );
    assert_eq!(reference.pointer("/dpop/payload/htm"), Some(&json!("POST")));
    assert_eq!(
        reference.pointer("/dpop/payload/nonce"),
        Some(&json!("ucs-nonce-1"))
    );

    for pointer in [
        "/unsigned/ok",
        "/tampered_signature/ok",
        "/tampered_payload/ok",
        "/dpop_tampered_signature/ok",
    ] {
        assert_eq!(
            reference.pointer(pointer),
            Some(&Value::Bool(false)),
            "malformed token must be rejected at {pointer}: {reference}"
        );
    }
    Ok(())
}

/// A fake client so `TK-06` proves the decorator alone (no container needed).
#[derive(Debug)]
struct FakeOpenBao {
    reply: Result<String, String>,
}

impl OpenBaoClient for FakeOpenBao {
    fn request(&self, _method: &str, _path: &str, _body: Option<&str>) -> Result<String, String> {
        self.reply.clone()
    }
}

// trace: PF-T02, TK-06, SAD-5.16, SAD-22.1
#[test]
fn tk_06_openbao_counting_decorator_records_calls() -> TestKitResult<()> {
    let counted = CountingOpenBao::new(FakeOpenBao {
        reply: Ok("{\"sealed\":true}".to_string()),
    });
    assert_eq!(counted.call_count(), 0, "a fresh decorator starts at zero");

    assert_eq!(
        counted.request("GET", "/v1/sys/seal-status", None),
        Ok("{\"sealed\":true}".to_string())
    );
    assert!(counted
        .request("PUT", "/v1/sys/unseal", Some("{\"key\":\"share-1\"}"))
        .is_ok());
    assert_eq!(
        counted.call_count(),
        2,
        "the decorator must record every call"
    );
    assert_eq!(
        counted.calls(),
        vec![
            OpenBaoCall {
                method: "GET".to_string(),
                path: "/v1/sys/seal-status".to_string(),
            },
            OpenBaoCall {
                method: "PUT".to_string(),
                path: "/v1/sys/unseal".to_string(),
            },
        ]
    );

    counted.reset();
    assert_eq!(
        counted.call_count(),
        0,
        "reset must clear the recorded calls"
    );

    // A failing call is still a call and must be recorded.
    let failing = CountingOpenBao::new(FakeOpenBao {
        reply: Err("connection refused".to_string()),
    });
    assert!(failing.request("GET", "/v1/sys/seal-status", None).is_err());
    assert_eq!(
        failing.call_count(),
        1,
        "a failed call must still be counted"
    );
    Ok(())
}

// trace: PF-T02, Tenants, SAD-12.9
#[test]
fn tenants_aa_bb_match_dev_seed() {
    let [aa, bb] = Tenants::aa_bb();
    assert_eq!(aa.id, "00000000-0000-7000-8000-0000000000aa");
    assert_eq!(aa.code, "AA");
    assert_eq!(aa.name_ar, "جامعة ألفا");
    assert_eq!(aa.name_en, "Alpha University");
    assert_eq!(aa.status, "ACTIVE");

    assert_eq!(bb.id, "00000000-0000-7000-8000-0000000000bb");
    assert_eq!(bb.code, "BB");
    assert_eq!(bb.name_ar, "جامعة بيتا");
    assert_eq!(bb.name_en, "Beta University");
    assert_eq!(bb.status, "ACTIVE");

    assert_ne!(aa.id, bb.id, "the two development tenants must be distinct");
    assert_ne!(aa.code, bb.code);

    // Keep the fixture traceable to the checked-in seed file.
    let seed =
        std::fs::read_to_string(repo_root().join("db/seeds/dev/V202612061000__dev_tenants.sql"));
    if let Ok(sql) = seed {
        for tenant in [aa, bb] {
            assert!(
                sql.contains(tenant.id),
                "seed file must contain {}",
                tenant.id
            );
            assert!(
                sql.contains(tenant.code),
                "seed file must contain {}",
                tenant.code
            );
        }
    }
}

// trace: PF-T02, boot-time-reference, SAD-22.1
#[test]
fn tk_boot_time_reference() -> TestKitResult<()> {
    // Every container image is pinned by digest (SAD §15.7, plan §7.2), and the
    // two images already in deploy/compose/compose.dev.yaml must agree.
    let pins = ums_test_kit::containers::all();
    assert_eq!(pins.len(), 6, "all six test-kit images must be declared");
    for pin in pins {
        assert_eq!(
            pin.digest.len(),
            7 + 64,
            "{} must be pinned by a sha256 digest",
            pin.reference()
        );
        assert!(pin.digest.starts_with("sha256:"));
        assert!(pin.reference().contains("@sha256:"));
        assert!(pin.digest[7..].chars().all(|c| c.is_ascii_hexdigit()));
    }
    let compose = std::fs::read_to_string(repo_root().join("deploy/compose/compose.dev.yaml"))?;
    assert!(
        compose.contains(ums_test_kit::containers::POSTGRES.digest),
        "PostgreSQL digest must match deploy/compose/compose.dev.yaml"
    );
    assert!(
        compose.contains(ums_test_kit::containers::PGBOUNCER.digest),
        "PgBouncer digest must match deploy/compose/compose.dev.yaml"
    );

    let _serial = container_guard();
    let started = Instant::now();
    let _environment = TestEnvironment::start()?;
    let millis = started.elapsed().as_millis();
    let line = format!("TK_BOOT_TIME_MS={millis}\n");
    let dir = target_dir();
    std::fs::create_dir_all(&dir)?;
    std::fs::write(dir.join("tk-boot-time.txt"), &line)?;
    println!("TK_BOOT_TIME_MS={millis}");
    Ok(())
}
