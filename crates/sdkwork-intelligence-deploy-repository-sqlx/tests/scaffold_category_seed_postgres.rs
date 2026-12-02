//! The baseline application-scaffold taxonomy against a real PostgreSQL schema.
//!
//! The seed manifest is the production path; this test executes the same SQL the
//! lifecycle runs for every profile and asserts the rows a fresh tenant needs
//! before its first `appTemplates.create`, including idempotent reseeding.
//!
//! Skipped without `SDKWORK_DATABASE_TEST_POSTGRES_URL`.

mod common;

use sqlx::{AssertSqlSafe, PgPool};

const CATEGORIES: &str =
    include_str!("../../../database/seeds/common/015_deploy_application_scaffold_categories.sql");

const EXPECTED_KEYS: [&str; 20] = [
    "apps",
    "games",
    "tools",
    "productivity",
    "education",
    "entertainment",
    "ai-assistants",
    "ai-coding",
    "ai-creative",
    "ai-productivity",
    "ai-games",
    "ai-model-eval",
    "edu-experiment",
    "culture-tourism",
    "healthcare",
    "board-games",
    "mini-games",
    "mobile-games",
    "office",
    "utilities",
];

async fn apply_seed(pool: &PgPool) {
    sqlx::raw_sql(AssertSqlSafe(CATEGORIES.to_owned()))
        .execute(pool)
        .await
        .expect("apply scaffold-category seed");
}

#[tokio::test]
#[ignore = "requires SDKWORK_DATABASE_TEST_POSTGRES_URL"]
async fn baseline_taxonomy_is_complete_and_reseed_is_idempotent() {
    let pool = common::postgres_pool().await;
    apply_seed(&pool).await;
    apply_seed(&pool).await;

    let total: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM deploy_application_scaffold_category
         WHERE tenant_id = 100001 AND deleted_at IS NULL",
    )
    .fetch_one(&pool)
    .await
    .expect("category count");
    assert_eq!(total, 20);

    let keys: Vec<String> = sqlx::query_scalar(
        "SELECT category_key FROM deploy_application_scaffold_category
         WHERE tenant_id = 100001 AND deleted_at IS NULL
         ORDER BY sort_order, id",
    )
    .fetch_all(&pool)
    .await
    .expect("category keys");
    assert_eq!(keys, EXPECTED_KEYS);

    let (active, bad_scope, first_id, last_id): (i64, i64, i64, i64) = sqlx::query_as(
        "SELECT
             COUNT(*) FILTER (WHERE status = 'ACTIVE'),
             COUNT(*) FILTER (WHERE organization_id <> 0 OR parent_id IS NOT NULL),
             MIN(id), MAX(id)
         FROM deploy_application_scaffold_category
         WHERE tenant_id = 100001 AND deleted_at IS NULL",
    )
    .fetch_one(&pool)
    .await
    .expect("category invariants");
    assert_eq!(active, 20);
    assert_eq!(bad_scope, 0);
    assert_eq!(first_id, 910001300001);
    assert_eq!(last_id, 910001300020);

    let uuids: i64 = sqlx::query_scalar(
        "SELECT COUNT(DISTINCT uuid) FROM deploy_application_scaffold_category
         WHERE tenant_id = 100001 AND deleted_at IS NULL",
    )
    .fetch_one(&pool)
    .await
    .expect("category uuids");
    assert_eq!(uuids, 20);
}
