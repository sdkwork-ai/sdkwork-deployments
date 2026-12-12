//! CDN subdomain mappings, hostname-attributed CDN ingest, pull-run ledger,
//! and storage snapshot gauges (REQ-2026-0003) on the forward-migrated schema.
//!
//! Requires `SDKWORK_DATABASE_TEST_POSTGRES_URL`; ignored by default like the
//! other PostgreSQL integration tests in this crate.

mod common;

use std::path::PathBuf;
use std::sync::Arc;

use sdkwork_database_config::DatabaseConfig;
use sdkwork_database_id::SnowflakeIdGenerator;
use sdkwork_database_lifecycle::LifecycleOrchestrator;
use sdkwork_database_spi::DefaultDatabaseModule;
use sdkwork_database_sqlx::DatabasePool;
use sdkwork_deploy_contract::{
    CreateAppRequest, CreateCdnDomainRequest, DeployServiceError, UpdateCdnDomainRequest,
    UsageEventAttribution, UsageEventIngestItem, UsageEventQuery,
};
use sdkwork_intelligence_deploy_repository_sqlx::DeployRepository;
use sdkwork_intelligence_deploy_service::repository::{
    RecordCdnUsagePullRunCommand, UpsertAppStorageSnapshotCommand,
};
use sdkwork_intelligence_deploy_service::DeployRepositoryPort;
use sqlx::PgPool;

/// The deploy module lives at the sdkwork-deployments repository root.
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
                engine: sdkwork_database_config::DatabaseEngine::Postgres,
                url,
                ..DatabaseConfig::default()
            },
        },
    )
}

async fn migrated_repository() -> DeployRepository {
    let pool = common::postgres_schema_pool().await;
    let module = deploy_module();
    let orchestrator = LifecycleOrchestrator::new(database_pool(pool.clone()), module.clone())
        .with_applied_by("sdkwork-deploy-cdn-storage-test");
    orchestrator
        .init()
        .await
        .expect("init on an empty schema must bootstrap the baseline");
    orchestrator
        .migrate()
        .await
        .expect("migrate must apply the full forward migration chain");
    DeployRepository::new(
        pool,
        SnowflakeIdGenerator::new(4).expect("Snowflake generator"),
        common::test_secret_key(),
    )
}

async fn create_app(repository: &DeployRepository, tenant_id: i64, slug: &str) -> String {
    let app = repository
        .create_app(
            tenant_id,
            Some(9),
            Some(11),
            None,
            &CreateAppRequest {
                name: format!("cdn-storage-app-{slug}"),
                slug: Some(slug.to_owned()),
                app_kind: sdkwork_deploy_contract::AppKind::StaticWeb,
                app_type: Some(1),
                runtime_config: None,
                metadata: None,
                description: None,
                default_environment: None,
                app_domain_label: None,
                app_domain_suffixes: None,
                owner_type: None,
                source_specs: None,
                idempotency_key: None,
            },
        )
        .await
        .expect("create app");
    app.id
}

fn cdn_request(hostname: &str) -> CreateCdnDomainRequest {
    CreateCdnDomainRequest {
        hostname: hostname.to_owned(),
        cdn_provider: "ALIYUN_CDN".to_owned(),
        provider_account_id: "acct-aliyun-1".to_owned(),
        binding_id: None,
        provider_domain_ref: Some(hostname.to_owned()),
        cname_target: Some("cdn.skyline.example.com.w.kunlunsl.com".to_owned()),
        environment: Some("production".to_owned()),
    }
}

