//! 域名归属校验文件：登记、归一化、自检。
//!
//! 各平台都要求在域名根路径可公开取回一个自己签发的文件，然后凭这份文件确认
//! 操作员确实控制该域名：
//!
//! | 平台 | 文件 | 典型来源 |
//! | --- | --- | --- |
//! | 微信公众号 | `MP_verify_<token>.txt` | JS 接口安全域名 / 网页授权域名 / 业务域名 |
//! | 微信小程序 | `MP_verify_<token>.txt` | 小程序业务域名 |
//! | 支付宝小程序 | `<token>.txt` | 小程序域名白名单 |
//! | 抖音小程序 | `<token>.txt` | 小程序服务器域名 |
//! | Google Search Console | `google<token>.html` | HTML 文件验证 |
//! | Apple | `apple-developer-domain-association.txt` | Associated Domains |
//!
//! 它们的机制相同，只有文件形态不同，所以这里是一个通用能力而不是"微信专用
//! 上传口"：一个 Zone 可以同时登记多份，边缘按 `<hostname>/<fileName>` 精确
//! 应答。
//!
//! # 存储即承诺
//!
//! 内容按上传原文逐字节存储、逐字节返回——平台按精确内容比对，任何改写（去尾
//! 换行、编码归一）都会把一次本可通过的验证变成"内容不匹配"。唯一的归一化是
//! 输入校验：文件名限定为单段 ASCII 且以 `.txt` / `.html` / `.xml` 结尾，内容
//! 拒绝控制字符但不改动任何字节。
//!
//! # 自检从不抛错
//!
//! 探查端口把传输错误折叠进结果而不是作为异常抛出：操作员要的是"为什么现在还
//! 不能去平台点验证"的一句话，不是一次 500。

use async_trait::async_trait;
use chrono::Utc;
use sdkwork_deploy_contract::{
    CreateDomainVerificationFileRequest, DeployServiceError, DeployServiceResult,
    DomainVerificationFileCheckResponse, DomainVerificationFilePage,
    DomainVerificationFileResponse,
};

/// 平台封闭集合的唯一来源见 [`sdkwork_deploy_contract::verification_file_catalog`]。
///
/// 本模块不再自带一份列表：DDL 的 `chk_deploy_dns_zone_verification_file_platform`、
/// 契约里 `DomainVerificationFileResponse.platform` 的枚举、边缘的 `Content-Type`
/// 表、以及三个控制台的选择项都由那份 catalog 推导，`verification_file_platform_parity`
/// 把它们钉在一起。
pub fn verification_platforms() -> Vec<&'static str> {
    sdkwork_deploy_contract::verification_platform_codes().collect()
}

/// 文件名上限（含扩展名）。平台签发的名字远短于此；上限只为封住滥用。
pub const VERIFICATION_FILE_NAME_MAX: usize = 128;

/// 文件内容上限（字节）。微信/支付宝的校验文件是一个短 token，Google 的
/// HTML 文件与 Apple 的关联文件也只有几行；4096 字节覆盖任何已知形态，并与
/// 边缘服务端的响应体上限一致。
pub const VERIFICATION_FILE_CONTENT_MAX: usize = 4096;

/// 校验文件实际使用的扩展名（单一来源在 contract 的 catalog 里）。
///
/// 边缘按扩展名推断 `Content-Type`，所以这份列表同时是"哪些文件能被应答"的定义。
pub use sdkwork_deploy_contract::VERIFICATION_FILE_EXTENSIONS;

/// 一个 Zone 最多登记多少份校验文件。
///
/// 边缘把命中主机名的整组文件缓存在进程内，所以这份上限首先是内存保护：平台
/// 数量有界（七种），同一平台换发的新旧文件也只有两份，32 足够任何真实用法，
/// 而它能挡住"用一个 zone 塞满边缘缓存"的租户。
pub const MAX_VERIFICATION_FILES_PER_ZONE: usize = 32;

