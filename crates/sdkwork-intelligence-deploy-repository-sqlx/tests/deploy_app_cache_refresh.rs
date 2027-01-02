//! DB-authoritative status is re-read by the gateway after a writer commits;
//! the lifecycle writer commits a refresh while updating and never opts out.

mod common;

use sdkwork_deploy_contract::{AppStatus, UpdateAppRequest};
use sdkwork_intelligence_deploy_service::DeployRepositoryPort;
use std::time::Duration;

#[tokio::test]
#[ignore = "requires SDKWORK_DATABASE_TEST_POSTGRES_URL"]
async fn committed_status_and_metadata_updates_emit_refresh_and_rollback_emits_nothing() {
    let (repository, reader_pool) =
        common::migrated_repository_with_pool("deploy app cache refresh test").await;
    let app = repository
        .create_app(
            7,
            Some(9),
            Some(11),
            None,
            &sdkwork_deploy_contract::CreateAppRequest {
                name: "gateway refresh test".into(),
                slug: Some("gateway-refresh-test".into()),
                app_kind: sdkwork_deploy_contract::AppKind::ApiService,
                app_type: Some(2),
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
        .expect("create isolated deploy application");
    // Observe app changes from a second connection, as another gateway replica would.
    sqlx::query("LISTEN sdkwork_deploy_app_changed")
        .execute(&reader_pool)
        .await
        .expect("listen");
    let mut listener = sqlx::postgres::PgListener::connect_with(&reader_pool)
        .await
        .expect("refresh listener");
    listener
        .listen("sdkwork_deploy_app_changed")
        .await
        .expect("subscribe to committed refresh");
    assert!(
        repository
            .gateway_admission_snapshot("7", &app.id)
            .await
            .unwrap()
            .is_none(),
        "draft and unactivated app is not admitted"
    );
    for status in [AppStatus::Active, AppStatus::Paused, AppStatus::Archived] {
        repository
            .update_app(
                7,
                Some(9),
                Some(11),
                &app.id,
                &UpdateAppRequest {
                    app_status: Some(status),
                    ..UpdateAppRequest::default()
                },
            )
            .await
            .expect("lifecycle status update");
        let notification = tokio::time::timeout(Duration::from_secs(3), listener.recv())
            .await
            .expect("refresh is delivered after commit")
            .expect("receive notification");
        let payload: serde_json::Value =
            serde_json::from_str(notification.payload()).expect("current schema change message");
        assert_eq!(payload["uuid"], app.id.as_str());
        let row = sqlx::query_as::<_, (String, i64)>(
            "SELECT app_status, version FROM deploy_app WHERE uuid = $1",
        )
        .bind(&app.id)
        .fetch_one(&reader_pool)
        .await
        .expect("published update is readable");
        assert_eq!(row.0, status.as_str());
        assert_eq!(
            row.1,
            payload["version"]
                .as_i64()
                .expect("current persisted version")
        );
        let projection = repository
            .gateway_admission_snapshot("7", &app.id)
            .await
            .unwrap()
            .unwrap();
        assert_eq!(
            projection,
            (status.as_str().to_owned(), app.id.clone(), row.1)
        );
    }
    repository
        .update_app(
            7,
            Some(9),
            Some(11),
            &app.id,
            &UpdateAppRequest {
                name: Some("renamed with live gateways".into()),
                ..UpdateAppRequest::default()
            },
        )
        .await
        .expect("metadata mutation without status change");
    let metadata = tokio::time::timeout(Duration::from_secs(3), listener.recv())
        .await
        .expect("metadata update invalidates the same cached record")
        .expect("metadata notification");
    let metadata: serde_json::Value =
        serde_json::from_str(metadata.payload()).expect("typed payload");
    assert_eq!(metadata["uuid"], app.id.as_str());
    assert_eq!(
        repository
            .gateway_admission_snapshot("7", &app.id)
            .await
            .unwrap()
            .unwrap(),
        (
            "ARCHIVED".to_owned(),
            app.id.clone(),
            metadata["version"].as_i64().unwrap()
        )
    );

    let mut transaction = repository.pool().begin().await.expect("transaction");
    sqlx::query("UPDATE deploy_app SET app_status = 'PAUSED' WHERE uuid = $1")
        .bind(&app.id)
        .execute(&mut *transaction)
        .await
        .expect("uncommitted state");
    sqlx::query("SELECT pg_notify('sdkwork_deploy_app_changed', '{}')")
        .execute(&mut *transaction)
        .await
        .expect("transaction-local notification");
    transaction.rollback().await.expect("rolled back");
    assert!(
        tokio::time::timeout(Duration::from_millis(200), listener.recv())
            .await
            .is_err(),
        "rolled-back notification must not be delivered"
    );
    let (status,): (String,) = sqlx::query_as("SELECT app_status FROM deploy_app WHERE uuid = $1")
        .bind(&app.id)
        .fetch_one(&reader_pool)
        .await
        .expect("committed state unchanged");
    assert_eq!(status, "ARCHIVED");
}
