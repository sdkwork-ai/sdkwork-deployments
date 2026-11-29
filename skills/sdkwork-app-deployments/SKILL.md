---
name: sdkwork-app-deployments
description: Use when any SDKWork application operation is required: creating or registering an application from its sdkwork-specs manifest, resolving or updating it, building and packaging, uploading an immutable artifact, recording the application source as an archive or Git directory, creating a release, deploying, verifying, or rolling back with explicit approval. Portable across BirdCoder, Codex, Claude Code, WorkBuddy, terminal and CI hosts.
owner: sdkwork-deployments maintainers
module: sdkwork-deploy
standards: APPLICATION_IDENTITY_SPEC.md, APPLICATION_FACTORY_DEPLOYMENT_SPEC.md, APP_MANIFEST_SPEC.md, APPLICATION_DEPLOY_LAYOUT_SPEC.md, SDKWORK_DEPLOY_SPEC.md, PACKAGING_SPEC.md, SDK_SPEC.md, AGENT_SKILLS_SPEC.md
---

# SDKWork Application Lifecycle

One skill for the whole application lifecycle: create or register the application from its
sdkwork-specs manifest, resolve or update it, build and package, upload the immutable artifact,
record its source, create a release, deploy, verify, and roll back. Keep build declarations in
`agent.app.config.json`, concrete environment values in `etc/`, artifact bytes in Drive, and
release/deployment state in SDKWork Deploy.

## When to use

Use this skill for any SDKWork application operation:

- create or register a new application from its `agent.app.config.json`, including the endpoint
  kind, platform targets and manifest linkage;
- retrieve or update the Deploy application; activate or pause it;
- list or change app domains, environment variables, platform targets, resource links, composition,
  health checks, database profiles and migrations, environments and promotions, signing identities,
  usage events, or remix settings;
- declare source specs or source repositories, or set and validate the application source;
- build, package, or upload an application artifact;
- create a release, start a deployment, verify deployment evidence, or roll back with explicit
  approval.

Do not use this skill for:

- publishing an app scaffold as a Deploy application scaffold — use `sdkwork-app-scaffold`;
- registering the commerce product listing or app-store catalog — that is a commerce boundary;
- platform-level domain zones, TLS certificates, or gateway administration — that is the Deploy
  control-plane surface, not an app operation.

## Inputs

- The nearest `AGENTS.md`, `agent.app.config.json`, applicable component `specs/`, and
  `etc/sdkwork.deployment.config.json`.
- Application id, slug, or name. Stop when the match is ambiguous; never create a second app to work
  around resolution.
- For a new application: the manifest's governed identity (`app.key`, `name`, `displayName`,
  `description`, `appType`), the runtime root's endpoint kind, its platform targets, and its
  `publish.platforms`. The manifest must pass
  `../sdkwork-specs/tools/check-app-manifest-standard.mjs` before registration.
- The created application's readiness (`apps.readiness.retrieve`) as the lifecycle gate: the six
  factory stages, their status, and the first blocking step.
- `devApp.build.targets[]` entries: `{ id, command, packageId, outputs[] }`, where each output is
  `{ path, type: "file" | "directory", fileName? }`.
- Source mode: `archive` (default) or `git`, with `repoProvider`, `repoUrl`, optional `repoRef`,
  optional `subPath`, optional `credentialSecretRef`, optional `cloneMode`.
- Release and deployment inputs: `platformTargetId`, `semanticVersion`, `deploymentKind`,
  `deploymentTarget`, and environment.
- An authenticated `deployClient` and `driveClient` from the approved bootstrap or injected provider.
- Explicit confirmation for a production action, a public listing, or when more than one app, target,
  or profile matches.

### Authentication

The scripts use the shared runtime at `tools/agent-skills-sdk/`. Log in once per profile, or inject
`SDKWORK_AUTH_TOKEN` plus `SDKWORK_ACCESS_TOKEN`. The public application access token
(`SDKWORK_ACCESS_TOKEN`) is isolation material; protected operations require a session. The saved
session refreshes automatically within 60 seconds of expiry; a 401 or failed refresh is a
stop-and-login condition, not a retry.