/// 自检外呼的一次结果。"从不失败"：传输错误进 `error`，让调用方拿到的永远
/// 是一个可呈报的 outcome，而不是一个需要再分类的异常。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VerificationProbeOutcome {
    pub status_code: Option<i32>,
    pub body: Option<Vec<u8>>,
    pub error: Option<String>,
}

/// 按平台爬虫的视角取回一个 URL 的响应原文。
#[async_trait]
pub trait VerificationFileProbePort: Send + Sync {
    /// GET `url`，有界超时与响应体上限，返回状态码与响应原文。
    async fn fetch_bytes(&self, url: &str) -> VerificationProbeOutcome;
}

/// 未配置探查端口的兜底实现：自检回答"探测端未配置"而不是误报不可达——
/// 两者给操作员的修复动作完全不同。
pub struct UnconfiguredVerificationFileProbe;

#[async_trait]
impl VerificationFileProbePort for UnconfiguredVerificationFileProbe {
    async fn fetch_bytes(&self, _url: &str) -> VerificationProbeOutcome {
        VerificationProbeOutcome {
            status_code: None,
            body: None,
            error: Some("verification probe is not configured for this deployment".to_owned()),
        }
    }
}

/// 一份校验文件在 sdkwork-drive 里的落点。
///
/// 行内仍保留 `content` 作为边缘的即时副本（迁移期与 Drive 不可用时的回退），
/// 这份引用是"字节已经被 Drive 持久化"的证据：节点、空间、摘要、长度与
/// `Content-Type`。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VerificationFileDriveRef {
    pub node_id: String,
    pub space_id: Option<String>,
    pub content_sha256: String,
    pub content_bytes: i64,
    pub content_type: String,
}

/// 一份已登记的校验文件，按仓储层交回的形态。
#[derive(Clone, Debug)]
pub struct VerificationFileRecord {
    /// 文件自身的 uuid：删除与自检都按它寻址，文件名可以被同一 Zone 的新文件
    /// 复用。
    pub id: String,
    pub hostname_id: Option<String>,
    pub platform: String,
    pub file_name: String,
    pub content: String,
    /// `None` 表示该行在 Drive 存储上线前登记（或写入 Drive 失败时的退让），
    /// 内容只存在于 `content` 列。
    pub drive: Option<VerificationFileDriveRef>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Clone, Debug)]
pub struct VerificationCheckTarget {
    pub apex_hostname: String,
    pub publication_hostname: String,
    pub txt_record_name: Option<String>,
    pub txt_record_value: Option<String>,
    pub txt_expires_at: Option<String>,
}

fn normalize_platform(value: &str) -> DeployServiceResult<String> {
    let value = value.trim().to_ascii_uppercase();
    if sdkwork_deploy_contract::verification_platform(&value).is_none() {
        return Err(DeployServiceError::validation(format!(
            "platform must be one of {}",
            verification_platforms().join(", ")
        )));
    }
    Ok(value)
}

/// 平台签发的文件形态是固定的：微信只会来取 `*.txt`，Google 只会来取
/// `*.html`。接受别的扩展名等于登记一份平台永远不会请求的文件，操作员看到
/// "已上传"却在平台侧永远验证不过——所以按 catalog 的规则直接拒绝。
fn require_platform_extension(platform: &str, file_name: &str) -> DeployServiceResult<()> {
    let extension = file_name
        .rsplit_once('.')
        .map(|(_, extension)| extension)
        .unwrap_or("");
    if sdkwork_deploy_contract::platform_accepts_extension(platform, extension) {
        return Ok(());
    }
    let spec = sdkwork_deploy_contract::verification_platform(platform);
    Err(DeployServiceError::validation(format!(
        "{platform} verification files are {}; {file_name} would never be fetched",
        spec.map(|spec| spec.file_name_hint).unwrap_or("<unknown>")
    )))
}

