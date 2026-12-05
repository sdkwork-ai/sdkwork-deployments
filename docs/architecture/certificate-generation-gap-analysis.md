# 证书生成能力：设计缺口与补全计划（商业化交付基线）

> 评审对象：`sdkwork-deployments`（控制面与签发）、`sdkwork-webserver`（边缘与 ACME 引擎）、
> `sdkwork-cloudrouter`（控制台）、`sdkwork-drive`（证书归档）。
>
> 结论：**当前不具备商业化交付条件**。存在 1 项使「租户级 CA 配置」完全失效的结构性缺陷，
> 以及 5 项会造成不可恢复运维后果的能力缺口。下文按阻断程度排序。

---

## P0 · 阻断交付

### P0-1 租户的 CA 配置不决定签发所用 CA

**证据**

1. `CertificateIssuanceRequest`（`certificate_issuance.rs`）字段只有
   `hostnames / cert_name / key_algorithm / dns01`，**没有任何 CA 或 directory 标识**。
2. `DeployService.certificate_issuer` 是部署级单例，由
   `certificate_issuance_from_env()` 依 `SDKWORK_DEPLOY_ACME_PROFILE` /
   `SDKWORK_DEPLOY_ACME_DIRECTORY_URL` 构造。
3. 订单创建只从 `deploy_acme_account` 取 `uuid` 绑定到订单；`ca_profile` 仅用于
   `ORDER BY` 排序偏好，**从不参与 CA 选择**。

**后果**

- 租户或证书声明 `LETS_ENCRYPT_PRODUCTION`，实际由环境变量决定；生产实测为
  `use_production=false`，即签出 **Let's Encrypt staging** 证书。
- 同一部署内**无法**让 A 租户走生产、B 租户走测试；「灵活配置」在架构上不成立。
- 控制台显示与证书实际来源不一致，属对外可见的错误陈述。

**补全设计**

1. `CertificateIssuanceRequest` 增加 `ca: CertificateAuthoritySelection`：
   ```rust
   pub struct CertificateAuthoritySelection {
       pub directory_url: String,
       pub eab: Option<ExternalAccountBinding>, // kid + hmac key 引用
   }
   ```
2. 订单在创建时把账户的 `directory_url` 固化到 `deploy_certificate_order`（新增列
   `account_directory_url`），使「这一单用哪个 CA」成为订单事实，而不是执行期的环境推断。
3. `AcmeCertificateIssuance` 由「单例配置」改为「按 directory 解析客户端 + 账号」；
   引擎的 `AcmeAccountStore` 已按 directory 键控，具备复用的基础。
4. 环境变量降级为**部署默认值**：仅当证书/账户未指定时使用，并在控制台标注
   「继承部署默认」。

**进度：机制已完成**

1. 订单认领查询携带账户的 `directory_url`（`CertificateOrderClaim.account_directory_url`）；
2. `CertificateIssuanceRequest` 增加 `ca_directory_url`，人工与管理两条路径都传入；
3. `AcmeCertificateIssuance` 由「固定签发器」改为**按 CA 目录解析**：

| 情形 | 行为 |
|---|---|
| 无账户目录 / 等于部署默认 | 用启动时构建的默认签发器 |
| 其它目录 | 按目录构建一次并缓存（账号存储本就按 directory 键控，不会重复注册账号） |
| 目录无法构建 | `CERTIFICATE_CA_UNAVAILABLE`，点名目录与原因 |

4. 环境变量降级为**部署默认值**：仅当订单没有指明 CA 时生效。

目录比较做了归一化（去尾斜杠、忽略大小写），使缓存键与「是否等于默认」的判定一致——
否则同一目录会建出两个签发器，进而向 CA 注册第二个账号，白白消耗账号配额。

**剩余验收（需部署后执行）**：同一部署内两个租户分别用 production / staging 账户各签一张，
证书 issuer 与 `directory_url` 对应；切换环境变量不影响已绑定证书。

---

