//! A manual renewal, end to end, for both presentation modes.
//!
//! "Renew now" on a managed certificate sets `renewal_status = PLANNED`; the
//! renewal sweep claims it, opens an order, and the issuance worker fulfils that
//! order. Whether the new version ever lands depends on something the console
//! never shows: **who presents the challenge**.
//!
//! * A `MANAGED` order is presented by the platform (a DNS account or the edge),
//!   and the worker can finish it unattended.
//! * A `MANUAL` order is parked after its TXT record is prepared — the worker
//!   refuses the claim until `presentation_ready_at` is set, and only an
//!   operator's `challenge/verify` sets that. A renewal sweep has no operator, so
//!   the order it opened can never be fulfilled unless the renewal path repeats
//!   the single-domain flow's two steps.
//!
//! The first test pins what works today. The second drives the manual mode and
//! states the question the fix has to answer. Requires
//! `SDKWORK_DATABASE_TEST_POSTGRES_URL`; ignored by default.

mod common;

use std::path::PathBuf;
use std::sync::Arc;

use sdkwork_database_config::{DatabaseConfig, DatabaseEngine};
use sdkwork_database_id::SnowflakeIdGenerator;
use sdkwork_database_lifecycle::LifecycleOrchestrator;
use sdkwork_database_spi::DefaultDatabaseModule;
use sdkwork_database_sqlx::DatabasePool;
use sdkwork_deploy_contract::{
    CertificateScope, ChallengePresentation, CreateAcmeAccountRequest, CreateCertificateRequest,
    RequestCertificateOrderRequest, ValidationMethod,
};
use sdkwork_intelligence_deploy_repository_sqlx::DeployRepository;
use sdkwork_intelligence_deploy_service::DeployRepositoryPort;
use sqlx::PgPool;

const TENANT_ID: i64 = 7;
const ORGANIZATION_ID: i64 = 9;
const WORKER_ID: &str = "manual-renewal-test-worker";

fn deploy_module() -> Arc<DefaultDatabaseModule> {
    let app_root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    Arc::new(DefaultDatabaseModule::from_app_root(&app_root).expect("load deploy database module"))
}

fn database_pool(pool: PgPool) -> DatabasePool {
    let url = std::env::var("SDKWORK_DATABASE_TEST_POSTGRES_URL").unwrap_or_default();
    DatabasePool::Postgres(
        pool,
        sdkwork_database_sqlx::PoolContext {
            config: DatabaseConfig {
                engine: DatabaseEngine::Postgres,
                url,
                ..DatabaseConfig::default()
            },
        },
    )
}

async fn migrated_repository() -> (DeployRepository, PgPool) {
    let pool = common::postgres_schema_pool().await;
    let module = deploy_module();
    let orchestrator = LifecycleOrchestrator::new(database_pool(pool.clone()), module.clone())
        .with_applied_by("sdkwork-deploy-manual-renewal-test");
    orchestrator
        .init()
        .await
        .expect("init on an empty schema must bootstrap the baseline");
    orchestrator
        .migrate()
        .await
        .expect("migrate must apply the full forward migration chain");
    seed_domain(&pool).await;
    let repository = DeployRepository::new(
        pool.clone(),
        SnowflakeIdGenerator::new(4).expect("Snowflake generator"),
        common::test_secret_key(),
    );
    seed_acme_account(&repository).await;
    (repository, pool)
}

async fn seed_domain(pool: &PgPool) {
    sqlx::raw_sql(
        "INSERT INTO deploy_dns_zone (id,uuid,tenant_id,organization_id,apex_hostname,status)
         VALUES (30,'zone-manual-renewal',7,9,'sdkwork.dev','ACTIVE');
         INSERT INTO deploy_domain (
            id,uuid,tenant_id,organization_id,zone_id,hostname_ascii,hostname_type,
            verification_status,verified_at,status
         ) VALUES
            (40,'domain-manual-renewal',7,9,30,'api.sdkwork.dev','EXACT','VERIFIED',NOW(),'ACTIVE');",
    )
    .execute(pool)
    .await
    .expect("seed domain resources");
}

async fn seed_acme_account(repository: &DeployRepository) {
    repository
        .create_acme_account(
            TENANT_ID,
            &CreateAcmeAccountRequest {
                ca_profile: "LETS_ENCRYPT_STAGING".to_owned(),
                directory_url: "https://acme-staging-v02.api.letsencrypt.org/directory".to_owned(),
                contact_email: "ops@manual-renewal.example".to_owned(),
                external_account_digest: None,
                owner_kind: None,
                owner_organization_id: None,
                owner_user_id: None,
                is_default: None,
            },
        )
        .await
        .expect("create the tenant's ACME account");
}