/// 接受 `<名称>.<txt|html|xml>` 的单段 ASCII 文件名。
fn normalize_file_name(value: &str) -> DeployServiceResult<String> {
    let value = value.trim();
    if value.is_empty() || value.len() > VERIFICATION_FILE_NAME_MAX {
        return Err(DeployServiceError::validation(
            "fileName must contain 1 to 128 characters",
        ));
    }
    // 扩展名之前的名称必须存在并以字母数字开头：裸 ".txt" 意味着名为空，
    // 任何平台都不签发这样的文件，而它能绕过"以字母数字开头"的名称校验。
    let (stem, extension) = match value.rsplit_once('.') {
        Some(parts) => parts,
        None => ("", ""),
    };
    let valid_extension = VERIFICATION_FILE_EXTENSIONS
        .iter()
        .any(|allowed| *allowed == extension);
    let valid = !stem.is_empty()
        && stem
            .chars()
            .next()
            .is_some_and(|c| c.is_ascii_alphanumeric())
        && value
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'))
        && valid_extension;
    if !valid {
        return Err(DeployServiceError::validation(
            "fileName must use ASCII letters, digits, dots, hyphens or underscores and end with .txt, .html or .xml",
        ));
    }
    Ok(value.to_owned())
}

fn normalize_content(value: &str) -> DeployServiceResult<String> {
    if value.is_empty() || value.len() > VERIFICATION_FILE_CONTENT_MAX {
        return Err(DeployServiceError::validation(
            "content must contain 1 to 4096 bytes",
        ));
    }
    // 控制字符（换行/回车/制表除外）会在响应体里产生不可预期字节；直接
    // 拒绝而不是悄悄剥离，剥离本身就是对"逐字节比对"承诺的破坏。
    if value
        .chars()
        .any(|c| c.is_control() && !matches!(c, '\n' | '\r' | '\t'))
    {
        return Err(DeployServiceError::validation(
            "content must not contain control characters",
        ));
    }
    Ok(value.to_owned())
}

fn to_response(
    zone_id: &str,
    hostname: String,
    record: VerificationFileRecord,
) -> DomainVerificationFileResponse {
    DomainVerificationFileResponse {
        id: record.id,
        zone_id: zone_id.to_owned(),
        hostname,
        hostname_id: record.hostname_id,
        platform: record.platform,
        file_name: record.file_name,
        content: record.content,
        created_at: record.created_at,
        updated_at: record.updated_at,
    }
}

/// Refuses a *new* file name once the zone holds
/// [`MAX_VERIFICATION_FILES_PER_ZONE`]; replacing an existing name is always
/// allowed, because a platform reissuing its file must not be blocked by the cap.
pub(crate) fn ensure_verification_file_capacity(
    existing_file_names: &[String],
    file_name: &str,
) -> DeployServiceResult<()> {
    if existing_file_names.len() >= MAX_VERIFICATION_FILES_PER_ZONE
        && !existing_file_names.iter().any(|name| name == file_name)
    {
        return Err(DeployServiceError::conflict(format!(
            "a zone may publish at most {MAX_VERIFICATION_FILES_PER_ZONE} verification files; \
             delete one before adding another"
        )));
    }
    Ok(())
}

impl crate::DeployService {
    /// Every verification file registered on the Zone, platform order first.
    pub(crate) async fn list_verification_files(
        &self,
        tenant_id: i64,
        owner: sdkwork_deploy_contract::OwnershipReach,
        zone_id: &str,
    ) -> DeployServiceResult<DomainVerificationFilePage> {
        let records = self
            .repository
            .list_dns_zone_verification_files(tenant_id, owner, zone_id)
            .await?;
        if records.is_empty() {
            return Ok(DomainVerificationFilePage {
                items: Vec::new(),
                total: 0,
                page: 1,
                page_size: 1,
            });
        }
        // Skip a retired host's row, not the other files in this zone.
        let mut items = Vec::with_capacity(records.len());
        for record in records {
            // Projection only: the target also enforces anonymous publication
            // gates. A deleted hostname may still have recoverable bytes and
            // must not make every sibling file unlistable, nor rebind to apex.
            match self
                .repository
                .retrieve_domain_verification_target(tenant_id, owner, zone_id, &record.id)
                .await
            {
                Ok(Some(target)) => {
                    items.push(to_response(zone_id, target.publication_hostname, record))
                }
                Ok(None) => {}
                Err(error)
                    if error.kind()
                        == sdkwork_deploy_contract::DeployServiceErrorKind::NotFound =>
                {
                    // The host is no longer active. Do not turn its retained
                    // TXT-derived bytes into an apex or DNS-only publication.
                    continue;
                }
                Err(error) => return Err(error),
            }
        }
        let total = items.len() as i64;
        let page_size = items.len().max(1) as i32;
        Ok(DomainVerificationFilePage {
            items,
            total,
            page: 1,
            page_size,
        })
    }