### P0-2 ACME 账户无法停用/重新启用/更正

**证据**：`DeployAppApi` 只有 `list_acme_accounts` / `create_acme_account`；无 update、
无 status 变更。后台管理面同样只有 list + create。

**后果**：叠加 P0-1 的「一个 profile 一个活动账户」规则后，**建错即锁死**——

- 邮箱写错、profile 选错，只能改数据库；
- 想从 staging 切到 production，无法停用旧的 staging 账户；
- 这正是我上一轮引入拒绝重复后放大的运维风险，必须在同版本内补齐。

**补全设计**：`PATCH /app/v3/api/acme_accounts/{accountId}`，字段
`status: ACTIVE|DISABLED`、`contactEmail`；规则：

| 操作 | 约束 |
|---|---|
| DISABLED → ACTIVE | 若同 profile 已有其它 ACTIVE，拒绝并指名 |
| ACTIVE → DISABLED | 允许；返回**依赖该账户的证书数量**，让操作者知道影响面 |
| 改 contactEmail | 允许；不影响已签发证书 |

---

## P1 · 商业化必备

### P1-1 CA 账号凭据必须存数据库（设计修正）

**原方案（已废弃）**：用 `SDKWORK_DEPLOY_ACME_ACCOUNT_ROOT` 指向目录做加密文件存储，
并在类生产环境未配置时拒绝启动。

**废弃原因**：`AcmeAccountStore` 契约只按 `directory_url` 键控，**没有租户维度**，
即这是「部署级、每个 CA 目录一个账号」。用文件存储有两个硬伤：

1. **多副本会各注册一个账号**：容器本地盘不共享，N 个副本 → N 个 CA 账号，直接消耗
   「每 IP 每 3 小时 50 个」的账号创建配额，且 CA 侧的历史与限流归属被拆散。
2. **与数据库脱节**：账号身份不随备份/迁移走，灾难恢复后等于换了账号。

**正确设计（已实现）**：新增 `deploy_acme_account_credential` 表，按 CA 目录存储凭据密文。

```sql
CREATE TABLE deploy_acme_account_credential (
    directory_url           TEXT PRIMARY KEY,
    credentials_ciphertext  BYTEA NOT NULL,   -- AES-256-GCM，密钥由服务既有 secret key 派生
    created_at              TIMESTAMPTZ NOT NULL,
    updated_at              TIMESTAMPTZ NOT NULL
);
```

要点：

| 项 | 决定 |
|---|---|
| 键 | `directory_url`（与引擎契约一致），不是租户 |
| 加密 | 复用 `sdkwork_utils_rust::{aes_gcm_encrypt, derive_aes_256_key}`，密钥取服务已有的 secret key，**不新增环境变量** |
| 实现位置 | `sdkwork-deploy-service-host`（已同时依赖 acme-service 与数据库池），避免 repository 层反向依赖引擎契约 |
| 装配 | `certificate_issuance_from_env` 改为接收 `PgPool` + secret key；`MemoryAcmeAccountStore` 仅保留给单元测试 |
| 可见性 | 控制台「账户」面板显示凭据是否已落库（P1-2 一并做） |

**为什么加密**：数据库备份、只读副本、运维查询都可能接触到该行；明文私钥等同于把 CA
账号交给任何有查询权限的人。密钥留在 secret 通道，密文进数据库，两者分离。

**实现落点**

| 部件 | 位置 |
|---|---|
| 表 | `database/migrations/postgres/0033_deploy_acme_account_credential.up.sql` |
| 存储 | `crates/sdkwork-deploy-service-host/src/acme_account_store_db.rs`（`DatabaseAcmeAccountStore`） |
| 装配 | `certificate_issuance_from_env(&PgPool)`；密钥读 `SDKWORK_DEPLOY_CERTIFICATE_MASTER_KEY_FILE`（既有变量，不新增） |
| 类型导出 | `sdkwork-webserver-acme-service` 补 `pub use instant_acme::AccountCredentials`——trait 签名本身用它，消费方必须能命名 |
| 回归 | `crates/sdkwork-deploy-service-host/tests/acme_account_store_db_postgres.rs`（3 项：密文不含明文且可复原、按目录隔离、换密钥即报错） |

