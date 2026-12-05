# 证书存储与边缘解析体系设计（Certificate Store & Edge Resolution）

> 状态：已定稿，作为 `sdkwork-deployments` / `sdkwork-drive` / `sdkwork-webserver` /
> `sdkwork-cloudrouter` 四仓改造的共同权威。
>
> 决策来源：产品方明确要求 —— 生成证书的**所有文件**都必须保存在 `sdkwork-drive`，
> 以便 `sdkwork-webserver` 读取；除创建者、证书生成人员、admin 与 `sdkwork-webserver`
> 之外任何人不可访问；证书空间按租户划分，并按组织与用户分离目录；同一域名存在多张证书
> 时，使用**最新开启**的那一张解析。

---

## 1. 目标与不变量

### 1.1 目标

1. 证书生成的**全部文件**写入 Drive，Drive 为唯一权威存储。
2. 任何人除了四类主体（创建者 / 生成人员 / admin / webserver）之外无法读取。
3. webserver 按**域名或 IP** 从 Drive 加载证书，不依赖本地文件挂载。
4. 同一域名多张证书时，按**启用状态**选择，取最新开启的那张。
5. 证书可随时**开启或关闭**，切换即时生效。

### 1.2 不变量（实现必须保持）

| 编号 | 不变量 |
|---|---|
| INV-1 | 一个证书版本归档的文件集恒为 6 个：`cert.pem` `chain.pem` `root.pem` `fullchain.pem` `privkey.pem` `manifest.json` |
| INV-2 | 归档目录路径是证书身份的纯函数，重试必落在同一目录 |
| INV-3 | 私钥只出现在 Drive 对象与 Drive 私有空间内，不写入任何日志、响应体、事件或错误详情 |
| INV-4 | 未被授权的 SNI 名不返回任何证书，握手失败——绝不回落到其它租户的证书 |
| INV-5 | 同一域名的解析结果在任一时刻是唯一的、确定的 |
| INV-6 | `manifest.json` 与实际写入的文件集合逐项一致 |

---

## 2. 存储模型

### 2.1 物理层（既有，不改）

Drive 的对象权威记录在 PostgreSQL：

```
dr_drive_storage_object(storage_provider_id, bucket, object_key, checksum_sha256_hex, ...)
```

实际字节存放在对象存储（本环境为腾讯 COS）。object key 形如：

```
{storage_root_prefix}/sdkwork-drive/uploader/tenants/{tenant}/organizations/{org}/
  users/{user}/spaces/{space_id}/actors/{actor_type}/{actor_id}/
  scene/certificate_archive/source/deploy.certificate/profile/{profile}/
  dt/{YYYY-MM-DD}/nodes/{node_id}/uploads/{upload_item_id}/content
```

`object_key` 含随机 `upload_item_id`，**不可由域名推导**。因此按域名加载必须靠索引查表，
不能靠拼路径（见 §4）。

### 2.2 空间层：每租户一个证书空间

```
id            : deploy-certificate-space-{tenant_id}
space_type    : certificate
display_name  : 证书库
owner_subject : app / app:sdkwork-deploy:system      （上传主体）
```

一个租户恰好一个证书空间。组织与用户通过**目录层级**分离（§2.3），不通过空间数量。

### 2.3 目录层：组织 / 用户分离

在证书空间根下，按归属分两级目录，再落到证书：

```
证书库/                                                ← 租户证书空间
  org/{organization_id}/                               ← 组织维度（无组织时为 org/_none）
    user/{actor_id}/                                   ← 创建者维度（系统生成时为 user/_system）
      {sanitize(certName)}-{certId[..8]}/              ← 证书身份
        v{versionNo}-{notAfter}/                       ← 版本
          cert.pem
          chain.pem
          root.pem
          fullchain.pem
          privkey.pem                                  ← 新增
          manifest.json
        state.json                                     ← 新增：启用状态与当前版本
```

规则：

- `organization_id` 缺失时使用 `_none`；`actor_id` 缺失（系统/自动续期）时使用 `_system`。
- 目录名分段只允许 `a-z 0-9 . - _`，其余替换为 `-`，折叠连续分隔符，去除首尾分隔符。
- **每个分段长度上限 64 字节**，超长从尾部截断（不截断 uuid 前缀）。
- 目录节点 id 是路径的确定性函数：