async fn create_certificate(
    repository: &DeployRepository,
    idempotency_key: &str,
    presentation: ChallengePresentation,
) -> String {
    repository
        .create_certificate(
            TENANT_ID,
            Some(ORGANIZATION_ID),
            Some(11),
            idempotency_key,
            &CreateCertificateRequest {
                cert_name: "api.sdkwork.dev".to_owned(),
                domain_ids: vec!["domain-manual-renewal".to_owned()],
                requested_identifiers: Vec::new(),
                ca_profile: "LETS_ENCRYPT_STAGING".to_owned(),
                certificate_scope: CertificateScope::SingleDomain,
                validation_method: ValidationMethod::Dns01,
                preferred_key_algorithm: "ECDSA".to_owned(),
                auto_renew: true,
                renew_before_days: 30,
                provider_account_id: None,
                acme_account_id: None,
                challenge_presentation: presentation,
            },
        )
        .await
        .expect("create certificate")
        .id
}

/// Records a served version so the certificate is `ACTIVE` with a current window.
///
/// The version rows are written directly, as the scheduler only reads the mirror
/// columns; a test that walked a real issuance would be asserting the CA path
/// rather than the renewal path under test.
async fn mark_issued(pool: &PgPool, certificate_id: &str) {
    let certificate_internal_id: i64 =
        sqlx::query_scalar("SELECT id FROM deploy_certificate WHERE uuid = $1")
            .bind(certificate_id)
            .fetch_one(pool)
            .await
            .expect("read certificate id");
    let version_id: i64 = 900_000_001;
    sqlx::query(
        "INSERT INTO deploy_certificate_version
            (id, uuid, tenant_id, certificate_id, version_no, serial_sha256, fingerprint_sha256,
             spki_sha256, chain_sha256, issuer, subject, key_algorithm, not_before, not_after,
             secret_bundle_ref, status)
         VALUES ($1, $2, $3, $4, 1, $5, $6, $7, $8, 'CN=test CA', 'CN=api.sdkwork.dev',
                 'ECDSA', NOW(), NOW() + INTERVAL '90 days', $9, 'ACTIVE')",
    )
    .bind(version_id)
    // The uuid column is VARCHAR(36): the served version needs a real uuid, and a
    // certificate id joined with a suffix overflows it.
    .bind(sdkwork_database_id::uuid_v4())
    .bind(TENANT_ID)
    .bind(certificate_internal_id)
    .bind("a".repeat(64))
    .bind("b".repeat(64))
    .bind("c".repeat(64))
    .bind("d".repeat(64))
    .bind(format!("secret://tls/{certificate_id}/v1"))
    .execute(pool)
    .await
    .expect("insert the served version");
    sqlx::query(
        "UPDATE deploy_certificate
            SET current_version_id = $1, status = 'ACTIVE', renewal_status = 'NONE',
                active_not_before = NOW(), active_not_after = NOW() + INTERVAL '90 days'
          WHERE id = $2",
    )
    .bind(version_id)
    .bind(certificate_internal_id)
    .execute(pool)
    .await
    .expect("activate the certificate");
}

async fn now_rfc3339(pool: &PgPool) -> String {
    // Rendered by Postgres in RFC 3339 rather than by its default `::text` form:
    // the sweep parses its instant, and the default rendering (`…+00`) is not
    // parseable as one.
    sqlx::query_scalar(
        "SELECT to_char(clock_timestamp() AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS.MS\"Z\"')",
    )
    .fetch_one(pool)
    .await
    .expect("read the database clock")
}

// ---------------------------------------------------------------------------
// What works today
// ---------------------------------------------------------------------------

/// A managed renewal reaches an order without an operator, and the order it opens
/// is presented by the platform, so the worker may fulfil it unattended.
#[tokio::test]
#[ignore = "requires SDKWORK_DATABASE_TEST_POSTGRES_URL"]
async fn a_managed_renewal_opens_a_platform_presented_order() {
    let (repository, pool) = migrated_repository().await;
    let certificate_id = create_certificate(
        &repository,
        "managed-renewal",
        ChallengePresentation::Managed,
    )
    .await;
    mark_issued(&pool, &certificate_id).await;

    repository
        .renew_certificate(TENANT_ID, &certificate_id)
        .await
        .expect("planning a renewal for an ACTIVE certificate must be allowed");
    let planned: String =
        sqlx::query_scalar("SELECT renewal_status FROM deploy_certificate WHERE uuid = $1")
            .bind(&certificate_id)
            .fetch_one(&pool)
            .await
            .expect("read the planned renewal");
    assert_eq!(
        planned, "PLANNED",
        "the operator's request must become pending work"
    );

    let claims = repository
        .claim_due_certificate_renewals(WORKER_ID, 50, 300, &now_rfc3339(&pool).await)
        .await
        .expect("the sweep must run");
    assert_eq!(
        claims.len(),
        1,
        "the requested renewal must be claimed: {claims:?}"
    );
    assert_eq!(claims[0].certificate_uuid, certificate_id);

    let order = repository
        .request_certificate_order(
            TENANT_ID,
            &RequestCertificateOrderRequest {
                certificate_id: certificate_id.clone(),
                idempotency_key: format!("renew:{}", claims[0].renewal_uuid),
                challenge_type: None,
            },
        )
        .await
        .expect("open the renewal order");
    let presentation_mode: String = sqlx::query_scalar(
        "SELECT presentation_mode FROM deploy_certificate_order WHERE uuid = $1",
    )
    .bind(&order.id)
    .fetch_one(&pool)
    .await
    .expect("read the order's presentation mode");
    assert_eq!(
        presentation_mode, "MANAGED",
        "a managed certificate renews through a platform-presented order"
    );
    let ready_at: Option<String> = sqlx::query_scalar(
        "SELECT presentation_ready_at::text FROM deploy_certificate_order WHERE uuid = $1",
    )
    .bind(&order.id)
    .fetch_one(&pool)
    .await
    .expect("read the release marker");
    assert!(
        ready_at.is_none(),
        "a managed order never needs an operator release, and must not carry one"
    );
}