无 master key 时退化为内存存储并告警；生产已由 `SDKWORK_DEPLOY_CERTIFICATE_MASTER_KEY_FILE`
的既有校验拒绝启动，因此不会静默退化。

### P1-2 引擎生效 CA 对操作者不可见

控制台显示账户 profile，但不显示引擎实际会用哪个 CA，两者不一致时无任何提示。
**补全**：新增只读信息位（如 `GET /app/v3/api/acme_accounts/effective`），返回
`deployment_default_profile` 与每个账户的 `effective` 判定；不一致时界面告警。

### P1-3 证书无法改绑账户（核心逻辑已实现）

证书固定账户（已实现），账户停用后若不能改绑，唯一出路是删证书或改 SQL——这正是
「一 profile 一账户」规则必须配一个逃生口的原因。

**已实现**：`rebind_certificate_account_repo`（仓储层 + 端口 + DB 回归）。

| 规则 | 理由 |
|---|---|
| 在途订单阻止改绑 | 未终结的订单属于旧账户；在其下方换账户，会让完成流程去跟一个没开过该订单的 CA 对话 |
| `ca_profile` 跟随账户 | 该字段是控制台展示与运维判断「哪家 CA 签的」的依据，只搬 pin 不搬它，行描述就失真 |
| 目标必须本租户且 `ACTIVE` | 指向停用账户会让下一次订单因非自选原因失败 |
| 目标与现值相同则拒绝 | 返回「成功但没变」比拒绝更糟 |

错误码：`CERTIFICATE_ACCOUNT_REBIND_IN_FLIGHT` / `_TARGET_INVALID` / `_UNCHANGED`。

**剩余**：`POST /app/v3/api/certificates/{id}/account` 路由与契约、控制台操作入口。

### P1-4 吊销流程未闭环（数据层已实现）

引擎有 `revoke.rs`，但此前没有记录与状态流转：`REVOKED` 只是状态枚举里的一个值，列表又
直接隐藏该状态——于是「证书从列表消失」与「被删除」无法区分，运维答不出审计必问的
「是否吊销、何时、为何」。

**已实现**（迁移 0034 + `revoke_certificate_repo`）：

| 动作 | 理由 |
|---|---|
| 证书 `status=REVOKED` + `revoked_at` + `revocation_reason` | 列表隐藏吊销行，没有这两列，行与删除无异 |
| 当前版本 `status=REVOKED` | 只读版本的下游不会继续服务已被 CA 公布吊销的证书 |
| 归档 `enabled=FALSE` | 边缘据此撤下域名；Drive 的 `state.json` 由同一开关驱动，两者不会矛盾 |
| 原因为封闭集合 | 该值会作为 reason code 转给 CA，CA 不认识的 code 会让整次吊销失败 |
| 二次吊销拒绝 | 否则会用新原因/时间覆盖原始审计条目 |

两列成对写入（`CHECK` 约束）：只有时间无法解释，只有原因无法排序。

**已修正的跨边界缺陷**：初版原因集合包含 `UNSPECIFIED` 却缺少 `AFFILIATION_CHANGED`，
与引擎 `CertificateRevocationReason` 枚举（KeyCompromise / AffiliationChanged /
Superseded / CessationOfOperation / PrivilegeWithdrawn，无 Unspecified）不匹配。后果是
存下一个引擎无法映射的原因 → 吊销永远无法完成，同时挡住一次合法的吊销。现已把数据库
约束、基线 DDL 与仓储常量统一为该枚举的精确镜像。

**已实现（闭环）**