```bash
# Diagnose base URLs, tokens, and SDK resolution from the target app root
node skills/sdkwork-app-deployments/scripts/run.mjs doctor --cwd <app-root> --check-sdk-import

# Password on stdin; the session is cached at ~/.sdkwork/agent-skills/<profile>.json (0600)
node skills/sdkwork-app-deployments/scripts/run.mjs login \
  --cwd <app-root> --iam-base-url "$SDKWORK_IAM_APP_API_BASE_URL" \
  --account you@sdkwork.com --password-stdin --profile standalone.development
# Keep the same profile for later calls.
export SDKWORK_DEPLOY_PROFILE=standalone.development
```

Full credential, refresh, logout, and base-URL contract:
[references/auth.md](references/auth.md). Login persistence and the
BirdCoder/Codex/Claude Code/WorkBuddy/CI matrix:
[references/agent-compatibility.md](references/agent-compatibility.md).

In this repository the app root that declares all four SDKs is
`apps/sdkwork-deployments-pc`, so pass `--cwd apps/sdkwork-deployments-pc` when
running from the repository root.

The SDKs are published to npm. Install `@sdkwork/deployments-app-sdk`,
`@sdkwork/deployments-backend-sdk`, `@sdkwork/drive-app-sdk`, and
`@sdkwork/iam-app-sdk` in the target app; the runtime uses the installed
packages, runs on plain Node for published builds, and enables the TypeScript
transform only for a local sdkwork-space source checkout. `doctor` reports
`runtimeMode`, the resolved entry, and installed-versus-contract SDK versions.

## Workflow

### Scripts and generic API calls

Both skills share one runtime. Prefer the dedicated workflow below; use the generic dispatcher for
an operation that has no dedicated step. It still calls the generated SDK transport, never raw HTTP.

```bash
# Any app-surface operation from the generated registry
node skills/sdkwork-app-deployments/scripts/run.mjs api --cwd <app-root> \
  --operation apps.source.update --path-param appId=<id> --input source.json

# Upload + register an immutable artifact (Drive uploader + artifact.create)
node skills/sdkwork-app-deployments/scripts/run.mjs upload --cwd <app-root> \
  --app-id <id> --file dist/app.zip --package-type 1

# Discover operations (app and backend surfaces)
node skills/sdkwork-app-deployments/scripts/run.mjs ops --api backend --filter appTemplates
```

The generated operation map is [references/api-map.md](references/api-map.md). Operation ids that
exist on both surfaces (for example `scaffolds.list`) require `--api app|backend`.

### Application operation map

| Operation | SDK call |
| --- | --- |
| List / create / retrieve / update | `deployClient.app.list`, `.create`, `.retrieve`, `.update` |
| Activate / pause | `deployClient.app.activate`, `.pause` |
| Domains / env variables / health checks | `deployClient.app.domains.list`, `deployClient.envVariable.*`, `deployClient.monitor.*` |
| Database profiles / migrations | `deployClient.appDatabase.*` |
| Environments / promotions | `deployClient.appEnvironment.*` |
| Signing identities / usage events | `deployClient.signing.*`, `deployClient.usage.list` |
| Platform targets / resource links / composition / remix | `deployClient.app.platformTargets.*`, `.resourceLinks.*`, `.composition.update`, `.remix.*` |
| Source | `deployClient.app.source.retrieve`, `.update`, `.delete`, `.validate` |
| Source specs / repositories | `deployClient.app.sourceSpecs.*`, `.sourceRepositories.*` |
| Build / package | `deployClient.build.*`, `deployClient.package.*` |
| Upload session / artifact | `driveClient.uploader.uploadArchive`, `deployClient.uploadSession.*`, `deployClient.artifact.*` |
| Release / release history | `deployClient.release.create`, `.list`, `.retrieve` |
| Deployment / status | `deployClient.deployment.create`, `.list`, `.retrieve` |

