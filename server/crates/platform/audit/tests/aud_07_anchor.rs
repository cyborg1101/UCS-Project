//! `AUD-07` acceptance test for `ums-audit` (plan §5.10; SAD v3.2 §15.5,
//! §18.7; `DEC-PF-17`): the WORM anchor is written to the `audit-anchor`
//! bucket through `ObjectStore` and carries the latest chained hash.
//!
//! Integration test requires Docker (SeaweedFS S3 gateway + sealed OpenBao +
//! PostgreSQL/PgBouncer); verified in Linux CI (`DEC-17`) and BLOCKED on a host
//! without Docker.
#![allow(clippy::expect_used, clippy::unwrap_used, clippy::panic)]

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use aws_sdk_s3::config::{BehaviorVersion, Credentials, Region};
use chrono::Utc;
use ums_audit::{
    append, chain_pending, AnchorPayload, Anchorer, AuditEntry, ANCHOR_SCHEMA,
    DEFAULT_ANCHOR_BUCKET,
};
use ums_config::{DbSettings, OpenBaoSource, Secret};
use ums_db::{
    tenant_tx, DbError, ModuleName, ModulePool, PoolSpec, TenantTx, TxContext, TxProfile,
};
use ums_object_store::{
    open_object, Bucket, Key, KeyWrapper, ObjectStore, OpenBaoKeyWrapper, S3ObjectStore,
};
use ums_problem::CorrelationId;
use ums_test_kit::db::TestDb;
use ums_test_kit::openbao::SealedOpenBao;
use ums_test_kit::seaweedfs::{
    SeaweedServer, SEAWEED_ACCESS_KEY, SEAWEED_REGION, SEAWEED_SECRET_KEY,
};
use uuid::Uuid;

const TENANT_A: &str = "11111111-1111-4111-8111-111111111111";
const CORRELATION: &str = "01JGZ0000000000000000000AB";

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

fn settings_for(db: &TestDb, user: &str, pgbouncer: bool) -> DbSettings {
    let port = if pgbouncer {
        db.pgbouncer_port().expect("PgBouncer is running")
    } else {
        db.host_port()
    };
    DbSettings {
        host: "127.0.0.1".to_string(),
        port,
        database: db.database().to_string(),
        user: user.to_string(),
        password: Secret::new(Vec::new()),
    }
}