    /// Registers a verification file, or replaces the one with the same name.
    ///
    /// Replacement is whole on purpose: when a platform reissues its file, the
    /// old name *and* content stop being valid together, and keeping either
    /// leaves the edge answering something the platform no longer accepts.
    pub(crate) async fn create_verification_file(
        &self,
        tenant_id: i64,
        owner: sdkwork_deploy_contract::OwnershipReach,
        zone_id: &str,
        request: &CreateDomainVerificationFileRequest,
    ) -> DeployServiceResult<DomainVerificationFileResponse> {
        let platform = normalize_platform(&request.platform)?;
        let file_name = normalize_file_name(&request.file_name)?;
        require_platform_extension(&platform, &file_name)?;
        if matches!(
            platform.as_str(),
            "WECHAT_OFFICIAL_ACCOUNT" | "WECHAT_MINI_PROGRAM"
        ) {
            let valid = file_name
                .strip_prefix("MP_verify_")
                .and_then(|name| name.strip_suffix(".txt"))
                .is_some_and(|token| {
                    !token.is_empty()
                        && token.bytes().all(|byte| {
                            byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_'
                        })
                });
            if !valid {
                return Err(DeployServiceError::validation(
                    "WeChat verification files must use MP_verify_<token>.txt",
                ));
            }
        }
        let content = normalize_content(&request.content)?;
        let zone = self
            .repository
            .retrieve_domain_zone(tenant_id, owner, zone_id)
            .await?;
        let bound = self
            .repository
            .resolve_verification_file_hostname(
                tenant_id,
                owner,
                zone_id,
                request.hostname_id.as_deref(),
                request.hostname.as_deref(),
            )
            .await?;
        let bound = match bound {
            Some((id, hostname)) if id > 0 => Some((id, hostname)),
            Some((_, hostname)) => Some((-1, hostname)),
            None => None,
        };
        let publication_hostname = bound
            .as_ref()
            .map(|(_, hostname)| hostname.clone())
            .unwrap_or_else(|| zone.apex_hostname.clone());
        let existing: Vec<String> = self
            .repository
            .list_dns_zone_verification_files(tenant_id, owner, zone_id)
            .await?
            .into_iter()
            .map(|record| record.file_name)
            .collect();
        ensure_verification_file_capacity(&existing, &file_name)?;
        // The bytes go to sdkwork-drive when the host installed a store. The
        // inline copy is written either way: the edge serves from it today, and
        // a Drive outage must not turn a working verification file into a 500.
        let drive_ref = self
            .persist_verification_object(
                tenant_id,
                owner,
                zone_id,
                &zone.apex_hostname,
                &publication_hostname,
                &file_name,
                &content,
            )
            .await;
        let bound_subdomain = bound.as_ref().filter(|(id, _)| *id < 0);
        let record_result = match bound_subdomain {
            Some((_, hostname)) => {
                self.repository
                    .upsert_bound_verification_file(
                        tenant_id,
                        owner,
                        zone_id,
                        &platform,
                        &file_name,
                        &content,
                        drive_ref.as_ref(),
                        hostname.clone(),
                    )
                    .await
            }
            None => {
                self.repository
                    .upsert_dns_zone_verification_file(
                        tenant_id,
                        owner,
                        zone_id,
                        &platform,
                        &file_name,
                        &content,
                        drive_ref.as_ref(),
                        bound.as_ref().map(|(id, _)| *id),
                    )
                    .await
            }
        };
        if std::env::var_os("SDKWORK_DOMAIN_VERIFY_DIAGNOSTIC").is_some() {
            eprintln!("verification bindings={bound:?} returned={record_result:?}");
        }
        let record = record_result?;
        Ok(to_response(zone_id, publication_hostname, record))
    }

