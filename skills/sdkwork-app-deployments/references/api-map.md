# Deploy API Map

Generated from the authored OpenAPI contracts by
`node tools/agent-skills-sdk/generate-api-map.mjs`. Do not hand-edit.

Auth on every operation: `Authorization: Bearer <authToken>` plus
`Access-Token: <accessToken>` (`authMode: "dual-token"`). The `iam` surface is
credential-entry only and accepts the public application access token.

| Surface | Operation | Method | Path | Summary |
| --- | --- | --- | --- | --- |
| app | `acmeAccountEnvironment.retrieve` | GET | `/app/v3/api/acme_account_environment` | 读取签发引擎实际生效的 CA 配置 |
| app | `acmeAccounts.create` | POST | `/app/v3/api/acme_accounts` | 为租户登记一个证书颁发机构账号 |
| app | `acmeAccounts.list` | GET | `/app/v3/api/acme_accounts` | 列出租户的证书颁发机构账号 |
| app | `acmeAccounts.update` | PATCH | `/app/v3/api/acme_accounts/{accountId}` | 修改证书颁发机构账号的状态或联系邮箱 |
| app | `appDatabaseMigrations.create` | POST | `/app/v3/api/apps/{appId}/database_profiles/{profileId}/migrations` | Add a versioned migration definition to a database profile |
| app | `appDatabaseMigrations.list` | GET | `/app/v3/api/apps/{appId}/database_profiles/{profileId}/migrations` | List versioned migration definitions of a database profile |
| app | `appDatabaseMigrations.retrieve` | GET | `/app/v3/api/apps/{appId}/database_profiles/{profileId}/migrations/{migrationId}` | Retrieve a versioned migration definition |
| app | `appDatabaseProfiles.create` | POST | `/app/v3/api/apps/{appId}/database_profiles` | Declare the database structure contract of an app |
| app | `appDatabaseProfiles.list` | GET | `/app/v3/api/apps/{appId}/database_profiles` | List the database structure contracts of an app |
| app | `appDatabaseProfiles.retrieve` | GET | `/app/v3/api/apps/{appId}/database_profiles/{profileId}` | Retrieve a database structure contract |
| app | `appDatabaseProfiles.update` | PATCH | `/app/v3/api/apps/{appId}/database_profiles/{profileId}` | Update a database structure contract |
| app | `appEnvironmentPromotions.create` | POST | `/app/v3/api/apps/{appId}/environments/{environmentId}/promotions` | Promote a release into the environment |
| app | `appEnvironmentPromotions.list` | GET | `/app/v3/api/apps/{appId}/environments/{environmentId}/promotions` | List the immutable promotion history of an environment |
| app | `appEnvironments.create` | POST | `/app/v3/api/apps/{appId}/environments` | Create an environment in the promotion chain |
| app | `appEnvironments.list` | GET | `/app/v3/api/apps/{appId}/environments` | List the environments of an app |
| app | `appEnvironments.retrieve` | GET | `/app/v3/api/apps/{appId}/environments/{environmentId}` | Retrieve an environment |
| app | `appEnvironments.update` | PATCH | `/app/v3/api/apps/{appId}/environments/{environmentId}` | Update an environment (name, approval requirement, status) |
| app | `apps.activate` | POST | `/app/v3/api/apps/{appId}/activate` | 激活应用 |
| app | `apps.capability.retrieve` | GET | `/app/v3/api/apps/{appId}/capability` | Read an application's capability document |
| app | `apps.capability.reviews.decision.update` | PUT | `/app/v3/api/apps/{appId}/capability/reviews/{reviewId}/decision` | Decide a pending capability review |
| app | `apps.capability.reviews.list` | GET | `/app/v3/api/apps/{appId}/capability/reviews` | List an application's capability reviews |
| app | `apps.capability.revisions.list` | GET | `/app/v3/api/apps/{appId}/capability/revisions` | List an application's capability revisions |
| app | `apps.capability.revisions.retrieve` | GET | `/app/v3/api/apps/{appId}/capability/revisions/{revisionId}` | Read one capability revision including its snapshot |
| app | `apps.capability.submit` | POST | `/app/v3/api/apps/{appId}/capability/submit` | Submit the current capability document for review |
| app | `apps.capability.update` | PUT | `/app/v3/api/apps/{appId}/capability` | Replace an application's capability document |
| app | `apps.composition.update` | PUT | `/app/v3/api/apps/{appId}/composition` | Replace and publish the complete live app composition |
| app | `apps.create` | POST | `/app/v3/api/apps` | Create a tenant app |
| app | `apps.domains.list` | GET | `/app/v3/api/apps/{appId}/domains` | List an app's publishing domains |
| app | `apps.envVariables.create` | POST | `/app/v3/api/apps/{appId}/env_variables` | 创建环境变量 |
| app | `apps.envVariables.list` | GET | `/app/v3/api/apps/{appId}/env_variables` | 获取环境变量列表 |
| app | `apps.healthChecks.create` | POST | `/app/v3/api/apps/{appId}/health_checks` | 创建健康检查 |
| app | `apps.healthChecks.list` | GET | `/app/v3/api/apps/{appId}/health_checks` | 获取健康检查配置 |
| app | `apps.list` | GET | `/app/v3/api/apps` | List the apps the caller may reach |
| app | `apps.pause` | POST | `/app/v3/api/apps/{appId}/pause` | 暂停应用 |
| app | `apps.readiness.retrieve` | GET | `/app/v3/api/apps/{appId}/readiness` | Derived application factory readiness |
| app | `apps.remix.retrieve` | GET | `/app/v3/api/apps/{appId}/remix` | Retrieve the remix state and download instructions |
| app | `apps.remix.update` | PUT | `/app/v3/api/apps/{appId}/remix` | Enable or disable remix |
| app | `apps.resourceLinks.delete` | DELETE | `/app/v3/api/apps/{appId}/resource_links/{resourceLinkId}` | Retire an account binding |
| app | `apps.resourceLinks.list` | GET | `/app/v3/api/apps/{appId}/resource_links` | List an application's account bindings |
| app | `apps.resourceLinks.update` | PUT | `/app/v3/api/apps/{appId}/resource_links` | Bind or replace an application's account binding |
| app | `apps.retrieve` | GET | `/app/v3/api/apps/{appId}` | Retrieve a tenant app |
| app | `apps.source.delete` | DELETE | `/app/v3/api/apps/{appId}/source` | Retire the application's remix source |
| app | `apps.source.retrieve` | GET | `/app/v3/api/apps/{appId}/source` | Retrieve the application's remix source |
| app | `apps.source.update` | PUT | `/app/v3/api/apps/{appId}/source` | Replace the application's remix source |
| app | `apps.source.validate` | POST | `/app/v3/api/apps/{appId}/source/validate` | Validate the application's Git source repository |
| app | `apps.sourceSpecs.create` | POST | `/app/v3/api/apps/{appId}/source_specs` | Declare a source spec for an app |
| app | `apps.sourceSpecs.delete` | DELETE | `/app/v3/api/apps/{appId}/source_specs/{specId}` | Delete a source spec |
| app | `apps.sourceSpecs.list` | GET | `/app/v3/api/apps/{appId}/source_specs` | List an app's source specs |
| app | `apps.sourceSpecs.retrieve` | GET | `/app/v3/api/apps/{appId}/source_specs/{specId}` | Retrieve a source spec |
| app | `apps.sourceSpecs.source.update` | PUT | `/app/v3/api/apps/{appId}/source_specs/{specId}/source` | Register the uploaded source behind a spec |
| app | `apps.sourceSpecs.update` | PATCH | `/app/v3/api/apps/{appId}/source_specs/{specId}` | Update a source spec |
| app | `apps.uninstall` | POST | `/app/v3/api/apps/{appId}/uninstall` | Forward-only application uninstall |
| app | `apps.update` | PATCH | `/app/v3/api/apps/{appId}` | Update a tenant app |
| app | `artifacts.create` | POST | `/app/v3/api/artifacts` | Register a Drive-backed deployment artifact |
| app | `artifacts.delete` | DELETE | `/app/v3/api/artifacts/{artifactId}` | 保留并下架制品 |
| app | `artifacts.list` | GET | `/app/v3/api/artifacts` | 获取租户制品列表 |
| app | `artifacts.retrieve` | GET | `/app/v3/api/artifacts/{artifactId}` | 获取制品详情 |
| app | `builds.create` | POST | `/app/v3/api/apps/{appId}/builds` | Trigger a governed build |
| app | `builds.list` | GET | `/app/v3/api/apps/{appId}/builds` | List builds of an app |
| app | `builds.retrieve` | GET | `/app/v3/api/apps/{appId}/builds/{buildId}` | Retrieve a build |
| app | `builds.update` | PATCH | `/app/v3/api/apps/{appId}/builds/{buildId}/state` | Report a build state transition from the build runner |
| app | `buildTemplates.create` | POST | `/app/v3/api/build_templates` | Create a governed build template |
| app | `buildTemplates.list` | GET | `/app/v3/api/build_templates` | List tenant build templates |
| app | `buildTemplates.retrieve` | GET | `/app/v3/api/build_templates/{buildTemplateId}` | Retrieve a build template |
| app | `cdnDomains.create` | POST | `/app/v3/api/apps/{appId}/cdn_domains` | Bind a CDN subdomain to an app |
| app | `cdnDomains.list` | GET | `/app/v3/api/apps/{appId}/cdn_domains` | List the CDN subdomain mappings of an app |
| app | `cdnDomains.update` | PATCH | `/app/v3/api/apps/{appId}/cdn_domains/{cdnDomainId}` | Update a CDN subdomain mapping lifecycle |
| app | `channelDirectUploadPlans.create` | POST | `/app/v3/api/apps/{appId}/channel_direct_upload_plans` | Plan a direct-mode miniprogram-ci upload |
| app | `channelReleases.create` | POST | `/app/v3/api/apps/{appId}/channel_releases` | Create a draft WeChat channel release record |
| app | `channelReleases.list` | GET | `/app/v3/api/apps/{appId}/channel_releases` | List WeChat channel release records |
| app | `channelReleases.publishCommands.create` | POST | `/app/v3/api/apps/{appId}/channel_releases/{channelReleaseId}/publish_commands` | Run one WeChat channel publish step |
| app | `channelReleases.retrieve` | GET | `/app/v3/api/apps/{appId}/channel_releases/{channelReleaseId}` | Retrieve one WeChat channel release record |
| app | `channelReleases.update` | PATCH | `/app/v3/api/apps/{appId}/channel_releases/{channelReleaseId}` | Advance one WeChat channel release to a new observed state |
| app | `channels.create` | POST | `/app/v3/api/apps/{appId}/channels/{channelId}/promotions` | Promote a release into a channel with immutable rollout history |
| app | `channels.list` | GET | `/app/v3/api/apps/{appId}/channels` | List release channels of an app |
| app | `channels.retrieve` | GET | `/app/v3/api/apps/{appId}/channels/{channelId}` | Retrieve a release channel |
| app | `channels.rollouts.list` | GET | `/app/v3/api/apps/{appId}/channels/{channelId}/rollouts` | List immutable rollout history of a channel |
| app | `deployments.create` | POST | `/app/v3/api/apps/{appId}/deployments` | Create a deployment against a typed target |
| app | `deployments.list` | GET | `/app/v3/api/apps/{appId}/deployments` | List deployments of an app |
| app | `deployments.retrieve` | GET | `/app/v3/api/apps/{appId}/deployments/{deploymentId}` | Retrieve a deployment |
| app | `deployments.vmDispatch.create` | POST | `/app/v3/api/apps/{appId}/deployments/{deploymentId}/vm_dispatch` | Resolve and authorize one VM deployment target |
| app | `deployments.vmObservations.create` | POST | `/app/v3/api/apps/{appId}/deployments/{deploymentId}/vm_observations` | Record a fenced VM deployment execution observation |
| app | `downloadPublications.publish` | POST | `/app/v3/api/download_publications/{catalogKey}` | Upsert a complete download catalog snapshot and publish it |
| app | `marketplace.scaffolds.install` | POST | `/app/v3/api/marketplace/scaffolds/{scaffoldUuid}/install` | Install a free, Git-backed template as a new application |
| app | `marketplace.scaffolds.list` | GET | `/app/v3/api/marketplace/scaffolds` | Browse the tenant application scaffold marketplace |
| app | `marketplace.scaffolds.retrieve` | GET | `/app/v3/api/marketplace/scaffolds/{scaffoldUuid}` | Retrieve a marketplace application scaffold |
| app | `packages.create` | POST | `/app/v3/api/apps/{appId}/packages` | Register an immutable deployment package |
| app | `packages.list` | GET | `/app/v3/api/apps/{appId}/packages` | List deployment packages of an app |
| app | `packages.retrieve` | GET | `/app/v3/api/apps/{appId}/packages/{packageId}` | Retrieve a deployment package |
| app | `platformTargets.create` | POST | `/app/v3/api/apps/{appId}/platform_targets` | Create a platform target |
| app | `platformTargets.list` | GET | `/app/v3/api/apps/{appId}/platform_targets` | List platform targets of an app |
| app | `platformTargets.retrieve` | GET | `/app/v3/api/apps/{appId}/platform_targets/{platformTargetId}` | Retrieve a platform target |
| app | `releases.create` | POST | `/app/v3/api/apps/{appId}/releases` | Create an immutable semantic version release |
| app | `releases.list` | GET | `/app/v3/api/apps/{appId}/releases` | List app releases |
| app | `releases.retrieve` | GET | `/app/v3/api/apps/{appId}/releases/{releaseId}` | Retrieve an app release |
| app | `scaffolds.categories.list` | GET | `/app/v3/api/scaffold_categories` | List template categories |
| app | `scaffolds.create` | POST | `/app/v3/api/scaffolds` | Publish an application as a scaffold listing |
| app | `scaffolds.delete` | DELETE | `/app/v3/api/scaffolds/{scaffoldUuid}` | Withdraw the caller's application scaffold |
| app | `scaffolds.list` | GET | `/app/v3/api/scaffolds` | List the caller's application scaffolds |
| app | `scaffolds.retrieve` | GET | `/app/v3/api/scaffolds/{scaffoldUuid}` | Retrieve the caller's application scaffold |
| app | `scaffolds.submit` | POST | `/app/v3/api/scaffolds/{scaffoldUuid}/submit` | Submit an application scaffold for review |
| app | `scaffolds.update` | PATCH | `/app/v3/api/scaffolds/{scaffoldUuid}` | Update the caller's application scaffold listing |
| app | `scaffolds.versions.create` | POST | `/app/v3/api/scaffolds/{scaffoldUuid}/versions` | Add a version to the caller's application scaffold |
| app | `scaffolds.versions.list` | GET | `/app/v3/api/scaffolds/{scaffoldUuid}/versions` | List versions of the caller's application scaffold |
| app | `signingIdentities.create` | POST | `/app/v3/api/signing_identities` | Create a signing identity (secret reference only) |
| app | `signingIdentities.list` | GET | `/app/v3/api/signing_identities` | List tenant signing identities |
| app | `signingIdentities.retrieve` | GET | `/app/v3/api/signing_identities/{signingIdentityId}` | Retrieve a signing identity |
| app | `sourceRepositories.create` | POST | `/app/v3/api/apps/{appId}/source_repositories` | Bind a Git source repository to an app |
| app | `sourceRepositories.list` | GET | `/app/v3/api/apps/{appId}/source_repositories` | List source repositories of an app |
| app | `sourceRepositories.retrieve` | GET | `/app/v3/api/apps/{appId}/source_repositories/{sourceRepositoryId}` | Retrieve a source repository |
| app | `storageSnapshots.list` | GET | `/app/v3/api/apps/{appId}/storage_snapshots` | List daily resident-storage snapshots of an app |
| app | `updateConfig.retrieve` | GET | `/app/v3/api/updates/config` | Public update configuration for one client identity |
| app | `updateDownload.redirect` | GET | `/app/v3/api/updates/download/{productKey}/{platform}/{architecture}/{channel}` | Stable redirect to the installer or store page for one update target |
| app | `updateFeed.retrieve` | GET | `/app/v3/api/updates/feed/{productKey}/{platform}/{architecture}/{channelFile}` | electron-updater manifest for one application update target |
| app | `updateTargets.delete` | DELETE | `/app/v3/api/apps/{appId}/update_targets/{platform}/{architecture}` | Delete one update target |
| app | `updateTargets.list` | GET | `/app/v3/api/apps/{appId}/update_targets` | List one application's update targets |
| app | `updateTargets.release.publish` | POST | `/app/v3/api/apps/{appId}/update_targets/{platform}/{architecture}/releases/publish` | Publish one version on the target's current or stated channel |
| app | `updateTargets.releases.list` | GET | `/app/v3/api/apps/{appId}/update_targets/{platform}/{architecture}/releases` | List one target's release history, newest first |
| app | `updateTargets.releases.rollback` | POST | `/app/v3/api/apps/{appId}/update_targets/{platform}/{architecture}/releases/{version}/rollback` | Roll one target back to an earlier published version |
| app | `updateTargets.retrieve` | GET | `/app/v3/api/apps/{appId}/update_targets/{platform}/{architecture}` | Read one update target |
| app | `updateTargets.rollout.publish` | POST | `/app/v3/api/apps/{appId}/update_targets/{platform}/{architecture}/rollout/publish` | Change rollout percentage or state without publishing a version |
| app | `updateTargets.summary.retrieve` | GET | `/app/v3/api/apps/{appId}/update_targets/summary` | Per-platform update rollup rendered on the application list row |
| app | `updateTargets.update` | PUT | `/app/v3/api/apps/{appId}/update_targets/{platform}/{architecture}` | Create the target when absent and patch the supplied fields otherwise |
| app | `uploadSessions.cancel` | POST | `/app/v3/api/upload_sessions/{uploadSessionId}/cancel` | 取消上传会话 |
| app | `uploadSessions.complete` | POST | `/app/v3/api/upload_sessions/{uploadSessionId}/complete` | 完成上传会话 |
| app | `uploadSessions.create` | POST | `/app/v3/api/upload_sessions` | 创建 Drive-backed 包上传会话 |
| app | `uploadSessions.retrieve` | GET | `/app/v3/api/upload_sessions/{uploadSessionId}` | 获取上传会话 |
| app | `usageEvents.list` | GET | `/app/v3/api/usage_events` | List tenant usage metering events |
| backend | `apps.factoryReconciliation.list` | GET | `/backend/v3/api/apps/factory_reconciliation` | 工厂跨模块引用对账 |
| backend | `apps.identityProvision` | POST | `/backend/v3/api/apps/{appId}/identity_provision` | 重试应用身份开通 |
| backend | `apps.list` | GET | `/backend/v3/api/apps` | 获取应用台账列表 |
| backend | `apps.updateTarget.delete` | DELETE | `/backend/v3/api/apps/{appId}/update_targets/{platform}/{architecture}` | Delete one update target |
| backend | `apps.updateTarget.list` | GET | `/backend/v3/api/apps/{appId}/update_targets` | List one application's update targets |
| backend | `apps.updateTarget.releases.list` | GET | `/backend/v3/api/apps/{appId}/update_targets/{platform}/{architecture}/releases` | List one target's release history, newest first |
| backend | `apps.updateTarget.releases.publish` | POST | `/backend/v3/api/apps/{appId}/update_targets/{platform}/{architecture}/releases/publish` | Publish one version on the target's current or stated channel |
| backend | `apps.updateTarget.releases.rollback` | POST | `/backend/v3/api/apps/{appId}/update_targets/{platform}/{architecture}/releases/{version}/rollback` | Roll one target back to an earlier published version |
| backend | `apps.updateTarget.retrieve` | GET | `/backend/v3/api/apps/{appId}/update_targets/{platform}/{architecture}` | Read one update target |
| backend | `apps.updateTarget.update` | PUT | `/backend/v3/api/apps/{appId}/update_targets/{platform}/{architecture}` | Create the target when absent and patch the supplied fields otherwise |
| backend | `apps.updateTargetsRollout.publish` | POST | `/backend/v3/api/apps/{appId}/update_targets/{platform}/{architecture}/rollout/publish` | Change rollout percentage or state without publishing a version |
| backend | `apps.updateTargetsSummary.retrieve` | GET | `/backend/v3/api/apps/{appId}/update_targets/summary` | Per-platform update rollup rendered on the application list row |
| backend | `auditLogs.list` | GET | `/backend/v3/api/audit_logs` | 获取审计日志列表 |
| backend | `clusters.create` | POST | `/backend/v3/api/node_clusters` | 创建节点集群 |
| backend | `clusters.list` | GET | `/backend/v3/api/node_clusters` | 获取节点集群列表 |
| backend | `clusters.update` | PUT | `/backend/v3/api/node_clusters/{clusterId}` | 更新节点集群 |
| backend | `configs.create` | POST | `/backend/v3/api/nginx/configs` | 创建 Nginx 配置 |
| backend | `configs.deploy` | POST | `/backend/v3/api/nginx/configs/{configId}/deploy` | 部署 Nginx 配置 |
| backend | `configs.list` | GET | `/backend/v3/api/nginx/configs` | 获取 Nginx 配置列表 |
| backend | `configs.retrieve` | GET | `/backend/v3/api/nginx/configs/{configId}` | 获取 Nginx 配置详情 |
| backend | `configs.update` | PUT | `/backend/v3/api/nginx/configs/{configId}` | 更新 Nginx 配置 |
| backend | `configs.validate` | POST | `/backend/v3/api/nginx/configs/{configId}/validate` | 校验 Nginx 配置 |
| backend | `create` | POST | `/backend/v3/api/source_events` | Ingest a Git webhook push event and trigger builds |
| backend | `entitlements.list` | GET | `/backend/v3/api/entitlements` | List Commerce-backed entitlement projections |
| backend | `list` | GET | `/backend/v3/api/source_events` | List ingested Git webhook events |
| backend | `run` | POST | `/backend/v3/api/retention/run` | Apply platform retention policies |
| backend | `runtime.reload` | POST | `/backend/v3/api/nginx/reload` | 热加载 Nginx |
| backend | `runtime.retrieve` | GET | `/backend/v3/api/nginx/status` | 获取 Nginx 状态 |
| backend | `scaffolds.categories.create` | POST | `/backend/v3/api/scaffold_categories` | 创建脚手架分类 |
| backend | `scaffolds.categories.delete` | DELETE | `/backend/v3/api/scaffold_categories/{categoryUuid}` | 删除脚手架分类 |
| backend | `scaffolds.categories.list` | GET | `/backend/v3/api/scaffold_categories` | 获取脚手架分类列表 |
| backend | `scaffolds.categories.retrieve` | GET | `/backend/v3/api/scaffold_categories/{categoryUuid}` | 获取脚手架分类详情 |
| backend | `scaffolds.categories.update` | PATCH | `/backend/v3/api/scaffold_categories/{categoryUuid}` | 更新脚手架分类 |
| backend | `scaffolds.delete` | DELETE | `/backend/v3/api/scaffolds/{scaffoldUuid}` | 删除应用脚手架 |
| backend | `scaffolds.list` | GET | `/backend/v3/api/scaffolds` | 获取应用脚手架列表（全状态） |
| backend | `scaffolds.retrieve` | GET | `/backend/v3/api/scaffolds/{scaffoldUuid}` | 获取应用脚手架详情 |
| backend | `scaffolds.update` | PATCH | `/backend/v3/api/scaffolds/{scaffoldUuid}` | 审核或调整应用脚手架 |
| backend | `scaffolds.versions.list` | GET | `/backend/v3/api/scaffolds/{scaffoldUuid}/versions` | 获取应用脚手架版本列表 |
| backend | `scaffolds.versions.retrieve` | GET | `/backend/v3/api/scaffolds/{scaffoldUuid}/versions/{versionUuid}` | 获取应用脚手架版本详情 |
| backend | `servers.create` | POST | `/backend/v3/api/servers` | 注册服务器节点 |
| backend | `servers.list` | GET | `/backend/v3/api/servers` | 获取服务器节点列表 |
| backend | `servers.update` | PUT | `/backend/v3/api/servers/{serverId}` | 更新服务器节点 |
| backend | `signingIdentityHealth.list` | GET | `/backend/v3/api/signing_identity_health` | List signing identity expiry health |
| backend | `tlsAccounts.create` | POST | `/backend/v3/api/tls/accounts` | Create an ACME account binding |
| backend | `tlsAccounts.list` | GET | `/backend/v3/api/tls/accounts` | List ACME accounts of the tenant |
| backend | `tlsOrders.advance` | POST | `/backend/v3/api/tls/orders/{orderId}/advance` | Advance a certificate order one canonical state machine step |
| backend | `tlsOrders.challengeResult` | POST | `/backend/v3/api/tls/orders/{orderId}/challenge_result` | Record a challenge validation result |
| backend | `tlsOrders.create` | POST | `/backend/v3/api/tls/orders/{orderId}/versions` | Store the issued certificate version and complete the order |
| backend | `tlsOrders.fail` | POST | `/backend/v3/api/tls/orders/{orderId}/fail` | Fail a certificate order with a stable error code |

Operations: 177.
