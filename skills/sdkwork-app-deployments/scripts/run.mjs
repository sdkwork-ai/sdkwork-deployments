#!/usr/bin/env node
/**
 * Skill-local launcher. Delegates to the shared agent-skills-sdk runtime so both
 * skills use one auth and API implementation.
 *
 * The runtime lives in the repository at `tools/agent-skills-sdk/`. A copied
 * skill keeps one directory beside it, and an agent may point at another
 * checkout with `SDKWORK_AGENT_SKILLS_SDK`.
 */
import { existsSync } from 'node:fs'
import { spawnSync } from 'node:child_process'
import path from 'node:path'
import { fileURLToPath } from 'node:url'

const here = path.dirname(fileURLToPath(import.meta.url))
const candidates = [
  process.env.SDKWORK_AGENT_SKILLS_SDK,
  path.resolve(here, '../../../tools/agent-skills-sdk/run.mjs'),
  path.resolve(here, '../agent-skills-sdk/run.mjs'),
  path.resolve(here, '../runtime/run.mjs'),
].filter(candidate => typeof candidate === 'string' && candidate !== '')
const runner = candidates.find(candidate => existsSync(candidate))
if (runner === undefined) {
  console.error(
    'agent-skills-sdk runtime not found. Keep this skill beside tools/agent-skills-sdk, '
    + 'or set SDKWORK_AGENT_SKILLS_SDK to that directory\'s run.mjs.',
  )
  process.exit(1)
}
const result = spawnSync(process.execPath, [runner, ...process.argv.slice(2)], { stdio: 'inherit' })
if (result.error) throw result.error
process.exit(result.status ?? 1)
