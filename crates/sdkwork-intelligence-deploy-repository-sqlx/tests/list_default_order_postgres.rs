//! Default list ordering: an unspecified sort is newest-first.
//!
//! Every list in this file runs against real PostgreSQL so the SQL order is
//! verified, including the `id DESC` tie-breaker when two rows share a
//! `created_at`. The app-center reads this module's `apps.list`,
//! `appEnvironments.list` and `apps.resourceLinks.list`, all of which are
//! offset lists; the sibling all-items lists use the same default.
//!
//! Requires `SDKWORK_DATABASE_TEST_POSTGRES_URL`; ignored by default like the
//! other PostgreSQL integration tests in this crate.

mod common;

use sdkwork_deploy_contract::{AppResourceKind, ListAppsQuery};
use sdkwork_intelligence_deploy_service::{
    AppResourceLinkRepositoryPort, DeployRepositoryPort, ListAppResourceLinksCommand,
};
use sqlx::PgPool;

const TENANT_ID: i64 = 7;

fn fixture_uuid(id: i64) -> String {
    format!("00000000-0000-4000-8000-{id:012}")
}

fn quiet_filters() -> ListAppsQuery {
    ListAppsQuery {
        page: 1,
        page_size: 100,
        ..Default::default()
    }
}

async fn seed_app(pool: &PgPool, id: i64, tenant_id: i64, created_at: &str) -> String {
    let uuid = fixture_uuid(id);
    sqlx::query(
        "INSERT INTO deploy_app (id, uuid, tenant_id, organization_id, name, slug, app_kind,
                                 app_status, type, runtime_config, metadata, data_scope,
                                 default_environment, owner_type, user_id,
                                 created_at, updated_at, version)
         VALUES ($1, $2, $3, 0, $4, $4, 'STATIC_WEB', 'ACTIVE', 1, '{}', '{}', 1,
                 'production', 'TENANT', NULL, CAST($5 AS TIMESTAMPTZ), CAST($5 AS TIMESTAMPTZ), 1)",
    )
    .bind(id)
    .bind(&uuid)
    .bind(tenant_id)
    .bind(format!("order-app-{id}"))
    .bind(created_at)
    .execute(pool)
    .await
    .expect("seed deploy_app");
    uuid
}

async fn seed_environment(
    pool: &PgPool,
    id: i64,
    app_id: i64,
    env_key: &str,
    env_level: &str,
    created_at: &str,
) {
    sqlx::query(
        "INSERT INTO deploy_app_environment (id, uuid, tenant_id, organization_id, app_id,
                                             env_key, env_name, env_level, env_status,
                                             created_at, updated_at, version)
         VALUES ($1, $2, $3, 0, $4, $5, $5, $6, 'ACTIVE',
                 CAST($7 AS TIMESTAMPTZ), CAST($7 AS TIMESTAMPTZ), 1)",
    )
    .bind(id)
    .bind(fixture_uuid(id))
    .bind(TENANT_ID)
    .bind(app_id)
    .bind(env_key)
    .bind(env_level)
    .bind(created_at)
    .execute(pool)
    .await
    .expect("seed deploy_app_environment");
}

async fn seed_resource_link(
    pool: &PgPool,
    id: i64,
    app_id: i64,
    resource_ref: &str,
    created_at: &str,
) {
    sqlx::query(
        "INSERT INTO deploy_application_resource_link (id, tenant_id, organization_id, app_id,
                                                      env_key, resource_kind, resource_ref,
                                                      provider_code, is_default, binding_status,
                                                      metadata, created_at, updated_at, version)
         VALUES ($1, $2, 0, $3, 'production', 'official_account', $4, 'wechat', FALSE, 'ACTIVE',
                 '{}', CAST($5 AS TIMESTAMPTZ), CAST($5 AS TIMESTAMPTZ), 1)",
    )
    .bind(fixture_uuid(id))
    .bind(TENANT_ID)
    .bind(app_id)
    .bind(resource_ref)
    .bind(created_at)
    .execute(pool)
    .await
    .expect("seed deploy_application_resource_link");
}

async fn seed_platform_target(
    pool: &PgPool,
    id: i64,
    app_id: i64,
    target_key: &str,
    created_at: &str,
) {
    sqlx::query(
        "INSERT INTO deploy_app_platform_target (id, uuid, tenant_id, organization_id, app_id,
                                                target_key, platform, tech_stack, target_status,
                                                created_at, updated_at, version)
         VALUES ($1, $2, $3, 0, $4, $5, 'WEB', 'OTHER', 'ACTIVE',
                 CAST($6 AS TIMESTAMPTZ), CAST($6 AS TIMESTAMPTZ), 1)",
    )
    .bind(id)
    .bind(fixture_uuid(id))
    .bind(TENANT_ID)
    .bind(app_id)
    .bind(target_key)
    .bind(created_at)
    .execute(pool)
    .await
    .expect("seed deploy_app_platform_target");
}

