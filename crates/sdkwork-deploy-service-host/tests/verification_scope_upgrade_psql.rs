//! Apply the actual pre-subdomain SQL followed by 0039 in an empty disposable
//! schema. This exercises SQL fidelity, not the consolidated baseline installer.
use std::sync::Arc;

use sdkwork_database_config::{DatabaseConfig, DatabaseEngine};
use sdkwork_database_lifecycle::history;
use sdkwork_database_sqlx::{DatabasePool, PoolContext};

#[tokio::test]
#[ignore = "requires SDKWORK_DATABASE_TEST_POSTGRES_URL for an empty disposable PostgreSQL database"]
async fn legacy_baseline_sql_then_0039_preserves_zone_and_enables_file_scope() {
    let url = std::env::var("SDKWORK_DATABASE_TEST_POSTGRES_URL")
        .expect("explicit disposable database URL");
    let admin = sqlx::PgPool::connect(&url).await.expect("admin connection");
    let schema = format!(
        "sdkwork_scope_upgrade_{}",
        sdkwork_database_id::uuid_v4().replace('-', "")
    );
    sqlx::raw_sql(sqlx::AssertSqlSafe(format!("CREATE SCHEMA {schema}")))
        .execute(&admin)
        .await
        .expect("owned fixture schema");
    admin.close().await;
    let scoped_url = format!(
        "{url}{}options=-c%20search_path%3D{schema}",
        if url.contains('?') { '&' } else { '?' }
    );
    let pg_pool = sqlx::postgres::PgPoolOptions::new()
        .max_connections(4)
        .after_connect(move |conn, _| {
            let schema = schema.clone();
            Box::pin(async move {
                sqlx::raw_sql(sqlx::AssertSqlSafe(format!("SET search_path TO {schema}")))
                    .execute(conn)
                    .await?;
                Ok(())
            })
        })
        .connect(&scoped_url)
        .await
        .expect("owned fixture pool");
    let pool = DatabasePool::Postgres(
        pg_pool.clone(),
        PoolContext {
            config: DatabaseConfig {
                engine: DatabaseEngine::Postgres,
                url: scoped_url.clone(),
                ..Default::default()
            },
        },
    );
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let baseline = std::fs::read_to_string(
        root.join("database/ddl/baseline/postgres/0001_deploy_baseline.sql"),
    )
    .expect("legacy baseline");
    history::execute_sql_script_atomically(&pool, &baseline)
        .await
        .expect("actual pre-scope baseline SQL");
    sqlx::query("INSERT INTO deploy_dns_zone (id, uuid, tenant_id, organization_id, apex_hostname, user_id) VALUES (27970000, '00000000-0000-0000-0000-000000027970', 171, 0, 'upgrade.example', 181)").execute(&pg_pool).await.expect("historical zone fixture");
    let old = sqlx::query("INSERT INTO deploy_dns_zone_verification_file (id, uuid, tenant_id, organization_id, zone_id, platform, file_name, content) VALUES (27970001, '00000000-0000-0000-0000-000000027971', 171, 0, 27970000, 'WECHAT_OFFICIAL_ACCOUNT', 'MP_verify_upgrade.txt', 'upgrade-token')").execute(&pg_pool).await.expect("pre-migration zone-wide record");
    assert_eq!(old.rows_affected(), 1);
    let migration = std::fs::read_to_string(
        root.join("database/migrations/postgres/0039_deploy_domain_subdomain_verification.up.sql"),
    )
    .expect("actual scoped migration");
    history::execute_sql_script_atomically(&pool, &migration)
        .await
        .expect("0039 upgrade on actual historical schema");
    let row: (Option<String>, i64, Option<String>, String) = sqlx::query_as("SELECT hostname_ascii, hostname_key, hostname_id, content FROM deploy_dns_zone_verification_file WHERE file_name = 'MP_verify_upgrade.txt'").fetch_one(&pg_pool).await.expect("legacy file retained and scoped");
    assert_eq!(row, (None, 0, None, "upgrade-token".into()));
    let repository = Arc::new(
        sdkwork_intelligence_deploy_repository_sqlx::DeployRepository::new(
            pg_pool.clone(),
            sdkwork_database_id::SnowflakeIdGenerator::new(4).expect("ids"),
            [11; 32],
        ),
    );
    use sdkwork_intelligence_deploy_service::PublicVerificationRepositoryPort;
    let proof = repository
        .lookup_publication("upgrade.example")
        .await
        .expect("upgraded publication query works");
    assert!(
        proof.contains(&("MP_verify_upgrade.txt".into(), "upgrade-token".into())),
        "a legacy zone-wide proof remains readable after the hostname-scope migration"
    );
    let router = sdkwork_deploy_service_host::publication_router::router(repository);
    use axum::body::Body;
    use tower::ServiceExt;
    let response = router
        .oneshot(
            axum::http::Request::get("/app/v3/api/domain_verification_files/MP_verify_upgrade.txt")
                .header("Host", "upgrade.example")
                .body(Body::empty())
                .expect("legacy proof request"),
        )
        .await
        .expect("anonymous public response");
    assert_eq!(response.status(), axum::http::StatusCode::OK);
    assert_eq!(
        axum::body::to_bytes(response.into_body(), 32)
            .await
            .expect("proof bytes")
            .as_ref(),
        b"upgrade-token"
    );
    pg_pool.close().await;
}
