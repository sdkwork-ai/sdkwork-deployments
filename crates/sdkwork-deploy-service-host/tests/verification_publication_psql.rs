//! Bootstrap a disposable PostgreSQL schema with Deploy's real lifecycle.
//! The prepared schema name is passed only to the isolated router regression.
use std::sync::Arc;

use sdkwork_database_config::{DatabaseConfig, DatabaseEngine};
use sdkwork_database_lifecycle::LifecycleOrchestrator;
use sdkwork_database_spi::DefaultDatabaseModule;
use sdkwork_database_sqlx::{DatabasePool, PoolContext};

#[tokio::test]
#[ignore = "requires SDKWORK_DATABASE_TEST_POSTGRES_URL pointing to a disposable PostgreSQL database"]
async fn test_verify_publication() {
    let url = std::env::var("SDKWORK_DATABASE_TEST_POSTGRES_URL")
        .expect("database fixture requires SDKWORK_DATABASE_TEST_POSTGRES_URL");
    let admin = sqlx::PgPool::connect(&url)
        .await
        .expect("fixture admin connection");
    sqlx::raw_sql("CREATE UNLOGGED TABLE IF NOT EXISTS deploy_verification_fixture_owner (id INT GENERATED ALWAYS AS IDENTITY PRIMARY KEY)")
        .execute(&admin).await.expect("fixture control table");
    let owner_id: i32 = sqlx::query_scalar(
        "INSERT INTO deploy_verification_fixture_owner VALUES (DEFAULT) RETURNING id",
    )
    .fetch_one(&admin)
    .await
    .expect("reserve fixture schema identity");
    let schema = format!(
        "sdkwork_verification_fixture_{}_{}",
        std::process::id(),
        owner_id
    );
    println!("MIGRATION_FIXTURE_SCHEMA={schema}");
    sqlx::raw_sql(sqlx::AssertSqlSafe(format!("CREATE SCHEMA {schema}")))
        .execute(&admin)
        .await
        .expect("create fixture schema; only disposable DB is permitted");
    admin.close().await;
    let render_url = format!(
        "{url}{}options=-c%20search_path%3D{schema}",
        if url.contains('?') { '&' } else { '?' }
    );
    let config = DatabaseConfig {
        engine: DatabaseEngine::Postgres,
        url: render_url.clone(),
        max_connections: 4,
        min_connections: 1,
        ..Default::default()
    };
    let pg_pool = sqlx::postgres::PgPoolOptions::new()
        .max_connections(4)
        .after_connect({
            let schema = schema.clone();
            move |connection, _| {
                let schema = schema.clone();
                Box::pin(async move {
                    sqlx::raw_sql(sqlx::AssertSqlSafe(format!("SET search_path TO {schema}")))
                        .execute(connection)
                        .await?;
                    Ok(())
                })
            }
        })
        .connect(&url)
        .await
        .expect("schema-bound fixture pool");
    let pool = DatabasePool::Postgres(
        pg_pool,
        PoolContext {
            config: config.clone(),
        },
    );
    let identity = pool
        .postgres_schema_identity()
        .await
        .expect("schema identity");
    assert_eq!(
        identity
            .as_ref()
            .map(|identity| identity.current_schema())
            .as_deref(),
        Some(schema.as_str())
    );
    let module_root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let module =
        Arc::new(DefaultDatabaseModule::from_app_root(&module_root).expect("deploy module"));
    let orch = LifecycleOrchestrator::new(pool.clone(), module.clone())
        .with_applied_by("domain-verification-regression");
    orch.init().await.expect("real Deploy baseline");
    orch.migrate()
        .await
        .expect("real Deploy upgrade migrations");
    // Exercise the committed schema, not an auxiliary pool or cached DDL.
    // The child integration test uses this exact schema URL for all its queries.
    let validated = std::env::current_exe().expect("current test executable");
    let result = std::process::Command::new(validated)
        .args(["--ignored", "--exact", "publication_router::tests::persisted_exact_host_proof_keeps_anonymous_reader_and_scope_boundaries", "--nocapture"])
        .env("SDKWORK_VERIFICATION_TEST_POSTGRES_URL", &render_url)
        .status().expect("run schema-bound anonymous reader test");
    assert!(result.success(), "prepared schema router regression failed");
}
