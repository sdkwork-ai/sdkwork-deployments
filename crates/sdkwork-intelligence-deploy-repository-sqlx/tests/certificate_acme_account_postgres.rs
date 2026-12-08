//! A certificate's ACME account: chosen once, then reused.
//!
//! Two behaviours are pinned here because neither is visible from a type check and
//! both would be found only in production:
//!
//! * **One active account per CA profile.** Order creation prefers the
//!   production-profile account and then the most recently updated one, so two
//!   active rows for one profile make the effective account depend on insertion
//!   order. That is an ambiguity no operator chose.
//! * **A certificate keeps its account.** Adding a second account — for a different
//!   CA profile, for a migration — must not move certificates that already exist.
//!   The account is pinned on the certificate's first order and every later order
//!   for it reuses that account, which is also what makes the CA's per-account
//!   limits and history attributable.
//!
//! Requires `SDKWORK_DATABASE_TEST_POSTGRES_URL`; ignored by default.

mod common;

use sdkwork_database_id::SnowflakeIdGenerator;
use sdkwork_deploy_contract::{
    CertificateScope, ChallengePresentation, CreateAcmeAccountRequest, CreateCertificateRequest,
    DeployServiceErrorKind, RequestCertificateOrderRequest, UpdateAcmeAccountRequest,
    ValidationMethod,
};
use sdkwork_intelligence_deploy_repository_sqlx::DeployRepository;
use sdkwork_intelligence_deploy_service::{DeployRepositoryPort, IssuanceAccountScope};

const TENANT_ID: i64 = 7;
const ORGANIZATION_ID: i64 = 9;

fn account_request(ca_profile: &str) -> CreateAcmeAccountRequest {
    CreateAcmeAccountRequest {
        ca_profile: ca_profile.to_owned(),
        directory_url: if ca_profile == "LETS_ENCRYPT_PRODUCTION" {
            "https://acme-v02.api.letsencrypt.org/directory".to_owned()
        } else {
            "https://acme-staging-v02.api.letsencrypt.org/directory".to_owned()
        },
        contact_email: "ops@account.example".to_owned(),
        external_account_digest: None,
        owner_kind: None,
        owner_organization_id: None,
        owner_user_id: None,
        is_default: None,
    }
}

async fn seed_domains(pool: &sqlx::PgPool) {
    sqlx::raw_sql(
        "INSERT INTO deploy_dns_zone (
            id,uuid,tenant_id,organization_id,apex_hostname,status
         ) VALUES (30,'zone-account',7,9,'example.com','ACTIVE');
         INSERT INTO deploy_domain (
            id,uuid,tenant_id,organization_id,zone_id,hostname_ascii,hostname_type,
            verification_status,verified_at,status
         ) VALUES
            (40,'domain-account',7,9,30,'api.example.com','EXACT','VERIFIED',NOW(),'ACTIVE');",
    )
    .execute(pool)
    .await
    .expect("seed certificate account resources");
}

async fn repository() -> (DeployRepository, sqlx::PgPool) {
    let pool = common::postgres_pool().await;
    seed_domains(&pool).await;
    let repository = DeployRepository::new(
        pool.clone(),
        SnowflakeIdGenerator::new(7).expect("Snowflake generator"),
        common::test_secret_key(),
    );
    (repository, pool)
}

