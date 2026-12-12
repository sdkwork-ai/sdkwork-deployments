//! Manual DNS-01 certificate issuance, end to end, without a live CA: exactly
//! what `/admin/domains/certificates` drives on the server now that the console
//! asks for **one** domain per certificate.
//!
//! The console's flow is four server decisions, and every one of them can be
//! wrong without a CA to blame:
//!
//! 1. `create` plans the identifier set from one typed domain;
//! 2. the first worker pass prepares the TXT authorization and **parks** the
//!    order — it must not ask the CA to validate a record nobody published;
//! 3. `challenge/verify` refuses while the record is invisible and releases the
//!    order only against the exact TXT value the console displayed;
//! 4. `artifact` hands back a self-consistent public ZIP once a version exists.
//!
//! This suite exercises all four through the same `DeployAppApi` the route
//! handlers call, against a real migrated PostgreSQL. Two seams are scripted so
//! the test needs no ACME server: the issuance port (which plays the CA phases)
//! and the presentation inspector (which answers what DNS currently shows). Both
//! are ports precisely so this is possible, and the TXT record printed by the
//! suite is derived with the engine's own helpers, so it is the record the
//! console renders rather than a stand-in.
//!
//! Requires a PostgreSQL the integration suite can migrate (`DATABASE_URL`):
//!
//! ```text
//! cargo test -p sdkwork-intelligence-deploy-repository-sqlx \
//!   --test certificate_manual_dns01_postgres -- --nocapture
//! ```

mod common;

use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use base64::Engine as _;
use sdkwork_deploy_certificate_material::{FileKeyProvider, MaterialKind};
use sdkwork_deploy_contract::{
    CertificateChallengePresentationList, CertificateScope, CreateCertificateRequest, DeployAppApi,
    DeployAppRequestContext, DeployCredentialKind, DeployServiceError, DeployServiceResult,
    RequestCertificateOrderRequest, ValidationMethod,
};
use sdkwork_deploy_drive_port::MemoryDeployDrivePort;
use sdkwork_intelligence_deploy_repository_sqlx::DeployRepository;
use sdkwork_intelligence_deploy_service::certificate_issuance::{
    CertificateIssuancePort, CertificateIssuanceRequest, PreparedCertificateChallenge,
    PreparedCertificateOrder,
};
use sdkwork_intelligence_deploy_service::certificate_presentation::{
    CertificatePresentationInspectorPort, PresentationReport, PresentationResolverReport,
};
use sdkwork_intelligence_deploy_service::{DeployRepositoryPort, DeployService};
use sdkwork_webserver_acme_service::{
    dns01_record_name, dns01_txt_value, Dns01RecordHandle, IssuedCertificateMaterial,
};
use sqlx::PgPool;

const TENANT_ID: i64 = 7;
const ORGANIZATION_ID: i64 = 9;
const ACTOR_ID: i64 = 11;
const WORKER_ID: &str = "manual-dns01-test-worker";

/// A name no public CA would ever validate, so a test that ever reached one
/// would be refused rather than issued for free.
const DOMAIN: &str = "manual-dns01-test.example";

/// The console does not require the domain to be registered first; this apex is
/// only what the panel renders the relative owner (`_acme-challenge`) against.
const ZONE_APEX: &str = "example";

const NAMESPACE: &str = "sdkwork-deploy-manual-dns01-test";

fn console_context() -> DeployAppRequestContext {
    DeployAppRequestContext {
        tenant_id: TENANT_ID,
        actor_id: Some(ACTOR_ID),
        organization_id: Some(ORGANIZATION_ID),
        session_id: Some("manual-dns01-test".to_owned()),
        app_id: None,
        credential_kind: DeployCredentialKind::UserSession,
        service_principal: false,
        // The administration console path: the caller holds the capability that lets it
        // issue under the tenant's default account, which is the account this fixture
        // seeds.
        permissions: vec![
            sdkwork_intelligence_deploy_service::ISSUE_AS_PLATFORM_PERMISSION.to_owned(),
        ],
        auth_token: None,
        access_token: None,
    }
}

fn sha256_hex(bytes: &[u8]) -> String {
    sdkwork_deploy_certificate_material::sha256_hex(bytes)
}

/// The SHA-256 digest the DNS-01 TXT record publishes for one key authorization.
///
/// The engine hands the bytes straight to base64url, so the bytes (not a hex
/// rendering) are what the record carries; the digest itself is computed by the
/// material crate's own helper so this suite has no second SHA implementation.
fn key_authorization_digest(key_authorization: &str) -> String {
    sha256_hex(key_authorization.as_bytes())
}

// ---------------------------------------------------------------------------
// The scripted CA
// ---------------------------------------------------------------------------

/// Plays the CA's half of the two-phase conversation.
///
/// The record name comes from the engine's own `dns01_record_name`, and the value
/// is the base64url digest of a key authorization exactly as the engine builds it,
/// so what the console displays here is the shape it displays in production.
struct ScriptedCa {
    prepared: Mutex<Vec<Vec<String>>>,
    completed: Mutex<Vec<(String, Vec<String>)>>,
    /// Hostnames the completion reports as issued; set by the test so a mismatch
    /// between the plan and the issued names is what earlier tests prove.
    issued_hostnames: Vec<String>,
    /// When set, every authorization is already valid at the CA (cached), so the
    /// prepare pass returns no challenge to present.
    all_already_valid: bool,
}

impl ScriptedCa {
    fn new(issued_hostnames: Vec<String>) -> Self {
        Self {
            prepared: Mutex::new(Vec::new()),
            completed: Mutex::new(Vec::new()),
            issued_hostnames,
            all_already_valid: false,
        }
    }

    fn already_valid(issued_hostnames: Vec<String>) -> Self {
        Self {
            all_already_valid: true,
            ..Self::new(issued_hostnames)
        }
    }

    fn prepared_count(&self) -> usize {
        self.prepared.lock().expect("prepared lock").len()
    }

    fn prepared_hostnames(&self) -> Vec<Vec<String>> {
        self.prepared.lock().expect("prepared lock").clone()
    }

    fn completed_orders(&self) -> Vec<(String, Vec<String>)> {
        self.completed.lock().expect("completed lock").clone()
    }
}

#[async_trait]
impl CertificateIssuancePort for ScriptedCa {
    async fn issue(
        &self,
        _request: CertificateIssuanceRequest,
    ) -> DeployServiceResult<IssuedCertificateMaterial> {
        // A manual certificate must never take the single-shot path: that path
        // hands the CA a name set the operator has not proven yet.
        Err(DeployServiceError::Internal(
            "a manual certificate must prepare, park and complete; issue() is the managed path"
                .to_owned(),
        ))
    }