```
cert-org-{tenant}-{org}
cert-user-{tenant}-{org}-{actor}
cert-segment-{tenant}-{org}-{actor}-{certFolder}
cert-version-{tenant}-{org}-{actor}-{certFolder}-{versionNo}
```

创建遇 `Conflict` 视为成功（幂等），复用确定性 id。

### 2.4 版本文件集

| 文件 | 媒体类型 | 说明 |
|---|---|---|
| `cert.pem` | `application/x-pem-file` | 叶子证书 |
| `chain.pem` | `application/x-pem-file` | 中间 CA，按签发顺序；可为空（自签场景） |
| `root.pem` | `application/x-pem-file` | 根证书 |
| `fullchain.pem` | `application/x-pem-file` | 叶子在前，TLS 终结器直接加载；**最后写** |
| `privkey.pem` | `application/x-pem-file` | 私钥；写入顺序在其前 |
| `manifest.json` | `application/json` | 元数据清单，最后写 |

写入顺序：`cert.pem` → `chain.pem` → `root.pem` → `privkey.pem` → `fullchain.pem` →
`manifest.json`。

> 顺序理由：任何中断都必须让「TLS 终结器会加载的文件」或「清单」缺失，使不完整版本
> 一眼可见，而不是出现「能加载但清单声称的文件不存在」的状态。

### 2.5 manifest.json 契约

```jsonc
{
  "schemaVersion": 2,                  // 2 起包含私钥，读取方须据此判断
  "certificateId": "<uuid>",
  "certificateVersionId": "<uuid>",
  "certName": "example.com",
  "orderId": "<uuid>",                 // 导入版本省略
  "versionNo": 2,
  "caProfile": "LETS_ENCRYPT_PRODUCTION",
  "issuer": "C=US, O=..., CN=R11",
  "subject": "CN=example.com",
  "identifiers": ["example.com", "*.example.com"],
  "notBefore": "2026-11-24T09:00:00Z",
  "notAfter": "2027-02-22T09:00:00Z",
  "serialSha256": "…",
  "fingerprintSha256": "…",
  "spkiSha256": "…",
  "chainSha256": "…",
  "keyAlgorithm": "ECDSA",
  "containsPrivateKey": true,          // 新增
  "owner": {                            // 新增：归属，用于审计与隔离核对
    "organizationId": "9",
    "actorId": "377816760880988160"
  },
  "bundle": ["cert.pem","chain.pem","root.pem","privkey.pem","fullchain.pem","manifest.json"],
  "archivedAt": "2026-11-24T10:22:35Z"
}
```

摘要字段一律取自已存储的数据库行，**不重新计算**，避免清单与行出现两种说法。

### 2.6 state.json 契约（启用状态索引）

放在**证书目录**下（不是版本目录），表示「这张证书现在处于什么状态」：

```jsonc
{
  "schemaVersion": 1,
  "certificateId": "<uuid>",
  "enabled": true,
  "activeVersionId": "<certificate version uuid>",   // 显式指定的版本；缺省取最新版本
  "identifiers": ["example.com", "*.example.com"],   // 冗余副本，供无 manifest 时快速索引
  "updatedAt": "2026-12-05T06:00:00Z",
  "updatedBy": "user:377816760880988160"
}
```

语义：

- `enabled = false`：该证书不参与 SNI 解析（关闭）。
- `enabled = true` 且 `activeVersionId` 存在：优先使用该版本。
- `enabled = true` 且 `activeVersionId` 缺省：使用该证书 `notAfter` 最新的版本。

---

## 3. 访问控制（私有性）

### 3.1 主体矩阵

| 主体 | 空间可见 | 读 | 写 |
|---|---|---|---|
| 创建者（`user:{actor_id}`） | ✅ | ✅ | ✅（自己的目录） |
| 证书生成人员（同 org 的运维） | ✅ | ✅ | ❌ |
| admin（`group`/`organization` 管理组） | ✅ | ✅ | ✅ |
| `sdkwork-webserver`（`app`） | ✅ | ✅ | ❌ |
| 其他用户 / app | ❌ | ❌ | ❌ |

