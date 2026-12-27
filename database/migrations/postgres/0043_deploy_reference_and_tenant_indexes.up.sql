-- sdkwork:migration
-- id: 0043_deploy_reference_and_tenant_indexes
-- engine: postgres
-- module: deploy
-- purpose: Add leading supporting indexes for foreign-key/reference columns and
--   tenant-leading indexes for tenant-scoped tables that had no tenant-prefixed
--   path (DATABASE_SPEC.md section 10.1, DB180). These back parent lookups,
--   scoped joins, and tenant-scoped list/count reads without column-side casts.
-- reversible: true
-- rollback: down-migration
-- transactional: false
-- lock: share-update-exclusive (concurrent builds; does not block reads/writes)
-- lock_timeout: 5s
-- statement_timeout: 120min
--
-- Run each statement outside a transaction (CREATE INDEX CONCURRENTLY is
-- rejected inside one). An interrupted build may leave an invalid index; drop
-- that exact invalid index and rerun.

SET lock_timeout = '5s';
SET statement_timeout = '120min';

CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_deploy_domain_zone_id
    ON deploy_domain (zone_id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_deploy_domain_dns_record_zone_id
    ON deploy_domain_dns_record (zone_id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_deploy_domain_dns_record_domain_id
    ON deploy_domain_dns_record (domain_id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_deploy_certificate_identifier_domain_id
    ON deploy_certificate_identifier (domain_id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_deploy_deployment_rollback_from_deployment_id
    ON deploy_deployment (rollback_from_deployment_id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_deploy_app_variant_rule_target_variant_id
    ON deploy_app_variant_rule (target_variant_id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_deploy_app_mount_resource_id
    ON deploy_app_mount (resource_id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_deploy_app_binding_domain_id
    ON deploy_app_binding (domain_id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_deploy_app_binding_default_variant_id
    ON deploy_app_binding (default_variant_id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_deploy_app_binding_forced_variant_id
    ON deploy_app_binding (forced_variant_id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_deploy_listener_certificate_binding_certificate_id
    ON deploy_listener_certificate_binding (certificate_id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_deploy_listener_certificate_binding_certificate_version_id
    ON deploy_listener_certificate_binding (certificate_version_id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_deploy_app_revision_supersedes_revision_id
    ON deploy_app_revision (supersedes_revision_id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_deploy_runtime_assignment_trigger_app_revision_id
    ON deploy_runtime_assignment (trigger_app_revision_id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_deploy_app_target_observation_site_revision_id
    ON deploy_app_target_observation (site_revision_id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_deploy_app_target_observation_node_target_id
    ON deploy_app_target_observation (node_target_id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_deploy_certificate_order_acme_account_id
    ON deploy_certificate_order (acme_account_id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_deploy_certificate_challenge_identifier_id
    ON deploy_certificate_challenge (identifier_id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_deploy_certificate_renewal_certificate_order_id
    ON deploy_certificate_renewal (certificate_order_id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_deploy_certificate_renewal_previous_version_id
    ON deploy_certificate_renewal (previous_version_id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_deploy_certificate_renewal_resulting_version_id
    ON deploy_certificate_renewal (resulting_version_id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_deploy_certificate_distribution_node_target_id
    ON deploy_certificate_distribution (node_target_id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_deploy_tls_runtime_assignment_listener_certificate_fa36b735
    ON deploy_tls_runtime_assignment (listener_certificate_binding_id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_deploy_tls_runtime_assignment_certificate_version_id
    ON deploy_tls_runtime_assignment (certificate_version_id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_deploy_tls_target_observation_node_target_id
    ON deploy_tls_target_observation (node_target_id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_deploy_app_source_spec_route_spec_id_app_id_environment
    ON deploy_app_source_spec_route (spec_id, app_id, environment);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_deploy_app_platform_target_build_template_id
    ON deploy_app_platform_target (build_template_id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_deploy_build_platform_target_id
    ON deploy_build (platform_target_id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_deploy_build_template_id
    ON deploy_build (template_id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_deploy_build_source_repository_id
    ON deploy_build (source_repository_id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_deploy_signing_identity_platform_target_id
    ON deploy_signing_identity (platform_target_id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_deploy_package_platform_target_id
    ON deploy_package (platform_target_id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_deploy_package_build_id
    ON deploy_package (build_id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_deploy_package_signing_identity_id
    ON deploy_package (signing_identity_id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_deploy_release_channel_platform_target_id
    ON deploy_release_channel (platform_target_id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_deploy_release_channel_current_release_id
    ON deploy_release_channel (current_release_id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_deploy_channel_rollout_release_id
    ON deploy_channel_rollout (release_id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_deploy_usage_event_app_id
    ON deploy_usage_event (app_id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_deploy_app_usage_daily_app_id
    ON deploy_app_usage_daily (app_id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_deploy_app_environment_current_release_id
    ON deploy_app_environment (current_release_id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_deploy_environment_promotion_release_id
    ON deploy_environment_promotion (release_id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_deploy_environment_promotion_from_environment_id
    ON deploy_environment_promotion (from_environment_id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_deploy_application_scaffold_category_parent_id
    ON deploy_application_scaffold_category (parent_id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_deploy_application_scaffold_category_id
    ON deploy_application_scaffold (category_id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_deploy_download_catalog_app_id
    ON deploy_download_catalog (app_id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_deploy_download_item_package_id
    ON deploy_download_item (package_id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_deploy_download_item_artifact_id
    ON deploy_download_item (artifact_id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_deploy_download_update_channel_id
    ON deploy_download_update (channel_id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_deploy_channel_release_app_id
    ON deploy_channel_release (app_id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_deploy_channel_template_app_id
    ON deploy_channel_template (app_id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_deploy_channel_domain_app_id
    ON deploy_channel_domain (app_id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_deploy_certificate_archive_certificate_id
    ON deploy_certificate_archive (certificate_id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_deploy_app_capability_revision_app_id
    ON deploy_app_capability_revision (app_id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_deploy_app_capability_review_app_id
    ON deploy_app_capability_review (app_id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_deploy_app_capability_review_revision_id
    ON deploy_app_capability_review (revision_id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_deploy_app_capability_text_app_id
    ON deploy_app_capability_text (app_id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_deploy_app_work_mode_app_id
    ON deploy_app_work_mode (app_id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_deploy_app_work_mode_tool_capability_id
    ON deploy_app_work_mode_tool (capability_id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_deploy_app_work_mode_tool_app_id
    ON deploy_app_work_mode_tool (app_id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_deploy_app_scene_app_id
    ON deploy_app_scene (app_id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_deploy_app_scene_asset_capability_id
    ON deploy_app_scene_asset (capability_id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_deploy_app_scene_asset_app_id
    ON deploy_app_scene_asset (app_id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_deploy_app_model_binding_app_id
    ON deploy_app_model_binding (app_id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_deploy_app_market_asset_app_id
    ON deploy_app_market_asset (app_id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_deploy_app_embed_app_id
    ON deploy_app_embed (app_id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_deploy_cdn_domain_app_id
    ON deploy_cdn_domain (app_id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_deploy_cdn_domain_binding_id
    ON deploy_cdn_domain (binding_id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_deploy_app_storage_snapshot_app_id
    ON deploy_app_storage_snapshot (app_id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_deploy_app_update_release_app_id
    ON deploy_app_update_release (app_id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_deploy_domain_verification_tenant_scope
    ON deploy_domain_verification (tenant_id, id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_deploy_nginx_config_tenant_scope
    ON deploy_nginx_config (tenant_id, id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_deploy_certificate_material_tenant_scope
    ON deploy_certificate_material (tenant_id, id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_deploy_env_variable_tenant_scope
    ON deploy_env_variable (tenant_id, id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_deploy_health_check_tenant_scope
    ON deploy_health_check (tenant_id, id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_deploy_health_result_tenant_scope
    ON deploy_health_result (tenant_id, id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_deploy_tls_policy_tenant_scope
    ON deploy_tls_policy (tenant_id, id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_deploy_certificate_challenge_tenant_scope
    ON deploy_certificate_challenge (tenant_id, id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_deploy_certificate_distribution_tenant_scope
    ON deploy_certificate_distribution (tenant_id, id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_deploy_tls_runtime_snapshot_tenant_scope
    ON deploy_tls_runtime_snapshot (tenant_id, id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_deploy_tls_runtime_assignment_tenant_scope
    ON deploy_tls_runtime_assignment (tenant_id, id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_deploy_app_platform_target_tenant_scope
    ON deploy_app_platform_target (tenant_id, id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_deploy_package_tenant_scope
    ON deploy_package (tenant_id, id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_deploy_release_channel_tenant_scope
    ON deploy_release_channel (tenant_id, id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_deploy_channel_rollout_tenant_scope
    ON deploy_channel_rollout (tenant_id, id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_deploy_app_database_profile_tenant_scope
    ON deploy_app_database_profile (tenant_id, id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_deploy_app_database_migration_tenant_scope
    ON deploy_app_database_migration (tenant_id, id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_deploy_app_environment_tenant_scope
    ON deploy_app_environment (tenant_id, id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_deploy_dns_zone_verification_file_tenant_scope
    ON deploy_dns_zone_verification_file (tenant_id, id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_deploy_download_card_tenant_scope
    ON deploy_download_card (tenant_id, id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_deploy_download_item_tenant_scope
    ON deploy_download_item (tenant_id, id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_deploy_download_update_tenant_scope
    ON deploy_download_update (tenant_id, id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_deploy_app_source_tenant_scope
    ON deploy_app_source (tenant_id, id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_deploy_cdn_usage_pull_run_tenant_scope
    ON deploy_cdn_usage_pull_run (tenant_id, id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_deploy_app_update_release_tenant_scope
    ON deploy_app_update_release (tenant_id, id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_deploy_domain_verification_file_tenant_scope
    ON deploy_domain_verification_file (tenant_id);
