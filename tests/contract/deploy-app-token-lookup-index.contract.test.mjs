#!/usr/bin/env node
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../..');
const lookup = readFileSync(
  path.join(ROOT, 'crates/sdkwork-deploy-app-token/src/lookup.rs'),
  'utf8',
).replace(/^\s*\/\/\/?[^\n]*$/gm, '');

// Tenant and deploy application id predicates must bind BIGINT values so the
// deploy_app lookup uses its PK/tenant indexes instead of casting columns.
assert.match(lookup, /WHERE a\.tenant_id = \$1/);
assert.match(lookup, /a\.id = \$4/);
assert.doesNotMatch(lookup, /a\.tenant_id::text = \$1/);
assert.doesNotMatch(lookup, /a\.id::text = \$4/);
assert.match(lookup, /tenant_id\.trim\(\)\.parse::<i64>\(\)/);
assert.match(lookup, /deploy_application_id_i64/);
assert.match(lookup, /\$4::bigint IS NOT NULL AND a\.id = \$4/);

const apps = readFileSync(
  path.join(
    ROOT,
    'crates/sdkwork-intelligence-deploy-repository-sqlx/src/apps.rs',
  ),
  'utf8',
).replace(/^\s*\/\/\/?[^\n]*$/gm, '');
const support = readFileSync(
  path.join(
    ROOT,
    'crates/sdkwork-intelligence-deploy-repository-sqlx/src/support.rs',
  ),
  'utf8',
).replace(/^\s*\/\/\/?[^\n]*$/gm, '');
const factory = readFileSync(
  path.join(
    ROOT,
    'crates/sdkwork-intelligence-deploy-repository-sqlx/src/factory_reconcile.rs',
  ),
  'utf8',
).replace(/^\s*\/\/\/?[^\n]*$/gm, '');
assert.match(apps, /a\.tenant_id = \$1 AND \(a\.uuid = \$2 OR a\.id = \$3\)/);
assert.doesNotMatch(apps, /a\.id::text = \$2/);
assert.match(apps, /app_id_i64/);
assert.match(support, /tenant_id = \$1 AND \(uuid = \$2 OR id = \$3\)/);
assert.doesNotMatch(support, /id::text = \$2/);
assert.match(support, /app_id_i64/);
assert.match(factory, /a\.id = CASE/);
assert.doesNotMatch(factory, /a\.id::text = i\.deploy_application_id/);

process.stdout.write('deploy-app-token-lookup-index.contract.test.mjs passed\n');
