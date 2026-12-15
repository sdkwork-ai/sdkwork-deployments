//! `deploy_app.runtime_config` persistence.
//!
//! `AppsRuntimeConfig` carries the application's public runtime document
//! (name, icons, brand colors, ICP/public-security filing information, SEO
//! metadata). `CreateAppRequest.runtime_config` and
//! `UpdateAppRequest.runtime_config` were accepted by the DTO but never bound
//! into the `deploy_app` INSERT/UPDATE, so every runtime configuration write
//! was silently dropped and a freshly created app always answered `{}`.
//!
//! These tests pin the persistence contract:
//! 1. `apps.create` stores the supplied runtime document and echoes it back;
//! 2. `apps.update` replaces it when present;
//! 3. an update without `runtimeConfig` leaves the stored document alone;
//! 4. a non-object runtime document is rejected before reaching the column.
//!
//! Requires `SDKWORK_DATABASE_TEST_POSTGRES_URL`; ignored by default like the
//! other PostgreSQL integration tests in this crate.

mod common;

use sdkwork_deploy_contract::{AppKind, CreateAppRequest, UpdateAppRequest};
use sdkwork_intelligence_deploy_service::DeployRepositoryPort;
use serde_json::json;

const TENANT_ID: i64 = 7;
const ACTOR_ID: i64 = 11;

fn branding_runtime_config() -> serde_json::Value {
    json!({
        "branding": {
            "siteName": "Acme Router",
            "shortName": "Acme",
            "logo": {
                "kind": "image",
                "source": "external_url",
                "publicUrl": "https://cdn.example.test/acme-logo.png"
            },
            "icon": {
                "kind": "image",
                "source": "external_url",
                "publicUrl": "https://cdn.example.test/acme-icon.png"
            },
            "brandColor": "#0f172a",
            "accentColor": "#e9583f",
            "icpRecordNumber": "京ICP备00000000号-1",
            "icpRecordUrl": "https://beian.miit.gov.cn/",
            "policeRecordNumber": "京公网安备 11000000000000号",
            "policeRecordUrl": "https://beian.mps.gov.cn/"
        }
    })
}

#[tokio::test]
#[ignore = "requires SDKWORK_DATABASE_TEST_POSTGRES_URL"]
async fn create_and_update_persist_the_app_runtime_config() {
    let (repository, _pool) =
        common::migrated_repository_with_pool("sdkwork-deploy-app-runtime-config-test").await;
    let runtime_config = branding_runtime_config();

    let created = repository
        .create_app(
            TENANT_ID,
            Some(0),
            Some(ACTOR_ID),
            None,
            &CreateAppRequest {
                name: "Runtime App".to_string(),
                slug: None,
                app_kind: AppKind::PcWeb,
                app_type: None,
                runtime_config: Some(runtime_config.clone()),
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
        .expect("create app with a runtime config");

    assert_eq!(
        created.runtime_config.as_ref(),
        Some(&runtime_config),
        "apps.create must persist and echo the supplied runtime document",
    );

    let replacement = json!({
        "branding": {
            "siteName": "Acme Cloud Router",
            "icpRecordNumber": "京ICP备00000001号-1"
        }
    });
    let replacement_patch: UpdateAppRequest = serde_json::from_value(json!({
        "runtimeConfig": replacement.clone()
    }))
    .expect("runtime config patch parses");
    let updated = repository
        .update_app(
            TENANT_ID,
            Some(ACTOR_ID),
            Some(0),
            &created.id,
            &replacement_patch,
        )
        .await
        .expect("update the app runtime config");
    assert_eq!(
        updated.runtime_config.as_ref(),
        Some(&replacement),
        "apps.update with runtimeConfig replaces the stored document",
    );

    let rename_patch: UpdateAppRequest =
        serde_json::from_value(json!({ "name": "Renamed Runtime App" })).expect("rename parses");
    let renamed = repository
        .update_app(
            TENANT_ID,
            Some(ACTOR_ID),
            Some(0),
            &created.id,
            &rename_patch,
        )
        .await
        .expect("rename the app without touching its runtime config");
    assert_eq!(renamed.name, "Renamed Runtime App");
    assert_eq!(
        renamed.runtime_config.as_ref(),
        Some(&replacement),
        "an update that omits runtimeConfig must leave the stored document untouched",
    );
}

#[tokio::test]
#[ignore = "requires SDKWORK_DATABASE_TEST_POSTGRES_URL"]
async fn create_rejects_a_non_object_runtime_config() {
    let (repository, _pool) =
        common::migrated_repository_with_pool("sdkwork-deploy-app-runtime-config-invalid-test")
            .await;

    let result = repository
        .create_app(
            TENANT_ID,
            Some(0),
            Some(ACTOR_ID),
            None,
            &CreateAppRequest {
                name: "Invalid Runtime App".to_string(),
                slug: None,
                app_kind: AppKind::PcWeb,
                app_type: None,
                runtime_config: Some(json!(["not", "an", "object"])),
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
        .await;

    assert!(
        result.is_err(),
        "a scalar/array runtimeConfig must be rejected before it reaches the JSONB column",
    );
}
