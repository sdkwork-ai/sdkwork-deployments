# Domains, Deployments And Releases

Read this when reporting what a deployment produced, or when the request asks
about the live address, DNS, certificates, deployment status or release history.
Creation ends before these facts exist; a deployment is what gives them meaning.

## Hostnames

`apps.domains.list` returns every hostname the application answers on:

```bash
node skills/sdkwork-app-deployments/scripts/run.mjs api \
  --cwd apps/sdkwork-deployments-pc --operation apps.domains.list \
  --path-param appId=<app-uuid> --query page=1 --query pageSize=50
```

| Field | Meaning |
|---|---|
| `hostname` | fully-qualified name; the live URL is `https://<hostname>/` |
| `kind` | `DEFAULT` platform-provisioned `<appDomainLabel>.app[-<env>].<suffix>`, or `CUSTOM` registered by the operator |
| `environment` | lifecycle tier the hostname serves |
| `bindingStatus` | `deploy_app_binding.status`: `PENDING`, `VERIFIED`, `ACTIVE`, `PAUSED`, `FAILED`, `ARCHIVED` |
| `verificationStatus` | DNS ownership: `NOT_REQUIRED` for a default name, else `PENDING`, `VERIFIED`, `FAILED`, `EXPIRED` |
| `isCanonical` | the app's canonical hostname in that environment |
| `dnsRecordName` / `dnsRecordValue` | custom name's TXT proof while unverified |
| `cnameTarget` | custom name's platform target for the operator's CNAME |

Rules:

- A `DEFAULT` hostname is platform-owned; do not ask the operator to publish DNS
  for it, and report TLS as platform-terminated.
- A `CUSTOM` hostname is usable only when `verificationStatus` is `VERIFIED` and
  `bindingStatus` is `ACTIVE`. Until then report the pending state and the exact
  TXT record and CNAME target the platform returned.
- DNS propagation and certificate issuance are asynchronous and owned by the
  platform edge. Never claim a custom domain is verified, live or TLS-secured
  from a deployment response alone; re-read `apps.domains.list` instead.
- The hosting carrier is external to deploy: readiness reports
  `HOSTING_CARRIER: EXTERNAL` once the deploy-side domain plan exists. The
  carrier row and certificate are verified in `sdkwork-webserver`, not here.

## Deployments

```bash
node skills/sdkwork-app-deployments/scripts/run.mjs api \
  --cwd apps/sdkwork-deployments-pc --operation deployments.retrieve \
  --path-param appId=<app-uuid> --path-param deploymentId=<deployment-uuid> \
  --unwrap item
```

`deployments.list` (`--query page=1 --query pageSize=10`) reads the history.

| Field | Meaning |
|---|---|
| `id` | deployment identity |
| `environment` | tier the release is applied to |
| `deploymentStatus` | raw platform status; `PENDING`/accepted is not serving yet |
| `deploymentKind` / `deploymentTarget` | where the release lands (`ARTIFACT_RELEASE` → `WEB_NODE`, store/OTA/container targets) |
| `strategy` / `percentage` | rollout: `IMMEDIATE`, `PERCENTAGE` (1–100) or `MANUAL_APPROVAL` |
| `startedAt` / `completedAt` / `createdAt` | timeline; completion can follow the accepted response |
| `rollbackFromDeploymentId` | lineage when this deployment is a rollback |
| `releaseId` | the immutable release this deployment applied |

Report the raw status and timestamps; never upgrade a deployment to `SUCCEEDED`
or `ACTIVE` because the release exists. Re-read `deployments.retrieve` when a
deployment is still rolling out.

## Releases and channels

`releases.list` and `releases.retrieve` return `semanticVersion`,
`releaseStatus`, `packageId`, `platformTargetId` and timestamps. Versions are
immutable; an update is a new release, never an edit.

`channels.list` / `channels.retrieve` / `channels.rollouts.list` read release
channels and their immutable rollout history; `channels.create` promotes a
release into a channel. Channel promotion and environment promotion
(`appEnvironmentPromotions.create`) are console operations with their own
approval; a promotion creates another deployment, not a second artifact.

## Reporting

Report together:

- the URL, hostname kind, `bindingStatus`, `verificationStatus`, and any pending
  TXT/CNAME records for a custom name;
- the release version, id and status;
- the deployment id, status, kind/target, environment and timeline;
- the previous deployment id and, for a rollback, the lineage;
- the readiness `status`/`blockingStep` when it still names a stage.

Do not report traffic, page views or certificate details this platform does not
provide; use the deployment/release records and the app panel's live views.