The publish-and-deliver path below is the default. Use the map directly for a management-only
request.

### 1. Create or resolve the application

Read the manifest and its recorded linkage first:

1. Read `agent.app.config.json`. `metadata.publishing.appIdByTarget["<profile>.<environment>"]` is
   the canonical linkage; the legacy linkage fields and `backend.appId` are read for older projects.
   A recorded id means the application already exists: resolve it by exact id and reuse it. Never
   create a second application for one project. A stale id is replaced only with explicit
   acknowledgement.
2. Validate the manifest with
   `node ../sdkwork-specs/tools/check-app-manifest-standard.mjs --root <app-root>`.
   Fix every reported field before going further.
3. Resolve exactly one endpoint kind from `runtime.family`, `runtime.framework` and
   `publish.platforms` (`PC_WEB`, `H5_WEB`, `STATIC_WEB`, `API_SERVICE`, `WECHAT_MINIPROGRAM`,
   `DOUYIN_MINIPROGRAM`, `IOS_APP`, `ANDROID_APP`, `HARMONYOS_APP`, `FLUTTER_APP`, `DESKTOP_APP`).
   New registrations do not use the legacy `SPA_WEB`; `API_SERVICE` is a positive classification,
   never the fallback. Fail closed on ambiguity and name the missing or conflicting fact.
4. Register with `apps.create` (name, appKind, slug, ownerType, description, defaultEnvironment,
   metadata, appDomainLabel, sourceSpecs) and a stable `Idempotency-Key` for the create intent; reuse
   the same key on a retry so the API replays the existing application instead of creating a second
   one. Then register one platform target per endpoint surface with `platformTargets.create`
   (targetKey, platform, techStack, bundle/package identity). Flutter is one `FLUTTER_APP`
   application with an Android and an iOS target.
5. Declare the target environment with `appEnvironments.create` (envKey, envName, envLevel) and make
   it `ACTIVE` with `appEnvironments.update`. `apps.create` writes `default_environment` but creates
   no environment row, so readiness keeps `ENVIRONMENT` pending and a promotion cannot target it
   until this step lands.
6. Write the platform app id back into the manifest under
   `metadata.publishing.appIdByTarget["<standalone|cloud>.<environment>"]`, read-modify-write, and
   preserve every other section.
7. Read the application and its readiness back: `apps.retrieve` and `apps.readiness.retrieve`.
   `REGISTRATION`, `PLATFORM_TARGET` and `ENVIRONMENT` must be `READY`; `IDENTITY` may be
   `pending_identity` until the backend `apps.identityProvision` operation (`--api backend`)
   succeeds; `SOURCE` is `NOT_APPLICABLE` until remix is enabled; `HOSTING_CARRIER` is `EXTERNAL`
   once the default-domain plan exists. Never report an application as ready, live or published from
   `apps.create` alone. List the hostnames provisioned at create with `apps.domains.list` and report
   their `kind`/`environment`/`bindingStatus`/`verificationStatus`; a default hostname is
   `NOT_REQUIRED` for DNS and binds when the deployment applies.

The exact request fields, endpoint table and commands are in
[references/app-creation.md](references/app-creation.md). When the request asks only to create the
application, stop after the creation evidence; otherwise continue with the publish path below.

### 2. Build and upload the artifact

1. Run only the selected `devApp.build.targets[].command`. If the targets are empty or the repo uses
   a legacy target list, stop and ask for a declared target; never infer `dist` or `build`.
2. Package each declared output. A `directory` output is zipped with its contents at the archive
   root; a `file` output is uploaded byte-for-byte.
3. Compute the SHA-256 hex digest of the final bytes.
4. Upload with `driveClient.uploader.uploadArchive` (`appResourceType: "deploy.artifact"`,
   `appResourceId: <appId>`, `scene: "deployment-package"`).
5. Register the artifact with `deployClient.artifact.create`. Pass the upload session, space, and node
   ids from the upload result; `siteId` carries the application id in the current contract.

