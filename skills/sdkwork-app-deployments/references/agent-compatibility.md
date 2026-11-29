# Agent Compatibility And Login

This skill is portable: it drives the Deploy API through Node scripts and the
generated SDKs, so any agent that can run shell commands can use it. BirdCoder is
the one host that additionally offers the `sdkwork_deploy_app` tool and the
conversation card/panel; every other host uses the same scripts and reports text.

## Host matrix

| Host | Surface | Authentication | Result surface |
|---|---|---|---|
| BirdCoder (Web/Desktop) | `sdkwork_deploy_app` tool, or the scripts | the app's signed-in IAM browser session; no password or token in the conversation | application/site card plus the right-sidebar details panel |
| Codex | shell + this skill | `run.mjs login` session cache, or injected env tokens | terminal text |
| Claude Code | shell + this skill | same session cache | terminal text |
| WorkBuddy | shell/plugin + this skill | same session cache | terminal text |
| CI or another headless runner | shell | `SDKWORK_AUTH_TOKEN` + `SDKWORK_ACCESS_TOKEN` | logs/artifacts |

The login is the same SDKWork IAM account in every host. A session cached by one
agent is reused by every other agent running as the same OS user; the user does
not log in again per agent.

## Installing the portable skill

- Keep the skill directory and `tools/agent-skills-sdk/` together; `run.mjs`
  resolves the runtime and the SDKs from `--cwd`.
- Node.js 20 or newer must run the scripts; the app root passed as `--cwd` must install
  `@sdkwork/deployments-app-sdk`, `@sdkwork/deployments-backend-sdk`,
  `@sdkwork/drive-app-sdk` and `@sdkwork/iam-app-sdk`.
- Codex/Claude Code: place the skill folder where that agent loads skills (or
  reference it from the project); WorkBuddy: mount it as a skill/plugin asset.
  The commands below are host-neutral.
- Ask the agent to run the commands, not to reimplement HTTP calls.

## One-time login

```bash
# 1. Diagnose base URLs, SDKs and whether a session exists.
node <skill>/scripts/run.mjs doctor --cwd <app-root> --check-sdk-import

# 2. Log in once for the profile. The user types the password into stdin;
#    the model must never capture or echo it. Run this in the user's terminal,
#    not through an agent's non-interactive stdin pipe.
node <skill>/scripts/run.mjs login \
  --cwd <app-root> \
  --iam-base-url "$SDKWORK_IAM_APP_API_BASE_URL" \
  --account you@sdkwork.com \
  --password-stdin \
  --profile standalone.development

# 3. Use any operation without logging in again. Keep the same profile for
#    login and every later call, for example:
export SDKWORK_DEPLOY_PROFILE=standalone.development
node <skill>/scripts/run.mjs api --cwd <app-root> \
  --operation apps.list --query page=1 --query pageSize=20
```

- Session: `~/.sdkwork/agent-skills/<profile>.json`, mode `0600`.
- If the agent has no interactive terminal, ask the user to run the login
  command in theirs; do not pipe a password through the model. CI uses the env
  tokens below instead.
- `api` and `upload` refresh automatically within 60 seconds of expiry.
- `refresh` renews manually; `logout` revokes and removes the local session.
- `SDKWORK_AUTH_TOKEN` (plus `SDKWORK_ACCESS_TOKEN`) skips login for CI and is
  never written to the session cache.

## Login states

| State | Detection | Action |
|---|---|---|
| No session | `doctor` reports no session; protected call instructs login | run the login command once |
| Valid session | `doctor` shows tokens and future `expiresAt` | continue |
| Expiring | `expiresAt` within 60s | automatic refresh on the next call |
| Refresh failed / 401 | refresh error or HTTP 401 | stop; run login again; do not retry the protected call |
| BirdCoder signed out | tool returns `signedOut` | sign in in the app; no CLI password |
| BirdCoder terminal-only | tool returns `NO_CLIENT` | open the Session in the app, or use this portable skill with CLI login |

## Behaviour differences

- BirdCoder returns a card and opens the app details panel; other hosts report
  the same facts as text and cannot render the panel.
- The scripts have no `NO_CLIENT` state: they either have a session or tell you
  to log in.
- A WorkBuddy sandbox that cannot run Node or read `~/.sdkwork` must use the
  injected env-token path or a host-side runner; do not paste tokens into the
  conversation.
- Never ask another host for a BirdCoder password; the BirdCoder session is
  owned by the app, and the portable path authenticates directly against IAM.
