//! `OBJ-01..OBJ-05` and `OBJ-07` acceptance tests for `ums-object-store`
//! (plan §5.8; SAD v3.2 §15.4, §18.7, §25.2; `DEC-PF-15`, `DEC-PF-17`).
//!
//! Integration tests require Docker (SeaweedFS S3 gateway + sealed OpenBao +
//! PostgreSQL/PgBouncer for `OBJ-05`); they are verified in Linux CI (`DEC-17`)
//! and BLOCKED on a host without Docker. `OBJ-06` is optional and not written.
#![allow(clippy::expect_used, clippy::unwrap_used)]

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use aws_sdk_s3::config::{BehaviorVersion, Credentials, Region};
use ums_config::{DbSettings, OpenBaoSource, Secret};
use ums_crypto::Dek;
use ums_db::{tenant_tx, ModuleName, ModulePool, PoolSpec, TenantTx, TxContext, TxProfile};
use ums_object_store::{
    open_object, seal_object, Bucket, Key, KeyWrapper, ObjectStore, OpenBaoKeyWrapper,
    S3ObjectStore, StoreError, WrapError, WRAP_RETRY_AFTER_SECONDS,
};
use ums_problem::CorrelationId;
use ums_test_kit::db::{PgBouncerOptions, TestDb};
use ums_test_kit::openbao::SealedOpenBao;
use ums_test_kit::seaweedfs::{
    SeaweedServer, SEAWEED_ACCESS_KEY, SEAWEED_REGION, SEAWEED_SECRET_KEY,
};
use uuid::Uuid;

const TENANT_A: &str = "11111111-1111-4111-8111-111111111111";
const TENANT_B: &str = "22222222-2222-4222-8222-222222222222";
const TENANT_C: &str = "33333333-3333-4333-8333-333333333333";

/// Serialize container-backed tests in one test binary.
fn container_guard() -> MutexGuard<'static, ()> {
    static LOCK: Mutex<()> = Mutex::new(());
    LOCK.lock().unwrap_or_else(PoisonError::into_inner)
}

fn runtime() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("tokio runtime")
}

fn aad_for(tenant: &Uuid, bucket: &Bucket, key: &Key) -> Vec<u8> {
    format!("{tenant}:{}:{}", bucket.name(), key.as_str()).into_bytes()
}

fn raw_s3_client(endpoint: &str) -> aws_sdk_s3::Client {
    let credentials = Credentials::new(
        SEAWEED_ACCESS_KEY,
        SEAWEED_SECRET_KEY,
        None,
        None,
        "pf-t15-test",
    );
    let config = aws_sdk_s3::config::Builder::new()
        .behavior_version(BehaviorVersion::latest())
        .region(Region::new(SEAWEED_REGION))
        .credentials_provider(credentials)
        .endpoint_url(endpoint)
        .force_path_style(true)
        .build();
    aws_sdk_s3::Client::from_conf(config)
}

struct ObjEnv {
    bao: SealedOpenBao,
    _seaweed: SeaweedServer,
    token: String,
    wrapper: Arc<OpenBaoKeyWrapper>,
    store: S3ObjectStore,
    s3: aws_sdk_s3::Client,
}

impl ObjEnv {
    fn start(tenants: &[&str]) -> Self {
        let bao = SealedOpenBao::start().expect("start OpenBao");
        let init = bao.init(1, 1).expect("init OpenBao");
        let status = bao.seal_status().expect("seal status");
        if status.sealed {
            bao.unseal(&init.keys_b64[0]).expect("unseal OpenBao");
        }
        let token = init.root_token;
        bao.mount_transit(&token).expect("mount transit");
        for tenant in tenants {
            let key = OpenBaoKeyWrapper::transit_key_name(&Uuid::parse_str(tenant).unwrap());
            bao.ensure_transit_key(&token, &key)
                .expect("ensure tenant KEK");
        }
        let seaweed = SeaweedServer::start().expect("start SeaweedFS");
        let source = Arc::new(OpenBaoSource::new(
            bao.addr(),
            Secret::new(token.clone().into_bytes()),
            "secret",
        ));
        let wrapper = Arc::new(OpenBaoKeyWrapper::new(source, Duration::from_millis(500)));
        let store = S3ObjectStore::new(
            &seaweed.endpoint(),
            SEAWEED_REGION,
            SEAWEED_ACCESS_KEY,
            SEAWEED_SECRET_KEY,
            wrapper.clone(),
            Duration::from_secs(10),
        )
        .expect("build S3ObjectStore");
        let s3 = raw_s3_client(&seaweed.endpoint());
        Self {
            bao,
            _seaweed: seaweed,
            token,
            wrapper,
            store,
            s3,
        }
    }

