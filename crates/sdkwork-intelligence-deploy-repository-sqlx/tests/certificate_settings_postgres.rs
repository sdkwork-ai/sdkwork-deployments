//! The certificate settings an operator may change, and the rollback that keeps a
//! failed creation from leaving an orphan row.
//!
//! Both behaviours live in the repository, so both are pinned here against a real
//! PostgreSQL: a partial PATCH has to leave the columns it did not name alone, and
//! the rollback has to refuse a certificate that already carries an order — the
//! two ways this could go wrong are "silently reset a setting" and "delete work
//! that progressed", and neither is visible from a type check.
//!
//! Requires `SDKWORK_DATABASE_TEST_POSTGRES_URL`; ignored by default.

mod common;

use sdkwork_database_id::SnowflakeIdGenerator;
use sdkwork_deploy_contract::{
    CertificateScope, ChallengePresentation, CreateAcmeAccountRequest, CreateCertificateRequest,
    DeployServiceErrorKind, RequestCertificateOrderRequest, UpdateCertificateRequest,
    ValidationMethod,
};
use sdkwork_intelligence_deploy_repository_sqlx::DeployRepository;
use sdkwork_intelligence_deploy_service::DeployRepositoryPort;

const TENANT_ID: i64 = 7;
const ORGANIZATION_ID: i64 = 9;

async fn seed_domains(pool: &sqlx::PgPool) {
    sqlx::raw_sql(
        "INSERT INTO deploy_dns_zone (
            id,uuid,tenant_id,organization_id,apex_hostname,status
         ) VALUES (10,'zone-settings',7,9,'example.com','ACTIVE');
         INSERT INTO deploy_domain (
            id,uuid,tenant_id,organization_id,zone_id,hostname_ascii,hostname_type,
            verification_status,verified_at,status
         ) VALUES
            (20,'domain-settings',7,9,10,'api.example.com','EXACT','VERIFIED',NOW(),'ACTIVE');",
    )
    .execute(pool)
    .await
    .expect("seed certificate settings resources");
}

async fn repository() -> (DeployRepository, sqlx::PgPool) {
    let pool = common::postgres_pool().await;
    seed_domains(&pool).await;
    let repository = DeployRepository::new(
        pool.clone(),
        SnowflakeIdGenerator::new(6).expect("Snowflake generator"),
        common::test_secret_key(),
    );
    (repository, pool)
}

/// Creates a managed certificate with settings an operator could have chosen.
///
/// `create_certificate` opens its first order, which needs an ACME account; the
/// account is seeded so the test reads the settings rather than a foreign-key
/// refusal.
async fn create_certificate(repository: &DeployRepository, idempotency_key: &str) -> String {
    repository
        .create_acme_account(
            TENANT_ID,
            &CreateAcmeAccountRequest {
                ca_profile: "LETS_ENCRYPT_STAGING".to_owned(),
                directory_url: "https://acme-staging-v02.api.letsencrypt.org/directory".to_owned(),
                contact_email: "ops@settings.example".to_owned(),
                external_account_digest: None,
                owner_kind: None,
                owner_organization_id: None,
                owner_user_id: None,
                is_default: None,
            },
        )
        .await
        .expect("create the tenant's ACME account");
    repository
        .create_certificate(
            TENANT_ID,
            Some(ORGANIZATION_ID),
            Some(11),
            idempotency_key,
            &CreateCertificateRequest {
                cert_name: "api.example.com".to_owned(),
                domain_ids: vec!["domain-settings".to_owned()],
                requested_identifiers: Vec::new(),
                ca_profile: "LETS_ENCRYPT_PRODUCTION".to_owned(),
                certificate_scope: CertificateScope::SingleDomain,
                validation_method: ValidationMethod::Auto,
                preferred_key_algorithm: "RSA".to_owned(),
                auto_renew: true,
                renew_before_days: 30,
                provider_account_id: None,
                acme_account_id: None,
                challenge_presentation: ChallengePresentation::Managed,
            },
        )
        .await
        .expect("create certificate")
        .id
}