async fn create_certificate(repository: &DeployRepository, idempotency_key: &str) -> String {
    repository
        .create_certificate(
            TENANT_ID,
            Some(ORGANIZATION_ID),
            Some(11),
            idempotency_key,
            &CreateCertificateRequest {
                cert_name: "api.example.com".to_owned(),
                domain_ids: vec!["domain-account".to_owned()],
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
        .id
}

/// The account a certificate is pinned to, as the internal id that orders record.
async fn pinned_account_id(pool: &sqlx::PgPool, certificate_id: &str) -> Option<i64> {
    sqlx::query_scalar("SELECT acme_account_id FROM deploy_certificate WHERE uuid = $1")
        .bind(certificate_id)
        .fetch_one(pool)
        .await
        .expect("read the certificate's pinned account")
}

/// The account the certificate's latest order runs against.
async fn latest_order_account_id(pool: &sqlx::PgPool, certificate_id: &str) -> i64 {
    sqlx::query_scalar(
        "SELECT o.acme_account_id
           FROM deploy_certificate_order o
           JOIN deploy_certificate c ON c.id = o.certificate_id
          WHERE c.uuid = $1
          ORDER BY o.id DESC LIMIT 1",
    )
    .bind(certificate_id)
    .fetch_one(pool)
    .await
    .expect("read the latest order's account")
}

async fn account_id_of(pool: &sqlx::PgPool, ca_profile: &str) -> i64 {
    sqlx::query_scalar(
        "SELECT id FROM deploy_acme_account
          WHERE tenant_id = $1 AND ca_profile = $2 AND status = 'ACTIVE'
          ORDER BY id DESC LIMIT 1",
    )
    .bind(TENANT_ID)
    .bind(ca_profile)
    .fetch_one(pool)
    .await
    .expect("read the account id")
}

/// Opens one order for the certificate, which is the moment the pin is written.
///
/// The repository's `create_certificate` only writes the row; the first order comes
/// from the service, so a test that drives the repository requests it explicitly.
async fn open_order(repository: &DeployRepository, certificate_id: &str, key: &str) {
    repository
        .request_certificate_order(
            TENANT_ID,
            &RequestCertificateOrderRequest {
                certificate_id: certificate_id.to_owned(),
                idempotency_key: key.to_owned(),
                challenge_type: None,
            },
        )
        .await
        .expect("open a certificate order");
}

/// Records a served version so the next order asks for version 2.
///
/// Orders are unique per (certificate, requested version), so a second order
/// cannot be opened for version 1 while the first is still open. Storing a version
/// is what a real re-issue does anyway: it happens after the previous version was
/// served.
async fn store_version(pool: &sqlx::PgPool, certificate_id: &str) {
    let certificate_internal_id: i64 =
        sqlx::query_scalar("SELECT id FROM deploy_certificate WHERE uuid = $1")
            .bind(certificate_id)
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
    .bind(900_000_101_i64)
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
    .bind(900_000_101_i64)
    .bind(certificate_internal_id)
    .execute(pool)
    .await
    .expect("activate the certificate");
    // Serving a version is what ends its order. Leaving the order open would model a
    // database state the product never produces, and would make "work in flight"
    // look permanent.
    sqlx::query(
        "UPDATE deploy_certificate_order SET status = 'VERSION_STORED'
          WHERE certificate_id = $1 AND status NOT IN ('VERSION_STORED', 'FAILED', 'CANCELLED')",
    )
    .bind(certificate_internal_id)
    .execute(pool)
    .await
    .expect("close the served order");
}

/// Creating the first account lets the certificate be created at all; the order it
/// opens is what pins the account.
#[tokio::test]
#[ignore = "requires SDKWORK_DATABASE_TEST_POSTGRES_URL"]
async fn the_first_order_pins_the_account_the_certificate_keeps() {
    let (repository, pool) = repository().await;
    repository
        .create_acme_account(TENANT_ID, &account_request("LETS_ENCRYPT_STAGING"))
        .await
        .expect("create the staging account");
    let staging = account_id_of(&pool, "LETS_ENCRYPT_STAGING").await;

    let certificate_id = create_certificate(&repository, "pin-first-order").await;
    open_order(&repository, &certificate_id, "pin-first-order-1").await;

    assert_eq!(
        pinned_account_id(&pool, &certificate_id).await,
        Some(staging),
        "the certificate must remember the account its first order used"
    );
    assert_eq!(
        latest_order_account_id(&pool, &certificate_id).await,
        staging,
        "and that order must name the same account"
    );
}

/// A second account for a different profile must not move an existing certificate,
/// even though the resolver would now prefer it.
#[tokio::test]
#[ignore = "requires SDKWORK_DATABASE_TEST_POSTGRES_URL"]
async fn a_newer_preferred_account_does_not_take_over_an_existing_certificate() {
    let (repository, pool) = repository().await;
    repository
        .create_acme_account(TENANT_ID, &account_request("LETS_ENCRYPT_STAGING"))
        .await
        .expect("create the staging account");
    let staging = account_id_of(&pool, "LETS_ENCRYPT_STAGING").await;
    let certificate_id = create_certificate(&repository, "pin-takeover").await;
    open_order(&repository, &certificate_id, "pin-takeover-1").await;
    store_version(&pool, &certificate_id).await;

    // A production account is what a bare resolution would now prefer.
    repository
        .create_acme_account(TENANT_ID, &account_request("LETS_ENCRYPT_PRODUCTION"))
        .await
        .expect("create the production account");
    let production = account_id_of(&pool, "LETS_ENCRYPT_PRODUCTION").await;
    assert_ne!(staging, production);

    // Re-issuing the same certificate must reuse its pinned account. This is the
    // "regeneration uses the same account" requirement.
    open_order(&repository, &certificate_id, "pin-takeover-2").await;

    assert_eq!(
        latest_order_account_id(&pool, &certificate_id).await,
        staging,
        "the second order must reuse the pinned account, not the newly preferred one"
    );
    assert_eq!(
        pinned_account_id(&pool, &certificate_id).await,
        Some(staging),
        "and the pin itself must not move"
    );
}

/// A retired account fails the order loudly instead of silently repointing it.
#[tokio::test]
#[ignore = "requires SDKWORK_DATABASE_TEST_POSTGRES_URL"]
async fn a_retired_pinned_account_is_refused_rather_than_replaced() {
    let (repository, pool) = repository().await;
    repository
        .create_acme_account(TENANT_ID, &account_request("LETS_ENCRYPT_STAGING"))
        .await
        .expect("create the staging account");
    let certificate_id = create_certificate(&repository, "pin-retired").await;
    open_order(&repository, &certificate_id, "pin-retired-1").await;
    store_version(&pool, &certificate_id).await;

    sqlx::query(
        "UPDATE deploy_acme_account SET status = 'DISABLED'
          WHERE tenant_id = $1 AND ca_profile = 'LETS_ENCRYPT_STAGING'",
    )
    .bind(TENANT_ID)
    .execute(&pool)
    .await
    .expect("retire the account");

    let error = repository
        .request_certificate_order(
            TENANT_ID,
            &RequestCertificateOrderRequest {
                certificate_id: certificate_id.clone(),
                idempotency_key: "pin-retired-second-order".to_owned(),
                challenge_type: None,
            },
        )
        .await
        .expect_err("a retired account must refuse the order");
    assert_eq!(error.kind(), DeployServiceErrorKind::Conflict);
    assert!(
        format!("{error}").contains("CERTIFICATE_ACME_ACCOUNT_INACTIVE"),
        "the refusal must name the condition, got: {error}"
    );
}

/// One active account per CA profile, so the effective account is never decided by
/// insertion order.
#[tokio::test]
#[ignore = "requires SDKWORK_DATABASE_TEST_POSTGRES_URL"]
async fn a_second_active_account_for_one_profile_is_refused() {
    let (repository, _pool) = repository().await;
    repository
        .create_acme_account(TENANT_ID, &account_request("LETS_ENCRYPT_STAGING"))
        .await
        .expect("create the staging account");

    let conflict = repository
        .create_acme_account(TENANT_ID, &account_request("LETS_ENCRYPT_STAGING"))
        .await
        .expect_err("a duplicate active profile must be refused");
    assert_eq!(conflict.kind(), DeployServiceErrorKind::Conflict);
    assert!(
        format!("{conflict}").contains("CERTIFICATE_ACME_ACCOUNT_EXISTS"),
        "the refusal must name the existing account, got: {conflict}"
    );

    // A different profile is a different CA account and stays allowed.
    repository
        .create_acme_account(TENANT_ID, &account_request("LETS_ENCRYPT_PRODUCTION"))
        .await
        .expect("a different profile must be allowed");
}

/// Which profile the account row names is what the console shows; a tenant with
/// only a staging account must read as staging, not as "no account".
#[tokio::test]
#[ignore = "requires SDKWORK_DATABASE_TEST_POSTGRES_URL"]
async fn the_account_list_reports_the_profile_so_the_console_can_show_it() {
    let (repository, _pool) = repository().await;
    repository
        .create_acme_account(TENANT_ID, &account_request("LETS_ENCRYPT_STAGING"))
        .await
        .expect("create the staging account");

    let page = repository
        .list_acme_accounts(TENANT_ID, 1, 20)
        .await
        .expect("list the tenant's accounts");
    assert_eq!(page.items.len(), 1, "one account was created");
    assert_eq!(page.items[0].ca_profile, "LETS_ENCRYPT_STAGING");
}

/// The new-order guard keeps this platform from walking into the authority's own limit.
///
/// The CA permits 300 orders per account per three hours; reaching that means every
/// issuance for the account fails at once, with a message the operator cannot act on.
/// The guard refuses earlier, while the window still has room to drain.
#[tokio::test]
#[ignore = "requires SDKWORK_DATABASE_TEST_POSTGRES_URL"]
async fn new_orders_are_held_once_the_window_guard_is_reached() {
    let (repository, pool) = repository().await;
    repository
        .create_acme_account(TENANT_ID, &account_request("LETS_ENCRYPT_STAGING"))
        .await
        .expect("create the staging account");
    let certificate_id = create_certificate(&repository, "guard-window").await;
    open_order(&repository, &certificate_id, "guard-window-1").await;
    store_version(&pool, &certificate_id).await;
    let account = account_id_of(&pool, "LETS_ENCRYPT_STAGING").await;

    // Fill the window with orders the guard counts. The unique constraint is on
    // (certificate, requested version), so these are synthetic rows attributed to the
    // same account — which is exactly what the guard counts.
    let certificate_internal_id: i64 =
        sqlx::query_scalar("SELECT id FROM deploy_certificate WHERE uuid = $1")
            .bind(&certificate_id)
            .fetch_one(&pool)
            .await
            .expect("read certificate id");
    sqlx::query(
        "INSERT INTO deploy_certificate_order
            (id, uuid, tenant_id, certificate_id, acme_account_id, requested_version_no,
             request_sha256, idempotency_key, presentation_mode, status, attempt_count,
             deadline_at, created_at, updated_at)
         SELECT 910000000 + g, gen_random_uuid()::text, $1, $2, $3,
                1000 + g, repeat('a', 64), 'guard-filler-' || g, 'MANAGED', 'VERSION_STORED',
                0, NOW() + INTERVAL '1 hour', NOW(), NOW()
           FROM generate_series(1, 250) AS g",
    )
    .bind(TENANT_ID)
    .bind(certificate_internal_id)
    .bind(account)
    .execute(&pool)
    .await
    .expect("fill the order window");

    let error = repository
        .request_certificate_order(
            TENANT_ID,
            &RequestCertificateOrderRequest {
                certificate_id: certificate_id.clone(),
                idempotency_key: "guard-window-2".to_owned(),
                challenge_type: None,
            },
        )
        .await
        .expect_err("the guard must refuse a new order at the limit");
    assert_eq!(error.kind(), DeployServiceErrorKind::Conflict);
    let message = format!("{error}");
    assert!(
        message.contains("CERTIFICATE_ACME_ORDER_GUARD"),
        "got: {message}"
    );
    // The refusal says what the operator needs: how many, in what window, and the guard.
    assert!(message.contains("251"), "got: {message}");
    assert!(message.contains("3 hours"), "got: {message}");
}

/// Three ownership levels coexist on one authority, and only one platform row is the
/// default at a time.
///
/// Before ownership existed, a second account on the same profile was refused outright —
/// which is what made "each user has their own account" impossible. The rule is now per
/// owner, and the default is a single row that administration issuance uses.
#[tokio::test]
#[ignore = "requires SDKWORK_DATABASE_TEST_POSTGRES_URL"]
async fn ownership_separates_accounts_and_keeps_one_default() {
    let (repository, pool) = repository().await;

    let platform = repository
        .create_acme_account(TENANT_ID, &account_request("LETS_ENCRYPT_STAGING"))
        .await
        .expect("platform default");
    assert_eq!(platform.owner_kind, "PLATFORM");

    let organization = repository
        .create_acme_account(
            TENANT_ID,
            &CreateAcmeAccountRequest {
                contact_email: "org@account.example".to_owned(),
                owner_kind: Some("ORGANIZATION".to_owned()),
                owner_organization_id: Some("9".to_owned()),
                ..account_request("LETS_ENCRYPT_STAGING")
            },
        )
        .await
        .expect("organization account");
    assert_eq!(organization.owner_kind, "ORGANIZATION");
    assert_eq!(organization.owner_organization_id.as_deref(), Some("9"));

    let user = repository
        .create_acme_account(
            TENANT_ID,
            &CreateAcmeAccountRequest {
                contact_email: "user@account.example".to_owned(),
                owner_kind: Some("USER".to_owned()),
                owner_user_id: Some("11".to_owned()),
                ..account_request("LETS_ENCRYPT_STAGING")
            },
        )
        .await
        .expect("user account");
    assert_eq!(user.owner_kind, "USER");
    assert_eq!(user.owner_user_id.as_deref(), Some("11"));

    // Each owner resolves to its own account.
    let resolved_user = repository
        .resolve_issuance_account(
            TENANT_ID,
            IssuanceAccountScope::User { user_id: 11 },
            Some("LETS_ENCRYPT_STAGING"),
        )
        .await
        .expect("the user's own account");
    assert_eq!(resolved_user.id, user.id);
    let resolved_org = repository
        .resolve_issuance_account(
            TENANT_ID,
            IssuanceAccountScope::Organization { organization_id: 9 },
            Some("LETS_ENCRYPT_STAGING"),
        )
        .await
        .expect("the organization's account");
    assert_eq!(resolved_org.id, organization.id);

    // A user who has registered nothing is refused rather than borrowing the platform's.
    let stranger = repository
        .resolve_issuance_account(
            TENANT_ID,
            IssuanceAccountScope::User { user_id: 4242 },
            Some("LETS_ENCRYPT_STAGING"),
        )
        .await
        .expect_err("a user without an account must be refused");
    assert!(
        format!("{stranger}").contains("CERTIFICATE_ACME_USER_ACCOUNT_REQUIRED"),
        "got: {stranger}"
    );
    let _ = pool;
}

/// A profile and a directory that disagree describe two different authorities, so the
/// row is refused before it can reach a CA.
#[tokio::test]
#[ignore = "requires SDKWORK_DATABASE_TEST_POSTGRES_URL"]
async fn a_profile_that_contradicts_its_directory_is_refused() {
    let (repository, _pool) = repository().await;
    let error = repository
        .create_acme_account(
            TENANT_ID,
            &CreateAcmeAccountRequest {
                ca_profile: "LETS_ENCRYPT_PRODUCTION".to_owned(),
                // A staging directory under a production profile: the console would
                // report production while the engine signed against staging.
                directory_url: "https://acme-staging-v02.api.letsencrypt.org/directory".to_owned(),
                contact_email: "ops@account.example".to_owned(),
                external_account_digest: None,
                owner_kind: None,
                owner_organization_id: None,
                owner_user_id: None,
                is_default: None,
            },
        )
        .await
        .expect_err("a contradictory pair must be refused");
    assert!(
        format!("{error}").contains("CERTIFICATE_ACME_DIRECTORY_MISMATCH"),
        "got: {error}"
    );

    // A custom authority is accepted: a private PKI or an enterprise CA is a legitimate
    // deployment, and the operator's directory is the only truth for it.
    let custom = repository
        .create_acme_account(
            TENANT_ID,
            &CreateAcmeAccountRequest {
                ca_profile: "SOME_OTHER_CA".to_owned(),
                directory_url: "https://acme.example/directory".to_owned(),
                contact_email: "ops@account.example".to_owned(),
                external_account_digest: None,
                owner_kind: None,
                owner_organization_id: None,
                owner_user_id: None,
                is_default: None,
            },
        )
        .await
        .expect("a custom authority must be registrable");
    assert_eq!(custom.ca_profile, "SOME_OTHER_CA");
    assert_eq!(custom.directory_url, "https://acme.example/directory");
}

/// An account can be retired and corrected, which is what makes the duplicate rule
/// workable: without an update path a wrong profile would be unfixable through the
/// product.
#[tokio::test]
#[ignore = "requires SDKWORK_DATABASE_TEST_POSTGRES_URL"]
async fn an_account_can_be_retired_corrected_and_reactivated() {
    let (repository, _pool) = repository().await;
    let created = repository
        .create_acme_account(TENANT_ID, &account_request("LETS_ENCRYPT_STAGING"))
        .await
        .expect("create the staging account");
    assert_eq!(created.status, "ACTIVE");

    let corrected = repository
        .update_acme_account(
            TENANT_ID,
            &created.id,
            &UpdateAcmeAccountRequest {
                status: None,
                contact_email: Some("fixed@account.example".to_owned()),
            },
        )
        .await
        .expect("correct the contact address");
    assert_eq!(corrected.contact_email, "fixed@account.example");
    assert_eq!(
        corrected.status, "ACTIVE",
        "changing the address must not change the status"
    );

    let retired = repository
        .update_acme_account(
            TENANT_ID,
            &created.id,
            &UpdateAcmeAccountRequest {
                status: Some("DISABLED".to_owned()),
                contact_email: None,
            },
        )
        .await
        .expect("retire the account");
    assert_eq!(retired.status, "DISABLED");

    let reactivated = repository
        .update_acme_account(
            TENANT_ID,
            &created.id,
            &UpdateAcmeAccountRequest {
                status: Some("ACTIVE".to_owned()),
                contact_email: None,
            },
        )
        .await
        .expect("re-activate while no competitor exists");
    assert_eq!(reactivated.status, "ACTIVE");
}

/// Re-activating is refused while another account of the same profile is active,
/// so "which one is in effect" is never decided by recency.
#[tokio::test]
#[ignore = "requires SDKWORK_DATABASE_TEST_POSTGRES_URL"]
async fn reactivating_is_refused_while_a_competitor_is_active() {
    let (repository, _pool) = repository().await;
    let first = repository
        .create_acme_account(TENANT_ID, &account_request("LETS_ENCRYPT_STAGING"))
        .await
        .expect("create the first staging account");
    repository
        .update_acme_account(
            TENANT_ID,
            &first.id,
            &UpdateAcmeAccountRequest {
                status: Some("DISABLED".to_owned()),
                contact_email: None,
            },
        )
        .await
        .expect("retire the first account");
    repository
        // A distinct address: the table enforces one row per
        // (tenant, profile, contact email), which is a separate rule from the
        // one-active-account rule under test here.
        .create_acme_account(
            TENANT_ID,
            &CreateAcmeAccountRequest {
                contact_email: "replacement@account.example".to_owned(),
                ..account_request("LETS_ENCRYPT_STAGING")
            },
        )
        .await
        .expect("create a replacement while the first is retired");

    let conflict = repository
        .update_acme_account(
            TENANT_ID,
            &first.id,
            &UpdateAcmeAccountRequest {
                status: Some("ACTIVE".to_owned()),
                contact_email: None,
            },
        )
        .await
        .expect_err("a second active account for one profile must be refused");
    assert_eq!(conflict.kind(), DeployServiceErrorKind::Conflict);
    assert!(format!("{conflict}").contains("CERTIFICATE_ACME_ACCOUNT_EXISTS"));
}

/// An update that names nothing is refused rather than recorded as a no-op write.
#[tokio::test]
#[ignore = "requires SDKWORK_DATABASE_TEST_POSTGRES_URL"]
async fn an_empty_update_is_refused() {
    let (repository, _pool) = repository().await;
    let created = repository
        .create_acme_account(TENANT_ID, &account_request("LETS_ENCRYPT_STAGING"))
        .await
        .expect("create the staging account");
    let error = repository
        .update_acme_account(TENANT_ID, &created.id, &UpdateAcmeAccountRequest::default())
        .await
        .expect_err("an empty update must be refused");
    assert!(
        format!("{error}").contains("CERTIFICATE_ACME_ACCOUNT_UPDATE_EMPTY"),
        "got: {error}"
    );
}

/// Rebinding moves both the pin and the profile the console shows.
///
/// Without this the only remedies for a wrongly chosen account would be deleting the
/// certificate or editing SQL — which is why the duplicate-account rule needs an
/// escape hatch at all.
#[tokio::test]
#[ignore = "requires SDKWORK_DATABASE_TEST_POSTGRES_URL"]
async fn a_certificate_can_be_moved_to_another_account() {
    let (repository, pool) = repository().await;
    repository
        .create_acme_account(TENANT_ID, &account_request("LETS_ENCRYPT_STAGING"))
        .await
        .expect("create the staging account");
    let certificate_id = create_certificate(&repository, "rebind-move").await;
    open_order(&repository, &certificate_id, "rebind-move-1").await;
    store_version(&pool, &certificate_id).await;

    repository
        .create_acme_account(TENANT_ID, &account_request("LETS_ENCRYPT_PRODUCTION"))
        .await
        .expect("create the production account");
    let production = account_id_of(&pool, "LETS_ENCRYPT_PRODUCTION").await;

    let production_uuid: String =
        sqlx::query_scalar("SELECT uuid FROM deploy_acme_account WHERE id = $1")
            .bind(production)
            .fetch_one(&pool)
            .await
            .expect("read the production account uuid");
    let rebound = repository
        .rebind_certificate_account(TENANT_ID, &certificate_id, &production_uuid)
        .await
        .expect("rebind the certificate");
    assert_eq!(
        rebound.ca_profile, "LETS_ENCRYPT_PRODUCTION",
        "the profile the console shows must follow the account"
    );
    assert_eq!(
        pinned_account_id(&pool, &certificate_id).await,
        Some(production),
        "the pin must move"
    );

    // The next order runs against the new account.
    let next_version_order = "rebind-move-2";
    open_order(&repository, &certificate_id, next_version_order).await;
    assert_eq!(
        latest_order_account_id(&pool, &certificate_id).await,
        production,
        "orders opened after the rebind must use the new account"
    );
}

/// Work in flight belongs to the old account, so it blocks the move.
#[tokio::test]
#[ignore = "requires SDKWORK_DATABASE_TEST_POSTGRES_URL"]
async fn rebinding_is_refused_while_an_order_is_still_in_progress() {
    let (repository, pool) = repository().await;
    repository
        .create_acme_account(TENANT_ID, &account_request("LETS_ENCRYPT_STAGING"))
        .await
        .expect("create the staging account");
    let certificate_id = create_certificate(&repository, "rebind-in-flight").await;
    // Opening the first order leaves it in REQUESTED: not terminal.
    open_order(&repository, &certificate_id, "rebind-in-flight-1").await;

    repository
        .create_acme_account(TENANT_ID, &account_request("LETS_ENCRYPT_PRODUCTION"))
        .await
        .expect("create the production account");
    let production_uuid: String = sqlx::query_scalar(
        "SELECT uuid FROM deploy_acme_account WHERE ca_profile = 'LETS_ENCRYPT_PRODUCTION'",
    )
    .fetch_one(&pool)
    .await
    .expect("read the production account uuid");

    let error = repository
        .rebind_certificate_account(TENANT_ID, &certificate_id, &production_uuid)
        .await
        .expect_err("an in-flight order must block the rebind");
    assert_eq!(error.kind(), DeployServiceErrorKind::Conflict);
    assert!(
        format!("{error}").contains("CERTIFICATE_ACCOUNT_REBIND_IN_FLIGHT"),
        "got: {error}"
    );
}

/// A disabled account is not a legal destination, and no-op moves are refused so an
/// operator is told the truth instead of seeing a success that changed nothing.
#[tokio::test]
#[ignore = "requires SDKWORK_DATABASE_TEST_POSTGRES_URL"]
async fn rebinding_rejects_a_disabled_target_and_a_pointless_move() {
    let (repository, pool) = repository().await;
    repository
        .create_acme_account(TENANT_ID, &account_request("LETS_ENCRYPT_STAGING"))
        .await
        .expect("create the staging account");
    let certificate_id = create_certificate(&repository, "rebind-invalid").await;
    open_order(&repository, &certificate_id, "rebind-invalid-1").await;
    store_version(&pool, &certificate_id).await;

    repository
        .create_acme_account(TENANT_ID, &account_request("LETS_ENCRYPT_PRODUCTION"))
        .await
        .expect("create the production account");
    let production_uuid: String = sqlx::query_scalar(
        "SELECT uuid FROM deploy_acme_account WHERE ca_profile = 'LETS_ENCRYPT_PRODUCTION'",
    )
    .fetch_one(&pool)
    .await
    .expect("read the production account uuid");

    // A disabled destination would make the next order fail for a reason nobody chose.
    sqlx::query(
        "UPDATE deploy_acme_account SET status = 'DISABLED'
          WHERE ca_profile = 'LETS_ENCRYPT_PRODUCTION'",
    )
    .execute(&pool)
    .await
    .expect("disable the production account");
    let error = repository
        .rebind_certificate_account(TENANT_ID, &certificate_id, &production_uuid)
        .await
        .expect_err("a disabled target must be refused");
    assert!(
        format!("{error}").contains("CERTIFICATE_ACCOUNT_REBIND_TARGET_INVALID"),
        "got: {error}"
    );

    // Re-enabling makes it a valid destination...
    sqlx::query(
        "UPDATE deploy_acme_account SET status = 'ACTIVE'
          WHERE ca_profile = 'LETS_ENCRYPT_PRODUCTION'",
    )
    .execute(&pool)
    .await
    .expect("re-enable the production account");
    repository
        .rebind_certificate_account(TENANT_ID, &certificate_id, &production_uuid)
        .await
        .expect("rebind to an active account");

    // ...but moving it there twice is not a success worth reporting.
    let unchanged = repository
        .rebind_certificate_account(TENANT_ID, &certificate_id, &production_uuid)
        .await
        .expect_err("a no-op rebind must be refused");
    assert!(
        format!("{unchanged}").contains("CERTIFICATE_ACCOUNT_REBIND_UNCHANGED"),
        "got: {unchanged}"
    );
}
