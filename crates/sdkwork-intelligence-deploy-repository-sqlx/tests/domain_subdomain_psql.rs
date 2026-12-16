mod common;

use sdkwork_database_id::SnowflakeIdGenerator;
use sdkwork_deploy_contract::{
    CreateDomainDnsRecordRequest, CreateDomainHostnameRequest, CreateDomainVerificationFileRequest,
    CreateDomainZoneRequest, DeployAppApi, DeployAppRequestContext, DeployServiceErrorKind,
    UpdateDomainHostnameRequest,
};
use sdkwork_deploy_drive_port::{MemoryDeployDrivePort, MemoryDeployVerificationObjectStore};
use sdkwork_intelligence_deploy_repository_sqlx::DeployRepository;
use sdkwork_intelligence_deploy_service::{
    DeployRepositoryPort, DeployService, VerificationFileProbePort, VerificationProbeOutcome,
};
use std::sync::{Arc, Mutex};

struct StaticProbe {
    paths: Mutex<Vec<String>>,
    response: Vec<u8>,
}
#[async_trait::async_trait]
impl VerificationFileProbePort for StaticProbe {
    async fn fetch_bytes(&self, url: &str) -> VerificationProbeOutcome {
        self.paths.lock().expect("paths").push(url.into());
        VerificationProbeOutcome {
            status_code: Some(200),
            body: Some(self.response.clone()),
            error: None,
        }
    }
}

