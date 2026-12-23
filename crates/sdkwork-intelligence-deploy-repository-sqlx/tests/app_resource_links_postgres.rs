//! Account bindings against a real PostgreSQL schema: the upsert addressing
//! rules, the payment-default slot, soft delete, and the `0013` backfill from
//! `deploy_app.metadata.integrations`.
//!
//! Requires `SDKWORK_DATABASE_TEST_POSTGRES_URL`; ignored by default like the
//! other PostgreSQL integration tests in this crate (`pnpm test:postgres` runs
//! the ignored set).
//!
//! The harness applies the real lifecycle chain, so this binary also proves that
//! migrations `0012_deploy_application_resource_link_reconcile` and
//! `0013_deploy_application_resource_link_backfill` apply on a schema built from
//! the baseline. The backfill runs there on an empty table (the app does not exist
//! yet), so the migration file is re-executed after the fixture is seeded — which
//! is also what proves its idempotency.

mod common;

use sdkwork_deploy_contract::{
    AppPublishEnvironment, AppResourceKind, AppResourceLinkStatus, DeployServiceErrorKind,
    NormalizedAppResourceLink, UpsertAppResourceLinkRequest,
};
use sdkwork_intelligence_deploy_service::{
    AppResourceLinkRepositoryPort, DeleteAppResourceLinkCommand, ListAppResourceLinksCommand,
    UpsertAppResourceLinkCommand,
};
use serde_json::json;

const TENANT_ID: i64 = 7;
const ORGANIZATION_ID: i64 = 9;
const ACTOR_ID: i64 = 11;

const APP_UUID: &str = "00000000-0000-4000-8000-0000000000b1";
const OTHER_APP_UUID: &str = "00000000-0000-4000-8000-0000000000b2";
const APP_ID: i64 = 9201;
const OTHER_APP_ID: i64 = 9202;

const BACKFILL_SQL: &str = include_str!(
    "../../../database/migrations/postgres/0013_deploy_application_resource_link_backfill.up.sql"
);
const REPORT_SQL: &str = include_str!("../../../tools/report_app_resource_links.sql");

async fn seed_app(pool: &sqlx::PgPool, id: i64, uuid: &str, slug: &str) {
    sqlx::query(
        "INSERT INTO deploy_app (id, uuid, tenant_id, organization_id, name, slug, app_kind,
             app_status, created_at, updated_at)
         VALUES ($1, $2, $3, $4, $5, $5, 'API_SERVICE', 'ACTIVE', NOW(), NOW())",
    )
    .bind(id)
    .bind(uuid)
    .bind(TENANT_ID)
    .bind(0)
    .bind(slug)
    .execute(pool)
    .await
    .expect("insert app");
}

fn binding(
    environment: AppPublishEnvironment,
    resource_kind: AppResourceKind,
    resource_ref: &str,
    provider_code: Option<&str>,
    is_default: bool,
    metadata: serde_json::Value,
) -> NormalizedAppResourceLink {
    UpsertAppResourceLinkRequest {
        environment,
        resource_kind,
        resource_ref: resource_ref.to_owned(),
        provider_code: provider_code.map(str::to_owned),
        is_default,
        binding_status: AppResourceLinkStatus::Active,
        metadata,
    }
    .normalize()
    .expect("the fixture binding is valid")
}

fn upsert(app_uuid: &str, binding: NormalizedAppResourceLink) -> UpsertAppResourceLinkCommand {
    UpsertAppResourceLinkCommand {
        tenant_id: TENANT_ID,
        organization_id: ORGANIZATION_ID,
        actor_id: ACTOR_ID,
        app_uuid: app_uuid.to_owned(),
        binding,
    }
}

fn list_command(app_uuid: &str) -> ListAppResourceLinksCommand {
    ListAppResourceLinksCommand {
        tenant_id: TENANT_ID,
        app_uuid: app_uuid.to_owned(),
        environment: None,
        resource_kind: None,
        page: 1,
        page_size: 20,
    }
}

