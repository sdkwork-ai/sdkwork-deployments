-- sdkwork:migration
-- id: 0042_deploy_app_kind_pad_docker
-- engine: postgres
-- module: sdkwork-deployments
-- purpose: Restore the pre-0042 deploy_app endpoint kind and app_surface
--   vocabularies without rewriting any row.
-- reversible: true
-- rollback: forward-fix by re-applying 0042 after retiring or correcting rows
--   that use the removed PAD_APP / DOCKER_APP / PAD / DOCKER values.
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
            'FLUTTER_APP', 'DESKTOP_APP'
        )
    );

ALTER TABLE deploy_app
    DROP CONSTRAINT IF EXISTS chk_deploy_app_app_surface;

ALTER TABLE deploy_app
    ADD CONSTRAINT chk_deploy_app_app_surface CHECK (
        app_surface IS NULL
        OR app_surface IN (
            'H5', 'PC', 'MINI_PROGRAM', 'FLUTTER', 'IOS', 'ANDROID',
            'HARMONYOS', 'API_SERVICE', 'DESKTOP', 'STATIC', 'OTHER'
        )
    );

COMMIT;