### 3.2 Drive ACL：能力已具备，缺的是授权记录

核查 `sdkwork-drive` 的 `domain::permission_role`：角色链**已经完整**——

```
reader(1) < commenter(2) < writer(3) < owner(4)
```

`drive_role_satisfies(effective, required)` 按 rank 比较，因此 `reader` 天然满足只读、
且不满足写。生产库 `dr_drive_node_permission` 里只看到 `owner`，是**没有写入过其它角色的
授权记录**，不是缺少角色定义。**因此 Drive 侧无需改代码。**

授权落点（部署配置，非代码）：

- webserver：证书空间根节点上写一条 `subject_type=app`、
  `subject_id=app:sdkwork-webserver:*`、`role=reader`，`inherited=true` 覆盖整棵树。
- admin：`subject_type=group|organization`，`role=owner|writer`。
- 创建者：目录建立时授予 `user/{actor_id}` 的 `owner`。

> 待办：这三条授权目前需要运维在部署时写入；控制面在 `ensure_folder` 时尚未自动授予。
> 自动授予属于 Drive 写入方的职责扩展，需产品确认后另行实施。

---

## 4. 解析体系（webserver）

### 4.1 为什么必须查索引

`object_key` 含随机 upload item id，不可推导。webserver 必须：

```
SNI / IP → 索引中的域名 → 证书 → 版本 → dr_drive_storage_object → (bucket, object_key) → COS
```

### 4.2 权威与缓存：两个平面，一条投影

**权威是 Drive 的对象存储**，本地 `/opt/deploy/drive/certificates` 是**缓存**。两者职责
必须分清，否则会得到"盘上有、解析器看不见"或"盘上有、但不是最新的"两类故障。

```
dr_drive_storage_object            ← 权威：bucket + object_key + checksum
        │  缓存投影（本设计新增）
        ▼
<cache root>/org-*/user-*/*/v*/{fullchain.pem,privkey.pem}
<cache root>/org-*/user-*/*/state.json
        │  扫描（drive_certificates）
        ▼
rustls SNI 解析器
```

投影由 `data_plane/drive_certificate_sync.rs` 承担，**与数据面同生命周期启动**：

| 策略 | 行为 |
|---|---|
| 触发 | 默认 30s 一轮，可用 `SDKWORK_WEBSERVER_DRIVE_CERTIFICATE_SYNC_INTERVAL_SECS` 调（5–3600） |
| 增量判定 | 按 `dr_drive_storage_object.checksum_sha256_hex` 比对本地字节，**不是时间戳**：Drive 的记录跨重启有效，热缓存零下载 |
| 原子性 | 先写临时兄弟文件再 `rename`，扫描器永远不会读到半个 `privkey.pem` |
| 失败策略 | 某张证书失败只计数跳过，**保留其旧缓存**；整轮读取失败则整轮作废，绝不以"读不到"为由撤下在用证书 |
| 修剪 | 只有成功读到权威索引的一轮才修剪；且只删 `org-*/user-*/*` 下本投影拥有的目录，扁平 bundle 目录不碰 |
| 边界 | 单轮最多 `max_certificates` 张、`timeout` 秒；超时只记日志，缓存继续服务 |
| 权限 | `privkey.pem` 落盘即 `0600` |

只缓存握手所需的 `fullchain.pem` + `privkey.pem`：其余文件随时可从 Drive 取，缓存它们
只会让每轮要多校验的字节翻倍。`state.json` 每轮重写，因为它的 `enabled` 是运维的实时
答复，不属于任何一个 bundle。

**域名关联关系**经此贯通：`deploy_certificate_identifier` → 投影写入 `state.json` 的
`identifiers` → 扫描器按名建索引 → SNI 命中。证书"覆盖哪些域名"只有一个来源。

### 4.3 解析算法

