-- sdkwork:migration
-- id: 0039_deploy_domain_subdomain_verification
-- engine: postgres
-- module: deploy
-- purpose: Reverse the subdomain publication schema without touching legacy zone files.
-- reversible: true
-- rollback: down-migration

DELETE FROM deploy_dns_zone_verification_file WHERE hostname_key <> 0;
DROP TABLE IF EXISTS deploy_domain_verification_file;
DROP INDEX IF EXISTS uk_deploy_dns_zone_verification_host_file;
DROP INDEX IF EXISTS idx_deploy_dns_zone_verification_hostname;
ALTER TABLE deploy_dns_zone_verification_file
    DROP COLUMN IF EXISTS hostname_ascii,
    DROP COLUMN IF EXISTS hostname_key,
    DROP COLUMN IF EXISTS hostname_id;
ALTER TABLE deploy_dns_zone_verification_file
    ADD CONSTRAINT uk_deploy_dns_zone_verification_file_name UNIQUE (zone_id, file_name);
