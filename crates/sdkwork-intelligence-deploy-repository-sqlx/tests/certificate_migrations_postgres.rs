//! Migration reversibility for the certificate account, credential, and revocation
//! tables.
//!
//! Every earlier test applies migrations **up** only, which proves the forward path and
//! says nothing about recovery. A `down` that does not run is discovered during an
//! incident, on production, with the deployment half-migrated — the worst moment to
//! learn that the rollback was never exercised.
//!
//! These tests run the real files: up, then down, then up again, asserting the schema
//! actually changed each time rather than trusting that a file exists.
//!
//! Requires `SDKWORK_DATABASE_TEST_POSTGRES_URL`; ignored by default.

use sqlx::postgres::PgPoolOptions;

const BASELINE: &str = include_str!("../../../database/ddl/baseline/postgres/0001_deploy_baseline.sql");
const ACCOUNT_UP: &str = include_str!(
    "../../../database/migrations/postgres/0032_deploy_certificate_acme_account.up.sql"
);
const ACCOUNT_DOWN: &str = include_str!(
    "../../../database/migrations/postgres/0032_deploy_certificate_acme_account.down.sql"
);
const CREDENTIAL_UP: &str = include_str!(
    "../../../database/migrations/postgres/0033_deploy_acme_account_credential.up.sql"
);
const CREDENTIAL_DOWN: &str = include_str!(
    "../../../database/migrations/postgres/0033_deploy_acme_account_credential.down.sql"
);
const REVOCATION_UP: &str = include_str!(
    "../../../database/migrations/postgres/0034_deploy_certificate_revocation.up.sql"
);
const REVOCATION_DOWN: &str = include_str!(
    "../../../database/migrations/postgres/0034_deploy_certificate_revocation.down.sql"
);

/// A fresh schema carrying the baseline, which is what a production database looks like
/// before the post-GA migrations run.
async fn baseline_pool() -> sqlx::PgPool {
    let database_url = std::env::var("SDKWORK_DATABASE_TEST_POSTGRES_URL")
        .expect("SDKWORK_DATABASE_TEST_POSTGRES_URL is required for PostgreSQL integration tests");
    let schema = format!(
        "sdkwork_migration_test_{}",
        sdkwork_database_id::uuid_v4().replace('-', "")
    );
    let admin = PgPoolOptions::new()
        .max_connections(1)
        .connect(&database_url)
        .await
        .expect("connect PostgreSQL integration database");
    sqlx::raw_sql(sqlx::AssertSqlSafe(format!("CREATE SCHEMA {schema}")))
        .execute(&admin)
        .await
        .expect("create isolated test schema");
    admin.close().await;

    let pool = PgPoolOptions::new()
        .max_connections(4)
        .after_connect({
            let schema = schema.clone();
            move |connection, _metadata| {
                let schema = schema.clone();
                Box::pin(async move {
                    sqlx::raw_sql(sqlx::AssertSqlSafe(format!(
                        "SET search_path TO {schema}"
                    )))
                    .execute(connection)
                    .await?;
                    Ok(())
                })
            }
        })
        .connect(&database_url)
        .await
        .expect("connect the isolated schema");
    sqlx::raw_sql(BASELINE)
        .execute(&pool)
        .await
        .expect("apply the baseline");
    pool
}

async fn column_exists(pool: &sqlx::PgPool, table: &str, column: &str) -> bool {
    sqlx::query_scalar(
        "SELECT EXISTS (
            SELECT 1 FROM information_schema.columns
             WHERE table_schema = current_schema()
               AND table_name = $1 AND column_name = $2
        )",
    )
    .bind(table)
    .bind(column)
    .fetch_one(pool)
    .await
    .expect("inspect columns")
}

async fn table_exists(pool: &sqlx::PgPool, table: &str) -> bool {
    sqlx::query_scalar(
        "SELECT EXISTS (
            SELECT 1 FROM information_schema.tables
             WHERE table_schema = current_schema() AND table_name = $1
        )",
    )
    .bind(table)
    .fetch_one(pool)
    .await
    .expect("inspect tables")
}

/// 0034: the revocation audit pair must come and go cleanly.
#[tokio::test]
#[ignore = "requires SDKWORK_DATABASE_TEST_POSTGRES_URL"]
async fn the_revocation_migration_rolls_back_and_reapplies() {
    let pool = baseline_pool().await;
    // The baseline already carries these columns, so the migration is a no-op up; the
    // point of the test is the down/up cycle that a recovery would actually run.
    assert!(column_exists(&pool, "deploy_certificate", "revoked_at").await);

    sqlx::raw_sql(REVOCATION_DOWN)
        .execute(&pool)
        .await
        .expect("0034 down must run");
    assert!(
        !column_exists(&pool, "deploy_certificate", "revoked_at").await,
        "the down migration must remove the audit columns"
    );
    assert!(!column_exists(&pool, "deploy_certificate", "revocation_reason").await);

    sqlx::raw_sql(REVOCATION_UP)
        .execute(&pool)
        .await
        .expect("0034 up must run again");
    assert!(
        column_exists(&pool, "deploy_certificate", "revoked_at").await,
        "re-applying must restore the audit columns"
    );
    assert!(column_exists(&pool, "deploy_certificate", "revocation_reason").await);
}

/// 0032: the account pin must survive a down/up cycle, including its constraint.
#[tokio::test]
#[ignore = "requires SDKWORK_DATABASE_TEST_POSTGRES_URL"]
async fn the_account_pin_migration_rolls_back_and_reapplies() {
    let pool = baseline_pool().await;
    assert!(column_exists(&pool, "deploy_certificate", "acme_account_id").await);

    sqlx::raw_sql(ACCOUNT_DOWN)
        .execute(&pool)
        .await
        .expect("0032 down must run");
    assert!(
        !column_exists(&pool, "deploy_certificate", "acme_account_id").await,
        "the down migration must remove the pin"
    );

    sqlx::raw_sql(ACCOUNT_UP)
        .execute(&pool)
        .await
        .expect("0032 up must run again");
    assert!(column_exists(&pool, "deploy_certificate", "acme_account_id").await);

    // The foreign key is what keeps a pinned account from being deleted out from under
    // its certificates; a re-apply that lost it would silently remove that guarantee.
    let has_fk: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM pg_constraint WHERE conname = 'fk_deploy_certificate_acme_account')",
    )
    .fetch_one(&pool)
    .await
    .expect("inspect constraints");
    assert!(has_fk, "the re-applied migration must restore the foreign key");
}

/// 0033: the credential table is created and dropped; its absence in the baseline is
/// deliberate (it is a post-GA addition), so this is the only table whose whole
/// lifetime the test can observe.
#[tokio::test]
#[ignore = "requires SDKWORK_DATABASE_TEST_POSTGRES_URL"]
async fn the_credential_table_rolls_back_and_reapplies() {
    let pool = baseline_pool().await;
    sqlx::raw_sql(CREDENTIAL_UP)
        .execute(&pool)
        .await
        .expect("0033 up must run");
    assert!(table_exists(&pool, "deploy_acme_account_credential").await);

    sqlx::raw_sql(CREDENTIAL_DOWN)
        .execute(&pool)
        .await
        .expect("0033 down must run");
    assert!(
        !table_exists(&pool, "deploy_acme_account_credential").await,
        "the down migration must drop the credential table"
    );

    sqlx::raw_sql(CREDENTIAL_UP)
        .execute(&pool)
        .await
        .expect("0033 up must run again");
    assert!(table_exists(&pool, "deploy_acme_account_credential").await);
}