    async fn create_bucket(&self, bucket: &Bucket) {
        // The S3 port can accept TCP before the gateway finishes initializing;
        // retry until CreateBucket succeeds or the bounded wait expires.
        let deadline = Instant::now() + Duration::from_secs(60);
        let outcome: Result<(), String> = loop {
            match self.s3.create_bucket().bucket(bucket.name()).send().await {
                Ok(_) => break Ok(()),
                Err(error) => {
                    let detail = format!("{error:?}");
                    if Instant::now() >= deadline {
                        break Err(detail);
                    }
                    tokio::time::sleep(Duration::from_millis(500)).await;
                }
            }
        };
        assert!(
            outcome.is_ok(),
            "create S3 bucket failed: {}",
            outcome.err().unwrap_or_default()
        );
    }
}

// trace: PF-T15, OBJ-01, SAD-15.4, SAD-18.7
#[test]
fn obj_01_put_then_get_returns_same_content_and_stored_object_has_no_plaintext() {
    let _guard = container_guard();
    let tenant = Uuid::parse_str(TENANT_A).unwrap();
    let env = ObjEnv::start(&[TENANT_A]);
    let bucket = Bucket::encrypted("quarantine").expect("encrypted bucket");
    let key = Key::new("obj-01/paper.bin").expect("valid key");
    let aad = aad_for(&tenant, &bucket, &key);
    let plaintext = b"OBJ-01-secret-plaintext-never-on-s3".to_vec();
    let rt = runtime();

    rt.block_on(async {
        env.create_bucket(&bucket).await;
        let sealed = seal_object(env.wrapper.as_ref(), &tenant, &plaintext, &aad)
            .await
            .expect("seal object");
        env.store
            .put(&bucket, &key, &sealed)
            .await
            .expect("put sealed object");
        let fetched = env
            .store
            .get(&bucket, &key)
            .await
            .expect("get sealed object");
        assert_eq!(fetched, sealed, "the stored envelope round-trips");
        let opened = open_object(env.wrapper.as_ref(), &tenant, &fetched, &aad)
            .await
            .expect("open object");
        assert_eq!(opened, plaintext, "decryption returns the same content");

        let raw = env
            .s3
            .get_object()
            .bucket(bucket.name())
            .key(key.as_str())
            .send()
            .await
            .expect("raw S3 get for plaintext check")
            .body
            .collect()
            .await
            .expect("collect raw body")
            .into_bytes();
        assert!(
            !raw.windows(plaintext.len())
                .any(|window| window == plaintext.as_slice()),
            "the stored object must not contain the plaintext"
        );
    });
}

// trace: PF-T15, OBJ-02, SAD-15.4
#[test]
fn obj_02_another_tenants_kek_cannot_unwrap_this_tenants_dek() {
    let _guard = container_guard();
    let tenant_a = Uuid::parse_str(TENANT_A).unwrap();
    let tenant_b = Uuid::parse_str(TENANT_B).unwrap();
    let env = ObjEnv::start(&[TENANT_A, TENANT_B]);
    let dek = Dek::generate().expect("generate DEK");
    let rt = runtime();

    rt.block_on(async {
        let wrapped = env
            .wrapper
            .wrap(&tenant_a, &dek)
            .await
            .expect("wrap DEK with tenant A KEK");
        let unwrapped = env
            .wrapper
            .unwrap(&tenant_a, &wrapped)
            .await
            .expect("tenant A can unwrap its own DEK");
        let sealed_with_original =
            ums_crypto::aead_seal(&dek, b"aad", b"check").expect("original DEK seals");
        let opened_with_unwrapped =
            ums_crypto::aead_open(&unwrapped, b"aad", &sealed_with_original)
                .expect("the unwrapped DEK opens what the original DEK sealed");
        assert_eq!(opened_with_unwrapped, b"check".to_vec());

        let rejected = match env.wrapper.unwrap(&tenant_b, &wrapped).await {
            Ok(_) => false,
            Err(WrapError::Rejected(_)) => true,
            Err(_) => false,
        };
        assert!(
            rejected,
            "another tenant's KEK must be rejected, not unwrap the DEK"
        );
    });
}

