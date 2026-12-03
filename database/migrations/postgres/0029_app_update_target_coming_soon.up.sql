-- sdkwork:migration
-- id: 0029_app_update_target_coming_soon
-- engine: postgres
-- module: deploy
-- description: Adds the announced-but-not-released ("coming soon") state to
--   the application update target ledger. A platform an application intends to
--   ship but has not built yet stays visible on the download page with an
--   operator-authored note instead of a broken package or a silent omission.
--   The state is presentation and delivery policy: a coming-soon target never
--   serves an update manifest, and publishing is refused until it is cleared.
-- reversible: true
-- rollback: down-migration drops the two columns
-- transactional: true
-- lock: access-exclusive
-- lock_timeout: 2s
-- statement_timeout: 30s

BEGIN;

ALTER TABLE deploy_app_update_target
    ADD COLUMN IF NOT EXISTS coming_soon BOOLEAN NOT NULL DEFAULT FALSE,
    ADD COLUMN IF NOT EXISTS coming_soon_note VARCHAR(160) NOT NULL DEFAULT '';

COMMENT ON COLUMN deploy_app_update_target.coming_soon IS
    'TRUE announces the platform on the public download page without offering a package; it forces enabled = FALSE and provider = none and blocks publication';
COMMENT ON COLUMN deploy_app_update_target.coming_soon_note IS
    'Operator-authored public note shown beside the coming-soon platform, for example an expected release window';

COMMIT;