    async fn prepare(
        &self,
        request: CertificateIssuanceRequest,
    ) -> DeployServiceResult<PreparedCertificateOrder> {
        self.prepared
            .lock()
            .expect("prepared lock")
            .push(request.hostnames.clone());
        if self.all_already_valid {
            // Lets Encrypt caches a completed authorization for up to 30 days: a
            // second order for the same name returns no challenge at all.
            return Ok(PreparedCertificateOrder {
                order_url: "https://ca.invalid/acme/order/scripted-cached".to_owned(),
                challenges: Vec::new(),
                already_valid: request.hostnames.clone(),
            });
        }
        let mut challenges = Vec::with_capacity(request.hostnames.len());
        for identifier in &request.hostnames {
            let digest = key_authorization_digest(&format!(
                "scripted-token.{}.scripted-thumbprint",
                sha256_hex(identifier.as_bytes())
            ));
            challenges.push(PreparedCertificateChallenge {
                identifier: identifier.clone(),
                record_name: Some(
                    dns01_record_name(identifier)
                        .expect("a certificate identifier is a valid DNS-01 owner"),
                ),
                record_value: Some(dns01_txt_value(digest.as_bytes())),
            });
        }
        Ok(PreparedCertificateOrder {
            order_url: "https://ca.invalid/acme/order/scripted-1".to_owned(),
            challenges,
            already_valid: Vec::new(),
        })
    }

    async fn complete(
        &self,
        order_url: &str,
        request: CertificateIssuanceRequest,
        managed_records: &[Dns01RecordHandle],
    ) -> DeployServiceResult<IssuedCertificateMaterial> {
        assert!(
            managed_records.is_empty(),
            "a manual order owns its records; the platform must not think it published them"
        );
        self.completed
            .lock()
            .expect("completed lock")
            .push((order_url.to_owned(), request.hostnames.clone()));
        Ok(scripted_material(&self.issued_hostnames))
    }
}

/// A real self-signed leaf for `hostnames`, in the engine's own output shape.
///
/// The digests and the validity window are derived from the very bytes produced
/// here rather than invented: the control plane re-derives them from the PEM and
/// refuses a declaration that does not describe the material, so a fixture with
/// placeholder hashes would only ever test that refusal.
fn scripted_material(hostnames: &[String]) -> IssuedCertificateMaterial {
    use rcgen::{date_time_ymd, CertificateParams, IsCa, KeyPair, PKCS_ECDSA_P256_SHA256};

    let key = KeyPair::generate_for(&PKCS_ECDSA_P256_SHA256).expect("scripted CA key");
    let mut params = CertificateParams::new(hostnames.to_vec()).expect("scripted params");
    params.is_ca = IsCa::ExplicitNoCa;
    params.not_before = date_time_ymd(2026, 1, 1);
    params.not_after = date_time_ymd(2026, 4, 1);
    let certificate = params.self_signed(&key).expect("scripted self-signed leaf");
    let leaf_pem = certificate.pem();
    // The engine presents a chain as leaf-first PEM. A self-signed test CA is its
    // own issuer, so the chain is the leaf itself; the assembly splits it, which
    // means the control plane's own derivation is what the digests below describe.
    let bundle = sdkwork_deploy_certificate_material::assemble(
        leaf_pem.as_bytes(),
        key.serialize_pem().as_bytes(),
        b"",
        None,
    )
    .expect("the scripted leaf assembles into a bundle");
    let facts = bundle.facts();
    IssuedCertificateMaterial {
        cert_name: hostnames.first().cloned().unwrap_or_default(),
        cert_type: 0,
        issuer: facts.issuer.clone(),
        subject: facts.subject.clone(),
        san_list: facts.san_list.clone(),
        serial_sha256: facts.serial_sha256.clone(),
        fingerprint_sha256: facts.fingerprint_sha256.clone(),
        spki_sha256: facts.spki_sha256.clone(),
        chain_sha256: facts.chain_sha256.clone(),
        key_algorithm: facts.key_algorithm.clone(),
        cert_pem: leaf_pem.clone(),
        private_key_pem: key.serialize_pem(),
        chain_pem: Some(leaf_pem),
        not_before: facts.not_before.clone(),
        not_after: facts.not_after.clone(),
        cert_path: String::new(),
        key_path: String::new(),
        chain_path: None,
    }
}

// ---------------------------------------------------------------------------
// The scripted DNS
// ---------------------------------------------------------------------------

/// Answers "does DNS show the record yet" from the test's own switch, and keeps
/// every question so the release path is shown to ask about the right value.
#[derive(Default)]
struct ScriptedInspector {
    asked: Mutex<Vec<(String, Vec<String>)>>,
    visible: Mutex<bool>,
}

impl ScriptedInspector {
    fn visible() -> Self {
        Self {
            asked: Mutex::new(Vec::new()),
            visible: Mutex::new(true),
        }
    }

    fn hidden() -> Self {
        Self {
            asked: Mutex::new(Vec::new()),
            visible: Mutex::new(false),
        }
    }

    /// Publishes or withdraws the record while the service keeps running, which
    /// is what an operator's DNS propagation looks like to the control plane.
    fn set_visible(&self, visible: bool) {
        *self.visible.lock().expect("inspector lock") = visible;
    }

    fn questions(&self) -> Vec<(String, Vec<String>)> {
        self.asked.lock().expect("inspector lock").clone()
    }
}

#[async_trait]
impl CertificatePresentationInspectorPort for ScriptedInspector {
    async fn inspect_dns_txt(
        &self,
        record_name: &str,
        expected: &[String],
    ) -> DeployServiceResult<PresentationReport> {
        self.asked
            .lock()
            .expect("inspector lock")
            .push((record_name.to_owned(), expected.to_vec()));
        let visible = *self.visible.lock().expect("inspector lock");
        Ok(PresentationReport {
            visible,
            reports: vec![PresentationResolverReport {
                resolver: "scripted-resolver".to_owned(),
                observed: if visible {
                    expected.to_vec()
                } else {
                    Vec::new()
                },
                error: None,
            }],
        })
    }
}

