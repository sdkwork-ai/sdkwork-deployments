//! Host-owned anonymous file reader. This endpoint never shares the operator
//! router or its authentication middleware, and never echoes stored content on
//! an error.
use axum::{
    body::Body,
    extract::{Path, State},
    http::{header, HeaderValue, Request, StatusCode},
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::any,
    Router,
};
use sdkwork_deploy_contract::{DeployServiceError, DeployServiceResult};
use sdkwork_intelligence_deploy_service::{
    normalize_public_host, verification_file_name, PublicVerificationRepositoryPort,
    PublishedVerificationFile, MAX_PUBLIC_FILE_BYTES,
};
use std::{sync::Arc, time::Instant};

pub fn router<R>(repository: Arc<R>) -> Router
where
    R: PublicVerificationRepositoryPort + Send + Sync + 'static,
{
    Router::new()
        .route(
            "/app/v3/api/domain_verification_files/{file_name}",
            any(get_or_head::<R>),
        )
        .route("/app/v3/api/domain_verification_files", any(not_found))
        .method_not_allowed_fallback(method_not_allowed)
        .layer(middleware::from_fn(public_file_headers))
        .with_state(repository)
}

async fn public_file_headers(request: Request<Body>, next: Next) -> Response {
    let mut response = next.run(request).await;
    response
        .headers_mut()
        .insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    response.headers_mut().insert(
        header::X_CONTENT_TYPE_OPTIONS,
        HeaderValue::from_static("nosniff"),
    );
    response
}

async fn not_found() -> Response {
    StatusCode::NOT_FOUND.into_response()
}

async fn method_not_allowed() -> Response {
    let mut response = StatusCode::METHOD_NOT_ALLOWED.into_response();
    response
        .headers_mut()
        .insert(header::ALLOW, HeaderValue::from_static("GET, HEAD"));
    response
}

async fn head<R>(
    State(repository): State<Arc<R>>,
    Path(file_name): Path<String>,
    headers: axum::http::HeaderMap,
) -> Response
where
    R: PublicVerificationRepositoryPort + Send + Sync + 'static,
{
    let response = read(State(repository), Path(file_name), headers).await;
    let (parts, _) = response.into_parts();
    Response::from_parts(parts, Body::empty())
}

async fn get_or_head<R>(
    method: axum::http::Method,
    state: State<Arc<R>>,
    path: Path<String>,
    headers: axum::http::HeaderMap,
) -> Response
where
    R: PublicVerificationRepositoryPort + Send + Sync + 'static,
{
    if method == axum::http::Method::GET {
        return read(state, path, headers).await;
    }
    if method == axum::http::Method::HEAD {
        return head(state, path, headers).await;
    }
    method_not_allowed().await
}

async fn read<R>(
    State(repository): State<Arc<R>>,
    Path(file_name): Path<String>,
    headers: axum::http::HeaderMap,
) -> Response
where
    R: PublicVerificationRepositoryPort + Send + Sync + 'static,
{
    let started = Instant::now();
    let host = headers
        .get(header::HOST)
        .and_then(|value| value.to_str().ok());
    let Some(host) = host else {
        return not_found().await;
    };
    let result = tokio::time::timeout(
        std::time::Duration::from_secs(2),
        load_published_file(repository.as_ref(), host, &file_name),
    )
    .await;
    let mut response = match result {
        Ok(Ok(Some(record))) => {
            let mut response = Response::new(Body::from(record.content));
            response.headers_mut().insert(
                header::CONTENT_TYPE,
                HeaderValue::from_static("application/x-sdkwork-verification-token; charset=utf-8"),
            );
            response
        }
        Ok(Ok(None)) => StatusCode::NOT_FOUND.into_response(),
        Ok(Err(DeployServiceError::Validation(_))) => StatusCode::NOT_FOUND.into_response(),
        Ok(Err(error)) => {
            tracing::warn!(operation = "public-verification-read", error = %error, "verification read failed");
            StatusCode::SERVICE_UNAVAILABLE.into_response()
        }
        Err(_) => StatusCode::GATEWAY_TIMEOUT.into_response(),
    };
    response.headers_mut().insert(
        "x-sdkwork-publication",
        HeaderValue::from_static("verification"),
    );
    tracing::debug!(
        publication_action = "read",
        elapsed_ms = started.elapsed().as_millis(),
        status = response.status().as_u16(),
        "verification publication read completed"
    );
    response
}

async fn load_published_file<R: PublicVerificationRepositoryPort + ?Sized>(
    repository: &R,
    host: &str,
    file_name: &str,
) -> DeployServiceResult<Option<PublishedVerificationFile>> {
    let Some(host) = normalize_public_host(host) else {
        return Ok(None);
    };
    let Some(file_name) = verification_file_name(file_name) else {
        return Ok(None);
    };
    let files = match repository.lookup_publication(&host).await {
        Ok(files) => files,
        Err(DeployServiceError::NotFound(_)) => return Ok(None),
        Err(error) => return Err(error),
    };
    // Multiple legacy rows must not make the first published filename
    // ambiguous. The only valid result has a single revision for this path.
    let mut matches = files.into_iter().filter(|(name, _)| name == file_name);
    let Some((_, content)) = matches.next() else {
        return Ok(None);
    };
    if matches.next().is_some() {
        return Err(DeployServiceError::conflict(
            "multiple verification file revisions exist for this hostname",
        ));
    }
    if content.is_empty() || content.len() > MAX_PUBLIC_FILE_BYTES {
        return Err(DeployServiceError::validation(
            "verification file has an invalid public length",
        ));
    }
    Ok(Some(PublishedVerificationFile { content }))
}