    async fn publish_verification_host_scope(
        &self,
        tenant_id: i64,
        owner: sdkwork_deploy_contract::OwnershipReach,
        apex: &str,
        publication: &str,
        file_name: &str,
    ) -> DeployServiceResult<()> {
        use sdkwork_webserver_acme_service::DnsRecordChange;
        let target = self
            .repository
            .list_domain_zone_dns_records(tenant_id, owner, apex, &Default::default(), 1, 200)
            .await?;
        let proof = format!("sdkwork-verification={file_name}");
        let (record_name, _) = self.published_host_scope(apex, publication, file_name);
        let relative = record_name
            .strip_suffix(&format!(".{apex}"))
            .unwrap_or(&record_name)
            .to_owned();
        let change = DnsRecordChange::new("TXT", &relative, &proof, Some(600), None, None)
            .map_err(|error| DeployServiceError::validation(error.to_string()))?;
        let previous = target.items.iter().any(|record| {
            record.record_type.eq_ignore_ascii_case("TXT")
                && record
                    .record_name
                    .eq_ignore_ascii_case(&format!("{relative}.{apex}"))
                && record
                    .record_value
                    .trim_matches('"')
                    .eq_ignore_ascii_case(&proof)
        });
        if previous {
            return Ok(());
        }
        let target = self
            .repository
            .domain_zone_dns_sync_target(tenant_id, owner, apex)
            .await?
            .ok_or_else(|| DeployServiceError::not_found("domain zone not found"))?;
        let resolved = self
            .certificate_dns01
            .resolve(crate::certificate_issuance::CertificateDns01Selector {
                tenant_id,
                certificate_provider_account_id: target.provider_account_id.as_deref(),
                hostname: apex,
            })
            .await?
            .ok_or_else(|| {
                DeployServiceError::validation(
                    "bind a DNS account before publishing this host scope",
                )
            })?;
        let stored = resolved
            .presenter
            .create_record(&resolved.zone_apex, &change)
            .await
            .map_err(crate::domain_dns_records::map_dns_sync_error)?;
        self.repository
            .insert_domain_zone_dns_record(
                tenant_id,
                owner,
                apex,
                &crate::repository::DomainDnsRecordUpsert {
                    record_name: crate::domain_dns_records::qualify_record_name(
                        &change.relative_owner,
                        &resolved.zone_apex,
                    ),
                    record_type: change.record_type,
                    record_value: stored.record_value,
                    ttl_seconds: stored
                        .ttl_seconds
                        .and_then(|value| i32::try_from(value).ok()),
                    priority: None,
                    record_line: change.record_line,
                    domain_id: None,
                    dns_provider: resolved
                        .presenter
                        .provider_kind()
                        .map(|kind| kind.as_str().to_owned())
                        .unwrap_or_else(|| "UNKNOWN".into()),
                    provider_account_id: resolved.provider_account_id.unwrap_or_else(|| {
                        crate::domain_dns_records::DEPLOYMENT_CONFIG_ACCOUNT.into()
                    }),
                    provider_record_ref: stored.provider_record_ref,
                    verification_status:
                        sdkwork_deploy_contract::dns_verification_status::UNVERIFIED.into(),
                    verification_message: Some(
                        "host scope created; public DNS lookup is still required".into(),
                    ),
                },
            )
            .await?;
        Ok(())
    }