```
resolve(server_name):
  候选 = 索引中 identifiers 覆盖 server_name 的证书
         （精确名 > 通配 > 正则，三者不混排）
  候选 = 候选.filter(state.enabled == true)
  若空 → 无证书（握手失败）                      // INV-4
  候选.sort by (state.activeVersionId 显式优先)
           then (version.notAfter desc)
           then (version.notBefore desc)
           then (certificateId asc)               // 决定性，与扫描顺序无关
  取第一个                                       // INV-5
```

### 4.3.1 IP 访问的真实边界（重要）

「按域名或 IP 访问」中，**按域名解析已实现；按 IP 的 TLS 证书选择在当前架构下不可达**，
原因是协议边界而非实现遗漏：

1. SNI（RFC 6066）的 `host_name` **只允许 DNS 名**，禁止 IP 字面量，因此不存在"用 IP 做
   SNI 查询"这回事。现有 `normalize_tls_server_name` 在文档中明确拒绝 IP 并说明了理由。
2. 无 SNI 的连接只能落到"监听器默认证书"。当前解析器**刻意 fail-closed**（
   `client_hello.server_name()?`），以避免把某租户的证书发给未授权主机——这正是
   INV-4 要求的。
3. 签发侧也只发 DNS 标识：ACME 引擎固定使用 `Identifier::Dns`，控制面的标识校验要求
   含点且仅允许 `[a-z0-9-]`，不会产生 `iPAddress` SAN。

所以按 IP 提供 TLS 需要三处联动改造（引擎支持 iPAddress SAN、契约接受 IP 标识、
监听器引入显式默认证书），且**必须伴随默认证书的授权语义**，否则会打开
"任意 SNI-less 客户端拿到某张证书"的口子。这是独立的产品决策，不在本次范围。

当前可用的 IP 相关能力：

- 客户端可以用 IP 访问**已配置**的监听器；能否拿到证书取决于该监听器是否配置了默认证书
  （既有能力，与本设计无关）。
- 域名解析路径（本次交付）不受影响。

### 4.4 刷新

- 对象存储在远端，`read_dir` 不可用，改为**带 TTL 的索引缓存**（默认 30s，可配）。
- 变更可通过既有 SIGHUP 触发立即刷新。
- 刷新仅在指纹集合变化时原子替换索引（沿用现有 `ArcSwap` 语义）。

---

## 5. 仓库改动清单

### 5.1 `sdkwork-deployments`

| 位置 | 改动 |
|---|---|
**已完成**（✅ 表示已落地并验证）：

| 位置 | 改动 |
|---|---|
| ✅ `layout.rs` | `ARCHIVED_BUNDLE_FILES` 含 `PrivateKey`；`archived_bundle_file_names`（5 PEM + manifest）；`organization_folder_name`/`user_folder_name`/`owner_segment`；`CertificateArchiveState` + `STATE_FILE_NAME`；manifest `schemaVersion=2` 加 `containsPrivateKey`/`owner` |
| ✅ `bundle_policy.rs` | `archive_bundle_files` 含私钥；`PUBLIC` 改为**被拒绝**（无法服务握手），`FULL` 为唯一策略 |
| ✅ `in_process.rs` | `resolve_archive_folders` 返回 `ResolvedArchiveFolders`（org/user/cert/version 四层 + 带 owner scope 的 node id）；`store_certificate_state` 写 `state.json`；`put_archive_file` 抽出以便 state 用证书级幂等键 |
| ✅ `memory.rs` | 同步三级目录与状态存储，测试可断言 |
| ✅ `selection.rs` | **默认改为 `drive`**；bundle 默认 `FULL`；`PUBLIC` 启动即报错 |
| ✅ `certificate_archive.rs` | 归档成功即写 `state.json`（enabled=true + activeVersionId）；新增 `set_certificate_activation` |
| ✅ `repository.rs` / `tls_control.rs` | `claim` 携带 `organization_id`/`actor_id`；`certificate_archive_ownership_repo`；`set_certificate_serving_repo`；归档完成置 `enabled=TRUE` |
| ✅ `dto.rs` | `CertificateResponse.enabled`、`CertificateActivationResponse`、`UpdateCertificateActivationRequest`、`CertificateArchiveClaim` 归属字段 |
| ✅ `app_ports.rs` / `app.rs` / `routes.rs` / `paths.rs` | `PATCH /app/v3/api/certificates/{certificateId}/activation` |
| ✅ 迁移 `0030_deploy_certificate_serving` | `deploy_certificate_archive.enabled` + 索引；基线 DDL 同步 |
| ✅ `openapi.yaml` | 新 operation + 两个 schema + `enabled` 属性 |