async fn seed_source_repository(pool: &PgPool, id: i64, app_id: i64, created_at: &str) {
    sqlx::query(
        "INSERT INTO deploy_source_repository (id, uuid, tenant_id, organization_id, app_id,
                                               repo_key, repo_provider, repo_url, repo_status,
                                               created_at, updated_at, version)
         VALUES ($1, $2, $3, 0, $4, $5, 'GITHUB', $6, 'PENDING',
                 CAST($7 AS TIMESTAMPTZ), CAST($7 AS TIMESTAMPTZ), 1)",
    )
    .bind(id)
    .bind(fixture_uuid(id))
    .bind(TENANT_ID)
    .bind(app_id)
    .bind(format!("repo-{id}"))
    .bind(format!("https://example.test/order-{id}.git"))
    .bind(created_at)
    .execute(pool)
    .await
    .expect("seed deploy_source_repository");
}

async fn seed_channel(
    pool: &PgPool,
    id: i64,
    app_id: i64,
    target_id: i64,
    channel_key: &str,
    created_at: &str,
) {
    sqlx::query(
        "INSERT INTO deploy_release_channel (id, uuid, tenant_id, organization_id, app_id,
                                             platform_target_id, channel_key, channel_status,
                                             created_at, updated_at, version)
         VALUES ($1, $2, $3, 0, $4, $5, $6, 'ACTIVE',
                 CAST($7 AS TIMESTAMPTZ), CAST($7 AS TIMESTAMPTZ), 1)",
    )
    .bind(id)
    .bind(fixture_uuid(id))
    .bind(TENANT_ID)
    .bind(app_id)
    .bind(target_id)
    .bind(channel_key)
    .bind(created_at)
    .execute(pool)
    .await
    .expect("seed deploy_release_channel");
}

async fn seed_database_profile(
    pool: &PgPool,
    id: i64,
    app_id: i64,
    profile_key: &str,
    created_at: &str,
    updated_at: &str,
) {
    sqlx::query(
        "INSERT INTO deploy_app_database_profile (id, uuid, tenant_id, organization_id, app_id,
                                                  profile_key, db_engine, catalog_name,
                                                  profile_status, created_at, updated_at, version)
         VALUES ($1, $2, $3, 0, $4, $5, 'POSTGRES', $5, 'DRAFT',
                 CAST($6 AS TIMESTAMPTZ), CAST($7 AS TIMESTAMPTZ), 1)",
    )
    .bind(id)
    .bind(fixture_uuid(id))
    .bind(TENANT_ID)
    .bind(app_id)
    .bind(profile_key)
    .bind(created_at)
    .bind(updated_at)
    .execute(pool)
    .await
    .expect("seed deploy_app_database_profile");
}

fn ids<T>(items: &[T], id: impl Fn(&T) -> &str) -> Vec<String> {
    items.iter().map(|item| id(item).to_owned()).collect()
}

