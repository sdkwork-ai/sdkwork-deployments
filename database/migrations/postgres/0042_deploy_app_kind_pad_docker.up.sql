-- sdkwork:migration
-- id: 0042_deploy_app_kind_pad_docker
-- engine: postgres
-- module: sdkwork-deployments
-- purpose: Extend the closed deploy_app endpoint vocabulary with PAD_APP
--   (tablet-first pad surface) and DOCKER_APP (container-only Docker/OCI
--   service surface), and keep deploy_app.app_surface aligned with the same
--   section 5 surface set.
-- reversible: true
-- rollback: down-migration restores the pre-0042 vocabularies. A row written
--   with PAD_APP, DOCKER_APP, PAD, or DOCKER must be corrected or retired
--   forward before the down migration can validate the narrower constraint.
-- transactional: true
-- lock: ACCESS EXCLUSIVE on deploy_app (constraint swap only; no row rewrite)
-- lock_timeout: 5s
-- statement_timeout: 60s

BEGIN;

ALTER TABLE deploy_app
    DROP CONSTRAINT IF EXISTS chk_deploy_app_app_kind;

ALTER TABLE deploy_app
    ADD CONSTRAINT chk_deploy_app_app_kind CHECK (
        app_kind IN (
            'STATIC_WEB', 'SPA_WEB', 'H5_WEB', 'PC_WEB',
            'API_SERVICE',
            'WECHAT_MINIPROGRAM', 'DOUYIN_MINIPROGRAM',
            'IOS_APP', 'ANDROID_APP', 'HARMONYOS_APP',
            'FLUTTER_APP', 'DESKTOP_APP', 'PAD_APP', 'DOCKER_APP'
        )
    );

ALTER TABLE deploy_app
    DROP CONSTRAINT IF EXISTS chk_deploy_app_app_surface;

ALTER TABLE deploy_app
    ADD CONSTRAINT chk_deploy_app_app_surface CHECK (
        app_surface IS NULL
        OR app_surface IN (
            'H5', 'PC', 'MINI_PROGRAM', 'FLUTTER', 'IOS', 'ANDROID',
            'HARMONYOS', 'API_SERVICE', 'DESKTOP', 'PAD', 'DOCKER',
            'STATIC', 'OTHER'
        )
    );

COMMIT;