#[tokio::test]
#[ignore = "requires SDKWORK_DATABASE_TEST_POSTGRES_URL"]
async fn cdn_domain_lifecycle_and_hostname_ingest_are_idempotent() {
    let repository = migrated_repository().await;
    let app_id = create_app(&repository, 7, "cdn-app").await;

    let domain = repository
        .create_cdn_domain(7, Some(9), &app_id, &cdn_request("cdn.skyline.example.com"))
        .await
        .expect("create cdn domain");
    assert_eq!(domain.status, "PENDING");
    assert_eq!(domain.hostname, "cdn.skyline.example.com");

    // Same (tenant, hostname, provider) again is a conflict, not a duplicate row.
    let duplicate = repository
        .create_cdn_domain(7, Some(9), &app_id, &cdn_request("cdn.skyline.example.com"))
        .await;
    assert!(matches!(duplicate, Err(DeployServiceError::Conflict(_))));

    let activated = repository
        .update_cdn_domain(
            7,
            Some(9),
            &app_id,
            &domain.id,
            &UpdateCdnDomainRequest {
                status: Some("ACTIVE".to_owned()),
                provider_domain_ref: None,
                cname_target: None,
            },
        )
        .await
        .expect("activate cdn domain");
    assert_eq!(activated.status, "ACTIVE");
    assert!(activated.verified_at.is_some());

    let page = repository
        .list_cdn_domains(7, &app_id, 1, 20)
        .await
        .expect("list cdn domains");
    assert_eq!(page.total, 1);

    // A CDN pull fact attributed only by accelerated hostname resolves tenant,
    // app, provider, and account through the mapping row.
    let item = UsageEventIngestItem {
        tenant_id: 0,
        organization_id: 0,
        app_uuid: None,
        binding_uuid: None,
        period_start: "2026-11-26T00:00:00.000Z".to_owned(),
        dimension: "cdn.egress_bytes".to_owned(),
        quantity: 5_242_880,
        unit: "BYTE".to_owned(),
        deduplication_key: "cdn:ALIYUN_CDN:20261126T0000Z:cdn.skyline.example.com:cdn.egress_bytes"
            .to_owned(),
        attribution: UsageEventAttribution {
            hostname: Some("CDN.Skyline.Example.COM.".to_owned()),
            cdn_provider: Some("ALIYUN_CDN".to_owned()),
            provider_account_id: Some("acct-aliyun-1".to_owned()),
            ..Default::default()
        },
        observed_at: "2026-11-26T00:05:00.000Z".to_owned(),
    };
    let first = repository
        .insert_usage_events_batch(&[item.clone()])
        .await
        .expect("ingest cdn fact");
    assert_eq!((first.ingested, first.duplicates), (1, 0));
    let replay = repository
        .insert_usage_events_batch(&[item])
        .await
        .expect("replay cdn fact");
    assert_eq!((replay.ingested, replay.duplicates), (0, 1));

    let facts = repository
        .list_usage_events(
            7,
            &UsageEventQuery {
                dimension: Some("cdn.egress_bytes".to_owned()),
                ..Default::default()
            },
        )
        .await
        .expect("list cdn facts");
    assert_eq!(facts.total, 1);
    assert_eq!(facts.items[0].app_id.as_deref(), Some(app_id.as_str()));

    let run = repository
        .record_cdn_usage_pull_run(&RecordCdnUsagePullRunCommand {
            tenant_id: 7,
            cdn_domain_id: domain.id.clone(),
            window_start: "2026-11-26T00:00:00.000Z".to_owned(),
            window_end: "2026-11-27T00:00:00.000Z".to_owned(),
            pull_status: "SUCCEEDED".to_owned(),
            facts_ingested: 1,
            facts_duplicated: 0,
            facts_rejected: 0,
            provider_request_ref: Some("req-1".to_owned()),
            error_code: None,
            error_message: None,
        })
        .await
        .expect("record pull run");
    assert_eq!(run.cdn_provider, "ALIYUN_CDN");
    assert_eq!(run.pull_status, "SUCCEEDED");
}

#[tokio::test]
#[ignore = "requires SDKWORK_DATABASE_TEST_POSTGRES_URL"]
async fn storage_snapshot_upsert_replaces_the_day_gauge() {
    let repository = migrated_repository().await;
    let app_id = create_app(&repository, 8, "storage-app").await;

    let command = |used_bytes: i64| UpsertAppStorageSnapshotCommand {
        tenant_id: 8,
        organization_id: 0,
        app_id: app_id.clone(),
        environment: "production".to_owned(),
        snapshot_date: "2026-11-26".to_owned(),
        drive_space_id: Some("space-1".to_owned()),
        provider_resource_uuid: None,
        storage_scope: "DEPLOYMENT_SPACE".to_owned(),
        used_bytes,
        object_count: 3,
        file_count: 2,
        source: "DRIVE_QUERY".to_owned(),
        source_revision: Some("rev-1".to_owned()),
        captured_at: None,
    };
    let first = repository
        .upsert_app_storage_snapshot(&command(1024))
        .await
        .expect("first snapshot");
    assert_eq!(first.used_bytes, 1024);

    // Re-capturing the same day replaces the gauge in place.
    let second = repository
        .upsert_app_storage_snapshot(&command(2048))
        .await
        .expect("recaptured snapshot");
    assert_eq!(second.id, first.id);
    assert_eq!(second.used_bytes, 2048);

    let page = repository
        .list_app_storage_snapshots(8, &app_id, 1, 20)
        .await
        .expect("list snapshots");
    assert_eq!(page.total, 1);

    let latest = repository
        .latest_app_storage_snapshots(8, &app_id)
        .await
        .expect("latest snapshots");
    assert_eq!(latest.len(), 1);
    assert_eq!(latest[0].used_bytes, 2048);
}