#[tokio::test]
#[ignore = "requires SDKWORK_DATABASE_TEST_POSTGRES_URL"]
async fn subdomain_files_keep_independent_bindings_and_scope_checks() {
    let pool = common::postgres_pool().await;
    sqlx::raw_sql(include_str!(
        "../../../database/migrations/postgres/0039_deploy_domain_subdomain_verification.up.sql"
    ))
    .execute(&pool)
    .await
    .expect("subdomain publication migration");
    let repository = Arc::new(DeployRepository::new(
        pool.clone(),
        SnowflakeIdGenerator::new(4).expect("id"),
        common::test_secret_key(),
    ));
    let probe = Arc::new(StaticProbe {
        paths: Mutex::new(Vec::new()),
        response: b"MP_token=\r\n\t".to_vec(),
    });
    let service = DeployService::new(
        repository.clone() as Arc<dyn DeployRepositoryPort>,
        Arc::new(MemoryDeployDrivePort),
    )
    .with_verification_store(Arc::new(MemoryDeployVerificationObjectStore))
    .with_verification_file_probe(probe.clone());
    let ctx = DeployAppRequestContext {
        tenant_id: 7,
        actor_id: Some(11),
        organization_id: Some(9),
        ..Default::default()
    };
    let suffix = sdkwork_database_id::uuid_v4().replace('-', "");
    let apex = format!("verify{suffix}.dev");
    let zone = service
        .create_domain_zone(
            &ctx,
            &CreateDomainZoneRequest {
                apex_hostname: apex.clone(),
                display_name: None,
                dns_provider: Some("manual".into()),
                provider_zone_ref: None,
                provider_account_id: None,
            },
        )
        .await
        .expect("zone");
    let host = format!("mp.{apex}");
    let dns_record = service
        .create_domain_zone_dns_record(
            &ctx,
            &zone.id,
            &CreateDomainDnsRecordRequest {
                record_type: "TXT".into(),
                host: "mp".into(),
                record_value: "sdkwork-verification=MP_verify_tokentext.txt".into(),
                ttl_seconds: Some(600),
                priority: None,
                record_line: None,
            },
        )
        .await
        .expect("DNS-only host");
    let published_host_marker = format!("_sdkwork-domain-proof.MP_verify_tokentext.txt.{host}");
    let published_host_relative = published_host_marker
        .strip_suffix(&format!(".{apex}"))
        .unwrap();
    service
        .create_domain_zone_dns_record(
            &ctx,
            &zone.id,
            &CreateDomainDnsRecordRequest {
                record_type: "TXT".into(),
                host: published_host_relative.into(),
                record_value: "\"sdkwork-verification=MP_verify_tokentext.txt\"".into(),
                ttl_seconds: Some(600),
                priority: None,
                record_line: None,
            },
        )
        .await
        .expect("published host marker");
    let file = |name: &str,
                content: &str,
                hostname_id: Option<String>,
                hostname: Option<String>| CreateDomainVerificationFileRequest {
        platform: "WECHAT_OFFICIAL_ACCOUNT".into(),
        file_name: name.into(),
        content: content.into(),
        hostname_id,
        hostname,
    };
    let sub_file = service
        .create_domain_zone_verification_file(
            &ctx,
            &zone.id,
            &file(
                "MP_verify_tokentext.txt",
                "MP_token=\r\n\t",
                None,
                Some("MP".into()),
            ),
        )
        .await
        .unwrap_or_else(|error| panic!("DNS-only subdomain: {error:?}"));
    assert_eq!(sub_file.hostname_id, None);
    assert_eq!(
        repository
            .verification_files_by_hostname_lookup(&apex)
            .await
            .expect("apex"),
        vec![]
    );
    assert_eq!(
        repository
            .verification_files_by_hostname_lookup(&host)
            .await
            .expect("subdomain")
            .len(),
        1
    );
    assert_eq!(
        repository
            .verification_files_by_hostname_lookup(&format!("other.{host}"))
            .await
            .expect("outside"),
        vec![]
    );
    let page = service
        .list_domain_zone_dns_records(&ctx, &zone.id, &Default::default())
        .await
        .expect("dns");
    assert_eq!(
        page.items[0].txt_record_value.as_deref(),
        Some(sub_file.id.as_str())
    );
    let root_file = service
        .create_domain_zone_verification_file(
            &ctx,
            &zone.id,
            &file("MP_verify_tokentext.txt", "root", None, None),
        )
        .await
        .expect("root");
    assert_eq!(
        repository
            .verification_files_by_hostname_lookup(&host)
            .await
            .expect("still isolated")[0]
            .1,
        "MP_token=\r\n\t"
    );
    service
        .delete_domain_zone_verification_file(&ctx, &zone.id, &root_file.id)
        .await
        .expect("delete root");
    let result = service
        .check_domain_zone_verification_file(&ctx, &zone.id, &sub_file.id)
        .await
        .expect("exact bytes");
    assert!(result.matched && result.reachable);
    assert_eq!(result.hostname.as_deref(), Some(host.as_str()));
    assert_eq!(
        probe.paths.lock().expect("paths")[0],
        format!("https://{host}/MP_verify_tokentext.txt")
    );
    service
        .delete_domain_zone_dns_record(&ctx, &zone.id, &dns_record.id)
        .await
        .expect("remove DNS row");
    assert_eq!(
        repository
            .verification_files_by_hostname_lookup(&host)
            .await
            .expect("withdrawn"),
        vec![]
    );
    assert!(service
        .check_domain_zone_verification_file(&ctx, &zone.id, &sub_file.id)
        .await
        .is_err());
    service
        .delete_domain_zone_verification_file(&ctx, &zone.id, &sub_file.id)
        .await
        .expect("delete");
    let hostname = service
        .create_domain_hostname(
            &ctx,
            &zone.id,
            &CreateDomainHostnameRequest {
                relative_name: "docs".into(),
            },
        )
        .await
        .expect("host");
    let bound = service
        .create_domain_zone_verification_file(
            &ctx,
            &zone.id,
            &file(
                "MP_verify_tokentext.txt",
                "doc",
                Some(hostname.id.clone()),
                None,
            ),
        )
        .await
        .expect("explicit host id");
    assert_eq!(bound.hostname_id.as_deref(), Some(hostname.id.as_str()));
    assert_eq!(
        repository
            .verification_files_by_hostname_lookup(&format!("docs.{apex}"))
            .await
            .expect("docs")
            .len(),
        1
    );
    assert_eq!(
        repository
            .verification_files_by_hostname_lookup(&apex)
            .await
            .expect("root"),
        vec![]
    );
    let denied = DeployAppRequestContext {
        actor_id: Some(12),
        ..ctx.clone()
    };
    assert_eq!(
        service
            .create_domain_zone_verification_file(
                &denied,
                &zone.id,
                &file("MP_verify_tokentext.txt", "bad", None, Some("docs".into()),)
            )
            .await
            .expect_err("owner gate")
            .kind(),
        DeployServiceErrorKind::NotFound
    );
    let invalid = service
        .create_domain_zone_verification_file(
            &ctx,
            &zone.id,
            &file("verify.txt", "bad", None, Some("MP".into())),
        )
        .await
        .expect_err("WeChat name shape");
    assert_eq!(invalid.kind(), DeployServiceErrorKind::Validation);
    let checked = service
        .check_domain_zone_verification_file(&ctx, &zone.id, &sub_file.id)
        .await
        .expect("raw byte verification");
    assert!(checked.matched);
    assert_eq!(checked.hostname.as_deref(), Some(host.as_str()));
    assert!(
        checked.txt_record_name.is_none(),
        "an upload is not a DNS ownership claim"
    );
    assert_eq!(
        probe.paths.lock().expect("paths").len(),
        1,
        "first success stops, no apex fallback"
    );
    // Registered host has independent file and challenge state; an upload alone
    // is not ownership verification.
    let claims = service
        .create_domain_hostname(
            &ctx,
            &zone.id,
            &CreateDomainHostnameRequest {
                relative_name: "www".into(),
            },
        )
        .await
        .expect("second host");
    let www = service
        .create_domain_zone_verification_file(
            &ctx,
            &zone.id,
            &file(
                "MP_verify_tokentext.txt",
                "www-proof",
                None,
                Some("www".into()),
            ),
        )
        .await
        .expect("explicit registered DNS owner");
    assert_eq!(www.hostname_id.as_deref(), Some(claims.id.as_str()));
    drop(www);
    service
        .update_domain_hostname(
            &ctx,
            &zone.id,
            &hostname.id,
            &UpdateDomainHostnameRequest {
                relative_name: "docs-renamed".into(),
            },
        )
        .await
        .expect("rename");
    assert_eq!(
        repository
            .verification_files_by_hostname_lookup(&format!("docs.{apex}"))
            .await
            .expect("old owner"),
        vec![]
    );
    assert_eq!(
        repository
            .verification_files_by_hostname_lookup(&format!("docs-renamed.{apex}"))
            .await
            .expect("new owner"),
        vec![]
    );
    let state: (i64, i64) = sqlx::query_as(
        "SELECT (SELECT count(*) FROM deploy_dns_zone_verification_file v JOIN deploy_dns_zone z ON z.id = v.zone_id WHERE z.uuid = $1),
                (SELECT count(*) FROM deploy_domain_dns_record r JOIN deploy_dns_zone z ON z.id = r.zone_id WHERE z.uuid = $1 AND r.record_type = 'TXT')"
    ).bind(&zone.id).fetch_one(&pool).await.expect("retired files");
    assert_eq!(state, (0, 0));
}
