//! A resolution record must be storable with no DNS provider bound.
//!
//! This is the regression the whole change exists for. Creating a record used to
//! resolve the zone's provider *first*, so a zone that had no cloud account
//! bound — the state every zone starts in — rejected the create with 40001 and
//! the operator lost the record they had just typed. Storage and publication are
//! two different capabilities and the stored row is the durable one.
//!
//! The tests use the service's default presenter (which reports "no provider"),
//! so they exercise exactly the unconfigured deployment an operator hits before
//! binding an account.

mod common;

use std::sync::Arc;

use sdkwork_deploy_contract::{
    dns_verification_status, CreateDomainDnsRecordRequest, CreateDomainZoneRequest, DeployAppApi,
    DeployAppRequestContext, DeployCredentialKind, DeployServiceError, DeployServiceResult,
    UpdateDomainDnsRecordRequest,
};
use sdkwork_deploy_drive_port::MemoryDeployDrivePort;
use sdkwork_intelligence_deploy_service::{
    CertificateDns01Context, CertificateDns01PresenterPort, CertificateDns01Selector,
    DeployRepositoryPort, DeployService,
};

/// A credential chain that cannot be walked.
///
/// Models the real failure the create path must survive: an unreachable account
/// center (or a rotated secret) makes provider resolution fail for reasons that
/// have nothing to do with the record the operator just typed.
struct UnreachableCredentialChain;

#[async_trait::async_trait]
impl CertificateDns01PresenterPort for UnreachableCredentialChain {
    async fn resolve(
        &self,
        _selector: CertificateDns01Selector<'_>,
    ) -> DeployServiceResult<Option<CertificateDns01Context>> {
        Err(DeployServiceError::Internal(
            "account center unreachable".to_owned(),
        ))
    }
}

/// A request context owned by `user_id`, which is what the zone gate reads.
fn context_for(tenant_id: i64, user_id: i64) -> DeployAppRequestContext {
    DeployAppRequestContext {
        tenant_id,
        actor_id: Some(user_id),
        organization_id: None,
        session_id: Some("dns-local-first".to_owned()),
        app_id: None,
        credential_kind: DeployCredentialKind::UserSession,
        service_principal: false,
        permissions: Vec::new(),
        auth_token: None,
        access_token: None,
    }
}

async fn zone_with_no_provider(service: &DeployService, tenant_id: i64, user_id: i64) -> String {
    let apex = format!(
        "noprovider{}.dev",
        sdkwork_database_id::uuid_v4().replace('-', "")
    );
    let zone = service
        .create_domain_zone(
            &context_for(tenant_id, user_id),
            &CreateDomainZoneRequest {
                apex_hostname: apex,
                display_name: Some("No provider zone".to_owned()),
                // No `dns_provider` and no `provider_account_id`: this is the
                // zone an operator creates before touching the account center.
                dns_provider: None,
                provider_zone_ref: None,
                provider_account_id: None,
            },
        )
        .await
        .expect("zone creation does not require a provider");
    zone.id
}

#[tokio::test]
#[ignore = "requires SDKWORK_DATABASE_TEST_POSTGRES_URL"]
async fn a_record_is_stored_even_when_no_dns_provider_is_bound() {
    let repository = common::migrated_repository("dns-local-first-test").await;
    let service = DeployService::new(
        Arc::new(repository.clone()) as Arc<dyn DeployRepositoryPort>,
        Arc::new(MemoryDeployDrivePort),
    );
    let tenant_id = 41;
    let user_id = 43;
    let zone_id = zone_with_no_provider(&service, tenant_id, user_id).await;

    // The exact call that used to answer 40001.
    let created = service
        .create_domain_zone_dns_record(
            &context_for(tenant_id, user_id),
            &zone_id,
            &CreateDomainDnsRecordRequest {
                record_type: "A".to_owned(),
                host: "www".to_owned(),
                record_value: "203.0.113.10".to_owned(),
                ttl_seconds: Some(600),
                priority: None,
                record_line: None,
            },
        )
        .await
        .expect("a record must be storable with no provider bound");

    // The row is real and carries what the operator typed: the relative owner
    // folded onto the zone apex, which is the absolute name the store keeps.
    assert!(
        created.record_name.starts_with("www.") && created.record_name.ends_with(".dev"),
        "the stored owner must be the absolute record name, got {}",
        created.record_name
    );
    assert_eq!(created.record_type, "A");
    assert_eq!(created.record_value, "203.0.113.10");
    assert_eq!(created.ttl_seconds, Some(600));
    // Nothing was published, so nothing claims to be verified.
    assert_eq!(
        created.verification_status,
        dns_verification_status::UNVERIFIED
    );
    assert_eq!(created.dns_provider, "UNASSIGNED");
    assert!(
        created.verification_message.is_some(),
        "an unpublished record must say why it is unverified"
    );

    // And it survives a read through the list the page renders.
    let page = service
        .list_domain_zone_dns_records(
            &context_for(tenant_id, user_id),
            &zone_id,
            &Default::default(),
        )
        .await
        .expect("the stored record is listable");
    assert_eq!(page.items.len(), 1);
    assert_eq!(page.items[0].id, created.id);
}