Read [references/source-and-artifact.md](references/source-and-artifact.md) for the exact calls.

### 3. Record the application source

- Archive mode (default): `app.source.update(appId, { kind: "ARCHIVE", archive: { artifactId } })`.
- Git mode: `app.source.update(appId, { kind: "GIT", git: { repoProvider, repoUrl, repoRef, subPath,
  credentialSecretRef, cloneMode } })`, then `app.source.validate(appId)`. A Git source is ready only
  when `git.repoStatus` is `VALIDATED`.
- Read back with `app.source.retrieve(appId)`: `sourceKind` must match and `readiness` must be
  `READY`.

### 4. Release and deploy

Use the composed publisher for the atomic path: application resolution, Drive upload, artifact
registration, release creation, and deployment creation. Pass `release.platformTargetId` and
`release.semanticVersion`; `packageId` defaults to the newly registered artifact. The deployment
block is optional. Pass `strategy` (`IMMEDIATE`, `PERCENTAGE`, `MANUAL_APPROVAL`) and, only for
`PERCENTAGE`, an integer `percentage` (1–100); the other strategies must not carry a share.

An update is a new release: build again, publish a new semantic version, and verify the new
deployment. Never edit a published release or re-upload the same version. Metadata, activation,
pause and archive are `apps.update` / `apps.activate` / `apps.pause` operations, not a release.

Read [references/publisher-flow.md](references/publisher-flow.md) before invoking the publisher.

### 5. Verify and report

Retrieve the deployment through the SDK and report the raw status and timestamps; run the declared
health or smoke check. Never claim success from deployment creation alone. Read the application's
hostnames (`apps.domains.list`) and report each one's kind, binding status, DNS verification status
and any pending TXT/CNAME record; a custom hostname is live only when verification and binding are
settled. Read [references/domains-and-deployments.md](references/domains-and-deployments.md) for the
field meanings, release/channel reads and the reporting contract. Use
[references/release-readiness.md](references/release-readiness.md) for the tier gates, promotion
approval and the post-release checklist before calling a release live.

### 6. Roll back

Rollback is a forward fix only, and only with explicit approval of the application and deployment id.
There is no `deployments.rollback` operation: create a new deployment against the release you want to
return to, and read lineage from the response-only `rollbackFromDeploymentId` field.

## Rules

- Standards: `../sdkwork-specs/APP_MANIFEST_SPEC.md`,
  `../sdkwork-specs/APPLICATION_FACTORY_DEPLOYMENT_SPEC.md`,
  `../sdkwork-specs/APPLICATION_DEPLOY_LAYOUT_SPEC.md`,
  `../sdkwork-specs/APP_CLIENT_ARCHITECTURE_ALIGNMENT_SPEC.md`,
  `../sdkwork-specs/DEPLOYMENT_SPEC.md`, `../sdkwork-specs/RELEASE_SPEC.md`,
  `../sdkwork-specs/ENVIRONMENT_SPEC.md` and `../sdkwork-specs/PACKAGING_SPEC.md`.
  Cite them; do not restate their bodies in this skill.
- Use only the generated SDK clients, the shared skill runtime, or the composed publisher. No raw
  HTTP, manual authorization headers, or local SDK forks.
- One deploy application is one endpoint (`APPLICATION_FACTORY_DEPLOYMENT_SPEC.md` §5). Resolve the
  endpoint kind from the manifest, register exactly one `appKind`, and never change it in place once
  the endpoint is released. New registrations use `PC_WEB`/`H5_WEB`, not the legacy `SPA_WEB`;
  `API_SERVICE` is never the fallback for an unclassified client.
- One project owns at most one application. A recorded app id is reused or reported, never
  duplicated; a second application for one project is a defect.
- The manifest is the source of truth for identity and runtime. Register from it; do not rewrite it
  to fit a console card, and record the platform id under
  `metadata.publishing.appIdByTarget` in the same change.
