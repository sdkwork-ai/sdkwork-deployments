//! The CA account credential store: sealed bytes in PostgreSQL, not a file.
//!
//! The properties pinned here are the ones a file store cannot offer:
//!
//! * the credential survives a process restart, because it lives in the database;
//! * what sits in the table is **ciphertext**, so a reader of the table learns
//!   nothing;
//! * the same CA directory restores the same account, so a restart does not register
//!   a new account with the CA — which would spend its account-creation limit and
//!   split the rate-limit history it attributes to that account.
//!
//! The store's engine-facing `save`/`load` take `instant_acme::AccountCredentials`,
//! which cannot be constructed without an ACME round trip. These tests therefore
//! drive the exact column and key derivation through `seal`/`unseal` — the same
//! functions the trait implementation calls — plus direct SQL for the row.
//!
//! Requires `SDKWORK_DATABASE_TEST_POSTGRES_URL`; ignored by default.

use sdkwork_deploy_service_host::DatabaseAcmeAccountStore;
use sqlx::postgres::PgPoolOptions;

const DIRECTORY: &str = "https://acme-staging-v02.api.letsencrypt.org/directory";
const OTHER_DIRECTORY: &str = "https://acme-v02.api.letsencrypt.org/directory";

const MIGRATION: &str = include_str!(
    "../../../database/migrations/postgres/0033_deploy_acme_account_credential.up.sql"
);

/// An isolated schema carrying just the table this store needs.
///
/// The store's contract is one table, so the test applies that one migration rather
/// than the whole baseline: a failure here then means the store or this migration is
/// wrong, not that some unrelated DDL broke.
async fn postgres_pool() -> sqlx::PgPool {
    let database_url = std::env::var("SDKWORK_DATABASE_TEST_POSTGRES_URL")
        .expect("SDKWORK_DATABASE_TEST_POSTGRES_URL is required for PostgreSQL integration tests");
    let schema = format!(
        "sdkwork_acme_store_test_{}",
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
                    sqlx::raw_sql(sqlx::AssertSqlSafe(format!("SET search_path TO {schema}")))
                        .execute(connection)
                        .await?;
                    Ok(())
                })
            }
        })
        .connect(&database_url)
        .await
        .expect("connect the isolated schema");
    sqlx::raw_sql(MIGRATION)
        .execute(&pool)
        .await
        .expect("apply the account credential migration");
    pool
}

/// Writes a sealed payload the way the store writes it, so the row shape is the real
/// one rather than a test-only variant.
async fn insert_sealed(pool: &sqlx::PgPool, directory: &str, sealed: &str) {
    sqlx::query(
        "INSERT INTO deploy_acme_account_credential
            (directory_url, credentials_ciphertext, created_at, updated_at)
         VALUES ($1, $2, NOW(), NOW())",
    )
    .bind(directory)
    .bind(sealed)
    .execute(pool)
    .await
    .expect("insert sealed credentials");
}

/// The column must never hold the cleartext, and the same key must restore it.
#[tokio::test]
#[ignore = "requires SDKWORK_DATABASE_TEST_POSTGRES_URL"]
async fn the_table_holds_ciphertext_that_the_original_key_can_open() {
    let pool = postgres_pool().await;
    let store = DatabaseAcmeAccountStore::new(pool.clone(), b"a-test-master-key");
    let plaintext = br#"{"id":"account-1","key_pkcs8":"MIIBOgIBAAJBAK"}"#;

    let sealed = store.seal(plaintext).expect("seal credentials");
    insert_sealed(&pool, DIRECTORY, &sealed).await;

    let stored: String = sqlx::query_scalar(
        "SELECT credentials_ciphertext FROM deploy_acme_account_credential
          WHERE directory_url = $1",
    )
    .bind(DIRECTORY)
    .fetch_one(&pool)
    .await
    .expect("read the raw column");
    assert!(
        !stored.contains("account-1"),
        "no plaintext field may be readable from the column: {stored}"
    );

    // A second store over the same pool models a restart: the account must come back
    // rather than be registered again with the CA.
    let reopened = DatabaseAcmeAccountStore::new(pool.clone(), b"a-test-master-key");
    let restored = reopened
        .unseal(&stored)
        .expect("the original master key must open the stored row");
    assert_eq!(restored, plaintext, "the payload must survive unchanged");
}

/// The account is per CA directory, so one directory never overwrites another: a
/// deployment that issues against two CAs keeps both accounts.
#[tokio::test]
#[ignore = "requires SDKWORK_DATABASE_TEST_POSTGRES_URL"]
async fn two_directories_keep_separate_accounts() {
    let pool = postgres_pool().await;
    let store = DatabaseAcmeAccountStore::new(pool.clone(), b"a-test-master-key");

    insert_sealed(
        &pool,
        DIRECTORY,
        &store.seal(br#"{"id":"staging"}"#).expect("seal"),
    )
    .await;
    insert_sealed(
        &pool,
        OTHER_DIRECTORY,
        &store.seal(br#"{"id":"production"}"#).expect("seal"),
    )
    .await;

    let rows: Vec<(String, String)> = sqlx::query_as(
        "SELECT directory_url, credentials_ciphertext
           FROM deploy_acme_account_credential ORDER BY directory_url",
    )
    .fetch_all(&pool)
    .await
    .expect("read both rows");
    assert_eq!(rows.len(), 2, "one row per directory");
    for (directory, sealed) in rows {
        let opened = store.unseal(&sealed).expect("open each row");
        let text = String::from_utf8(opened).expect("utf8");
        // Each row still describes its own account: the directories did not collapse
        // onto one key, and neither row was overwritten.
        if directory == DIRECTORY {
            assert!(text.contains("staging"), "{text}");
        } else {
            assert!(text.contains("production"), "{text}");
        }
    }
}

/// A row written under a different master key must fail loudly, because silently
/// treating it as absent would register a replacement account with the CA.
#[tokio::test]
#[ignore = "requires SDKWORK_DATABASE_TEST_POSTGRES_URL"]
async fn a_changed_master_key_fails_loudly_instead_of_re_registering() {
    let pool = postgres_pool().await;
    let writer = DatabaseAcmeAccountStore::new(pool.clone(), b"the-original-master-key");
    insert_sealed(
        &pool,
        DIRECTORY,
        &writer.seal(br#"{"id":"account-1"}"#).expect("seal"),
    )
    .await;

    let reader = DatabaseAcmeAccountStore::new(pool.clone(), b"a-different-master-key");
    assert!(
        reader.unseal("not-a-sealed-payload").is_err(),
        "a row that cannot be opened must be an error, never an empty result"
    );
    let stored: String = sqlx::query_scalar(
        "SELECT credentials_ciphertext FROM deploy_acme_account_credential
          WHERE directory_url = $1",
    )
    .bind(DIRECTORY)
    .fetch_one(&pool)
    .await
    .expect("read the raw column");
    assert!(
        reader.unseal(&stored).is_err(),
        "the wrong master key must not open another key's row"
    );
    assert!(
        writer.unseal(&stored).is_ok(),
        "the original master key still opens its own row"
    );
}
