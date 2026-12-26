//! Deploy core runtime helpers.

pub mod app_domains;
pub mod app_kind_rules;
pub mod app_source;
pub mod app_status;
pub mod certificate_key_algorithm;
pub mod certificate_validity;
pub mod database_profile;
pub mod factory_readiness;
pub mod gateway_admission;
pub mod mini_program_projection;
pub mod package_manifest;
pub mod runtime_env;
pub mod util;
pub mod versioning;

pub use app_domains::{
    app_domain_label, default_app_domain_pattern, default_app_hostname,
    default_app_hostname_with_label, effective_app_domain_label, effective_app_domain_suffixes,
    environment_for_app_domain_label, normalize_app_domain_label, normalize_app_domain_suffixes,
    parse_default_app_hostname, parse_platform_app_hostname, platform_app_domain_suffixes,
    DefaultAppHostname, PLATFORM_APP_DOMAIN_LABELS, PLATFORM_APP_DOMAIN_SUFFIXES,
};
pub use app_kind_rules::{
    package_size_ceiling, required_identity_field, validate_app_kind_platform,
    validate_package_format_for_platform, validate_package_size, validate_platform_identity,
    RequiredIdentityField, DESKTOP_INSTALLER_MAXIMUM_BYTES, DOUYIN_MINIPROGRAM_MAIN_PACKAGE_BYTES,
    DOUYIN_MINIPROGRAM_TOTAL_PACKAGE_BYTES, JVM_ARTIFACT_MAXIMUM_BYTES,
    PROCESS_BUNDLE_MAXIMUM_BYTES, WEB_BUNDLE_MAXIMUM_BYTES, WECHAT_MINIPROGRAM_MAIN_PACKAGE_BYTES,
    WECHAT_MINIPROGRAM_TOTAL_PACKAGE_BYTES,
};
pub use app_source::{
    advance_git_repository_validation, classify_git_repository_probe,
    evaluate_app_source_readiness, git_repository_validation_record, is_supported_clone_mode,
    is_supported_repo_provider, normalize_app_source_sub_path, normalize_source_ref,
    plan_git_repository_probe, remix_can_be_enabled, validate_source_repo_url,
    AppSourceArchiveFacts, AppSourceFacts, AppSourceGitFacts, AppSourceKind, AppSourceReadiness,
    AppSourceReadinessOutcome, AppSourceReadinessReason, GitRepositoryProbeObservation,
    GitRepositoryProbePlan, GitRepositoryProbeVerdict, GitRepositoryValidationRecord,
    GitRepositoryValidationStatus, GitValidationErrorCode, SourceRefError, SourceSubPathError,
    APP_SOURCE_CLONE_MODES, APP_SOURCE_REPO_PROVIDERS, MAXIMUM_SOURCE_REF_LENGTH,
    MAXIMUM_SOURCE_REPO_URL_LENGTH, MAXIMUM_SOURCE_SUB_PATH_LENGTH, REMIX_SOURCE_REPOSITORY_KEY,
    SOURCE_REPOSITORY_STATUS_INVALID, SOURCE_REPOSITORY_STATUS_PENDING,
    SOURCE_REPOSITORY_STATUS_VALIDATED,
};
pub use app_status::{
    validate_app_status_transition, AppStatusTransitionError, APP_STATUS_ACTIVE,
    APP_STATUS_ARCHIVED, APP_STATUS_DRAFT, APP_STATUS_PAUSED, STORED_APP_STATUSES,
};
pub use certificate_key_algorithm::{
    validate_certificate_key_algorithm, CERTIFICATE_DEFAULT_KEY_ALGORITHM,
    CERTIFICATE_KEY_ALGORITHMS, CERTIFICATE_KEY_ALGORITHM_ECDSA, CERTIFICATE_KEY_ALGORITHM_RSA,
};
pub use certificate_validity::{
    CERTIFICATE_DEFAULT_RENEW_BEFORE_DAYS, CERTIFICATE_MAXIMUM_RENEW_BEFORE_DAYS,
    CERTIFICATE_MINIMUM_RENEW_BEFORE_DAYS,
};
pub use database_profile::{
    validate_catalog_name, validate_database_engine, validate_migration_name,
    validate_migration_strategy, validate_migration_version, validate_profile_key,
    validate_profile_status, DATABASE_ENGINES, MIGRATION_STATUSES, MIGRATION_STRATEGIES,
    PROFILE_STATUSES,
};
pub use factory_readiness::{
    derive_factory_readiness, FactoryReadinessFacts, FactoryReadinessVerdict, FactoryStage,
    FactoryStageVerdict, READINESS_STATUS_BLOCKED, READINESS_STATUS_EXTERNAL,
    READINESS_STATUS_NOT_APPLICABLE, READINESS_STATUS_PENDING, READINESS_STATUS_READY,
};
pub use mini_program_projection::{
    plan_mini_program_projection, plan_mini_program_projection_with_ceilings, project_config_json,
    MiniProgramProjectionError, MiniProgramProjectionPlan, ProjectedEntry, ProjectionEntry,
    DEPLOY_PACKAGE_MANIFEST, MINI_PROGRAM_APP_JSON, PROJECT_CONFIG_FILE,
};
pub use gateway_admission::{GatewayAdmission, GatewayAdmissionSource};
pub use package_manifest::{
    canonical_manifest_sha256, validate_package_manifest, validate_sha256_hex,
    PackageManifestValidation, PACKAGE_MANIFEST_KIND, PACKAGE_MANIFEST_SCHEMA_VERSION,
};
pub use runtime_env::{
    deploy_dev_auth_bypass_enabled, deploy_entitlement_enforcement_enabled,
    deploy_environment_name, deploy_is_production_like_environment,
    deploy_use_dev_inline_auth_resolver, env_test_lock,
};
pub use util::{normalize_pagination, pagination_offset};
pub use versioning::{SemanticVersion, MAXIMUM_IDENTIFIER_LENGTH, MAXIMUM_VERSION_LENGTH};