#[tokio::test]
#[ignore = "requires SDKWORK_DATABASE_TEST_POSTGRES_URL"]
async fn a_channel_account_is_addressed_by_environment_and_kind() {
    let (repository, pool) = common::migrated_repository_with_pool("app-resource-links-test").await;
    seed_app(&pool, APP_ID, APP_UUID, "resource-link-app").await;

    let official = repository
        .upsert_app_resource_link(upsert(
            APP_UUID,
            binding(
                AppPublishEnvironment::Production,
                AppResourceKind::OfficialAccount,
                "wx-official-1",
                Some("wechat"),
                false,
                json!({ "displayName": "SDKWork official account" }),
            ),
        ))
        .await
        .expect("bind the production official account");
    assert_eq!(official.resource_ref, "wx-official-1");
    assert_eq!(official.environment, AppPublishEnvironment::Production);
    assert_eq!(official.binding_status, AppResourceLinkStatus::Active);
    assert!(
        !official.is_default,
        "a channel account has no default slot"
    );
    assert_eq!(official.version, "1");
    assert_eq!(official.app_id, APP_UUID);

    // Switching the environment's official account replaces the row instead of
    // colliding on `uk_single`: (app, environment, kind) is the address.
    let replaced = repository
        .upsert_app_resource_link(upsert(
            APP_UUID,
            binding(
                AppPublishEnvironment::Production,
                AppResourceKind::OfficialAccount,
                "wx-official-2",
                Some("wechat"),
                false,
                json!({ "displayName": "SDKWork service account" }),
            ),
        ))
        .await
        .expect("replace the production official account");
    assert_eq!(
        replaced.id, official.id,
        "one row per (app, environment, kind): the address is the same binding"
    );
    assert_eq!(replaced.resource_ref, "wx-official-2");
    assert_eq!(replaced.version, "2");

    let page = repository
        .list_app_resource_links(list_command(APP_UUID))
        .await
        .expect("list bindings");
    assert_eq!(page.total, 1, "replacement must not leave a second row");
    assert_eq!(page.items[0].resource_ref, "wx-official-2");
}

#[tokio::test]
#[ignore = "requires SDKWORK_DATABASE_TEST_POSTGRES_URL"]
async fn the_single_instance_rule_is_per_environment() {
    let (repository, pool) = common::migrated_repository_with_pool("app-resource-links-test").await;
    seed_app(&pool, APP_ID, APP_UUID, "resource-link-app").await;

    for environment in [
        AppPublishEnvironment::Development,
        AppPublishEnvironment::Production,
    ] {
        repository
            .upsert_app_resource_link(upsert(
                APP_UUID,
                binding(
                    environment,
                    AppResourceKind::MiniProgram,
                    "wx-mini-1",
                    Some("wechat"),
                    false,
                    json!({ "displayName": "SDKWork mini program" }),
                ),
            ))
            .await
            .unwrap_or_else(|error| panic!("bind the mini program for {environment:?}: {error}"));
    }

    let page = repository
        .list_app_resource_links(list_command(APP_UUID))
        .await
        .expect("list bindings");
    assert_eq!(
        page.total, 2,
        "the single-instance rule is per (app, environment), so two environments hold two rows"
    );
}
#[tokio::test]
#[ignore = "requires SDKWORK_DATABASE_TEST_POSTGRES_URL"]
async fn delete_retires_the_row_without_losing_it() {
    let (repository, pool) = common::migrated_repository_with_pool("app-resource-links-test").await;
    seed_app(&pool, APP_ID, APP_UUID, "resource-link-app").await;
    seed_app(
        &pool,
        OTHER_APP_ID,
        OTHER_APP_UUID,
        "other-resource-link-app",
    )
    .await;

    let bound = repository
        .upsert_app_resource_link(upsert(
            APP_UUID,
            binding(
                AppPublishEnvironment::Staging,
                AppResourceKind::MiniProgram,
                "wx-mini-9",
                Some("wechat"),
                false,
                json!({}),
            ),
        ))
        .await
        .expect("bind a mini program");

    // Another application's binding is not addressable through this application.
    let foreign = repository
        .delete_app_resource_link(DeleteAppResourceLinkCommand {
            tenant_id: TENANT_ID,
            app_uuid: OTHER_APP_UUID.to_owned(),
            resource_link_uuid: bound.id.clone(),
        })
        .await
        .expect_err("a binding of application A must not be deletable through application B");
    assert_eq!(foreign.kind(), DeployServiceErrorKind::NotFound);

    repository
        .delete_app_resource_link(DeleteAppResourceLinkCommand {
            tenant_id: TENANT_ID,
            app_uuid: APP_UUID.to_owned(),
            resource_link_uuid: bound.id.clone(),
        })
        .await
        .expect("retire the binding");

    let page = repository
        .list_app_resource_links(list_command(APP_UUID))
        .await
        .expect("list bindings");
    assert_eq!(page.total, 0, "a retired binding is not listed");

    let still_there: bool = sqlx::query_scalar(
        "SELECT deleted_at IS NOT NULL FROM deploy_application_resource_link
         WHERE tenant_id = $1 AND id = $2",
    )
    .bind(TENANT_ID)
    .bind(&bound.id)
    .fetch_one(&pool)
    .await
    .expect("read the retired row");
    assert!(still_there, "delete is soft: the audit trail stays");

    let second_delete = repository
        .delete_app_resource_link(DeleteAppResourceLinkCommand {
            tenant_id: TENANT_ID,
            app_uuid: APP_UUID.to_owned(),
            resource_link_uuid: bound.id,
        })
        .await
        .expect_err("a retired binding cannot be retired twice");
    assert_eq!(second_delete.kind(), DeployServiceErrorKind::NotFound);
}