// trace: PF-T15, OBJ-03, SAD-15.4, SAD-25.2
#[test]
fn obj_03_destroying_the_tenant_kek_makes_objects_unreadable() {
    let _guard = container_guard();
    let tenant = Uuid::parse_str(TENANT_C).unwrap();
    let env = ObjEnv::start(&[TENANT_C]);
    let bucket = Bucket::encrypted("quarantine").expect("encrypted bucket");
    let key = Key::new("obj-03/shredded.bin").expect("valid key");
    let aad = aad_for(&tenant, &bucket, &key);
    let plaintext = b"OBJ-03-crypto-shredded-content".to_vec();
    let rt = runtime();

    rt.block_on(async {
        env.create_bucket(&bucket).await;
        let sealed = seal_object(env.wrapper.as_ref(), &tenant, &plaintext, &aad)
            .await
            .expect("seal object");
        env.store
            .put(&bucket, &key, &sealed)
            .await
            .expect("put sealed object");
        assert_eq!(
            open_object(env.wrapper.as_ref(), &tenant, &sealed, &aad)
                .await
                .expect("readable before key destruction"),
            plaintext
        );

        let transit_key = OpenBaoKeyWrapper::transit_key_name(&tenant);
        env.bao
            .destroy_transit_key(&env.token, &transit_key)
            .expect("destroy tenant KEK");

        let fetched = env
            .store
            .get(&bucket, &key)
            .await
            .expect("envelope still downloadable");
        let err = open_object(env.wrapper.as_ref(), &tenant, &fetched, &aad)
            .await
            .expect_err("object must be unreadable after KEK destruction");
        assert!(
            matches!(&err, StoreError::Wrap(WrapError::Rejected(_))),
            "expected a rejected wrap failure after crypto-shredding, got {err:?}"
        );
        assert_eq!(err.status(), 400);
    });
}

// trace: PF-T15, OBJ-04, DEC-PF-17, SAD-18.7
#[test]
fn obj_04_presigned_url_expires_after_ttl_and_encrypted_buckets_reject_presign() {
    let _guard = container_guard();
    let env = ObjEnv::start(&[TENANT_A]);
    let unencrypted = Bucket::unencrypted("exam-pkg").expect("unencrypted bucket");
    let encrypted = Bucket::encrypted("quarantine").expect("encrypted bucket");
    let key = Key::new("obj-04/presigned.txt").expect("valid key");
    let body = b"presigned-payload".to_vec();
    let rt = runtime();

    rt.block_on(async {
        env.create_bucket(&unencrypted).await;
        env.create_bucket(&encrypted).await;
        env.s3
            .put_object()
            .bucket(unencrypted.name())
            .key(key.as_str())
            .body(aws_sdk_s3::primitives::ByteStream::from(body.clone()))
            .send()
            .await
            .expect("seed object for presigned GET");

        let url = env
            .store
            .presign_get(&unencrypted, &key, Duration::from_secs(2))
            .await
            .expect("presign GET for an unencrypted bucket");
        let client = reqwest::Client::new();
        let first = client
            .get(url.as_str())
            .send()
            .await
            .expect("presigned GET before expiry");
        assert_eq!(
            first.status().as_u16(),
            200,
            "the fresh presigned URL works"
        );
        assert_eq!(first.bytes().await.expect("body").as_ref(), body.as_slice());

        let presign_put = env
            .store
            .presign_put(&unencrypted, &key, Duration::from_secs(2))
            .await
            .expect("presign PUT for an unencrypted bucket");
        assert!(presign_put.as_str().starts_with("http"));

        tokio::time::sleep(Duration::from_secs(3)).await;
        let deadline = Instant::now() + Duration::from_secs(5);
        let expired_status = loop {
            let response = client
                .get(url.as_str())
                .send()
                .await
                .expect("presigned GET after expiry");
            let status = response.status().as_u16();
            if status != 200 || Instant::now() >= deadline {
                break status;
            }
            tokio::time::sleep(Duration::from_millis(250)).await;
        };
        assert_ne!(
            expired_status, 200,
            "a presigned URL must stop working after its TTL"
        );
        assert!(
            (400..500).contains(&expired_status),
            "an expired presigned URL is refused with 4xx (got {expired_status})"
        );

        let err = env
            .store
            .presign_get(&encrypted, &key, Duration::from_secs(60))
            .await
            .expect_err("DEC-PF-17: encrypted buckets reject presigned GET");
        assert_eq!(
            err.status(),
            400,
            "presign on an encrypted bucket is 400: {err:?}"
        );
        let err = env
            .store
            .presign_put(&encrypted, &key, Duration::from_secs(60))
            .await
            .expect_err("DEC-PF-17: encrypted buckets reject presigned PUT");
        assert_eq!(
            err.status(),
            400,
            "presign on an encrypted bucket is 400: {err:?}"
        );
    });
}