#[tokio::test]
#[ignore = "requires SDKWORK_DATABASE_TEST_POSTGRES_URL"]
async fn an_unpublished_record_can_still_be_edited_and_deleted() {
    let repository = common::migrated_repository("dns-local-first-edit-test").await;
    let service = DeployService::new(
        Arc::new(repository.clone()) as Arc<dyn DeployRepositoryPort>,
        Arc::new(MemoryDeployDrivePort),
    );
    let tenant_id = 51;
    let user_id = 53;
    let zone_id = zone_with_no_provider(&service, tenant_id, user_id).await;
    let context = context_for(tenant_id, user_id);

    let created = service
        .create_domain_zone_dns_record(
            &context,
            &zone_id,
            &CreateDomainDnsRecordRequest {
                record_type: "A".to_owned(),
                host: "app".to_owned(),
                record_value: "198.51.100.7".to_owned(),
                ttl_seconds: None,
                priority: None,
                record_line: None,
            },
        )
        .await
        .expect("store the record");

    // Editing must work too: a stored row whose zone has no provider is not a
    // dead row, and the fix for a typo cannot require configuring DNS first.
    let updated = service
        .update_domain_zone_dns_record(
            &context,
            &zone_id,
            &created.id,
            &UpdateDomainDnsRecordRequest {
                record_type: "A".to_owned(),
                host: "app".to_owned(),
                record_value: "198.51.100.8".to_owned(),
                ttl_seconds: Some(300),
                priority: None,
                record_line: None,
            },
        )
        .await
        .expect("edit a record that was never published");
    assert_eq!(updated.record_value, "198.51.100.8");
    assert_eq!(updated.ttl_seconds, Some(300));
    // The new value has not been observed anywhere, so it is not verified.
    assert_eq!(
        updated.verification_status,
        dns_verification_status::UNVERIFIED
    );

    // And it can be removed.
    service
        .delete_domain_zone_dns_record(&context, &zone_id, &created.id)
        .await
        .expect("delete a record that was never published");

    let page = service
        .list_domain_zone_dns_records(&context, &zone_id, &Default::default())
        .await
        .expect("list after delete");
    assert!(page.items.is_empty());
}

#[tokio::test]
#[ignore = "requires SDKWORK_DATABASE_TEST_POSTGRES_URL"]
async fn verifying_without_a_resolver_reports_unreachable_not_mismatched() {
    let repository = common::migrated_repository("dns-verify-unreachable-test").await;
    let service = DeployService::new(
        Arc::new(repository.clone()) as Arc<dyn DeployRepositoryPort>,
        Arc::new(MemoryDeployDrivePort),
    );
    let tenant_id = 61;
    let user_id = 63;
    let zone_id = zone_with_no_provider(&service, tenant_id, user_id).await;
    let context = context_for(tenant_id, user_id);

    let created = service
        .create_domain_zone_dns_record(
            &context,
            &zone_id,
            &CreateDomainDnsRecordRequest {
                record_type: "A".to_owned(),
                host: "verify".to_owned(),
                record_value: "192.0.2.5".to_owned(),
                ttl_seconds: None,
                priority: None,
                record_line: None,
            },
        )
        .await
        .expect("store the record");

    // The default verifier has no resolver, so nothing may be claimed either way.
    let verified = service
        .verify_domain_zone_dns_record(&context, &zone_id, &created.id)
        .await
        .expect("verification runs even with no provider and no resolver");

    assert_eq!(
        verified.verification_status,
        dns_verification_status::UNREACHABLE,
        "no resolver must never be reported as evidence the record is wrong"
    );
    assert!(
        verified.verification_message.is_some(),
        "an unreachable check must say so"
    );
    assert!(
        verified.verified_at.is_some(),
        "the attempt must be timestamped even when it proved nothing"
    );
}

#[tokio::test]
#[ignore = "requires SDKWORK_DATABASE_TEST_POSTGRES_URL"]
async fn a_broken_credential_chain_does_not_cost_the_operator_the_record() {
    let repository = common::migrated_repository("dns-broken-credentials-test").await;
    // Not "no provider": the chain exists but raises, which used to be a second
    // way to lose the record even after the unbound-provider path was fixed.
    let service = DeployService::new(
        Arc::new(repository.clone()) as Arc<dyn DeployRepositoryPort>,
        Arc::new(MemoryDeployDrivePort),
    )
    .with_certificate_dns01_presenter(Arc::new(UnreachableCredentialChain));
    let tenant_id = 71;
    let user_id = 73;
    let zone_id = zone_with_no_provider(&service, tenant_id, user_id).await;

    let created = service
        .create_domain_zone_dns_record(
            &context_for(tenant_id, user_id),
            &zone_id,
            &CreateDomainDnsRecordRequest {
                record_type: "A".to_owned(),
                host: "resilient".to_owned(),
                record_value: "192.0.2.9".to_owned(),
                ttl_seconds: None,
                priority: None,
                record_line: None,
            },
        )
        .await
        .expect("an unresolvable credential chain must not reject the create");

    // The row is stored, unpublished, and says why in the operator's own terms.
    assert_eq!(created.record_value, "192.0.2.9");
    assert_eq!(created.dns_provider, "UNASSIGNED");
    assert_eq!(
        created.verification_status,
        dns_verification_status::UNVERIFIED
    );
    let message = created
        .verification_message
        .expect("the reason the record is unpublished must be recorded");
    assert!(
        message.contains("credential chain"),
        "the stored reason must name the credential chain, got: {message}"
    );
}