    fn published_host_scope(
        &self,
        apex: &str,
        publication: &str,
        file_name: &str,
    ) -> (String, String) {
        (
            format!("_sdkwork-domain-proof.{file_name}.{publication}"),
            format!("sdkwork-verification={file_name}"),
        )
    }

    /// Writes the file to sdkwork-drive, answering the reference to record.
    ///
    /// Best-effort by design: a deployment that selected the split (HTTP) Drive
    /// facade, or whose Drive write fails, still registers a working file from
    /// its inline copy. The failure is logged rather than raised, because the
    /// operator's upload did succeed — only its durable home is missing, and the
    /// next re-upload retries it.
    async fn persist_verification_object(
        &self,
        tenant_id: i64,
        owner: sdkwork_deploy_contract::OwnershipReach,
        zone_id: &str,
        apex_hostname: &str,
        publication_hostname: &str,
        file_name: &str,
        content: &str,
    ) -> Option<VerificationFileDriveRef> {
        let store = self.verification_store.as_ref()?;
        let extension = file_name
            .rsplit_once('.')
            .map(|(_, extension)| extension)
            .unwrap_or("");
        let command = sdkwork_deploy_drive_port::StoreVerificationFileCommand {
            scope: sdkwork_deploy_drive_port::DeployDriveScope {
                tenant_id,
                operator: owner.actor_id().map(|actor_id| {
                    sdkwork_deploy_drive_port::DeployDriveActor::user(actor_id.to_string())
                }),
            },
            apex_hostname: apex_hostname.to_owned(),
            publication_hostname: publication_hostname.to_owned(),
            file_name: file_name.to_owned(),
            content_type: sdkwork_deploy_contract::content_type_for_extension(extension).to_owned(),
            content: content.to_owned(),
        };
        match store.store_verification_file(command).await {
            Ok(reference) => Some(VerificationFileDriveRef {
                node_id: reference.node_id,
                space_id: Some(reference.space_id),
                content_sha256: reference.content_sha256,
                content_bytes: reference.content_length,
                content_type: sdkwork_deploy_contract::content_type_for_extension(extension)
                    .to_owned(),
            }),
            Err(error) => {
                tracing::warn!(
                    zone_id,
                    file_name,
                    error = %format!("{error:?}"),
                    "storing the verification file in drive failed; the row keeps its inline copy"
                );
                None
            }
        }
    }

    pub(crate) async fn delete_verification_file(
        &self,
        tenant_id: i64,
        owner: sdkwork_deploy_contract::OwnershipReach,
        zone_id: &str,
        file_id: &str,
    ) -> DeployServiceResult<()> {
        let deleted = self
            .repository
            .delete_dns_zone_verification_file(tenant_id, owner, zone_id, file_id)
            .await?;
        if !deleted {
            return Err(DeployServiceError::not_found(
                "no verification file with this id is registered on the zone",
            ));
        }
        Ok(())
    }

    /// 自检：按平台爬虫的视角取回 `https://<publication>/<fileName>`（失败再试
    /// http），与保存内容逐字节比对。
    ///
    /// 只查询已绑定发布主机，不能回退到区域根域。https 命中即采信——各平台校验的都是 https 上的安全域名；https 不可达
    /// 时再试 http，把"域名解析了但没配证书"与"根本没解析"区分开。内容不匹配
    /// 时两个方案都试完，操作员拿到的是两种协议各自的事实。
    pub(crate) async fn check_verification_file(
        &self,
        tenant_id: i64,
        owner: sdkwork_deploy_contract::OwnershipReach,
        zone_id: &str,
        file_id: &str,
    ) -> DeployServiceResult<DomainVerificationFileCheckResponse> {
        let apex = self
            .repository
            .retrieve_domain_verification_target(tenant_id, owner, zone_id, file_id)
            .await?
            .ok_or_else(|| DeployServiceError::not_found("verification file not found"))?;
        let record = self
            .repository
            .retrieve_dns_zone_verification_file(tenant_id, owner, zone_id, file_id)
            .await?;
        let scope = self.published_host_scope(
            &apex.apex_hostname,
            &apex.publication_hostname,
            &record.file_name,
        );
        let checked_at = Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Millis, true);