### 5.2 `sdkwork-drive`

**无需改动。** 角色链 `reader < commenter < writer < owner` 已实现并有单测；证书空间类型
`certificate` 已存在；节点授权接口已支持任意 `subject_type`。§3.2 的授权只是数据。

仅当要"控制面建目录时自动授予"时才需要扩展该仓库（见 §3.2 待办）。

### 5.3 `sdkwork-webserver`

**已完成**（均在 `drive_certificates.rs`）：

| 改动 | 说明 |
|---|---|
| ✅ 嵌套布局发现 | `collect_bundle_directories` + `collect_library_versions` 识别 `org-*/user-*/*/v*-*/`；扁平布局仍兼容；bundle id 为相对根路径 |
| ✅ `state.json` 读取 | `read_certificate_enabled` 从**证书层**读取；缺失/不可读/非 JSON 一律读为 enabled（向后兼容） |
| ✅ 启用优先 | `build_index` 直接 `filter(enabled)`：关闭的证书不进索引，"关闭即撤出"，不是降级排序 |
| ✅ 摘要纳入开关 | `bundle_digest` 含 `enabled`，否则只改开关不会触发索引替换 |
| ✅ 缓存重读开关 | PEM stat 未变时仍重读开关；修掉互斥锁重入死锁（guard 必须在插入前释放） |
| ✅ 缓存目录展平 | 嵌套 id 含 `/`，展平为 `-`，真实 id 由元数据保存并读回 |

**未做**：`tls_resolver.rs` 的排序未改动。原因是关闭语义已由"不进索引"实现，而
`activeVersionId` 的显式版本选择尚缺读取通路——当前每个版本各自成 bundle，索引按
notAfter 排序已等价于"最新版本"。显式固定版本属于后续增强。

**已完成**：对象存储 → 本地缓存的投影（`drive_certificate_sync.rs`）。权威是
`dr_drive_storage_object`，缓存根由 `SDKWORK_WEBSERVER_DRIVE_CERTIFICATE_ROOT` 指定；
数据面仍从本地缓存解析（握手不能等一次网络往返），但缓存由投影按 §4.2 的策略保持最新。
新增依赖 `sdkwork-drive-object-runtime` / `sdkwork-drive-storage-contract` /
`sdkwork-deploy-certificate-archive-port`，三者都挂在 `management` feature 下——
与 `sqlx` 同一门控，因为纯数据面构建没有数据库可读。

### 5.4 `sdkwork-cloudrouter`

**已完成**：

| 改动 | 说明 |
|---|---|
| ✅ service | `domainCenterService.updateCertificateActivation(id, enabled)`，走 `certificate.activation.update` |
| ✅ 列表开关 | 续期列内「对外提供」复选框，逐行切换；未签发的证书不显示开关 |
| ✅ 动作钩子 | `useCertificateListActions.setActivation`，成功后重读整页而非本地打补丁 |
| ✅ i18n | zh/en 双语 8 个键 |

---

## 6. 迁移与兼容

1. **旧版本目录**（无 `privkey.pem`、schemaVersion=1）继续可读；`state.json` 缺失时视为
   `enabled=true`、`activeVersionId` 缺省，解析行为等同于现状（notAfter 最新）。
2. **已归档证书**不自动补私钥；由「重新归档」命令或下次续期补齐。`manifest.json` 的
   `containsPrivateKey=false` 是明确的取值，不是错误。
3. 默认值调整：`SDKWORK_DEPLOY_CERTIFICATE_ARCHIVE` 缺省由 `off` 改为 `drive`；
   依赖「默认不归档」的部署须显式设置 `off`。

### 6.4 签发循环的运行形态（all-in-one 与拆分部署）