/// SaaS billing grain: the owning organization is server-resolved from the
/// app/mapping row (a submitted foreign organization id is ignored), and the
/// daily rebuild produces the per-organization rollup alongside app/tenant.
#[tokio::test]
#[ignore = "requires SDKWORK_DATABASE_TEST_POSTGRES_URL"]
async fn organization_attribution_is_server_resolved_and_rolled_up() {
    use sqlx::Row as _;

    let (repository, pool) =
        common::migrated_repository_with_pool("sdkwork-deploy-org-usage-test").await;
    let app = repository
        .create_app(
            7,
            Some(42),
            Some(9),
            None,
            &CreateAppRequest {
                name: "org-cdn-app".to_owned(),
                slug: Some("org-cdn-app".to_owned()),
                app_kind: sdkwork_deploy_contract::AppKind::StaticWeb,
                app_type: Some(1),
                runtime_config: None,
                metadata: None,
                description: None,
                default_environment: None,
                app_domain_label: None,
                app_domain_suffixes: None,
                owner_type: Some(sdkwork_deploy_contract::AppOwnerType::Organization),
                source_specs: None,
                idempotency_key: None,
            },
        )
        .await
        .expect("create organization app");
    let app_id = app.id;
    let stored_org: i64 =
        sqlx::query_scalar("SELECT organization_id FROM deploy_app WHERE uuid = $1")
            .bind(&app_id)
            .fetch_one(&pool)
            .await
            .expect("read stored organization");
    assert_eq!(stored_org, 42);

    repository
        .create_cdn_domain(7, Some(9), &app_id, &cdn_request("cdn.org.example.com"))
        .await
        .expect("create cdn domain");

    // Submitted organization 999 must be overridden by the mapping row's 42.
    let item = UsageEventIngestItem {
        tenant_id: 0,
        organization_id: 999,
        app_uuid: None,
        binding_uuid: None,
        period_start: "2026-11-26T00:00:00.000Z".to_owned(),
        dimension: "cdn.egress_bytes".to_owned(),
        quantity: 7_340_032,
        unit: "BYTE".to_owned(),
        deduplication_key: "cdn:ALIYUN_CDN:20261126000000:cdn.org.example.com:cdn.egress_bytes"
            .to_owned(),
        attribution: UsageEventAttribution {
            hostname: Some("cdn.org.example.com".to_owned()),
            cdn_provider: Some("ALIYUN_CDN".to_owned()),
            provider_account_id: Some("acct-aliyun-1".to_owned()),
            ..Default::default()
        },
        observed_at: "2026-11-26T00:05:00.000Z".to_owned(),
    };
    let ingest = repository
        .insert_usage_events_batch(&[item])
        .await
        .expect("ingest org fact");
    assert_eq!(ingest.ingested, 1);

    let fact_org: i64 = sqlx::query_scalar(
        "SELECT organization_id FROM deploy_usage_event WHERE tenant_id = 7 AND dimension = 'cdn.egress_bytes'",
    )
    .fetch_one(&pool)
    .await
    .expect("read fact organization");
    assert_eq!(fact_org, 42);

    let rebuilt = repository
        .rebuild_usage_daily(Some("2026-11-26T00:00:00Z"), Some("2026-11-27T00:00:00Z"))
        .await
        .expect("rebuild daily rollups");
    assert!(
        rebuilt.rebuilt_rows >= 3,
        "rebuilt rows: {}",
        rebuilt.rebuilt_rows
    );

    let org_row = sqlx::query(
        "SELECT quantity FROM deploy_organization_usage_daily
         WHERE tenant_id = 7 AND organization_id = 42 AND dimension = 'cdn.egress_bytes'",
    )
    .fetch_one(&pool)
    .await
    .expect("read organization daily row");
    assert_eq!(
        org_row.try_get::<i64, _>("quantity").expect("quantity"),
        7_340_032
    );

    let tenant_row = sqlx::query(
        "SELECT quantity FROM deploy_tenant_usage_daily
         WHERE tenant_id = 7 AND dimension = 'cdn.egress_bytes'",
    )
    .fetch_one(&pool)
    .await
    .expect("read tenant daily row");
    assert_eq!(
        tenant_row.try_get::<i64, _>("quantity").expect("quantity"),
        7_340_032
    );
}