#[cfg(test)]
mod tests {
    use super::router;
    use axum::{
        body::{to_bytes, Body},
        http::{Request, StatusCode},
    };
    use sdkwork_database_id::SnowflakeIdGenerator;
    use sdkwork_deploy_contract::{
        CreateDomainVerificationFileRequest, DeployAppApi as _, DeployAppRequestContext,
        DeployServiceError, DeployServiceResult, PERM_MANAGE_ALL_OWNERSHIP,
    };
    use sdkwork_intelligence_deploy_repository_sqlx::DeployRepository;
    use sdkwork_intelligence_deploy_service::DeployService;
    use sdkwork_intelligence_deploy_service::PublicVerificationRepositoryPort;
    use std::sync::Arc;
    use tower::ServiceExt;

    #[tokio::test]
    #[ignore = "requires a domain fixture database prepared by test_verify_publication"]
    async fn persisted_exact_host_proof_keeps_anonymous_reader_and_scope_boundaries() {
        let url = std::env::var("SDKWORK_VERIFICATION_TEST_POSTGRES_URL")
            .expect("run the migration fixture before the anonymous-reader assertion");
        let pool = sqlx::PgPool::connect(&url).await.expect("fixture pool");
        let repository = Arc::new(DeployRepository::new(
            pool.clone(),
            SnowflakeIdGenerator::new(4).expect("ids"),
            [11; 32],
        ));
        let ports: Arc<dyn sdkwork_intelligence_deploy_service::DeployRepositoryPort> =
            repository.clone();
        let service = DeployService::new(
            ports,
            Arc::new(sdkwork_deploy_drive_port::MemoryDeployDrivePort),
        );
        let context = DeployAppRequestContext {
            tenant_id: 71,
            actor_id: Some(81),
            permissions: vec![PERM_MANAGE_ALL_OWNERSHIP.into()],
            ..Default::default()
        };
        let zone: String =
            sqlx::query_scalar("SELECT uuid FROM deploy_dns_zone ORDER BY id LIMIT 1")
                .fetch_one(&pool)
                .await
                .expect("prepared zone");
        let file_name = "MP_verify_abcdef.txt";
        let uploaded = service
            .create_domain_zone_verification_file(
                &context,
                &zone,
                &CreateDomainVerificationFileRequest {
                    platform: "WECHAT_OFFICIAL_ACCOUNT".into(),
                    file_name: file_name.into(),
                    content: "abcdef-new".into(),
                    hostname_id: None,
                    hostname: Some("www.api.example.com".into()),
                },
            )
            .await
            .expect("DNS-only upload");
        assert_eq!(uploaded.hostname_id, None);
        let app = router(repository.clone());
        let read = |host: &'static str| {
            app.clone().oneshot(
                Request::get(format!("/app/v3/api/domain_verification_files/{file_name}"))
                    .header("Host", host)
                    .header("Authorization", "ignored")
                    .body(Body::empty())
                    .unwrap(),
            )
        };
        assert_eq!(
            read("www.api.example.com")
                .await
                .expect("anonymous read")
                .status(),
            StatusCode::NOT_FOUND,
            "a DNS-only row without its TXT proof is not public"
        );
        sqlx::query("INSERT INTO deploy_domain_dns_record (id,uuid,tenant_id,organization_id,zone_id,record_type,record_name,record_value,ttl_seconds,dns_provider,provider_account_id,record_status) SELECT $1,$2,71,0,id,'TXT',$3,'sdkwork-verification=MP_verify_abcdef.txt',600,'manual','verification-fixture','ENABLED' FROM deploy_dns_zone WHERE uuid=$4")
            .bind(391614512567900001_i64).bind("00000000-0000-0000-0000-000000000951")
            .bind("_sdkwork-domain-proof.MP_verify_abcdef.txt.www.api.example.com").bind(&zone)
            .execute(&pool).await.expect("scratch TXT proof");
        let response = read("www.api.example.com")
            .await
            .expect("anonymous proof read");
        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(
            response.headers()["content-type"],
            "application/x-sdkwork-verification-token; charset=utf-8"
        );
        assert_eq!(response.headers()["cache-control"], "no-store");
        assert_eq!(
            &to_bytes(response.into_body(), 4097).await.unwrap()[..],
            b"abcdef-new"
        );
        for host in [
            "example.com",
            "other.api.example.com",
            "www.api.example.com:444",
        ] {
            assert_eq!(
                read(host).await.expect("wrong host").status(),
                StatusCode::NOT_FOUND
            );
        }
        let reply = app
            .clone()
            .oneshot(
                Request::post(format!("/app/v3/api/domain_verification_files/{file_name}"))
                    .header("Host", "www.api.example.com")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .expect("read verb check");
        assert_eq!(reply.status(), StatusCode::METHOD_NOT_ALLOWED);
        // Fixture setup and this regression run against only the supplied schema.
        let _ = PublicVerificationRepositoryPort::lookup_publication(
            &*repository,
            "www.api.example.com",
        )
        .await;
        pool.close().await;
    }