只有 `sdkwork-deploy-certificate-worker` 二进制会调用
`process_due_certificate_orders` / `drain_due_certificate_archive`。all-in-one 网关镜像
内嵌 `sdkwork-deploy-app-api` 并**配置了签发引擎**，却没有该二进制——于是订单只能被创建，
永远不会被推进，最终超时。

因此 `sdkwork-api-deployments-assembly` 在 `assemble_api_router_with_pool` 装配完成后
**在进程内启动同一循环**：

| 项 | 行为 |
|---|---|
| 去重 | `OnceLock` 保证每进程至多一条循环；拆分部署的 worker 二进制走自己的路径，不受影响 |
| 身份 | 优先读 `SDKWORK_DEPLOY_CERTIFICATE_ISSUANCE_WORKER_ID` / `SDKWORK_NODE_INSTANCE_ID`；缺失时用 `in-process:{host}:{pid}`，同进程稳定、跨副本唯一（这正是租约持有者需要的两条性质） |
| 配置 | 与 worker 二进制共用 `CertificateIssuanceWorkerConfig`，租约必须大于 ACME 操作超时的校验照旧 |
| 失败 | 配置不完整只记一条日志并跳过——API 面必须起得来，一个变量拼错不该拖垮控制面 |

> 该方案不新增容器、不改镜像：当前生产是 all-in-one 形态，拆分为独立 worker 容器是
> 后续可选演进（届时删掉这一个 spawn 即可，二进制路径已就绪）。

---

## 7. 验收

| 断言 | 方式 | 结果 |
|---|---|---|
| 全 6 文件进入归档计划 | `every_generated_file_reaches_the_plan`、`the_bundle_is_the_five_pem_files_plus_the_manifest` | ✅ |
| 重试落在同一目录 | `folders_resolve_deterministically_for_a_retry` | ✅ |
| 目录按 org/user 分离 | `two_users_and_two_organizations_never_share_a_folder`、`a_store_writes_every_file_under_the_owner_folders` | ✅ |
| 嵌套库布局可被边缘读到 | `a_nested_certificate_library_bundle_is_indexed` | ✅ |
| 同域名多证书区分 | `nested_bundles_of_the_same_name_are_distinct` | ✅ |
| 关闭后不再解析 | `a_disabled_certificate_does_not_answer_its_name` | ✅ |
| 重新开启即恢复 | `enabling_a_certificate_again_brings_its_name_back` | ✅ |
| 坏/缺 state.json 不倒置 | `an_absent_or_broken_state_file_reads_as_enabled` | ✅ |
| 归档后默认开启 | `a_new_version_activates_its_certificate` | ✅ |
| 迁移可应用 | DB 测试套件实际建库并迁移到 0030 | ✅ |
| 缓存目录与扫描器同构 | `the_cache_tree_matches_the_scanner_layout` | ✅ |
| 自动化落在保留段 | `automation_lands_under_the_reserved_segments` | ✅ |
| 增量按校验和不按时间 | `a_cached_file_is_reused_only_when_its_checksum_matches` | ✅ |
| 写入原子无残留 | `writing_through_a_temporary_file_leaves_no_partial_copy` | ✅ |
| 修剪不越界 | `pruning_removes_only_the_projection_owned_tree` | ✅ |
| 失败不撤下在用证书 | 失败分支保留旧缓存（`project_one` 错误只计数） | ✅ |

回归结果：

- `sdkwork-deploy-certificate-archive-port`：**50 passed**
- `sdkwork-intelligence-deploy-service`：**242 passed**
- `sdkwork-deploy-contract`：**85 passed**
- `sdkwork-routes-deploy-app-api`：全套通过（含 `domain_certificate_blocks`）
- 证书 DB 套件（dns01/renewal/settings/手动续期）：**26 passed**
- `sdkwork-api-webserver-standalone-gateway --lib`：**510 passed**
- admin-domain 前端：**165 passed**；typecheck / i18n / 响应封套 / layering 均通过

最终（加入缓存投影后）：

- `sdkwork-api-webserver-standalone-gateway --lib`：**522 passed**（新增 12 个投影测试）
- `sdkwork-deployments` 全工作区 `cargo check`：通过
- admin-domain 前端：**173 passed**