#[tokio::test]
#[ignore = "requires SDKWORK_DATABASE_TEST_POSTGRES_URL"]
async fn unspecified_list_order_is_created_at_desc_then_id_desc() {
    let (repository, pool) =
        common::migrated_repository_with_pool("sdkwork-deploy-list-default-order-test").await;

    // -- apps.list + the operator ledger (backend apps.list) ----------------
    let base_app = seed_app(&pool, 9301, TENANT_ID, "2026-01-01T00:00:00Z").await;
    let newer_app = seed_app(&pool, 9302, TENANT_ID, "2026-01-03T00:00:00Z").await;
    let tie_app = seed_app(&pool, 9303, TENANT_ID, "2026-01-03T00:00:00Z").await;
    let other_tenant_app = seed_app(&pool, 9304, 8, "2026-01-04T00:00:00Z").await;
    let app_id: i64 = 9301;

    let app_page = repository
        .list_apps(TENANT_ID, Some(11), Some(0), &quiet_filters())
        .await
        .expect("list apps");
    assert_eq!(
        ids(&app_page.items, |item| item.id.as_str()),
        vec![tie_app.clone(), newer_app.clone(), base_app.clone()],
        "apps.list orders created_at DESC, then internal id DESC"
    );

    let admin_page = repository
        .list_apps_admin(None, None, &quiet_filters())
        .await
        .expect("list operator apps");
    assert_eq!(
        ids(&admin_page.items, |item| item.id.as_str()),
        vec![
            other_tenant_app.clone(),
            tie_app.clone(),
            newer_app.clone(),
            base_app.clone()
        ],
        "the operator ledger is globally newest-first, not grouped by tenant"
    );

    // -- appEnvironments.list (offset with page continuity) ------------------
    seed_environment(
        &pool,
        9401,
        app_id,
        "development",
        "DEVELOPMENT",
        "2026-01-01T00:00:00Z",
    )
    .await;
    seed_environment(
        &pool,
        9402,
        app_id,
        "production",
        "PRODUCTION",
        "2026-01-03T00:00:00Z",
    )
    .await;
    seed_environment(
        &pool,
        9403,
        app_id,
        "staging",
        "STAGING",
        "2026-01-03T00:00:00Z",
    )
    .await;

    let first_env_page = repository
        .list_app_environments(TENANT_ID, &base_app, 1, 2)
        .await
        .expect("list environments page 1");
    assert_eq!(first_env_page.total, 3);
    assert_eq!(
        ids(&first_env_page.items, |item| item.id.as_str()),
        vec![fixture_uuid(9403), fixture_uuid(9402)],
        "appEnvironments.list is newest-first with the id tie-breaker"
    );
    let second_env_page = repository
        .list_app_environments(TENANT_ID, &base_app, 2, 2)
        .await
        .expect("list environments page 2");
    assert_eq!(
        ids(&second_env_page.items, |item| item.id.as_str()),
        vec![fixture_uuid(9401)],
        "offset page 2 continues the same order without repeating a row"
    );

    // -- apps.resourceLinks.list (offset with page continuity) ---------------
    seed_resource_link(&pool, 9501, app_id, "acct-9501", "2026-01-01T00:00:00Z").await;
    seed_resource_link(&pool, 9502, app_id, "acct-9502", "2026-01-03T00:00:00Z").await;
    seed_resource_link(&pool, 9503, app_id, "acct-9503", "2026-01-03T00:00:00Z").await;

    let link_command = |page| ListAppResourceLinksCommand {
        tenant_id: TENANT_ID,
        app_uuid: base_app.clone(),
        environment: None,
        resource_kind: Some(AppResourceKind::OfficialAccount),
        page,
        page_size: 2,
    };
    let first_link_page = repository
        .list_app_resource_links(link_command(1))
        .await
        .expect("list resource links page 1");
    assert_eq!(first_link_page.total, 3);
    assert_eq!(
        ids(&first_link_page.items, |item| item.id.as_str()),
        vec![fixture_uuid(9503), fixture_uuid(9502)],
        "apps.resourceLinks.list is newest-first, not env_key-sorted"
    );
    let second_link_page = repository
        .list_app_resource_links(link_command(2))
        .await
        .expect("list resource links page 2");
    assert_eq!(
        ids(&second_link_page.items, |item| item.id.as_str()),
        vec![fixture_uuid(9501)],
        "offset page 2 continues the resource-link order without repeating a row"
    );

    // -- platformTargets.list (all-items list) -------------------------------
    seed_platform_target(&pool, 9601, app_id, "legacy-target", "2026-01-01T00:00:00Z").await;
    seed_platform_target(&pool, 9602, app_id, "new-target", "2026-01-02T00:00:00Z").await;
    let targets = repository
        .list_platform_targets(TENANT_ID, &base_app)
        .await
        .expect("list platform targets");
    assert_eq!(
        ids(&targets.items, |item| item.id.as_str()),
        vec![fixture_uuid(9602), fixture_uuid(9601)],
        "platformTargets.list is newest-first"
    );

    // -- sourceRepositories.list (all-items list) ----------------------------
    seed_source_repository(&pool, 9701, app_id, "2026-01-01T00:00:00Z").await;
    seed_source_repository(&pool, 9702, app_id, "2026-01-02T00:00:00Z").await;
    let repositories = repository
        .list_source_repositories(TENANT_ID, &base_app)
        .await
        .expect("list source repositories");
    assert_eq!(
        ids(&repositories.items, |item| item.id.as_str()),
        vec![fixture_uuid(9702), fixture_uuid(9701)],
        "sourceRepositories.list is newest-first"
    );

    // -- channels.list (all-items list) --------------------------------------
    seed_channel(&pool, 9801, app_id, 9601, "stable", "2026-01-01T00:00:00Z").await;
    seed_channel(&pool, 9802, app_id, 9601, "beta", "2026-01-02T00:00:00Z").await;
    let channels = repository
        .list_channels(TENANT_ID, &base_app)
        .await
        .expect("list channels");
    assert_eq!(
        ids(&channels.items, |item| item.id.as_str()),
        vec![fixture_uuid(9802), fixture_uuid(9801)],
        "channels.list is newest-first"
    );

    // -- appDatabaseProfiles.list (uses created_at, not updated_at) ----------
    seed_database_profile(
        &pool,
        9901,
        app_id,
        "older-created-newer-edited",
        "2026-01-01T00:00:00Z",
        "2026-01-05T00:00:00Z",
    )
    .await;
    seed_database_profile(
        &pool,
        9902,
        app_id,
        "newer-created-older-edited",
        "2026-01-02T00:00:00Z",
        "2026-01-01T00:00:00Z",
    )
    .await;
    let profiles = repository
        .list_app_database_profiles(TENANT_ID, &base_app, 1, 20)
        .await
        .expect("list database profiles");
    assert_eq!(
        ids(&profiles.items, |item| item.id.as_str()),
        vec![fixture_uuid(9902), fixture_uuid(9901)],
        "appDatabaseProfiles.list defaults to created_at DESC, not updated_at DESC"
    );
}