fn raw_s3_client(endpoint: &str) -> aws_sdk_s3::Client {
    let credentials = Credentials::new(
        SEAWEED_ACCESS_KEY,
        SEAWEED_SECRET_KEY,
        None,
        None,
        "pf-t11-test",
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

struct AnchorEnv {
    _bao: SealedOpenBao,
    _seaweed: SeaweedServer,
    wrapper: Arc<OpenBaoKeyWrapper>,
    store: Arc<S3ObjectStore>,
    s3: aws_sdk_s3::Client,
}

impl AnchorEnv {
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
        let store = Arc::new(
            S3ObjectStore::new(
                &seaweed.endpoint(),
                SEAWEED_REGION,
                SEAWEED_ACCESS_KEY,
                SEAWEED_SECRET_KEY,
                wrapper.clone(),
                Duration::from_secs(10),
            )
            .expect("build S3ObjectStore"),
        );
        let s3 = raw_s3_client(&seaweed.endpoint());
        Self {
            _bao: bao,
            _seaweed: seaweed,
            wrapper,
            store,
            s3,
        }
    }

    async fn create_bucket(&self, bucket: &Bucket) {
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

// trace: PF-T11, AUD-07, SAD-15.5, SAD-18.7, DEC-PF-17
#[test]
fn aud_07_anchor_is_written_through_object_store_and_carries_latest_hash() {
    let _guard = container_guard();
    let tenant_a = Uuid::parse_str(TENANT_A).expect("tenant uuid");
    let db = TestDb::fresh_with_pgbouncer().expect("test database with PgBouncer");
    let mut admin = db.client_as("postgres").expect("postgres client");
    let env = AnchorEnv::start(&[TENANT_A]);
    let anchor_bucket = Bucket::encrypted(DEFAULT_ANCHOR_BUCKET).expect("encrypted audit-anchor");
    let rt = runtime();

    let report = rt.block_on(async {
        env.create_bucket(&anchor_bucket).await;

        let write_settings = settings_for(&db, "app_kernel", true);
        let write_pool = ModulePool::connect(
            &write_settings,
            &PoolSpec::new(ModuleName::Kernel, 2, TxProfile::Background),
        )
        .await
        .expect("write pool");
        let chainer_settings = settings_for(&db, "app_audit_chainer", false);
        let chainer_pool = ModulePool::connect(
            &chainer_settings,
            &PoolSpec::new(ModuleName::Audit, 1, TxProfile::Background),
        )
        .await
        .expect("chainer pool");
        let reader_settings = settings_for(&db, "audit_reader", false);
        let reader_pool = ModulePool::connect(
            &reader_settings,
            &PoolSpec::new(ModuleName::Audit, 2, TxProfile::Background),
        )
        .await
        .expect("audit_reader pool");

        let tx_ctx = TxContext {
            tenant_id: tenant_a,
            user_id: None,
            correlation_id: CorrelationId::parse(CORRELATION).expect("valid correlation id"),
            profile: TxProfile::Background,
        };
        for action in ["TEST.ANCHOR.1", "TEST.ANCHOR.2"] {
            tenant_tx(&write_pool, &tx_ctx, async |tx: &mut TenantTx| {
                append(tx, &AuditEntry::new(action))
                    .await
                    .map_err(|_| DbError::QueryFailed)
            })
            .await
            .expect("append entry");
        }
        let sealed = chain_pending(&chainer_pool, Some(tenant_a), 1000)
            .await
            .expect("chain pending entries");
        assert_eq!(sealed, 2, "both entries are chained before anchoring");

        let wrapper: Arc<dyn KeyWrapper> = env.wrapper.clone();
        let anchorer = Anchorer::new(reader_pool, env.store.clone(), wrapper).expect("anchorer");
        assert_eq!(anchorer.bucket().name(), DEFAULT_ANCHOR_BUCKET);
        assert!(anchorer.bucket().is_encrypted());

        let at = Utc::now();
        let report = anchorer
            .anchor_tenant(tenant_a, at)
            .await
            .expect("anchor tenant chain");
        assert_eq!(report.bucket, DEFAULT_ANCHOR_BUCKET);
        assert_eq!(report.chain_pos, 2);
        assert!(
            report.key.starts_with(&format!("anchors/{tenant_a}/")),
            "anchor key is scoped to the tenant: {}",
            report.key
        );

        // The object round-trips through ObjectStore and carries the latest hash.
        let key = Key::new(&report.key).expect("valid anchor key");
        let fetched = env
            .store
            .get(&anchor_bucket, &key)
            .await
            .expect("fetch anchor object");
        let aad = Anchorer::anchor_aad(&tenant_a, &anchor_bucket, &report.key);
        let plaintext = open_object(env.wrapper.as_ref(), &tenant_a, &fetched, &aad)
            .await
            .expect("open anchor object");
        assert_eq!(
            report.payload_bytes,
            plaintext.len(),
            "payload size matches the sealed plaintext"
        );
        let payload: AnchorPayload =
            serde_json::from_slice(&plaintext).expect("anchor payload is JSON");
        assert_eq!(payload.schema, ANCHOR_SCHEMA);
        assert_eq!(payload.tenant_id, tenant_a);
        assert_eq!(payload.chain_pos, 2);
        assert_eq!(payload.entry_hash_hex, report.entry_hash_hex);

        // The stored S3 object must not expose the hash or schema in plaintext.
        let raw = env
            .s3
            .get_object()
            .bucket(anchor_bucket.name())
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
            !raw.windows(payload.entry_hash_hex.len())
                .any(|window| window == payload.entry_hash_hex.as_bytes()),
            "the stored anchor must not contain the plaintext hash"
        );
        assert!(
            !raw.windows(ANCHOR_SCHEMA.len())
                .any(|window| window == ANCHOR_SCHEMA.as_bytes()),
            "the stored anchor must not contain the plaintext payload"
        );
        report
    });

    // The blocking admin client is used outside the async runtime.
    let tenant_text = TENANT_A.to_string();
    let tip: String = admin
        .query_one(
            "SELECT encode(entry_hash, 'hex')::text FROM audit.audit_entry
              WHERE tenant_id = $1::text::uuid AND chain_pos = 2",
            &[&tenant_text],
        )
        .expect("chain tip hash")
        .get(0);
    assert_eq!(
        report.entry_hash_hex, tip,
        "the anchor payload carries the latest chained hash"
    );
}