// trace: PF-T15, OBJ-05, P-05, SAD-11.3
#[test]
fn obj_05_put_inside_tenant_tx_panics_in_test_mode() {
    let _guard = container_guard();
    let db = TestDb::fresh_with_pgbouncer_options(PgBouncerOptions {
        default_pool_size: 1,
        app_kernel_pool_size: 1,
        ..PgBouncerOptions::default()
    })
    .expect("test database with PgBouncer");
    let settings = DbSettings {
        host: "127.0.0.1".to_string(),
        port: db.pgbouncer_port().expect("PgBouncer is running"),
        database: db.database().to_string(),
        user: "app_kernel".to_string(),
        password: Secret::new(Vec::new()),
    };
    let spec = PoolSpec::new(ModuleName::Kernel, 1, TxProfile::Interactive);
    let env = ObjEnv::start(&[TENANT_A]);
    let bucket = Bucket::encrypted("quarantine").expect("encrypted bucket");
    let key = Key::new("obj-05/inside-tx.bin").expect("valid key");
    let body = ums_object_store::Sealed::from_parts(
        ums_object_store::ENVELOPE_SCHEMA_VERSION,
        ums_object_store::ENVELOPE_ALG,
        ums_object_store::Wrapped::new("vault:v1:stub"),
        [1_u8; 12],
        b"ciphertext".to_vec(),
    );
    let ctx = TxContext {
        tenant_id: Uuid::parse_str(TENANT_A).unwrap(),
        user_id: None,
        correlation_id: CorrelationId::parse("01JGZ0000000000000000000AB").expect("valid id"),
        profile: TxProfile::Interactive,
    };
    let rt = runtime();

    rt.block_on(async {
        env.create_bucket(&bucket).await;
    });
    let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        rt.block_on(async {
            let pool = ModulePool::connect(&settings, &spec)
                .await
                .expect("connect module pool");
            let _: Result<(), ums_db::DbError> =
                tenant_tx(&pool, &ctx, async |_tx: &mut TenantTx| {
                    let _ = env.store.put(&bucket, &key, &body).await;
                    Ok(())
                })
                .await;
        });
    }));
    assert!(
        outcome.is_err(),
        "P-05: an ObjectStore operation inside tenant_tx must panic in test mode"
    );
}

// trace: PF-T15, OBJ-07, DEC-PF-15, ADR-51, SAD-15.4
#[test]
fn obj_07_openbao_down_fails_fast_with_503_and_writes_no_partial_object() {
    let _guard = container_guard();
    let tenant = Uuid::parse_str(TENANT_A).unwrap();
    let env = ObjEnv::start(&[TENANT_A]);
    let bucket = Bucket::encrypted("quarantine").expect("encrypted bucket");
    let key = Key::new("obj-07/never-written.bin").expect("valid key");
    let aad = aad_for(&tenant, &bucket, &key);
    let rt = runtime();

    rt.block_on(async {
        env.create_bucket(&bucket).await;
    });
    // Stop the container outside the async runtime: the blocking container
    // client must not start its own runtime inside ours.
    env.bao.stop().expect("stop OpenBao");
    rt.block_on(async {
        let dek = Dek::generate().expect("generate DEK");
        let started = Instant::now();
        let err = env
            .wrapper
            .wrap(&tenant, &dek)
            .await
            .expect_err("wrap must fail when OpenBao is down");
        let elapsed = started.elapsed();
        assert!(
            elapsed <= Duration::from_secs(3),
            "OpenBao outage must fail fast, took {elapsed:?}"
        );
        assert_eq!(
            err,
            WrapError::Unavailable {
                retry_after_seconds: WRAP_RETRY_AFTER_SECONDS
            },
            "expected classified 503 + Retry-After"
        );
        assert_eq!(err.status(), 503);
        assert_eq!(err.retry_after_seconds(), Some(1));

        let seal_err = seal_object(env.wrapper.as_ref(), &tenant, b"never-written", &aad)
            .await
            .expect_err("sealing fails before any S3 write");
        assert_eq!(seal_err.status(), 503);
        assert_eq!(seal_err.retry_after_seconds(), Some(1));

        let raw = env
            .s3
            .get_object()
            .bucket(bucket.name())
            .key(key.as_str())
            .send()
            .await;
        assert!(
            raw.is_err(),
            "no partial object may be written when the wrap fails"
        );
    });
}
