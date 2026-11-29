# Application Creation From Standards

Read this before registering a new application, or when an existing
`agent.app.config.json` does not yet describe a publishable application. Creation
is deploy's first lifecycle stage; this file turns `sdkwork-specs` into the
registration calls the rest of the skill builds on.

## Preconditions

- `agent.app.config.json` at the application root, schema v3, per
  `../sdkwork-specs/APP_MANIFEST_SPEC.md`. Its `app`, `runtime`, `publish`,
  `artifacts`, `release` and `security` sections are the registration input; the
  manifest stays the source of truth.
- The application root layout per
  `../sdkwork-specs/APPLICATION_DEPLOY_LAYOUT_SPEC.md`, and the runtime identity
  aligned per `../sdkwork-specs/APP_CLIENT_ARCHITECTURE_ALIGNMENT_SPEC.md`.
- An authenticated `deployClient` (the skill's `login`/`doctor`/`api` runtime).
- Explicit approval for a production application or a public listing.

Validate the manifest before creating anything:

```bash
node ../sdkwork-specs/tools/check-app-manifest-standard.mjs --root <app-root>
```

Fix every reported field. A manifest that fails validation is not a creation
problem to work around; correct the manifest.

## Resolve exactly one endpoint kind

One deploy application is one endpoint (`APPLICATION_FACTORY_DEPLOYMENT_SPEC.md`
§5). Read `runtime.family`, `runtime.framework` and `publish.platforms`, then
register the matching `appKind`:

| Manifest root | `appKind` |
|---|---|
| web + react/vue/svelte, `WEB` | `PC_WEB` |
| web + `react-h5` / `H5` only | `H5_WEB` |
| web + `static-html` | `STATIC_WEB` (content-only static site) |
| server / API service | `API_SERVICE` |
| mini-program (`family: mini-program`) | `WECHAT_MINIPROGRAM` or `DOUYIN_MINIPROGRAM` by declared platform |
| mobile + `android-native` | `ANDROID_APP` |
| mobile + `ios-native` | `IOS_APP` |
| Harmony native | `HARMONYOS_APP` |
| Flutter | `FLUTTER_APP` (one application, one target per platform) |
| desktop (Electron/Tauri) | `DESKTOP_APP` |

Rules:

- `SPA_WEB` is legacy: do not register a new application as `SPA_WEB`; use
  `PC_WEB` or `H5_WEB`.
- `API_SERVICE` is a positive classification for a server, never the fallback
  for an unclassified client surface.
- A root that ships several endpoints is several applications, or the operator
  resolves the single endpoint explicitly; fail closed on ambiguity and name the
  missing/conflicting fact.
- A released `appKind` is immutable: a different endpoint is a new application.

## Register the application

```bash
node skills/sdkwork-app-deployments/scripts/run.mjs api \
  --cwd apps/sdkwork-deployments-pc --operation apps.create \
  --input app.json --idempotency-key "create:<app-key>:<environment>" --unwrap item
```

`apps.create` requires the `Idempotency-Key` header; the CLI forwards
`--idempotency-key` as that header. One key belongs to one create intent: reuse
the same key on a retry of the same request and the API replays the existing
application instead of creating a second one; reuse it with a different request
and the API rejects the call. `--unwrap item` prints the response envelope's
`data.item` (the created resource); without it the CLI prints the `data`
envelope.

`app.json` (`CreateAppRequest`) fields:

```json
{
  "name": "Skyline Store",
  "appKind": "PC_WEB",
  "slug": "skyline-store",
  "ownerType": "USER",
  "description": "Skyline Store PC web app",
  "defaultEnvironment": "development"
}
```

| Field | Rule |
|---|---|
| `name` | required, ≤200 chars, the manifest's `app.displayName` or `app.name` |
| `appKind` | required, the resolved endpoint kind above |
| `slug` | optional ≤120; derived from `app.key` when omitted |
| `ownerType` | `TENANT` (default, `organizationId = 0`), `ORGANIZATION` (caller must belong), or `USER` (needs a user subject); `PLATFORM` is rejected on this surface |
| `description` | optional ≤2000, the manifest's `app.description` |
| `defaultEnvironment` | optional ≤16; one of the five lifecycle tiers |
| `metadata` | optional JSONB (category, media, version, releaseNotes) |
| `appDomainLabel` | optional lowercase DNS label for `<label>.app[-<env>].<suffix>`; absent uses the slug |
| `sourceSpecs` | optional declaration of several client-class sources on one hostname; exactly one `isDefault` |
| `idempotencyKey` | one key per create intent; reuse it on a retry of the same intent |

The response is `AppResponse`. `id` is the UUID every app endpoint resolves
against; `deployApplicationId` is the IAM installation anchor. Preserve both.
A `409` slug conflict means another application in the tenant already owns the
derived slug: change the manifest's `app.key` or the registration name, then
create with a new idempotency key; retrying the same request cannot succeed.

## Register the platform targets

A created application has no platform target yet, and readiness reports
`PLATFORM_TARGET: PENDING` until one exists
(`APPLICATION_FACTORY_DEPLOYMENT_SPEC.md` §3 stage 1).

```bash
node skills/sdkwork-app-deployments/scripts/run.mjs api \
  --cwd apps/sdkwork-deployments-pc --operation platformTargets.create \
  --path-param appId=<app-uuid> --input target.json \
  --idempotency-key "target:<app-uuid>:<targetKey>" --unwrap item
```

`target.json` (`CreatePlatformTargetRequest`): required `targetKey` and
`platform` (`WEB`, `API`, `WECHAT`, `DOUYIN`, `IOS`, `ANDROID`, `HARMONYOS`);
optional `techStack` (`FLUTTER`, `NATIVE`, `UNI_APP`, `NODE`, `RUST`, `GO`,
`JAVA`, `OTHER`), `bundleId`, `packageName`, `appId`, `bundleName`,
`buildTemplateId`, `allowedChannels`, `idempotencyKey`.

Use one target per endpoint surface. Flutter keeps one `FLUTTER_APP`
application with an Android and an iOS target — never two applications.

```json
{
  "targetKey": "pc-web",
  "platform": "WEB",
  "techStack": "NODE"
}
```

`targetKey` is the target's stable surface key, the same card id the publishing
console uses (`pc-web`, `h5`, `desktop`, `android`, `ios`, `harmonyos`,
`mini-program`, `api-service`).

## Declare and activate the environment

`apps.create` records `defaultEnvironment` but does **not** create a
`deploy_app_environment` row. Readiness reports `ENVIRONMENT: PENDING`
(`NO_ENVIRONMENT`) and a promotion cannot target an environment until one is
declared and `ACTIVE`.

```bash
node skills/sdkwork-app-deployments/scripts/run.mjs api \
  --cwd apps/sdkwork-deployments-pc --operation appEnvironments.create \
  --path-param appId=<app-uuid> --input environment.json \
  --idempotency-key "environment:<app-uuid>:<envKey>" --unwrap item

node skills/sdkwork-app-deployments/scripts/run.mjs api \
  --cwd apps/sdkwork-deployments-pc --operation appEnvironments.update \
  --path-param appId=<app-uuid> --path-param environmentId=<environment-uuid> \
  --input environment-active.json \
  --idempotency-key "environment-active:<app-uuid>:<envKey>" --unwrap item
```

```json
{
  "envKey": "development",
  "envName": "Development",
  "envLevel": "DEVELOPMENT",
  "approvalRequired": false
}
```

`environment-active.json` is `{ "envStatus": "ACTIVE" }`. Allowed `envLevel`
values are `DEVELOPMENT`, `STAGING` and `PRODUCTION`; map the five lifecycle
tiers onto them (`development`/`test` → `DEVELOPMENT`, `staging`/`demo` →
`STAGING`, `production` → `PRODUCTION`). Set `approvalRequired` for a tier whose
promotions need approval (normally `production`). `envKey` is lowercase letters,
digits and hyphens. Declare the tier recorded as the app's
`defaultEnvironment`, plus any other tier the request intends to promote to.

## Hostnames provisioned at creation

`apps.create` reconciles the application's default publishing domain plan for
every lifecycle environment, so default hostnames exist before the first
deployment:

```bash
node skills/sdkwork-app-deployments/scripts/run.mjs api \
  --cwd apps/sdkwork-deployments-pc --operation apps.domains.list \
  --path-param appId=<app-uuid> --query page=1 --query pageSize=50
```

Report the hostname and its `environment`, `kind`, `bindingStatus` and
`verificationStatus`. A default hostname is `kind: DEFAULT` with
`verificationStatus: NOT_REQUIRED`; its binding settles when the deployment is
applied. A custom hostname is not created here: it is registered in the console,
needs its TXT/CNAME records, and is covered by
[domains-and-deployments.md](domains-and-deployments.md).

## Record the manifest linkage

Write the platform application id back into the project manifest in the same
change, read-modify-write, preserving every other section:

```json
{
  "metadata": {
    "publishing": {
      "appIdByTarget": {
        "<standalone|cloud>.<development|test|staging|demo|production>": "<app-uuid>"
      }
    }
  }
}
```

The profile key matches the host's active lifecycle tier; `testing` maps to
`test`. Keep the manifest under 1 MiB. A project with an existing recorded id
reuses it; never create a second application.

## Verify creation

```bash
node skills/sdkwork-app-deployments/scripts/run.mjs api \
  --cwd apps/sdkwork-deployments-pc --operation apps.retrieve \
  --path-param appId=<app-uuid> --unwrap item
node skills/sdkwork-app-deployments/scripts/run.mjs api \
  --cwd apps/sdkwork-deployments-pc --operation apps.readiness.retrieve \
  --path-param appId=<app-uuid>
```

Readiness is derived at read time over six factory stages (`REGISTRATION`,
`PLATFORM_TARGET`, `ENVIRONMENT`, `IDENTITY`, `SOURCE`, `HOSTING_CARRIER`) and
reports the first blocking stage. After registration, the target and the active
environment, expect `REGISTRATION`, `PLATFORM_TARGET` and `ENVIRONMENT` to be
`READY`. `IDENTITY` is provisioned by the create call; a `pending_identity`
verdict is retried through the backend `apps.identityProvision` operation
(`--api backend`). `SOURCE` is `NOT_APPLICABLE` until remix is enabled, and
`HOSTING_CARRIER` is `EXTERNAL` once the default-domain plan exists. Never report
an application as ready, live or published from `apps.create` alone.

## Creation evidence

- application `id` (UUID) and `deployApplicationId`;
- `appKind`, `ownerType`, `appStatus` (`DRAFT` until activated), `defaultEnvironment`;
- the recorded `metadata.publishing.appIdByTarget` entry;
- platform target ids and their `targetKey`/`platform`;
- the environment id, `envKey`, `envLevel` and `envStatus` (`ACTIVE` when the
  activation update succeeded);
- the provisioned default hostnames with their environment, kind and
  binding/verification status;
- readiness `status`, `blockingStep` and each check's status.

## Continue the lifecycle

Creation is done; continue with the skill's Workflow: build and upload the
artifact (step 2), record the source (step 3), create the release and deployment
(step 4), verify (step 5), update or roll back (step 6 and the update note in
step 4). If the request asked only to create the application, stop after the
creation evidence above.
