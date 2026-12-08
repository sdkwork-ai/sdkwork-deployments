//! Revocation: the record, the served version, and the edge all retire together.
//!
//! What these tests pin is the part that cannot be seen from a type check:
//!
//! * a revoked certificate is recorded with **when and why**, because the list hides
//!   revoked rows and otherwise the row would be indistinguishable from a deletion;
//! * the served version stops being `ACTIVE` and its archive switch turns off, which
//!   is how the edge learns to withdraw the name;
//! * revoking twice is refused rather than allowed to overwrite the audit entry;
//! * an unknown reason is refused, because it is forwarded to the CA as a reason code.
//!
//! Requires `SDKWORK_DATABASE_TEST_POSTGRES_URL`; ignored by default.

mod common;

use sdkwork_database_id::SnowflakeIdGenerator;
use sdkwork_deploy_contract::{
    CertificateScope, ChallengePresentation, CreateAcmeAccountRequest, CreateCertificateRequest,
    DeployServiceErrorKind, RequestCertificateOrderRequest, ValidationMethod,
};
use sdkwork_intelligence_deploy_repository_sqlx::DeployRepository;
use sdkwork_intelligence_deploy_service::DeployRepositoryPort;

const TENANT_ID: i64 = 7;
const ORGANIZATION_ID: i64 = 9;
const VERSION_ID: i64 = 900_000_201;

async fn seed_domains(pool: &sqlx::PgPool) {
    sqlx::raw_sql(
        "INSERT INTO deploy_dns_zone (
            id,uuid,tenant_id,organization_id,apex_hostname,status
         ) VALUES (50,'zone-revoke',7,9,'example.com','ACTIVE');
         INSERT INTO deploy_domain (
            id,uuid,tenant_id,organization_id,zone_id,hostname_ascii,hostname_type,
            verification_status,verified_at,status
         ) VALUES
            (60,'domain-revoke',7,9,50,'api.example.com','EXACT','VERIFIED',NOW(),'ACTIVE');",
    )
    .execute(pool)
    .await
    .expect("seed revocation resources");
}