fn service(
    repository: Arc<DeployRepository>,
    ca: Arc<ScriptedCa>,
    inspector: Arc<ScriptedInspector>,
) -> DeployService {
    let repository_port: Arc<dyn DeployRepositoryPort> = repository;
    DeployService::new(repository_port, Arc::new(MemoryDeployDrivePort))
        .with_certificate_issuance(ca)
        .with_certificate_presentation_inspector(inspector)
        .with_certificate_material_key_provider(Arc::new(
            FileKeyProvider::from_material(&common::test_secret_key(), "file:test/manual.key")
                .expect("custody provider"),
        ))
}

/// Calls the console's artifact operation through the contract trait.
///
/// `DeployService` also carries an inherent `retrieve_certificate_artifact` that
/// takes a tenant id; the route handler calls the trait method, so the test must
/// name it explicitly rather than let method resolution pick the inherent one.
async fn console_artifact(
    service: &DeployService,
    context: &DeployAppRequestContext,
    certificate_id: &str,
) -> DeployServiceResult<sdkwork_deploy_contract::CertificateArtifactResponse> {
    DeployAppApi::retrieve_certificate_artifact(service, context, certificate_id).await
}

/// The request the console builds for one domain.
fn single_domain_request(domain: &str) -> CreateCertificateRequest {
    CreateCertificateRequest {
        cert_name: domain.to_owned(),
        domain_ids: Vec::new(),
        requested_identifiers: vec![domain.to_owned()],
        ca_profile: "LETS_ENCRYPT_STAGING".to_owned(),
        certificate_scope: Default::default(),
        validation_method: ValidationMethod::Dns01,
        preferred_key_algorithm: "ECDSA".to_owned(),
        auto_renew: true,
        renew_before_days: 30,
        provider_account_id: None,
        acme_account_id: None,
        challenge_presentation: sdkwork_deploy_contract::ChallengePresentation::Manual,
    }
}

async fn fresh_service(
    ca: Arc<ScriptedCa>,
    inspector: Arc<ScriptedInspector>,
) -> (DeployService, Arc<DeployRepository>, PgPool) {
    let (repository, pool) = common::migrated_repository_with_pool(NAMESPACE).await;
    let repository = Arc::new(repository);
    seed_acme_account(&repository).await;
    let service = service(repository.clone(), ca, inspector);
    (service, repository, pool)
}

