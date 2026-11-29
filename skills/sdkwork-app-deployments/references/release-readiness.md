# Release Readiness And Promotion

Read this before a first launch, a tier promotion, or a decision that an
application is live. The skill's Workflow executes the operations; this file is
the gate between them.

## Tier gates

| Tier | Purpose | Evidence before moving on |
|---|---|---|
| `development` | per-change builds | application registered, deployment accepted, logs readable |
| `test` | integration | versioned release, artifact digest, green smoke checks |
| `staging` | production rehearsal | production-like values, verified hostname/TLS, health green, rollback rehearsed |
| `demo` | stable demonstration | pinned version, verified hostname, no unverified custom domain |
| `production` | public launch | explicit approval, release window, rollback target, monitoring owner |

A direct production request is the user's decision; it is never the default.
Do not promote a tier because the previous tier succeeded — promote because the
request asks for it and the gate evidence exists.

## Pre-release checklist

- `apps.readiness.retrieve`: `REGISTRATION`, `PLATFORM_TARGET`, `ENVIRONMENT`
  are `READY`; `IDENTITY` is active or its pending state is understood; `SOURCE`
  is `READY`/`NOT_APPLICABLE`; `HOSTING_CARRIER` is `EXTERNAL` (not pending).
- the release is immutable, has a new semantic version and a recorded artifact
  digest; release notes state what changed;
- the target environment row exists and is `ACTIVE`;
- environment variables, database profiles and migrations are prepared in the
  target tier (console, never argv);
- the hostname is known: default hostnames need no DNS; custom hostnames are
  `VERIFIED` + `ACTIVE`, with TLS owned by the platform edge;
- the previous deployment id is recorded as the rollback reference;
- for production, the exact application, tier and version are approved.

Unknown evidence means stop and ask; never fill it in by assumption.

## Promotion

- `appEnvironmentPromotions.create` promotes an existing release into an
  environment; it creates a new deployment and never rebuilds the artifact.
- `channels.create` / `channels.rollouts.list` move a release through a release
  channel and keep immutable rollout history.
- A production promotion requires the platform's approval. Do not work around a
  rejected or pending approval with a direct deployment.
- A channel/environment promotion is its own deployment; report it as such.

## Post-release verification

1. `deployments.retrieve` the new deployment; `PENDING`/accepted is not serving.
2. Read the deployment's `startedAt`/`completedAt` and current `deploymentStatus`.
3. `apps.domains.list`: the selected hostname's `bindingStatus` and
   `verificationStatus`; a deployment does not prove DNS or certificate state.
4. Run the declared health check or smoke request.
5. Read the latest deployment's logs and the app panel.
6. Keep `previousDeploymentId`/`rollbackFromDeploymentId` for rollback.

Never report "live" from a release id alone. Evidence is the application plus
environment, release version/id/status, deployment id/status/timeline, hostname
binding/verification and the health result.

## Rollout

- `IMMEDIATE` serves at once; `PERCENTAGE` serves a 1–100 share (canary);
  `MANUAL_APPROVAL` holds until the platform records approval.
- Pass `strategy`/`percentage` in the deployment request only for the intended
  rollout; `PERCENTAGE` requires `percentage`, and the other strategies must not
  carry one.
- Raising a canary share is another deployment of the same release, not a
  mutation. Report the strategy and share; a partial canary is not a completed
  production launch.

## Rollback readiness

- A rollback is a new deployment of an older release, never a release mutation.
- The rollback target is the previous deployment's release id.
- Rehearse the rollback in staging when schema or hostname changes.
- After a rollback, verify deployment status, hostname and health again, and
  report both the new deployment id and the restored release version.

## Stop rules

- Stop at the first failed stage and preserve earlier ids.
- Do not retry identical inputs; change the one thing the stage names.
- Do not call a production launch from a pending deployment, an unverified
  custom hostname, or a release without a deployment.