// ---------------------------------------------------------------------------
// The manual mode
// ---------------------------------------------------------------------------

/// A manual certificate's renewal opens an order nobody can release.
///
/// This is the defect the console fix has to answer: the sweep opens a `MANUAL`
/// order (because the certificate says so), the order parks after its TXT is
/// prepared, and the worker's claim predicate refuses it until an operator calls
/// `challenge/verify`. Nothing in the renewal path makes that call, so a manual
/// certificate's "renew now" waits for a human who was never told to publish the
/// new record — a new record that, unlike the first issuance, the console never
/// showed.
///
/// The assertions below are the evidence: the order is `MANUAL`, it is parked
/// with no release, and a worker pass cannot claim it.
#[tokio::test]
#[ignore = "requires SDKWORK_DATABASE_TEST_POSTGRES_URL"]
async fn a_manual_renewal_parks_an_order_the_renewal_path_cannot_release() {
    let (repository, pool) = migrated_repository().await;
    let certificate_id =
        create_certificate(&repository, "manual-renewal", ChallengePresentation::Manual).await;
    mark_issued(&pool, &certificate_id).await;

    repository
        .renew_certificate(TENANT_ID, &certificate_id)
        .await
        .expect("planning a renewal for an ACTIVE manual certificate must be allowed");
    let claims = repository
        .claim_due_certificate_renewals(WORKER_ID, 50, 300, &now_rfc3339(&pool).await)
        .await
        .expect("the sweep must run");
    assert_eq!(
        claims.len(),
        1,
        "the manual renewal must be claimed: {claims:?}"
    );

    let order = repository
        .request_certificate_order(
            TENANT_ID,
            &RequestCertificateOrderRequest {
                certificate_id: certificate_id.clone(),
                idempotency_key: format!("renew:{}", claims[0].renewal_uuid),
                challenge_type: None,
            },
        )
        .await
        .expect("open the renewal order");

    let (presentation_mode, ready_at): (String, Option<String>) = sqlx::query_as(
        "SELECT presentation_mode, presentation_ready_at::text
           FROM deploy_certificate_order WHERE uuid = $1",
    )
    .bind(&order.id)
    .fetch_one(&pool)
    .await
    .expect("read the renewal order");
    assert_eq!(
        presentation_mode, "MANUAL",
        "the order copies the certificate's presentation mode, which is the root of the trap"
    );
    assert!(
        ready_at.is_none(),
        "nobody released it: a renewal sweep has no operator to publish the new TXT"
    );

    // Once the first pass records the CA order URL and the TXT records, the order
    // is parked: it stays invisible to every later worker pass until someone
    // releases it, and a renewal sweep has no such someone. The console-facing
    // read model meanwhile says only "planned".
    sqlx::query(
        "UPDATE deploy_certificate_order
            SET external_order_url = 'https://ca.invalid/acme/order/renewal-1'
          WHERE uuid = $1",
    )
    .bind(&order.id)
    .execute(&pool)
    .await
    .expect("mark the order as prepared");
    let claimable_after_preparing: bool = sqlx::query_scalar(
        "SELECT (o.presentation_mode <> 'MANUAL'
                 OR o.external_order_url IS NULL
                 OR o.presentation_ready_at IS NOT NULL)
           FROM deploy_certificate_order o WHERE o.uuid = $1",
    )
    .bind(&order.id)
    .fetch_one(&pool)
    .await
    .expect("evaluate the claim predicate after preparation");
    assert!(
        !claimable_after_preparing,
        "a prepared manual renewal waits on an operator and must not be claimable"
    );

    let status: String =
        sqlx::query_scalar("SELECT renewal_status FROM deploy_certificate WHERE uuid = $1")
            .bind(&certificate_id)
            .fetch_one(&pool)
            .await
            .expect("read the renewal status");
    // `PROCESSING` is the sweep's "a worker holds this", and it persists because the
    // worker that would have moved on never gets the order. Either way the console
    // reads a renewal in flight with no order it can release.
    assert!(
        matches!(status.as_str(), "PLANNED" | "PROCESSING"),
        "the certificate sits in a renewal state no operator can advance, got {status}"
    );
    assert_ne!(
        status, "NONE",
        "the renewal must not have been quietly dropped"
    );
}