| 环节 | 行为 |
|---|---|
| 端口 | `CertificateIssuancePort::revoke_certificate(ca_directory, cert_pem, reason)`；默认实现即拒绝，因为「不能吊销」不能被读成「已吊销」 |
| 引擎 | 适配器按 `issuer_for(directory)` 选中**签过该证书的 CA**，并把原因映射为引擎的 reason code |
| 顺序 | 读材料取叶子证书 → **先调 CA** → 成功后才落库。CA 拒绝时证书继续服务，可重试 |
| 接口 | `POST /app/v3/api/certificates/{certificateId}/revoke`（`certificates.revoke`，`deploy.certificates.write`） |

先行检查用「含已吊销」的读取：普通读取会隐藏吊销行，已吊销的证书会看起来不存在，从而把
第二次吊销又送给 CA。

**剩余**：控制台吊销入口、吊销记录查询视图（当前吊销后从列表消失，只能靠数据库审计）。

### P1-5 归档 ACL 依赖人工授权

证书（含私钥）默认归档到 Drive，但 webserver 的只读授权需人工写
`dr_drive_node_permission`。缺授权时边缘读不到证书且无告警。
**补全**：归档完成后自动确保 `app:sdkwork-webserver` 的 `reader` 授权（`inherited`），
缺失时在控制台证书行上提示。

---

## P2 · 配置完整度

| 项 | 缺口 | 补全 |
|---|---|---|
| 密钥算法 | 证书可选 RSA/ECDSA，但账户级无默认 | 账户默认算法，证书继承 |
| 续期窗口 | 证书级 `renewBeforeDays` 已可编辑 | 增加租户级默认 |
| 挑战方式 | 证书可选 HTTP-01/DNS-01，但无手动/托管切换语义校验 | 建单时校验组合合法性并给出原因 |
| CA 目录 | API 接受任意 `directoryUrl` | ✅ 已实现：`expected_directory_for_profile` 强制 profile 与 directory 一致，未映射的 profile 直接拒绝 |
| 限流保护 | 无 | ✅ 已实现：订单创建前按账户统计 3 小时窗口内订单数，达到守卫值（250，CA 上限 300）即拒绝并说明窗口与计数 |

---

## 交付顺序（建议）

## 交付就绪矩阵（代码层面）

| # | 能力 | 实现 | 单元/DB 回归 |
|---|---|---|---|
| 1 | 账户 profile/directory 决定签发 CA | 按目录解析签发器 + 部署默认回退 | ✅ |
| 2 | 账户生命周期（停用/启用/改邮箱） | `PATCH /acme_accounts/{id}` | ✅ |
| 3 | 凭据入库 + 生效 CA 可见 | `deploy_acme_account_credential` + `GET /acme_account_environment` | ✅ |
| 4 | 证书改绑账户 | `PATCH /certificates/{id}/account` | ✅ |
| 5 | 吊销闭环 | 引擎 → 记录 → 版本 → 边缘开关 + 审计视图 | ✅ |
| 6 | 配置完整度 | profile/directory 强校验、新订单限流守卫 | ✅ |

**运行时证据**：`an_order_selects_the_issuer_for_its_own_directory`
真实构造两个 `CertificateIssuer` 并断言——绑定 staging 的订单拿到与默认不同的签发器、
同一目录重复解析返回同一实例（否则会向 CA 注册第二个账号）、尾斜杠与大小写差异仍归入
默认签发器。这是 P0-1 机制第一次被实际执行，而不只是被阅读。

**回归证据**：证书相关数据库测试 **46 项**（账户 13 / DNS-01 6 / 迁移回滚 3 / 设置 3 /
续期 15 / 吊销 4 / 手动续期 2）；控制台 **180 项**；边缘网关 **522 项**；
workspace check、响应封套、operation-pattern、crate naming、composition、layering、i18n 全过。

## 仍未就绪的运营项（代码之外）

| 项 | 状态 | 为什么不能算已完成 |
|---|---|---|
| 真实 CA 端到端 | ❌ | 从未与真实 ACME 服务器往返；现有证明止于类型与数据库 |
| 生产部署 | ❌ | 生产仍运行 0.1.185，不含本文任何改动 |
| 运营配置 | ❌ | `SDKWORK_DEPLOY_ACME_PROFILE`、master key、webserver 只读 ACL、首个账户均未设置 |