/// A certificate with one served, active version and an enabled archive switch — the
/// state revocation is supposed to dismantle.
async fn served_certificate(repository: &DeployRepository, pool: &sqlx::PgPool) -> String {
    repository
        .create_acme_account(
            TENANT_ID,
            &CreateAcmeAccountRequest {
                ca_profile: "LETS_ENCRYPT_STAGING".to_owned(),
                directory_url: "https://acme-staging-v02.api.letsencrypt.org/directory".to_owned(),
                contact_email: "ops@revoke.example".to_owned(),
                external_account_digest: None,
                owner_kind: None,
                owner_organization_id: None,
                owner_user_id: None,
                is_default: None,
            },
        )
        .await
        .expect("create the tenant's ACME account");
    let certificate_id = repository
        .create_certificate(
            TENANT_ID,
            Some(ORGANIZATION_ID),
            Some(11),
            "revoke-certificate",
            &CreateCertificateRequest {
                cert_name: "api.example.com".to_owned(),
                domain_ids: vec!["domain-revoke".to_owned()],
                requested_identifiers: Vec::new(),
                ca_profile: "LETS_ENCRYPT_STAGING".to_owned(),
                certificate_scope: CertificateScope::SingleDomain,
                validation_method: ValidationMethod::Dns01,
                preferred_key_algorithm: "ECDSA".to_owned(),
                auto_renew: true,
                renew_before_days: 30,
                provider_account_id: None,
                acme_account_id: None,
                challenge_presentation: ChallengePresentation::Managed,
            },
        )
        .await
        .expect("create certificate")
        .id;
    repository
        .request_certificate_order(
            TENANT_ID,
            &RequestCertificateOrderRequest {
                certificate_id: certificate_id.clone(),
                idempotency_key: "revoke-order".to_owned(),
                challenge_type: None,
            },
        )
        .await
        .expect("open the first order");

    let certificate_internal_id: i64 =
        sqlx::query_scalar("SELECT id FROM deploy_certificate WHERE uuid = $1")
            .bind(&certificate_id)
            .fetch_one(pool)
            .await
            .expect("read certificate id");
    sqlx::query(
        "INSERT INTO deploy_certificate_version
            (id, uuid, tenant_id, certificate_id, version_no, serial_sha256,
             fingerprint_sha256, spki_sha256, chain_sha256, issuer, subject,
             key_algorithm, not_before, not_after, secret_bundle_ref, status)
         VALUES ($1, $2, $3, $4, 1, $5, $6, $7, $8, 'CN=test CA', 'CN=api.example.com',
                 'ECDSA', NOW(), NOW() + INTERVAL '90 days', $9, 'ACTIVE')",
    )
    .bind(VERSION_ID)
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
    .bind(VERSION_ID)
    .bind(certificate_internal_id)
    .execute(pool)
    .await
    .expect("activate the certificate");
    sqlx::query(
        "UPDATE deploy_certificate_order SET status = 'VERSION_STORED'
          WHERE certificate_id = $1 AND status NOT IN ('VERSION_STORED','FAILED','CANCELLED')",
    )
    .bind(certificate_internal_id)
    .execute(pool)
    .await
    .expect("close the served order");
    // The archive switch is what the edge reads; revocation must turn it off.
    sqlx::query(
        "INSERT INTO deploy_certificate_archive
            (id, uuid, tenant_id, certificate_id, certificate_version_id, bundle_kind,
             drive_space_id, drive_folder_node_id, manifest_sha256, enabled, status,
             created_at, updated_at)
         VALUES (900000301, $1, $2, $3, $4, 'PUBLIC', 'space-served', 'folder-served',
                 $5, TRUE, 'ARCHIVED', NOW(), NOW())",
    )
    .bind(sdkwork_database_id::uuid_v4())
    .bind(TENANT_ID)
    .bind(certificate_internal_id)
    .bind(VERSION_ID)
    .bind("e".repeat(64))
    .execute(pool)
    .await
    .expect("record an enabled archive");
    certificate_id
}

async fn repository() -> (DeployRepository, sqlx::PgPool) {
    let pool = common::postgres_pool().await;
    seed_domains(&pool).await;
    let repository = DeployRepository::new(
        pool.clone(),
        SnowflakeIdGenerator::new(12).expect("Snowflake generator"),
        common::test_secret_key(),
    );
    (repository, pool)
}

/// The whole point: one call retires the record, the version, and the edge switch.
#[tokio::test]
#[ignore = "requires SDKWORK_DATABASE_TEST_POSTGRES_URL"]
async fn revoking_retires_the_record_the_version_and_the_edge_switch() {
    let (repository, pool) = repository().await;
    let certificate_id = served_certificate(&repository, &pool).await;

    let revoked = repository
        .revoke_certificate(TENANT_ID, &certificate_id, "KEY_COMPROMISE")
        .await
        .expect("revoke the certificate");
    assert_eq!(revoked.status, "REVOKED");

    let (reason, revoked_at): (Option<String>, Option<chrono::DateTime<chrono::Utc>>) =
        sqlx::query_as(
            "SELECT revocation_reason, revoked_at FROM deploy_certificate WHERE uuid = $1",
        )
        .bind(&certificate_id)
        .fetch_one(&pool)
        .await
        .expect("read the audit pair");
    assert_eq!(reason.as_deref(), Some("KEY_COMPROMISE"));
    assert!(revoked_at.is_some(), "the time is half of the audit entry");

    let version_status: String =
        sqlx::query_scalar("SELECT status FROM deploy_certificate_version WHERE id = $1")
            .bind(VERSION_ID)
            .fetch_one(&pool)
            .await
            .expect("read the version status");
    assert_eq!(
        version_status, "REVOKED",
        "a version still marked ACTIVE would keep serving a revoked certificate"
    );

    let enabled: bool = sqlx::query_scalar(
        "SELECT enabled FROM deploy_certificate_archive WHERE certificate_version_id = $1",
    )
    .bind(VERSION_ID)
    .fetch_one(&pool)
    .await
    .expect("read the archive switch");
    assert!(
        !enabled,
        "the edge withdraws the name only when this is off"
    );
}