    #[tokio::test]
    async fn duplicate_revisions_never_serve_an_arbitrary_body() {
        struct Duplicate;
        impl PublicVerificationRepositoryPort for Duplicate {
            async fn lookup_publication(
                &self,
                _: &str,
            ) -> DeployServiceResult<Vec<(String, String)>> {
                Ok(vec![
                    ("MP_verify_tok.txt".into(), "one".into()),
                    ("MP_verify_tok.txt".into(), "two".into()),
                ])
            }
        }
        let mut response = router(Arc::new(Duplicate))
            .oneshot(
                Request::get("/app/v3/api/domain_verification_files/MP_verify_tok.txt")
                    .header("host", "www.example.com")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
        assert_eq!(
            &to_bytes(response.into_body(), 1024).await.unwrap()[..],
            b""
        );
    }

    struct Stub;
    impl PublicVerificationRepositoryPort for Stub {
        async fn lookup_publication(
            &self,
            host: &str,
        ) -> DeployServiceResult<Vec<(String, String)>> {
            Ok(if host == "mp.example.com" {
                vec![("MP_verify_tok.txt".into(), "MP_token=\r\n\t".into())]
            } else {
                Vec::new()
            })
        }
    }
    #[tokio::test]
    async fn exact_host_raw_file_and_minimal_http_surface() {
        let app = router(Arc::new(Stub));
        let mut get = Request::get("/app/v3/api/domain_verification_files/MP_verify_tok.txt")
            .header("host", "mp.example.com");
        get = get
            .header("x-forwarded-host", "evil.example.com")
            .header("authorization", "must not be used");
        let response = app
            .clone()
            .oneshot(get.body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(
            response.headers()["content-type"],
            "application/x-sdkwork-verification-token; charset=utf-8"
        );
        assert_eq!(
            &to_bytes(response.into_body(), 8192).await.unwrap()[..],
            b"MP_token=\r\n\t"
        );
        for (uri, method) in [
            (
                "/app/v3/api/domain_verification_files/MP_verify_tok.txt",
                "POST",
            ),
            (
                "/app/v3/api/domain_verification_files/MP_verify_tok.txt",
                "PUT",
            ),
            ("/app/v3/api/domain_verification_files", "GET"),
            (
                "/app/v3/api/domain_verification_files/MP_verify_tok.txt",
                "GET",
            ),
        ] {
            let request = Request::builder()
                .method(method)
                .uri(uri)
                .header("host", "other.example.com")
                .body(Body::empty())
                .unwrap();
            let response = app.clone().oneshot(request).await.unwrap();
            assert!(response.status().is_client_error(), "{method} {uri}");
        }
        let request = Request::get("/app/v3/api/domain_verification_files/MP_verify_tok.txt")
            .header("host", "mp.example.com")
            .body(Body::empty())
            .unwrap();
        let response = app.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(
            &to_bytes(response.into_body(), 8192).await.unwrap()[..],
            b"MP_token=\r\n\t"
        );
        let head = Request::head("/app/v3/api/domain_verification_files/MP_verify_tok.txt")
            .header("host", "mp.example.com")
            .body(Body::empty())
            .unwrap();
        let response = app.clone().oneshot(head).await.unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        assert!(to_bytes(response.into_body(), 8192)
            .await
            .unwrap()
            .is_empty());
        let req = Request::get("/app/v3/api/domain_verification_files/MP_verify_tok.txt")
            .header("host", "mp.example.com:443")
            .body(Body::empty())
            .unwrap();
        assert_eq!(
            app.clone().oneshot(req).await.unwrap().status(),
            StatusCode::NOT_FOUND
        );
    }
    struct Failing(bool);
    impl PublicVerificationRepositoryPort for Failing {
        async fn lookup_publication(&self, _: &str) -> DeployServiceResult<Vec<(String, String)>> {
            if self.0 {
                Err(DeployServiceError::Internal("database unavailable".into()))
            } else {
                Ok(vec![(
                    "MP_verify_tok.txt".into(),
                    "not the right host".into(),
                )])
            }
        }
    }
    #[tokio::test]
    async fn upstream_failure_does_not_turn_into_not_found() {
        let req = Request::get("/app/v3/api/domain_verification_files/MP_verify_tok.txt")
            .header("host", "mp.example.com")
            .body(Body::empty())
            .unwrap();
        let response = router(Arc::new(Failing(true))).oneshot(req).await.unwrap();
        assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
    }
}