- Creation is not a deployment: `apps.create` and `platformTargets.create` leave the application
  `DRAFT` with no release or deployment. Readiness is derived at read time; never write or claim a
  `READY` status from a create call.
- A registration is complete only when its target environment is declared and `ACTIVE`; without
  that row factory readiness stays `ENVIRONMENT: PENDING` and promotions cannot target the tier.
  Reuse one stable `Idempotency-Key` per create intent so a retry replays the application.
- Run the skill scripts from the target application root, or pass `--cwd <app-root>`; that root must
  declare the SDK packages. The scripts load the public SDK entrypoints, never generated `dist`
  internals.
- Keep session tokens out of argv, tracked files, and logs. Authenticate through the login command or
  environment variables; the session cache is user-private runtime state.
- Keep backend and app login profiles isolated. Never write tokens, passwords, presigned URLs, or
  secret values into tracked files, logs, or evidence.
- A Git `repoUrl` must not embed credentials; use `credentialSecretRef`. `subPath` must stay
  repository-relative and must not be absolute or contain `..`.
- Package type values: `1` archive, `2` static site, `3` Docker image, `4` jar, `5` war.
- Reuse one idempotency key per intent. A retry of the same bytes, app, and source intent keeps its
  key; a new artifact or changed source intent gets a new key.
- Never rebuild an artifact during deployment or during a retry; deploy the reviewed immutable
  archive and digest.
- Do not run the separate `sdkwork-dev-app` PlusApp registration flow unless the request also
  requires PlusApp catalog registration.
- Stop at the failed stage and preserve every id returned by earlier completed stages.
- Request explicit confirmation before a production deployment or first production app creation when
  the request does not already name that exact action.

## Verification

```bash
# From the repository root: skill package, generated registry, and runtime
node ../sdkwork-specs/tools/check-agent-skills.mjs --root .
node tools/agent-skills-sdk/generate-operations.mjs --check
node tools/agent-skills-sdk/generate-api-map.mjs --check
node --test tools/agent-skills-sdk/runtime.test.mjs

# Runtime evidence (run through the SDK, not curl)
# node ../sdkwork-specs/tools/check-app-manifest-standard.mjs --root <app-root> -> manifest valid
# deployClient.app.retrieve(appId)                       -> id, appKind, appStatus, defaultEnvironment
# deployClient.app.platformTargets.list(appId)           -> targetKey and platform per target
# deployClient.app.readiness.retrieve(appId)             -> six stages, status, blockingStep
# deployClient.app.source.retrieve(appId)                -> sourceKind, readiness, archive/git
# deployClient.artifact.retrieve(artifactId)             -> checksumSha256, contentLength
# deployClient.release.retrieve(appId, releaseId)        -> release id and version
# deployClient.deployment.retrieve(appId, deploymentId)  -> status and timestamps
```

An operation is complete only when the artifact digest, source read-back, release, and deployment
evidence agree. A source that reads back `MISSING`, an incomplete upload, or an unverified deployment
is incomplete work. A creation is complete only when the application, its platform targets and its
manifest linkage read back, and the readiness check names the expected blocking stage rather than a
missing registration or target.

## Output

Report:

- application id, `deployApplicationId`, slug, root, and whether it was reused or created;
- for a creation: `appKind`, `ownerType`, `appStatus` (`DRAFT`), `defaultEnvironment`, the
  `metadata.publishing.appIdByTarget` entry, the platform target ids and their `targetKey`/`platform`,
  the environment id/`envKey`/`envStatus`, and the readiness `status` with `blockingStep` and the
  stage statuses;
- operation performed, with the relevant ids (artifact, release, deployment, source spec, env var);
- build target, archive name, byte size, and SHA-256 digest;
- source mode, and for Git the provider, URL, ref, `subPath`, and `repoStatus`;
- Drive upload session and item ids;
- release version, id and status; deployment id, status, kind/target, environment and timeline;
- hostnames with kind, binding status, DNS verification status and any pending TXT/CNAME records;
- health result, and the rollback target;