/// Revoking twice would overwrite the original reason and time.
#[tokio::test]
#[ignore = "requires SDKWORK_DATABASE_TEST_POSTGRES_URL"]
async fn revoking_twice_is_refused() {
    let (repository, pool) = repository().await;
    let certificate_id = served_certificate(&repository, &pool).await;
    repository
        .revoke_certificate(TENANT_ID, &certificate_id, "SUPERSEDED")
        .await
        .expect("revoke once");

    let error = repository
        .revoke_certificate(TENANT_ID, &certificate_id, "PRIVILEGE_WITHDRAWN")
        .await
        .expect_err("a second revocation must be refused");
    assert_eq!(error.kind(), DeployServiceErrorKind::Conflict);
    assert!(
        format!("{error}").contains("CERTIFICATE_ALREADY_REVOKED"),
        "got: {error}"
    );

    let reason: Option<String> =
        sqlx::query_scalar("SELECT revocation_reason FROM deploy_certificate WHERE uuid = $1")
            .bind(&certificate_id)
            .fetch_one(&pool)
            .await
            .expect("read the reason");
    assert_eq!(
        reason.as_deref(),
        Some("SUPERSEDED"),
        "the first reason must survive"
    );
}

/// The audit view: a revoked certificate leaves the main list and is found here, with
/// the time and reason a customer question needs.
#[tokio::test]
#[ignore = "requires SDKWORK_DATABASE_TEST_POSTGRES_URL"]
async fn revoked_certificates_are_listed_only_by_the_audit_read() {
    let (repository, pool) = repository().await;
    let certificate_id = served_certificate(&repository, &pool).await;
    repository
        .revoke_certificate(TENANT_ID, &certificate_id, "KEY_COMPROMISE")
        .await
        .expect("revoke the certificate");

    // The serving list no longer shows it: that is what "revoked" means.
    let active = repository
        .list_certificates(TENANT_ID, 1, 20)
        .await
        .expect("list served certificates");
    assert!(
        active.items.iter().all(|item| item.id != certificate_id),
        "a revoked certificate must not appear in the serving list"
    );

    // The audit read does, and it carries the two fields that answer "when and why".
    let revoked = repository
        .list_revoked_certificates(TENANT_ID, 1, 20)
        .await
        .expect("list revoked certificates");
    assert_eq!(revoked.total, 1, "exactly one revocation was recorded");
    let row = revoked
        .items
        .iter()
        .find(|item| item.id == certificate_id)
        .expect("the revoked certificate must be listed");
    assert_eq!(row.status, "REVOKED");
    assert_eq!(row.revocation_reason.as_deref(), Some("KEY_COMPROMISE"));
    assert!(
        row.revoked_at.is_some(),
        "the timestamp is half of the audit answer"
    );
}

/// A reason the CA would reject must never reach the CA.
#[tokio::test]
#[ignore = "requires SDKWORK_DATABASE_TEST_POSTGRES_URL"]
async fn an_unknown_revocation_reason_is_refused() {
    let (repository, pool) = repository().await;
    let certificate_id = served_certificate(&repository, &pool).await;

    let error = repository
        .revoke_certificate(TENANT_ID, &certificate_id, "because I said so")
        .await
        .expect_err("free text is not a CA reason code");
    assert!(
        format!("{error}").contains("CERTIFICATE_REVOCATION_REASON_INVALID"),
        "got: {error}"
    );

    // Nothing was written: a refused revocation leaves the certificate serving.
    let status: String =
        sqlx::query_scalar("SELECT status FROM deploy_certificate WHERE uuid = $1")
            .bind(&certificate_id)
            .fetch_one(&pool)
            .await
            .expect("read the status");
    assert_eq!(status, "ACTIVE");
}
