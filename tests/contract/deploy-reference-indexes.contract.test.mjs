#!/usr/bin/env node
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../..');
const baseline = readFileSync(
  path.join(ROOT, 'database/ddl/baseline/postgres/0001_deploy_baseline.sql'),
  'utf8',
);
const up = readFileSync(
  path.join(ROOT, 'database/migrations/postgres/0043_deploy_reference_and_tenant_indexes.up.sql'),
  'utf8',
);
const down = readFileSync(
  path.join(ROOT, 'database/migrations/postgres/0043_deploy_reference_and_tenant_indexes.down.sql'),
  'utf8',
);

const expected = [
  'idx_deploy_domain_zone_id',
  'idx_deploy_domain_verification_tenant_scope',
  'idx_deploy_nginx_config_tenant_scope',
  'idx_deploy_app_source_spec_route_spec_id_app_id_environment',
  'idx_deploy_tls_runtime_assignment_listener_certificate_fa36b735',
  'idx_deploy_download_item_package_id',
  'idx_deploy_app_environment_tenant_scope',
  'idx_deploy_download_item_tenant_scope',
];
for (const name of expected) {
  assert.ok(name.length <= 63, `index name exceeds PostgreSQL identifier limit: ${name}`);
  assert.ok(baseline.includes(`CREATE INDEX IF NOT EXISTS ${name}`), `baseline missing ${name}`);
  assert.ok(up.includes(`CREATE INDEX CONCURRENTLY IF NOT EXISTS ${name}`), `up missing ${name}`);
  assert.ok(down.includes(`DROP INDEX CONCURRENTLY IF EXISTS ${name}`), `down missing ${name}`);
}
const baselineIndexCount = (baseline.match(/CREATE INDEX IF NOT EXISTS idx_deploy_/g) ?? []).length;
const upIndexCount = (up.match(/^CREATE INDEX CONCURRENTLY IF NOT EXISTS /gm) ?? []).length;
assert.equal(upIndexCount, 95, `expected 95 generated indexes, got ${upIndexCount}`);
assert.ok(baselineIndexCount >= 95);
assert.ok(down.startsWith('-- sdkwork:migration'));
// Dropped/retired tables must not get indexes.
assert.ok(!up.includes('ON deploy_app_template ('), 'retired template table indexed');
assert.ok(!up.includes('ON deploy_app_template_category ('), 'retired template category indexed');
// Spot checks for both composite FK and tenant-leading paths.
assert.ok(
  up.includes(
    'ON deploy_app_source_spec_route (spec_id, app_id, environment);',
  ),
);
assert.ok(up.includes('ON deploy_domain (zone_id);'));
assert.ok(up.includes('ON deploy_domain_verification_file (tenant_id);'));
assert.ok(
  !/DROP INDEX CONCURRENTLY IF EXISTS idx_deploy_domain_zone_id;/.test(up),
);

process.stdout.write('deploy-reference-indexes.contract.test.mjs passed\n');