/// An order cannot be opened without an account to open it against.
///
/// The console has no "create a CA account" step, so this fixture is also the
/// documented precondition of the single-domain flow: a tenant with no ACTIVE
/// ACME account reads `no active ACME account for this tenant; create one first`
/// from `create`, which is the deployment's own backend-API surface.
async fn seed_acme_account(repository: &DeployRepository) {
    use sdkwork_deploy_contract::CreateAcmeAccountRequest;
    repository
        .create_acme_account(
            TENANT_ID,
            &CreateAcmeAccountRequest {
                ca_profile: "LETS_ENCRYPT_STAGING".to_owned(),
                directory_url: "https://acme-staging-v02.api.letsencrypt.org/directory".to_owned(),
                contact_email: "ops@manual-dns01-test.example".to_owned(),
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

/// Registers a VERIFIED claim, which a managed certificate still requires.
///
/// A manual DNS-01 certificate does not need it (the TXT proof is the ownership
/// proof), and that difference is asserted by the managed test below.
async fn seed_verified_claim(pool: &PgPool, uuid: &str, id: i64, hostname: &str) {
    sqlx::query(
        "INSERT INTO deploy_dns_zone (id,uuid,tenant_id,organization_id,apex_hostname,status)
         VALUES ($1,$2,$3,$4,$5,'ACTIVE') ON CONFLICT DO NOTHING",
    )
    .bind(id + 1000)
    .bind(format!("{uuid}-zone"))
    .bind(TENANT_ID)
    .bind(ORGANIZATION_ID)
    .bind(ZONE_APEX)
    .execute(pool)
    .await
    .expect("seed dns zone");
    sqlx::query(
        "INSERT INTO deploy_domain (
            id,uuid,tenant_id,organization_id,zone_id,hostname_ascii,hostname_type,
            verification_status,verified_at,status
         ) VALUES ($1,$2,$3,$4,$5,$6,'EXACT','VERIFIED',NOW(),'ACTIVE')",
    )
    .bind(id)
    .bind(uuid)
    .bind(TENANT_ID)
    .bind(ORGANIZATION_ID)
    .bind(id + 1000)
    .bind(hostname)
    .execute(pool)
    .await
    .expect("seed verified claim");
}

/// The lease holder and expiry of a certificate's manual order.
async fn order_lease(pool: &PgPool, certificate_id: &str) -> (Option<String>, Option<String>) {
    sqlx::query_as(
        "SELECT o.lease_owner, o.lease_expires_at::text
           FROM deploy_certificate_order o
           JOIN deploy_certificate c ON c.id = o.certificate_id
          WHERE c.uuid = $1",
    )
    .bind(certificate_id)
    .fetch_one(pool)
    .await
    .expect("read the order lease")
}

// ---------------------------------------------------------------------------
// Output
// ---------------------------------------------------------------------------

/// Prints the DNS configuration exactly as an operator would need to paste it.
fn print_authorization(domain: &str, presentation: &CertificateChallengePresentationList) {
    println!("--- BEGIN CERTIFICATE DNS CONFIGURATION ---");
    println!("domain            : {domain}");
    println!("presentation mode : {}", presentation.presentation_mode);
    println!("released          : {}", presentation.presentation_released);
    for item in &presentation.items {
        let owner = item.record_name.as_deref().unwrap_or("-");
        let relative = owner
            .strip_suffix(&format!(".{ZONE_APEX}"))
            .unwrap_or(owner);
        println!("identifier        : {}", item.identifier);
        println!(
            "record type       : {}",
            item.record_type.as_deref().unwrap_or("TXT")
        );
        println!("record name (FQDN): {owner}");
        println!("record name (host): {relative}");
        println!(
            "record value      : {}",
            item.record_value.as_deref().unwrap_or("-")
        );
        println!("challenge status  : {}", item.status);
    }
    println!("--- END CERTIFICATE DNS CONFIGURATION ---");
}

fn print_issued(certificate: &sdkwork_deploy_contract::CertificateResponse) {
    println!("--- BEGIN ISSUED CERTIFICATE ---");
    println!("certName    : {}", certificate.cert_name);
    println!("identifiers : {}", certificate.identifiers.join(", "));
    println!(
        "issuer      : {}",
        certificate.issuer.as_deref().unwrap_or("-")
    );
    println!(
        "notBefore   : {}",
        certificate.not_before.as_deref().unwrap_or("-")
    );
    println!(
        "notAfter    : {}",
        certificate.not_after.as_deref().unwrap_or("-")
    );
    println!("status      : {}", certificate.status);
    println!("archive     : {}", certificate.archive_status.as_str());
    println!("--- END ISSUED CERTIFICATE ---");
}

fn artifact_bytes(content_base64: &str) -> Vec<u8> {
    base64::engine::general_purpose::STANDARD
        .decode(content_base64)
        .expect("the artifact content is base64")
}

/// Entry names of a stored ZIP, read from its central directory.
fn zip_entry_names(bytes: &[u8]) -> Vec<String> {
    let mut names = Vec::new();
    let mut cursor = 0usize;
    while cursor + 46 <= bytes.len() {
        if &bytes[cursor..cursor + 4] == b"PK\x01\x02" {
            let name_len = u16::from_le_bytes([bytes[cursor + 28], bytes[cursor + 29]]) as usize;
            let start = cursor + 46;
            if start + name_len <= bytes.len() {
                names.push(String::from_utf8_lossy(&bytes[start..start + name_len]).into_owned());
            }
        }
        cursor += 1;
    }
    names
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

/// The happy path: one domain → TXT authorization → release → issued version.
#[tokio::test]
#[ignore = "requires SDKWORK_DATABASE_TEST_POSTGRES_URL"]
async fn one_domain_waits_for_its_txt_record_and_issues_after_release() {
    let ca = Arc::new(ScriptedCa::new(vec![DOMAIN.to_owned()]));
    let inspector = Arc::new(ScriptedInspector::visible());
    let (service, _repository, pool) = fresh_service(ca.clone(), inspector.clone()).await;
    let context = console_context();

    // 1. The console asks for one domain, provable by hand.
    let certificate = service
        .create_certificate(
            &context,
            "manual-dns01-create",
            &single_domain_request(DOMAIN),
        )
        .await
        .expect("a single-domain manual request must be accepted");
    assert_eq!(certificate.identifiers, vec![DOMAIN.to_owned()]);
    assert_eq!(certificate.validation_method, ValidationMethod::Dns01);
    assert_eq!(
        certificate.presentation_mode,
        sdkwork_deploy_contract::ChallengePresentation::Manual
    );
    assert_eq!(certificate.status, "PENDING");
    assert!(certificate.current_version_id.is_none());

    // 2. The first worker pass prepares the TXT and parks.
    let first = service
        .process_due_certificate_orders(WORKER_ID, 5, 900)
        .await
        .expect("the issuance batch must run");
    assert_eq!(first.claimed, 1, "the manual order must be claimed once");
    assert_eq!(
        first.stored, 0,
        "a manual order must not store a version before the record is published: {first:?}"
    );
    assert_eq!(
        ca.prepared_hostnames(),
        vec![vec![DOMAIN.to_owned()]],
        "one domain must produce exactly one identifier"
    );
    assert!(
        ca.completed_orders().is_empty(),
        "the order must be parked before validation"
    );
    // Parked means "waiting on a human", not "a worker still owns it": keeping the
    // preparation lease would make the later release wait for it to lapse.
    let parked_lease = order_lease(&pool, &certificate.id).await;
    assert!(
        parked_lease.0.is_none() && parked_lease.1.is_none(),
        "the preparation pass must drop its lease when it parks the order, found {:?}",
        parked_lease
    );

    let presentation = service
        .list_certificate_challenges(&context, &certificate.id)
        .await
        .expect("the console must be able to read the TXT instructions");
    assert_eq!(presentation.presentation_mode, "MANUAL");
    assert!(!presentation.presentation_released);
    assert_eq!(presentation.items.len(), 1, "one domain, one TXT record");
    let item = &presentation.items[0];
    let record_name = item
        .record_name
        .clone()
        .expect("the TXT owner must be published");
    let record_value = item
        .record_value
        .clone()
        .expect("the TXT value must be published");
    assert_eq!(record_name, format!("_acme-challenge.{DOMAIN}"));
    assert_eq!(item.record_type.as_deref(), Some("TXT"));
    assert_eq!(item.identifier, DOMAIN);
    // The value is a function of the identifier only, because the scripted CA
    // derives it from a fixed token. Pinning it proves the console reads the same
    // string the CA will compare, not merely "some value".
    assert_eq!(
        record_value,
        "ZjNlYzIyMWZmNWRiNWNjMTIxMjY4MzRlNmUwYWRhNDBhYTBhNTI2NDg4NDkxZDJkZDJiYTBlODdlMWEyMjc0MQ"
    );
    print_authorization(DOMAIN, &presentation);

    // A parked order is not claimable again: polling must not spend a CA attempt.
    let parked = service
        .process_due_certificate_orders(WORKER_ID, 5, 900)
        .await
        .expect("the issuance batch must run");
    assert_eq!(
        parked.claimed, 0,
        "a parked manual order must not be re-claimed"
    );
    assert_eq!(ca.prepared_count(), 1, "no second CA order may be created");

    // 3. The release checks the exact value before asking the CA.
    let released = service
        .verify_certificate_challenge(&context, &certificate.id)
        .await
        .expect("a visible record must be releasable");
    assert!(released.accepted, "the first release is accepted");
    let questions = inspector.questions();
    assert_eq!(
        questions.len(),
        1,
        "the platform checks DNS exactly once per release"
    );
    assert_eq!(
        questions[0].0, record_name,
        "it must check the record it handed out"
    );
    assert_eq!(
        questions[0].1,
        vec![record_value.clone()],
        "it must check exactly the value the console displayed"
    );

    let repeat = service
        .verify_certificate_challenge(&context, &certificate.id)
        .await
        .expect("a repeated release must not fail");
    assert!(
        !repeat.accepted,
        "a repeated release reports nothing left to do"
    );

    // The release must make the order claimable immediately. A parked manual order
    // has no CA call in flight, so neither the preparation pass nor the release may
    // leave a live lease behind: the claim predicate skips a leased order, which
    // used to delay completion by up to the whole 15-minute lease window after the
    // operator pressed "issue".
    let (lease_owner, lease_expires_at) = order_lease(&pool, &certificate.id).await;
    assert!(
        lease_owner.is_none() && lease_expires_at.is_none(),
        "the release must clear the order lease, found owner={lease_owner:?} expires={lease_expires_at:?}"
    );

    // 4. The resume pass completes the prepared order.
    let second = service
        .process_due_certificate_orders(WORKER_ID, 5, 900)
        .await
        .expect("the issuance batch must run");
    if second.stored != 1 {
        let failure: (String, Option<String>) = sqlx::query_as(
            "SELECT o.status, o.last_error_code
               FROM deploy_certificate_order o
               JOIN deploy_certificate c ON c.id = o.certificate_id
              WHERE c.uuid = $1",
        )
        .bind(&certificate.id)
        .fetch_one(&pool)
        .await
        .expect("read the order after a failed batch");
        panic!("resume pass failed: {second:?} order={failure:?}");
    }
    assert_eq!(
        second.stored, 1,
        "the released order must store a version: {second:?}"
    );
    let completed = ca.completed_orders();
    assert_eq!(
        completed.len(),
        1,
        "the prepared order must be resumed, not replaced"
    );
    assert_eq!(
        completed[0].0, "https://ca.invalid/acme/order/scripted-1",
        "the resume must use the order URL the preparation recorded"
    );
    assert_eq!(completed[0].1, vec![DOMAIN.to_owned()]);

    let issued = service
        .retrieve_certificate(&context, &certificate.id)
        .await
        .expect("the issued certificate must be readable");
    assert_eq!(issued.status, "ACTIVE");
    assert_eq!(issued.identifiers, vec![DOMAIN.to_owned()]);
    assert!(issued.current_version_id.is_some());
    print_issued(&issued);

    // 5. The downloaded ZIP holds the public material, never the key.
    let artifact = console_artifact(&service, &context, &certificate.id)
        .await
        .expect("the issued certificate must have a downloadable archive");
    assert_eq!(artifact.media_type, "application/zip");
    let bytes = artifact_bytes(&artifact.content_base64);
    assert_eq!(
        artifact.size_bytes,
        bytes.len() as i64,
        "the size must describe the bytes"
    );
    assert_eq!(
        artifact.sha256,
        sha256_hex(&bytes),
        "the digest must describe the bytes"
    );
    let entries = zip_entry_names(&bytes);
    println!("--- BEGIN CERTIFICATE ARCHIVE ---");
    println!("fileName : {}", artifact.file_name);
    println!("entries  : {entries:?}");
    println!("size     : {} bytes", artifact.size_bytes);
    println!("sha256   : {}", artifact.sha256);
    println!("--- END CERTIFICATE ARCHIVE ---");
    for expected in [
        "cert.pem",
        "chain.pem",
        "root.pem",
        "fullchain.pem",
        "certificate.json",
    ] {
        assert!(
            entries.iter().any(|entry| entry == expected),
            "the archive must contain {expected}, got {entries:?}"
        );
    }
    assert!(
        !entries.iter().any(|entry| entry.contains("privkey")),
        "the archive must never carry the private key, got {entries:?}"
    );

    // 6. The order and the certificate agree about how it was stored.
    let settled: Vec<(String, String, i64)> = sqlx::query_as(
        "SELECT o.status, v.status, COUNT(m.id)
           FROM deploy_certificate_order o
           JOIN deploy_certificate c ON c.id = o.certificate_id
           JOIN deploy_certificate_version v ON v.id = c.current_version_id
           LEFT JOIN deploy_certificate_material m ON m.certificate_version_id = v.id
          WHERE c.uuid = $1
          GROUP BY o.status, v.status",
    )
    .bind(&certificate.id)
    .fetch_all(&pool)
    .await
    .expect("read the settled issuance");
    assert_eq!(settled.len(), 1, "one order, one version");
    assert_eq!(
        settled[0].0, "VERSION_STORED",
        "the order must reach its terminal state"
    );
    assert_eq!(settled[0].1, "ACTIVE", "the version must be the served one");
    assert!(
        settled[0].2 >= MaterialKind::ALL.len() as i64,
        "the sealed material set must be complete, found {}",
        settled[0].2
    );
}

/// Two certificates for the same names must not open two live orders.
///
/// ACME reuses a pending order for the same account and identifier set, so both
/// local orders would point at one CA order and only one of them could finalize
/// it — the observed shape of "timed out waiting for an order update".
#[tokio::test]
#[ignore = "requires SDKWORK_DATABASE_TEST_POSTGRES_URL"]
async fn a_second_live_order_for_the_same_names_is_refused() {
    let ca = Arc::new(ScriptedCa::new(vec![DOMAIN.to_owned()]));
    let inspector = Arc::new(ScriptedInspector::hidden());
    let (service, repository, _pool) = fresh_service(ca, inspector).await;
    let context = console_context();

    let first = service
        .create_certificate(
            &context,
            "order-guard-first",
            &single_domain_request(DOMAIN),
        )
        .await
        .expect("first certificate");
    let second = service
        .create_certificate(
            &context,
            "order-guard-second",
            &single_domain_request(DOMAIN),
        )
        .await
        .expect("second certificate");

    repository
        .request_certificate_order(
            TENANT_ID,
            &RequestCertificateOrderRequest {
                certificate_id: first.id.clone(),
                idempotency_key: "order-guard-first".to_owned(),
                challenge_type: None,
            },
        )
        .await
        .expect("first order");

    let refused = repository
        .request_certificate_order(
            TENANT_ID,
            &RequestCertificateOrderRequest {
                certificate_id: second.id.clone(),
                idempotency_key: "order-guard-second".to_owned(),
                challenge_type: None,
            },
        )
        .await;
    match refused {
        Err(DeployServiceError::Conflict(detail)) => {
            assert!(
                detail.contains("CERTIFICATE_ORDER_IN_PROGRESS"),
                "the refusal must name the live order: {detail}"
            );
        }
        other => panic!("a duplicate identifier set must be refused, got {other:?}"),
    }

    // A different set of names is not blocked by the guard.
    let other = service
        .create_certificate(
            &context,
            "order-guard-other",
            &single_domain_request("other.example"),
        )
        .await
        .expect("other certificate");
    repository
        .request_certificate_order(
            TENANT_ID,
            &RequestCertificateOrderRequest {
                certificate_id: other.id.clone(),
                idempotency_key: "order-guard-other".to_owned(),
                challenge_type: None,
            },
        )
        .await
        .expect("a different identifier set still opens");
}

/// A cached CA authorization needs no TXT: the order must not park on one.
#[tokio::test]
#[ignore = "requires SDKWORK_DATABASE_TEST_POSTGRES_URL"]
async fn a_cached_authorization_completes_without_a_txt_presentation() {
    let ca = Arc::new(ScriptedCa::already_valid(vec![DOMAIN.to_owned()]));
    let inspector = Arc::new(ScriptedInspector::hidden());
    let (service, _repository, pool) = fresh_service(ca.clone(), inspector).await;
    let context = console_context();
    let certificate = service
        .create_certificate(
            &context,
            "cached-authorization",
            &single_domain_request(DOMAIN),
        )
        .await
        .expect("create");

    let first = service
        .process_due_certificate_orders(WORKER_ID, 5, 900)
        .await
        .expect("prepare");
    assert_eq!(first.claimed, 1);

    // The prepare pass released the order itself: there is nothing for the
    // operator to publish, so parking it would wait forever.
    let ready_at: Option<String> = sqlx::query_scalar(
        "SELECT o.presentation_ready_at::text
           FROM deploy_certificate_order o
           JOIN deploy_certificate c ON c.id = o.certificate_id
          WHERE c.uuid = $1",
    )
    .bind(&certificate.id)
    .fetch_one(&pool)
    .await
    .expect("read the order");
    assert!(
        ready_at.is_some(),
        "a cached authorization must release the order, not park it"
    );
    let presentation = service
        .list_certificate_challenges(&context, &certificate.id)
        .await
        .expect("presentation");
    assert!(presentation.presentation_released);
    assert!(
        presentation
            .items
            .iter()
            .all(|item| item.record_name.is_none()),
        "no TXT value exists for an already-valid authorization"
    );

    let second = service
        .process_due_certificate_orders(WORKER_ID, 5, 900)
        .await
        .expect("complete");
    assert_eq!(second.stored, 1);
    assert_eq!(ca.completed_orders().len(), 1);
}

/// A wildcard request publishes one TXT value: the apex is a separate name.
#[tokio::test]
#[ignore = "requires SDKWORK_DATABASE_TEST_POSTGRES_URL"]
async fn a_wildcard_order_covers_only_the_wildcard_by_default() {
    let ca = Arc::new(ScriptedCa::new(vec!["*.wild.example".to_owned()]));
    let inspector = Arc::new(ScriptedInspector::hidden());
    let (service, _repository, _pool) = fresh_service(ca.clone(), inspector).await;
    let context = console_context();
    let request = CreateCertificateRequest {
        cert_name: "wild-only".to_owned(),
        domain_ids: Vec::new(),
        requested_identifiers: vec!["*.wild.example".to_owned()],
        ca_profile: "LETS_ENCRYPT_STAGING".to_owned(),
        certificate_scope: CertificateScope::Wildcard,
        validation_method: ValidationMethod::Dns01,
        preferred_key_algorithm: "ECDSA".to_owned(),
        auto_renew: true,
        renew_before_days: 30,
        provider_account_id: None,
        acme_account_id: None,
        challenge_presentation: sdkwork_deploy_contract::ChallengePresentation::Manual,
    };
    let certificate = service
        .create_certificate(&context, "wild-only", &request)
        .await
        .expect("create");
    assert_eq!(
        certificate.identifiers,
        vec!["*.wild.example".to_owned()],
        "a wildcard certificate does not silently include its apex"
    );

    let first = service
        .process_due_certificate_orders(WORKER_ID, 5, 900)
        .await
        .expect("prepare");
    assert_eq!(first.claimed, 1);
    let presentation = service
        .list_certificate_challenges(&context, &certificate.id)
        .await
        .expect("presentation");
    assert_eq!(
        presentation.items.len(),
        1,
        "one identifier publishes one TXT value, not two"
    );
    assert_eq!(presentation.items[0].identifier, "*.wild.example");
    assert_eq!(
        presentation.items[0].record_name.as_deref(),
        Some("_acme-challenge.wild.example")
    );
    // The console decides whether the issue button is available from this
    // status: a parked manual order is PRESENTING, not "already validated".
    assert_eq!(presentation.items[0].status, "PRESENTING");
}

/// The operator's "check DNS" command reports visibility and releases nothing.
#[tokio::test]
#[ignore = "requires SDKWORK_DATABASE_TEST_POSTGRES_URL"]
async fn checking_dns_reports_visibility_without_releasing_the_order() {
    let ca = Arc::new(ScriptedCa::new(vec![DOMAIN.to_owned()]));
    let inspector = Arc::new(ScriptedInspector::hidden());
    let (service, _repository, pool) = fresh_service(ca.clone(), inspector.clone()).await;
    let context = console_context();

    let certificate = service
        .create_certificate(
            &context,
            "manual-dns01-check",
            &single_domain_request(DOMAIN),
        )
        .await
        .expect("create");
    let first = service
        .process_due_certificate_orders(WORKER_ID, 5, 900)
        .await
        .expect("prepare");
    assert_eq!(first.claimed, 1);

    // Not published yet: the check says so and the order stays parked.
    let hidden = service
        .check_certificate_challenge(&context, &certificate.id)
        .await
        .expect("check a hidden record");
    assert!(!hidden.all_visible);
    assert_eq!(hidden.items.len(), 1);
    assert_eq!(
        hidden.items[0].record_name,
        format!("_acme-challenge.{DOMAIN}")
    );
    assert_eq!(hidden.items[0].record_type, "TXT");
    assert!(!hidden.items[0].visible);
    assert!(hidden.items[0].resolvers.len() == 1);
    assert_eq!(hidden.items[0].resolvers[0].resolver, "scripted-resolver");
    assert!(hidden.items[0].resolvers[0].observed.is_empty());
    let ready_at: Option<String> = sqlx::query_scalar(
        "SELECT o.presentation_ready_at::text
           FROM deploy_certificate_order o
           JOIN deploy_certificate c ON c.id = o.certificate_id
          WHERE c.uuid = $1",
    )
    .bind(&certificate.id)
    .fetch_one(&pool)
    .await
    .expect("read the order");
    assert!(
        ready_at.is_none(),
        "a read-only check must never release the order"
    );
    assert_eq!(ca.prepared_count(), 1);

    // Published: the same command now sees the exact value, still without releasing.
    inspector.set_visible(true);
    let visible = service
        .check_certificate_challenge(&context, &certificate.id)
        .await
        .expect("check a published record");
    assert!(visible.all_visible);
    assert!(visible.items[0].visible);
    assert_eq!(
        visible.items[0].resolvers[0].observed,
        vec![visible.items[0].record_value.clone()]
    );
    let ready_at: Option<String> = sqlx::query_scalar(
        "SELECT o.presentation_ready_at::text
           FROM deploy_certificate_order o
           JOIN deploy_certificate c ON c.id = o.certificate_id
          WHERE c.uuid = $1",
    )
    .bind(&certificate.id)
    .fetch_one(&pool)
    .await
    .expect("read the order");
    assert!(
        ready_at.is_none(),
        "checking a visible record still does not release it"
    );

    // Only the release command starts validation; completion follows as before.
    let released = service
        .verify_certificate_challenge(&context, &certificate.id)
        .await
        .expect("release");
    assert!(released.accepted);
    let second = service
        .process_due_certificate_orders(WORKER_ID, 5, 900)
        .await
        .expect("complete");
    assert_eq!(second.stored, 1);
    assert_eq!(
        inspector.questions().len(),
        3,
        "two checks and one release each ask DNS exactly once"
    );
}

/// An unpublished record keeps the order parked and the CA untouched.
#[tokio::test]
#[ignore = "requires SDKWORK_DATABASE_TEST_POSTGRES_URL"]
async fn an_invisible_record_is_refused_with_the_record_not_published() {
    let ca = Arc::new(ScriptedCa::new(vec![DOMAIN.to_owned()]));
    let (mut service, _repository, _pool) =
        fresh_service(ca.clone(), Arc::new(ScriptedInspector::visible())).await;
    let context = console_context();
    let certificate = service
        .create_certificate(
            &context,
            "manual-dns01-hidden-create",
            &single_domain_request(DOMAIN),
        )
        .await
        .expect("create");
    service
        .process_due_certificate_orders(WORKER_ID, 5, 900)
        .await
        .expect("prepare the order");
    let owner = format!("_acme-challenge.{DOMAIN}");

    // Repoint the inspector at a DNS that does not show the record.
    service =
        service.with_certificate_presentation_inspector(Arc::new(ScriptedInspector::hidden()));
    let refusal = service
        .verify_certificate_challenge(&context, &certificate.id)
        .await
        .expect_err("an unpublished record must not be handed to the CA");
    let text = format!("{refusal}");
    assert!(
        text.contains("CERTIFICATE_DNS_RECORD_NOT_VISIBLE"),
        "the refusal must name the stable code, got {text}"
    );
    assert!(
        text.contains(&owner),
        "the refusal must name the record the operator has to publish, got {text}"
    );

    // Nothing was released, so nothing was completed.
    assert!(
        ca.completed_orders().is_empty(),
        "the CA must not have been asked"
    );
    let presentation = service
        .list_certificate_challenges(&context, &certificate.id)
        .await
        .expect("still readable");
    assert!(!presentation.presentation_released);
}

/// A managed certificate offers no TXT instructions to publish.
///
/// Its challenge read reports the mode and nothing else, which is what lets the
/// console tell "this certificate has no record to publish" apart from "the
/// records are not prepared yet" instead of showing an empty table either way.
#[tokio::test]
#[ignore = "requires SDKWORK_DATABASE_TEST_POSTGRES_URL"]
async fn a_managed_certificate_has_no_manual_presentation() {
    let ca = Arc::new(ScriptedCa::new(vec![DOMAIN.to_owned()]));
    let (service, _repository, pool) =
        fresh_service(ca, Arc::new(ScriptedInspector::visible())).await;
    // A managed certificate keeps the pre-verification gate: only a manual
    // DNS-01 order may name a hostname the tenant has not proven yet.
    seed_verified_claim(&pool, "domain-managed", 71, DOMAIN).await;
    let context = console_context();
    let mut request = single_domain_request(DOMAIN);
    request.challenge_presentation = sdkwork_deploy_contract::ChallengePresentation::Managed;

    let certificate = service
        .create_certificate(&context, "manual-dns01-managed", &request)
        .await
        .expect("create a managed certificate");
    let presentation = service
        .list_certificate_challenges(&context, &certificate.id)
        .await
        .expect("a managed certificate still answers the challenge read");
    assert_eq!(presentation.presentation_mode, "MANAGED");
    assert!(
        presentation.items.is_empty(),
        "a managed certificate has no TXT instructions to show"
    );
}

/// The ZIP cannot exist before a version does, and the refusal says so.
#[tokio::test]
#[ignore = "requires SDKWORK_DATABASE_TEST_POSTGRES_URL"]
async fn the_archive_is_refused_before_issuance() {
    let ca = Arc::new(ScriptedCa::new(vec![DOMAIN.to_owned()]));
    let (service, _repository, pool) =
        fresh_service(ca, Arc::new(ScriptedInspector::visible())).await;
    let context = console_context();
    let certificate = service
        .create_certificate(
            &context,
            "manual-dns01-no-version",
            &single_domain_request(DOMAIN),
        )
        .await
        .expect("create");

    let refusal = console_artifact(&service, &context, &certificate.id)
        .await
        .expect_err("a certificate with no version has no archive");
    assert!(
        format!("{refusal}").contains("no issued version"),
        "the refusal must say why, got {refusal}"
    );

    let orders: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM deploy_certificate_order o
           JOIN deploy_certificate c ON c.id = o.certificate_id
          WHERE c.uuid = $1",
    )
    .bind(&certificate.id)
    .fetch_one(&pool)
    .await
    .expect("count the first order");
    assert_eq!(orders, 1, "creation must request exactly one order");
}

/// An empty TXT list has to say why it is empty.
///
/// This is the production failure this test pins: a MANUAL certificate created
/// while the tenant had no CA account ends up with no order at all, so the
/// challenge list legitimately returns `items: []`. Reported bare, that empty
/// list reads as "the worker is about to prepare the record" — the operator
/// waits for a record no worker will ever produce. The reason tells them what to
/// do instead, and it names the CA account before the missing order because
/// restoring the account is what makes the order possible.
#[tokio::test]
#[ignore = "requires SDKWORK_DATABASE_TEST_POSTGRES_URL"]
async fn an_empty_presentation_explains_that_no_account_exists() {
    let ca = Arc::new(ScriptedCa::new(vec![DOMAIN.to_owned()]));
    let inspector = Arc::new(ScriptedInspector::visible());
    let (service, repository, pool) = fresh_service(ca, inspector).await;

    // The tenant has no account: creation is refused outright.
    //
    // This test used to assert the opposite — that the intent was accepted and the order
    // skipped, so the console could explain the empty presentation afterwards. That
    // policy is what let a user request a certificate while owning no CA account at all,
    // and it is why the empty state had to explain something that should never have been
    // reachable. The requirement is now that the account exists first.
    sqlx::query("DELETE FROM deploy_acme_account WHERE tenant_id = $1")
        .bind(TENANT_ID)
        .execute(&pool)
        .await
        .expect("remove the tenant's account");
    let error = service
        .create_certificate(
            &console_context(),
            "no-account-create",
            &single_domain_request(DOMAIN),
        )
        .await
        .expect_err("a request with no CA account must be refused");
    assert!(
        format!("{error}").contains("CERTIFICATE_ACME_DEFAULT_ACCOUNT_REQUIRED"),
        "the refusal must name the missing account, got: {error}"
    );

    // And nothing was written, so no unreachable `PENDING` row is left behind.
    let certificates: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM deploy_certificate WHERE tenant_id = $1 AND deleted_at IS NULL",
    )
    .bind(TENANT_ID)
    .fetch_one(&pool)
    .await
    .expect("count certificates");
    assert_eq!(certificates, 0, "a refused request must not create a row");
}

/// The TXT configuration the console shows is computable without the CA.
///
/// This test is the answer to "can I see the exact record before touching DNS?":
/// it builds the tenant's DNS-01 presentation context the same way every managed
/// issuance does — the real `CertificateDns01Context` over the engine's
/// `ManualDns01Presenter`, against the apex the plan derives — and then derives
/// the owner and value with the engine's own helpers. The output is the record an
/// operator pastes into their provider, with no ACME call and no database
/// involved, so it is the quickest way to inspect what a given domain will ask
/// for.
#[test]
fn dns_configuration_is_derivable_without_a_ca() {
    let context = sdkwork_intelligence_deploy_service::CertificateDns01Context {
        presenter: Arc::new(sdkwork_webserver_acme_service::ManualDns01Presenter),
        zone_apex: ZONE_APEX.to_owned(),
        provider_account_id: None,
    };
    assert!(
        context.provider_account_id.is_none(),
        "manual mode has no account pin"
    );

    let digest = key_authorization_digest(&format!(
        "scripted-token.{}.scripted-thumbprint",
        sha256_hex(DOMAIN.as_bytes())
    ));
    let owner = dns01_record_name(DOMAIN).expect("a hostname yields a DNS-01 owner");
    let value = dns01_txt_value(digest.as_bytes());
    let presentation = CertificateChallengePresentationList {
        presentation_mode: "MANUAL".to_owned(),
        presentation_released: false,
        pending_reason: None,
        error: None,
        items: vec![
            sdkwork_deploy_contract::CertificateChallengePresentationResponse {
                identifier: DOMAIN.to_owned(),
                record_name: Some(owner),
                record_type: Some("TXT".to_owned()),
                record_value: Some(value),
                expires_at: None,
                status: "PENDING".to_owned(),
            },
        ],
    };
    print_authorization(DOMAIN, &presentation);

    let item = &presentation.items[0];
    assert_eq!(
        item.record_name.as_deref(),
        Some("_acme-challenge.manual-dns01-test.example")
    );
    assert_eq!(item.record_type.as_deref(), Some("TXT"));
    let printed = item.record_value.clone().expect("a value to publish");
    assert!(!printed.is_empty(), "the TXT value must never be empty");
    assert!(
        !printed.contains('='),
        "the value is base64url without padding, as the CA compares it: {printed}"
    );
}

// ---------------------------------------------------------------------------
// The worker's manual guard, at the executor's own boundary
// ---------------------------------------------------------------------------

/// The order records a CA order URL, and only the release marks it claimable
/// again.
///
/// `process_due_certificate_orders` is covered above; this pins the database side
/// of the same claim: after the first pass the order carries exactly one CA order
/// URL and no release, and the release is what sets the ready instant the claim
/// predicate filters on. Inverting either leaves an order that validates a record
/// nobody published.
#[tokio::test]
#[ignore = "requires SDKWORK_DATABASE_TEST_POSTGRES_URL"]
async fn the_order_only_becomes_claimable_again_when_the_release_is_recorded() {
    let ca = Arc::new(ScriptedCa::new(vec![DOMAIN.to_owned()]));
    let (service, _repository, pool) =
        fresh_service(ca.clone(), Arc::new(ScriptedInspector::visible())).await;
    let context = console_context();
    let certificate = service
        .create_certificate(
            &context,
            "manual-dns01-branch",
            &single_domain_request(DOMAIN),
        )
        .await
        .expect("create");

    let before: (Option<String>, Option<String>, String) = sqlx::query_as(
        "SELECT o.external_order_url, o.presentation_ready_at::text, o.status
           FROM deploy_certificate_order o
           JOIN deploy_certificate c ON c.id = o.certificate_id
          WHERE c.uuid = $1",
    )
    .bind(&certificate.id)
    .fetch_one(&pool)
    .await
    .expect("read the freshly requested order");
    assert!(
        before.0.is_none(),
        "a fresh manual order has no CA order yet"
    );
    assert!(before.1.is_none(), "a fresh manual order is not released");

    let first = service
        .process_due_certificate_orders(WORKER_ID, 5, 900)
        .await
        .expect("first pass");
    assert_eq!(first.claimed, 1);
    assert_eq!(first.stored, 0);

    let parked: (Option<String>, Option<String>, String) = sqlx::query_as(
        "SELECT o.external_order_url, o.presentation_ready_at::text, o.status
           FROM deploy_certificate_order o
           JOIN deploy_certificate c ON c.id = o.certificate_id
          WHERE c.uuid = $1",
    )
    .bind(&certificate.id)
    .fetch_one(&pool)
    .await
    .expect("read the parked order");
    assert_eq!(
        parked.0.as_deref(),
        Some("https://ca.invalid/acme/order/scripted-1"),
        "the preparation pass must record the CA order URL it created"
    );
    assert!(
        parked.1.is_none(),
        "the preparation pass must not release the order"
    );
    assert_eq!(
        ca.prepared_count(),
        1,
        "the preparation pass creates exactly one CA order"
    );

    // The writer that turns the release into work runs on the worker's clock,
    // which a database update cannot move. In production a record is published
    // minutes after preparation; the test waits the same second instead of
    // pinning a semantic it would then be testing against a fake.
    tokio::time::sleep(std::time::Duration::from_millis(1_100)).await;
    service
        .verify_certificate_challenge(&context, &certificate.id)
        .await
        .expect("release the prepared order");
    let released: Option<String> = sqlx::query_scalar(
        "SELECT o.presentation_ready_at::text
           FROM deploy_certificate_order o
           JOIN deploy_certificate c ON c.id = o.certificate_id
          WHERE c.uuid = $1",
    )
    .bind(&certificate.id)
    .fetch_one(&pool)
    .await
    .expect("read the released order");
    assert!(
        released.is_some(),
        "the release must record the instant the claim predicate filters on"
    );
}