#[tokio::test]
#[ignore = "requires SDKWORK_DATABASE_TEST_POSTGRES_URL"]
async fn a_foreign_tenant_cannot_reach_the_bindings() {
    let (repository, pool) = common::migrated_repository_with_pool("app-resource-links-test").await;
    seed_app(&pool, APP_ID, APP_UUID, "resource-link-app").await;
    repository
        .upsert_app_resource_link(upsert(
            APP_UUID,
            binding(
                AppPublishEnvironment::Production,
                AppResourceKind::OfficialAccount,
                "wx-official-1",
                Some("wechat"),
                false,
                json!({}),
            ),
        ))
        .await
        .expect("bind the official account");

    let mut command = list_command(APP_UUID);
    command.tenant_id = TENANT_ID + 1;
    let error = repository
        .list_app_resource_links(command)
        .await
        .expect_err("another tenant must not resolve this application");
    assert_eq!(error.kind(), DeployServiceErrorKind::NotFound);
}

/// The legacy document, exactly as the console writes it:
/// `deploy_app.metadata.integrations` with one environment and entries that are
/// deliberately both parseable and not.
fn legacy_integrations_document() -> serde_json::Value {
    json!({
        "schema": "sdkwork.application.integrations/v1",
        "linkedApplications": [{ "groupId": "iam", "id": "iam-1" }],
        "environments": {
            "production": {
                "officialAccount": {
                    "id": "iam-official-1",
                    "appId": "wx-official-doc",
                    "displayName": "SDKWork official account",
                    "providerCode": "wechat",
                    "resourceAccountKind": "official-account",
                    "enabled": true
                },
                "miniProgram": {
                    "id": "iam-mini-1",
                    "appId": "wx-mini-doc",
                    "displayName": "SDKWork mini program",
                    "providerCode": "wechat",
                    "resourceAccountKind": "mini-program",
                    "enabled": true
                },
                "paymentAccounts": [
                    {
                        "id": "pay-1",
                        "accountNo": "6222000000000101",
                        "accountName": "primary merchant",
                        "providerCode": "stripe",
                        "environment": "production",
                        "accountMode": "DIRECT",
                        "isDefault": true
                    },
                    {
                        "id": "pay-2",
                        "accountNo": "6222000000000102",
                        "accountName": "second default of the same provider",
                        "providerCode": "stripe",
                        "environment": "production",
                        "accountMode": "DIRECT",
                        "isDefault": true
                    },
                    {
                        "id": "pay-3",
                        "accountNo": "2022000000000103",
                        "accountName": "alipay merchant",
                        "providerCode": "alipay",
                        "environment": "production",
                        "accountMode": "DIRECT",
                        "isDefault": true
                    },
                    {
                        "id": "pay-unparseable",
                        "accountName": "entry without a merchant account",
                        "providerCode": "stripe",
                        "isDefault": false
                    }
                ]
            },
            // Not a lifecycle environment: left in the document, reported by
            // tools/report_app_resource_links.sql.
            "qa": {
                "officialAccount": {
                    "id": "iam-official-qa",
                    "appId": "wx-official-qa",
                    "providerCode": "wechat"
                }
            }
        }
    })
}

async fn count_bindings(pool: &sqlx::PgPool) -> i64 {
    sqlx::query_scalar(
        "SELECT COUNT(*) FROM deploy_application_resource_link
         WHERE tenant_id = $1 AND app_id = $2 AND deleted_at IS NULL",
    )
    .bind(TENANT_ID)
    .bind(APP_ID)
    .fetch_one(pool)
    .await
    .expect("count bindings")
}