/// End-to-end pull: credential resolves through the (memory) account center,
/// the canned provider fact ingests with server-side attribution, and the
/// pull-run ledger records the window.
#[tokio::test]
#[ignore = "requires SDKWORK_DATABASE_TEST_POSTGRES_URL"]
async fn service_pull_ingests_and_ledgers_the_window() {
    use std::sync::Arc as StdArc;

    let (repository, pool) =
        common::migrated_repository_with_pool("sdkwork-deploy-cdn-pull-test").await;
    let app_id = create_app(&repository, 7, "pull-app").await;
    // The domain pins the aliyun account the memory center seeds below.
    let domain = repository
        .create_cdn_domain(
            7,
            Some(9),
            &app_id,
            &CreateCdnDomainRequest {
                hostname: "cdn.pull.example.com".to_owned(),
                cdn_provider: "ALIYUN_CDN".to_owned(),
                provider_account_id: "acct-aliyun-cdn".to_owned(),
                binding_id: None,
                provider_domain_ref: Some("cdn.pull.example.com".to_owned()),
                cname_target: None,
                environment: Some("production".to_owned()),
            },
        )
        .await
        .expect("create cdn domain");
    repository
        .update_cdn_domain(
            7,
            Some(9),
            &app_id,
            &domain.id,
            &UpdateCdnDomainRequest {
                status: Some("ACTIVE".to_owned()),
                provider_domain_ref: None,
                cname_target: None,
            },
        )
        .await
        .expect("activate cdn domain");

    let accounts = sdkwork_deploy_cloud_account_port::MemoryCloudAccountPort::new().with_account(
        sdkwork_deploy_cloud_account_port::memory::MemoryCloudAccountSeed::tenant(
            "acct-aliyun-cdn",
            7,
            "aliyun",
        )
        .with_capabilities(&["cdn"]),
    );
    let service = sdkwork_intelligence_deploy_service::DeployService::new(
        StdArc::new(repository.clone()),
        StdArc::new(sdkwork_deploy_drive_port::MemoryDeployDrivePort),
    )
    .with_cloud_accounts(StdArc::new(accounts));

    let item = UsageEventIngestItem {
        tenant_id: 0,
        organization_id: 0,
        app_uuid: None,
        binding_uuid: None,
        period_start: "2026-11-26T00:00:00.000Z".to_owned(),
        dimension: "cdn.egress_bytes".to_owned(),
        quantity: 1_048_576,
        unit: "BYTE".to_owned(),
        deduplication_key: "cdn:ALIYUN_CDN:20261126000000:cdn.pull.example.com:cdn.egress_bytes"
            .to_owned(),
        attribution: UsageEventAttribution {
            hostname: Some("cdn.pull.example.com".to_owned()),
            cdn_provider: Some("ALIYUN_CDN".to_owned()),
            provider_account_id: Some("acct-aliyun-cdn".to_owned()),
            ..Default::default()
        },
        observed_at: "2026-11-26T00:05:00.000Z".to_owned(),
    };
    let adapter = sdkwork_deploy_cdn_port::MemoryCdnUsagePullAdapter::new(vec![item]);
    let window =
        sdkwork_deploy_cdn_port::PullWindow::new("2026-11-26T00:00:00Z", "2026-11-26T01:00:00Z");
    let outcome = service
        .pull_cdn_domain_usage(&adapter, &domain.id, &window)
        .await
        .expect("pull cdn usage");
    assert_eq!(outcome.facts_ingested, 1);

    let run_count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM deploy_cdn_usage_pull_run WHERE pull_status = 'SUCCEEDED'",
    )
    .fetch_one(&pool)
    .await
    .expect("count pull runs");
    assert_eq!(run_count, 1);

    let active = service
        .list_active_cdn_domains_for_pull()
        .await
        .expect("list active domains");
    assert_eq!(active.len(), 1);
}