        let mut reachable: Option<(i32, &str)> = None;
        let mut details: Vec<String> = Vec::new();
        let target = apex.publication_hostname.as_str();
        for scheme in ["https", "http"] {
            let url = format!("{scheme}://{target}/{}", record.file_name);
            let outcome = self.verification_probe.fetch_bytes(&url).await;
            guard_probe_resolution(&outcome, target, &apex.apex_hostname)?;
            match (outcome.status_code, outcome.body) {
                (Some(status), Some(body)) if (200..300).contains(&status) => {
                    if body == record.content.as_bytes() {
                        return Ok(DomainVerificationFileCheckResponse {
                            host_scope_txt: Some(
                                sdkwork_deploy_contract::DomainVerificationHostScopeTxt {
                                    record_name: scope.0.clone(),
                                    record_value: scope.1.clone(),
                                },
                            ),
                            file_name: match apex.txt_record_value.as_ref() {
                                Some(_) => Some(record.id.clone()),
                                None => None,
                            },
                            txt_record_name: apex.txt_record_name.clone(),
                            txt_record_value: apex.txt_record_value.clone(),
                            txt_expires_at: apex.txt_expires_at.clone(),
                            hostname_id: record.hostname_id.clone(),
                            hostname: Some(target.to_owned()),
                            reachable: true,
                            matched: true,
                            status_code: Some(status),
                            scheme: Some(scheme.to_owned()),
                            detail: None,
                            checked_at: checked_at.clone(),
                        });
                    }
                    reachable = Some((status, scheme));
                    details.push(format!(
                            "{scheme}://{target}: reachable (HTTP {status}) but content differs from the stored file"
                        ));
                }
                (Some(status), _) => {
                    details.push(format!("{scheme}://{target}: HTTP {status}"));
                }
                (None, _) => {
                    let error = outcome.error.unwrap_or_else(|| "request failed".to_owned());
                    details.push(format!("{scheme}://{target}: {error}"));
                }
            }
        }
        let (status_code, scheme, hostname) = reachable
            .map(|(status, scheme)| {
                (
                    Some(status),
                    Some(scheme.to_owned()),
                    reachable.map(|_| target.to_owned()),
                )
            })
            .unwrap_or((None, None, None));
        Ok(DomainVerificationFileCheckResponse {
            host_scope_txt: Some(sdkwork_deploy_contract::DomainVerificationHostScopeTxt {
                record_name: scope.0,
                record_value: scope.1,
            }),
            file_name: match apex.txt_record_value.as_ref() {
                Some(_) => Some(record.id.clone()),
                None => None,
            },
            txt_record_name: apex.txt_record_name.clone(),
            txt_record_value: apex.txt_record_value.clone(),
            txt_expires_at: apex.txt_expires_at.clone(),
            hostname_id: record.hostname_id.clone(),
            hostname,
            reachable: reachable.is_some(),
            matched: false,
            status_code,
            scheme,
            detail: Some(details.join("; ")),
            checked_at,
        })
    }
}