#[tokio::test]
#[ignore = "requires SDKWORK_DATABASE_TEST_POSTGRES_URL"]
async fn a_partial_patch_changes_only_the_settings_it_names() {
    let (repository, _pool) = repository().await;
    let certificate_id = create_certificate(&repository, "settings-patch").await;

    let updated = repository
        .update_certificate(
            TENANT_ID,
            &certificate_id,
            &UpdateCertificateRequest {
                auto_renew: None,
                renew_before_days: Some(45),
                ca_profile: None,
                preferred_key_algorithm: Some("ECDSA".to_owned()),
            },
        )
        .await
        .expect("a partial update must be accepted");
    assert_eq!(
        updated.renew_before_days, 45,
        "the named lead time must apply"
    );
    assert_eq!(updated.preferred_key_algorithm, "ECDSA");
    assert!(
        updated.auto_renew,
        "an omitted autoRenew must keep the stored value instead of defaulting it"
    );
    assert_eq!(
        updated.ca_profile.as_str(),
        "LETS_ENCRYPT_PRODUCTION",
        "an omitted caProfile must keep the stored value"
    );
    assert_eq!(
        updated.identifiers,
        vec!["api.example.com".to_owned()],
        "the identifier set is not editable and must survive an update"
    );

    // Turning automatic renewal off is the one setting a manual operator needs,
    // and it must not disturb the window it was created with.
    let stopped = repository
        .update_certificate(
            TENANT_ID,
            &certificate_id,
            &UpdateCertificateRequest {
                auto_renew: Some(false),
                ..UpdateCertificateRequest::default()
            },
        )
        .await
        .expect("disabling auto renewal must be accepted");
    assert!(!stopped.auto_renew);
    assert_eq!(
        stopped.renew_before_days, 45,
        "the lead time is independent of the flag"
    );
}

#[tokio::test]
#[ignore = "requires SDKWORK_DATABASE_TEST_POSTGRES_URL"]
async fn an_invalid_or_empty_patch_is_refused_with_a_stable_code() {
    let (repository, _pool) = repository().await;
    let certificate_id = create_certificate(&repository, "settings-invalid").await;

    let empty = repository
        .update_certificate(
            TENANT_ID,
            &certificate_id,
            &UpdateCertificateRequest::default(),
        )
        .await
        .expect_err("an empty PATCH must be refused rather than write nothing");
    assert_eq!(empty.kind(), DeployServiceErrorKind::Validation);
    assert!(
        format!("{empty}").contains("CERTIFICATE_UPDATE_EMPTY"),
        "the refusal must carry a stable code, got {empty}"
    );

    let bad_window = repository
        .update_certificate(
            TENANT_ID,
            &certificate_id,
            &UpdateCertificateRequest {
                renew_before_days: Some(2),
                ..UpdateCertificateRequest::default()
            },
        )
        .await
        .expect_err("a lead time below the floor must be refused");
    assert_eq!(bad_window.kind(), DeployServiceErrorKind::Validation);
}

#[tokio::test]
#[ignore = "requires SDKWORK_DATABASE_TEST_POSTGRES_URL"]
async fn a_creation_rollback_refuses_a_certificate_that_already_has_an_order() {
    let (repository, pool) = repository().await;
    let certificate_id = create_certificate(&repository, "settings-rollback").await;
    // The repository's `create_certificate` writes the row only; opening the
    // first order is the service's step, so this test opens one the way the
    // service does before asserting that the rollback refuses.
    repository
        .request_certificate_order(
            TENANT_ID,
            &RequestCertificateOrderRequest {
                certificate_id: certificate_id.clone(),
                idempotency_key: format!("initial:{certificate_id}"),
                challenge_type: None,
            },
        )
        .await
        .expect("open the first order");

    // Creation opened the first order, so the intent exists and must not be undone.
    let refusal = repository
        .rollback_certificate_creation(TENANT_ID, &certificate_id)
        .await
        .expect_err("a certificate with an order must not be rolled back");
    assert_eq!(refusal.kind(), DeployServiceErrorKind::Conflict);
    assert!(
        format!("{refusal}").contains("CERTIFICATE_CREATION_NOT_ROLLBACKABLE"),
        "the refusal must carry a stable code, got {refusal}"
    );
    let still_there: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM deploy_certificate WHERE tenant_id = $1 AND uuid = $2",
    )
    .bind(TENANT_ID)
    .bind(&certificate_id)
    .fetch_one(&pool)
    .await
    .expect("count the certificate");
    assert_eq!(
        still_there, 1,
        "the rollback must not have deleted anything"
    );
}