**在这四项完成前，本文所述能力仅在代码库中存在，不构成可交付的产品能力。**

## 上线执行清单

### 0. 交付完整性（已审计）

| 项 | 状态 |
|---|---|
| `Cargo.lock` 一致（`cargo metadata --locked`） | ✅ 构建可用 `--locked` |
| 迁移编号唯一、up/down 配对（0032/0033/0034） | ✅ |
| 无残留临时文件 | ✅ |

**已知缺口**：0007/0015/0016/0017/0019/0020/0022/0027 只有 up 没有 down（**既有问题**，非本轮引入）。这些迁移无法回滚。

### 1. 提交顺序（跨仓库约束）

`sdkwork-webserver` 必须先落地：本轮在 `sdkwork-webserver-acme-service` 补了
`pub use instant_acme::AccountCredentials`，而 deployments 的账号存储实现依赖该类型。
deployments 以 path 依赖引用同工作区兄弟仓库，CI 按 `agent.workflow.json` 克隆兄弟
仓库——**兄弟仓库未推送时 deployments 构建会失败**。

### 2. 版本与镜像

1. bump `sdkwork-api-cloud-gateway` 的 `release.currentVersion`（生产当前 0.1.185）
2. `bin/docker-image.sh build --image-tag <新版本>`
3. `bin/docker-deploy.sh upgrade --environment production --yes`

### 3. 运营配置（缺失则功能不可用）

| 变量 / 动作 | 作用 | 缺失后果 |
|---|---|---|
| `SDKWORK_DEPLOY_ACME_PROFILE=production` | 引擎默认 CA | 默认 staging，签出测试证书 |
| `SDKWORK_DEPLOY_CERTIFICATE_MASTER_KEY_FILE` | 账号凭据加密密钥 | 凭据无法入库，退化为内存（重启换账号） |
| `dr_drive_node_permission` 给 `app:sdkwork-webserver` 写 reader | 边缘读证书 | 证书归档后边缘读不到 |
| 域名中心登记首个 CA 账户 | 开单前置 | 所有签发返回 `NO_ACME_ACCOUNT` |

### 4. 端到端验收（建议先 staging）

1. 登记 `LETS_ENCRYPT_STAGING` 账户
2. 用一个真实可控域名申请证书，取 TXT → 发布 → 生成
3. 断言：`deploy_certificate_archive` 出现 `ARCHIVED`、`dr_drive_storage_object` 出现 6 条对象
4. 断言：边缘按域名返回该证书；关闭「服务」开关后不再返回
5. 吊销，断言列表移除、审计视图出现、边缘撤下
6. 将账户切到 `LETS_ENCRYPT_PRODUCTION` 重跑一次，确认证书签发者变化

1. **P0-1 + P0-2 + P1-2**（一个版本）：CA 选择生效、账户可管理、生效值可见。
2. **P1-1 + P1-3**：密钥持久化、证书改绑。
3. **P1-4 + P1-5**：吊销闭环、归档授权自动化。
4. **P2**：配置项补全与限流保护。

每一步都必须带：单元测试、数据库集成测试（真实 PostgreSQL + 迁移）、控制台测试、
契约门禁（响应封套 / operation-pattern / i18n / layering）。

## 当前已验证的基线（本版本）

- 证书全 6 文件（含私钥）归档到 Drive，org/user 分目录，默认 `drive`
- 边缘按 `state.json` 的 `enabled` 解析，同域名取启用者最新版本
- 证书固定 ACME 账户，重新签发复用同一账户（迁移 0032 + 5 项 DB 测试）
- 一个 profile 一个活动账户；重复创建被拒绝并指名
- 域名中心可列出/新建 CA 账户
- 证书 DB 套件 31 项、控制台 177 项、边缘 522 项全过