fn guard_probe_resolution(
    outcome: &VerificationProbeOutcome,
    hostname: &str,
    apex: &str,
) -> DeployServiceResult<()> {
    if outcome
        .error
        .as_deref()
        .is_some_and(|e| e.contains("DNS error"))
    {
        return Err(DeployServiceError::Internal(format!(
            "verification target DNS lookup failed for {hostname} ({apex})"
        )));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{
        ensure_verification_file_capacity, normalize_content, normalize_file_name,
        normalize_platform, MAX_VERIFICATION_FILES_PER_ZONE,
    };

    #[test]
    fn a_new_file_is_refused_once_the_zone_is_full() {
        let full: Vec<String> = (0..MAX_VERIFICATION_FILES_PER_ZONE)
            .map(|index| format!("MP_verify_{index}.txt"))
            .collect();
        assert!(
            ensure_verification_file_capacity(&full, "MP_verify_new.txt").is_err(),
            "a new name must be refused when the cap is reached"
        );
        // Replacing an existing name is the platform-reissue path and must work.
        assert!(ensure_verification_file_capacity(&full, "MP_verify_0.txt").is_ok());
        // One below the cap still accepts a new name.
        let roomy: Vec<String> = full
            .iter()
            .take(MAX_VERIFICATION_FILES_PER_ZONE - 1)
            .cloned()
            .collect();
        assert!(ensure_verification_file_capacity(&roomy, "MP_verify_new.txt").is_ok());
    }

    #[test]
    fn file_names_accept_the_shipped_platform_shapes() {
        // 微信各端（公众号 / 小程序）与 Apple 的 .txt
        assert_eq!(
            normalize_file_name(" MP_verify_aB123.txt ").unwrap(),
            "MP_verify_aB123.txt"
        );
        assert_eq!(
            normalize_file_name("apple-developer-domain-association.txt").unwrap(),
            "apple-developer-domain-association.txt"
        );
        // Google Search Console 的 HTML 文件、Bing 的 XML 文件
        assert_eq!(
            normalize_file_name("google1a2b3c4d5e6f7g8h.html").unwrap(),
            "google1a2b3c4d5e6f7g8h.html"
        );
        assert_eq!(
            normalize_file_name("BingSiteAuth.xml").unwrap(),
            "BingSiteAuth.xml"
        );
        for bad in [
            "",
            "no-extension",
            ".txt",
            "spaces in name.txt",
            "中文.txt",
            "/path/MP_verify.txt",
            "a.txt.exe",
            "a.php",
            "a.TXT",
            "a.txt/../b.txt",
        ] {
            assert!(normalize_file_name(bad).is_err(), "{bad} must be refused");
        }
        // 大写与内嵌点都在契约字符集内（schema 的 pattern 同此）。
        assert_eq!(
            normalize_file_name("UPPER.CASE.txt").unwrap(),
            "UPPER.CASE.txt"
        );
        let long = format!("{}.txt", "a".repeat(125));
        assert_eq!(long.len(), 129);
        assert!(normalize_file_name(&long).is_err());
        let at_limit = format!("{}.txt", "a".repeat(124));
        assert_eq!(at_limit.len(), 128);
        assert!(normalize_file_name(&at_limit).is_ok());
    }

    #[test]
    fn content_is_bounded_and_kept_verbatim() {
        assert_eq!(normalize_content("token-abc").unwrap(), "token-abc");
        // 换行被保留：逐字节存储意味着逐字节保留。
        assert_eq!(normalize_content("token\n").unwrap(), "token\n");
        assert!(normalize_content("").is_err());
        assert!(normalize_content(&"x".repeat(4097)).is_err());
        assert!(normalize_content(&"x".repeat(4096)).is_ok());
        assert!(normalize_content("ok\u{0}bad").is_err());
        // Google 的 HTML 校验文件是多行原文，必须整份存下来。
        let html = "<html>\n<body>\ngoogle-site-verification: google123.html\n</body>\n</html>\n";
        assert_eq!(normalize_content(html).unwrap(), html);
    }

    #[test]
    fn platforms_are_a_closed_set_normalized_to_wire_codes() {
        assert_eq!(
            normalize_platform("wechat_mini_program").unwrap(),
            "WECHAT_MINI_PROGRAM"
        );
        assert_eq!(
            normalize_platform(" WECHAT_OFFICIAL_ACCOUNT ").unwrap(),
            "WECHAT_OFFICIAL_ACCOUNT"
        );
        assert_eq!(normalize_platform("custom").unwrap(), "CUSTOM");
        assert!(normalize_platform("").is_err());
        assert!(normalize_platform("WECHAT").is_err());
    }
}
