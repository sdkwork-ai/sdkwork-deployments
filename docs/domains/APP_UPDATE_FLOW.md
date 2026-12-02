# 应用更新：检查、下载、安装的完整流程与返回结构

本页描述一次更新从「运营发布」到「设备上跑起新版本」的完整链路，以及每一跳的
返回结构。所有 JSON / YAML 样例都由
`crates/sdkwork-routes-deploy-app-api/tests/update_document_shapes.rs` 的真实序列化
产出（`cargo test --test update_document_shapes -- --nocapture` 可重新生成），不是
手写示意。

规范词表与协议见 [APP_UPDATE_STANDARD.md](./APP_UPDATE_STANDARD.md)。

---

## 1. 三个角色

| 角色 | 拥有什么 | 不拥有什么 |
| --- | --- | --- |
| **Deploy（服务端）** | 更新台账、渠道、灰度决策、清单生成、下载重定向 | 不安装、不重启、不校验设备签名 |
| **客户端（桌面 / 移动）** | 定时器、本地版本、安装包落盘、签名校验 | 不决定灰度、不决定版本 |
| **安装器（NSIS / 系统）** | 提权、文件替换、注册表、重启 | 不判断该不该更新 |

这条边界是整条链路能长期维护的前提：**谁能改什么，只有一个地方能改**。运营改灰度
不需要发版；客户端改协议需要发版；安装器不参与策略。

---

## 2. 发布侧：一次「发布」发生了什么

```
运营在弹窗点「发布版本」
        │
        ▼
POST /backend/v3/api/apps/{appId}/update_targets/{platform}/{arch}/releases/publish
  body: { version, downloadUrl, sha512, rolloutPercentage, minimumSupportedVersion, mandatory, ... }
        │
        ├─ 校验：交付标准与 (platform, deliveryKind) 配对可发布
        ├─ 校验：版本必须高于该渠道当前版本（否则提示用回滚）
        ├─ 校验：installer 类目标必须有 downloadUrl；store 类必须有 storeUrl
        ▼
单个事务：
  a. 同渠道当前记录 → status = superseded
  b. 插入新记录（status = published），记录「发布当时」的 minimumSupportedVersion
  c. 镜像到目标行（currentVersion / downloadUrl / publishedAt）
        │
        ▼
返回 UpdateReleaseResponse
```

三点值得注意：

1. **事务性**。a/b/c 同生共死。如果先标旧的 superseded 再插入失败，该渠道会没有
   当前版本——客户端会看到「没有更新」，而它刚刚被告知有过一版。
2. **下限按发布时快照**。`minimum_supported_version` 写进 release 记录，所以以后
   调高目标的下限，不会追溯性地把历史版本变成强制更新。
3. **回滚不是重发旧版本号**。回滚把当前记录标 `rolled_back`，再用旧版本的事实追加
   一条新记录。台账是一条直线，永远只追加。

---

## 3. 客户端检查更新

### 3.1 时序

```
┌─ 定时器 / 用户点「检查更新」 / 系统 resume ────────────────────────┐
│                                                                  │
│  ①  读 Deploy 配置                                               │
│     GET /app/v3/api/updates/config?product_key=&platform=        │
│         &architecture=                                           │
│     （channel / current_version 为可选参数：传了就能让服务端       │
│       直接判定强制更新；当前桌面端不传，自己比较版本）             │
│                                                                  │
│     优先级：新鲜缓存(30min) → 网络 → 陈旧缓存 → 打包内置清单      │
│     手动检查：绕过缓存 TTL 与灰度百分比                           │
│                                                                  │
│  ②  决策（服务端已做完，客户端只读结果）                          │
│     enabled=false / provider=none → 本次不检查（静默）            │
│     rolloutState=halted          → 停止采纳（静默）               │
│     supported=false              → 该平台不发布（静默）           │
│     灰度桶未命中                 → 保持当前版本，下轮再试（静默）  │
│                                                                  │
│  ③  应用 feed 到 electron-updater                                │
│     setFeedURL(generic, <manifestUrl 去掉文件名>)                 │
│     channel = doc.channel                                        │
│     allowPrerelease / allowDowngrade = doc.*                     │
│                                                                  │
│  ④  拉清单并比较版本                                              │
│     GET <feedUrl>/<channel>.yml   （mac 为 <channel>-mac.yml）    │
│     isUpdateAvailable && semver.gt(feed.version, app.version)     │
│                                                                  │
│  ⑤  进入 available 或 idle                                        │
└──────────────────────────────────────────────────────────────────┘
```

### 3.2 定时策略

| 参数 | 默认 | 说明 |
| --- | --- | --- |
| 基础间隔 | 600s | feed 的 `checkIntervalMinutes` 可在 `[1s, maxBackoff]` 内覆盖 |
| 退避上限 | max(间隔, 3600s) | 连续失败时 `delay *= 2` |
| 抖动 | ±20% | 避免整批设备同一秒打到一个 CDN 边缘 |
| 并发 | 单飞 | 同一时刻只有一个检查；手动与自动请求共享在途结果 |

失败**不会**把状态推到 `error` 弹窗然后卡住——只有手动检查的失败才会可见。

### 3.3 灰度分桶（为什么只有一个桶）

```
bucket  = sha256(product_key + "\0" + version + "\0" + install_id)[0] % 100
included = bucket < rollout_percentage
```

`install_id` 是首次运行时生成并持久化的随机 UUID。

因为 **version 参与哈希**，所以：放量从 10% 提到 20%，原本命中的设备仍然命中；
换一个版本会重新洗牌。

> 清单里**刻意不带 `stagingPercentage`**。electron-updater 会用另一套持久化 UUID
> （`stagingUserId`）独立算一次，两个桶不相关，20% 放量实际只会触达约 4%。一个决策
> 只能有一个 owner。

---

## 4. 下载流程

### 4.1 触发

| 场景 | 是否需要用户确认 |
| --- | --- |
| 手动检查发现新版本 | 是：先弹「发现新版本」，再下载 |
| 自动检查发现新版本 | 否：直接下到 `ready` |
| 强制更新策略命中 | 由强制更新窗口驱动（独立通道） |

### 4.2 时序

```
用户确认下载（或自动）
        │
        ▼
状态 → downloading (percent=0)
        │
        ▼
GET <manifest.files[0].url>
    · 若指向稳定重定向：
      GET /app/v3/api/updates/download/{product}/{platform}/{arch}/{channel}
      → 302 Location: <真实 CDN / 商店地址>   Cache-Control: no-cache
        │
        ├─ download-progress 事件 → percent 0..100 → 状态 downloading
        ├─ 100% → 状态 verifying（平台准备：解包 / 校验 / macOS 挂载）
        ▼
校验 sha512（electron-updater 内建）
        │
        ├─ 不匹配 → status=error, failedOperation=download → 可重试
        ▼
状态 → ready（安装包已就绪，等待安装授权）
```

下载失败会被归类，而不是把原始异常抛给用户：

| 分类 | 触发 |
| --- | --- |
| `download-space` | `ENOSPC` |
| `download-permission` | `EACCES` / `EPERM` / `EROFS` |
| `download-busy` | `EBUSY`（文件被占用） |
| `download-network` | `ERR_CONNECTION_*` / `ETIMEDOUT` / `ERR_NAME_NOT_RESOLVED` |
| `download` | 其余（含校验失败） |

> **ready 不是安装授权。** 下载完成只代表包在磁盘上。安装是另一次、带自己确认的
> 动作，因为安装会重启应用。

---

## 5. 安装流程

### 5.1 时序

```
状态 → installing
        │
        ▼
beforeRestart()  ── 前置检查，任一失败则退回 ready，不安装
  1. 命令队列 idle（等在途命令跑完）
  2. Host 探活：host.updateTasks('inspect')
        └─ 有运行中任务 → 弹「停止任务并更新 / 稍后」；选稍后则取消
  3. 全屏检测（macOS）：等退出全屏，超时则提示
  4. host.updateTasks('lock')：拒绝新的 HTTP 请求（含埋点）
        └─ 期间若有新任务启动 → tasks-changed，要求重新确认
  5. 关闭平台内嵌页（它持有即将失效的凭据）
  6. backend.stop()：优雅停止 Host
  7. 排空操作日志
        │
        ▼
quitAndInstall(true, true)
        │
        ▼
安装器接管进程（Windows: NSIS，perMachine → 安装器自带 requireAdministrator
清单 + electron-builder 打包的 elevate.exe 负责提权）
        │
        ▼
应用退出 → 文件替换 → 注册表/快捷方式 → 自动重新拉起
        │
        ▼
新版本首次启动：app.getVersion() 已变，下一次检查回到 idle
```

### 5.2 安装前置失败的处理

这一刻最容易出错的不是安装器，而是**应用正处于不该被打断的状态**。所以每一种前置
失败都有独立身份，且都保证 Host 被正确恢复：

| 失败 | 含义 | 恢复 |
| --- | --- | --- |
| `tasks-changed` | 确认后又起了新任务 | 要求重新确认 |
| `tasks-unavailable` | Host 不可用 | 保持 ready，下次可重试 |
| `stop-failed` | Host 非干净退出 | 不替换进程，报错 |
| `fullscreen-timeout` | macOS 未退出全屏 | 保持 ready |
| `stop-failed` 之外的异常 | 停止阶段抛出 | 解锁准入，不安装 |

`shellInstallerOwnsQuit` 标志保证：安装器接管退出后，应用自己的退出确认不会再拦一次。

---

## 6. 状态机

```
idle ──check──► checking ──┬─无更新──► idle
                           └─有更新──► available ──download──► downloading
                                                                     │
                                                          100% ──────┘
                                                                     ▼
                                                                verifying
                                                                     │
                                                                    ▼
                                                                 ready ──install──► installing ──► (进程退出)
                                                                     ▲
                                                                     └── 前置失败退回 ready

任意阶段失败 ──► error { failedOperation, failure, ... }  ──重试──► checking / downloading
```

`failedOperation` 区分 `check` / `download` / `install` / `configuration`，因为四者的
下一步动作完全不同：`check` 是「稍后再试」，`configuration` 是「去修配置文件」，
`download` 可以重试，`install` 需要先处理任务。

---

## 7. 返回结构（真实输出）

### 7.1 更新检查 · 配置文档

`GET /app/v3/api/updates/config?product_key=birdcoder-desktop&platform=windows&architecture=x64`

匿名可访问，`Cache-Control: public, max-age=60, stale-while-revalidate=300`。
以下是 `data` 部分：

```json
{
  "schemaVersion": "2026-12-02.sdkwork-app-update-target.v1",
  "productKey": "birdcoder-desktop",
  "appId": "9f1c2a7e-4b3d-4a1e-9c6f-2b8d5e0a1c33",
  "platform": "windows",
  "architecture": "x64",
  "supported": true,
  "enabled": true,
  "deliveryKind": "installer",
  "updateStandard": "electron-updater",
  "provider": "deployments",
  "channel": "stable",
  "allowedChannels": ["stable", "beta"],
  "currentVersion": "1.4.0",
  "releaseNotes": "Faster startup and a fixed update prompt.",
  "releaseNotesUrl": "https://birdcoder.com/releases/1.4.0",
  "downloadUrl": "https://cdn.birdcoder.com/app/BirdCoder-1.4.0-win-x64.exe",
  "manifestUrl": "https://api.birdcoder.com/app/v3/api/updates/feed/birdcoder-desktop/windows/x64/stable.yml",
  "minOsVersion": "10.0",
  "sha256": "3f786850e387550fdab836ed7e6dc881de23001b",
  "sizeBytes": "104857600",
  "minimumSupportedVersion": "1.2.0",
  "forceUpdate": false,
  "allowPrerelease": false,
  "allowDowngrade": false,
  "checkIntervalMinutes": 240,
  "rolloutPercentage": 20,
  "rolloutState": "active",
  "publishedAt": "2026-12-02T08:50:16.272Z",
  "revision": "rev-2026-12-02T08:50:16Z"
}
```

读法：

| 字段 | 客户端用它做什么 |
| --- | --- |
| `schemaVersion` | 不认识就整体拒绝，回落到打包清单。**这是唯一的安全阀** |
| `enabled` / `supported` / `provider` / `rolloutState` | 决定「这次要不要查」 |
| `channel` / `allowedChannels` | 决定查哪个渠道文件 |
| `manifestUrl` | 去掉最后一段得到清单目录，客户端自动拼 `<channel>.yml` |
| `currentVersion` | 与本地 `app.getVersion()` 比较 |
| `minimumSupportedVersion` + `forceUpdate` | 本地版本低于下限时 `forceUpdate` 被置真 |
| `checkIntervalMinutes` | 覆盖下次检查间隔 |
| `rolloutPercentage` | 服务端已据此决定是否下发，此处仅作回执 |
| `sizeBytes` / `sha256` | 展示与二次校验；`sha512` 走清单 |

> 空的可选字段**整体缺席**，不会发 `""`。否则客户端分不清「没有商店地址」和
> 「商店地址是空串」。

### 7.2 清单 · electron-updater YAML

`GET /app/v3/api/updates/feed/birdcoder-desktop/windows/x64/stable.yml`

`Content-Type: text/yaml; charset=utf-8`，**不是 JSON 信封**——这是
electron-updater 直接解析的文档：

```yaml
version: '1.4.0'
files:
  - url: 'https://cdn.birdcoder.com/app/BirdCoder-1.4.0-win-x64.exe'
    sha512: 'z4aBq0lY1k2m3n4o5p6q7r8s9t0uVwXyZ1a2B3c4D5e6F7g8H9i0J'
    size: 104857600
path: 'https://cdn.birdcoder.com/app/BirdCoder-1.4.0-win-x64.exe'
sha512: 'z4aBq0lY1k2m3n4o5p6q7r8s9t0uVwXyZ1a2B3c4D5e6F7g8H9i0J'
releaseDate: '2026-12-02T08:50:16.272Z'
```

两个 `sha512` 是**刻意**的：`files[].sha512` 是逐文件摘要，顶层那个是
electron-updater 6.x 仍会读取的 legacy 单文件字段。

macOS 请求的是 `stable-mac.yml`，路由剥掉 `-mac` 后缀后落到同一个渠道。

### 7.3 下载 · 302 重定向

`GET /app/v3/api/updates/download/birdcoder-desktop/windows/x64/stable`

```
HTTP/1.1 302 Found
Location: https://cdn.birdcoder.com/app/BirdCoder-1.4.0-win-x64.exe
Content-Disposition: attachment; filename="BirdCoder-1.4.0-win-x64.exe"
Cache-Control: no-cache
```

为什么是重定向而不是直接下发：

- CDN 路径、商店页、签名短链都可以随时换，客户端调的地址不变；
- `no-cache` 是必需的：缓存住的重定向会把运营刚撤回的版本继续发出去。

### 7.4 控制台 · 目标记录

`GET /backend/v3/api/apps/{appId}/update_targets/{platform}/{architecture}`
（或租户端 `/app/v3/api/apps/{appId}/update_targets/...`）：

```json
{
  "id": "2b7e4c11-8a5d-4f0e-9a3b-6c1d2e3f4a5b",
  "appId": "9f1c2a7e-4b3d-4a1e-9c6f-2b8d5e0a1c33",
  "platform": "windows",
  "architecture": "x64",
  "label": "Windows x64",
  "supported": true,
  "enabled": true,
  "deliveryKind": "installer",
  "updateStandard": "electron-updater",
  "provider": "deployments",
  "channel": "stable",
  "allowedChannels": ["stable"],
  "currentVersion": "1.4.0",
  "downloadUrl": "https://cdn.birdcoder.com/app/BirdCoder-1.4.0-win-x64.exe",
  "sha512": "z4aBq0lY1k2m3n4o5p6q7r8s9t0uVwXyZ1a2B3c4D5e6F7g8H9i0J",
  "sizeBytes": "104857600",
  "forceUpdate": false,
  "allowPrerelease": false,
  "allowDowngrade": false,
  "requireSignature": false,
  "checkIntervalMinutes": 240,
  "rolloutPercentage": 20,
  "rolloutState": "active",
  "publishedAt": "2026-12-02T08:50:16.272Z",
  "updatedAt": "2026-12-02T09:00:00.000Z",
  "version": "7"
}
```

`version` 是行版本（乐观锁用），与 `currentVersion`（发布版本）不是一回事。

### 7.5 控制台 · 发布记录

```json
{
  "id": "c4d5e6f7-a8b9-4c0d-8e1f-2a3b4c5d6e7f",
  "version": "1.4.0",
  "channel": "stable",
  "releaseNotes": "Faster startup and a fixed update prompt.",
  "rolloutPercentage": 20,
  "minimumSupportedVersion": "1.2.0",
  "mandatory": false,
  "status": "published",
  "publishedAt": "2026-12-02T08:50:16.272Z"
}
```

`status` 三态就是整个发布台账的状态机：

| status | 含义 | 客户端可见 |
| --- | --- | --- |
| `published` | 该渠道当前版本 | 是 |
| `superseded` | 被更新的一版取代 | 否（但可回滚到） |
| `rolled_back` | 被显式撤回 | 否（但可回滚到） |

### 7.6 客户端内部状态（UI 读的是这个，不是上面任何一个）

```json
{ "phase": "error", "failedOperation": "download", "failure": "download-space",
  "version": "1.4.0", "detail": "…" }
```

`phase` 取值：`idle` `checking` `available` `downloading` `verifying`
`installing` `ready` `error`。

失败被归纳成 14 种 `failure` 供 UI 选文案，**原始异常只进「查看技术详情」**，不进
用户可见文案。

---

## 8. 与行业方案的对齐

| 行业做法 | 本方案的对应 | 说明 |
| --- | --- | --- |
| electron-updater 的 `latest.yml` | `/updates/feed/.../<channel>.yml` | 同 schema，客户端零改动 |
| Sparkle appcast | `update_standard = sparkle`（macOS） | 字段：`sparkle:version` / `criticalUpdate` / `edSignature` |
| 应用商店托管更新（Play / App Store） | `delivery_kind = store` + `store_url` | 只发布元数据，**永不下发 iOS 二进制** |
| 语义版本比较 | `compare_versions`，含预发布优先级 | `1.4.0-beta.3 < 1.4.0`；`+build` 不参与 |
| 分阶段放量（Google staged rollout） | `rollout_percentage` + 确定性分桶 | 放量可加不可减地保留已命中设备 |
| Kill switch（撤回） | `rollout_state = halted` | 不消耗版本号 |
| 版本下限 / 强制更新 | `minimum_supported_version` + `force_update` | 下限按发布时快照 |
| 稳定下载地址 | `/updates/download/...` 302 | 与 GitHub Releases 的 `latest/download/` 同思路 |
| 摘要校验 | 清单 `sha512` + 文档 `sha256` | 传输完整性 |
| 只追加发布台账 | `deploy_app_update_release` | 审计可回放，纠正靠回滚 |

---

## 9. 能力完整性核对

已具备：

- 九个平台 × 四种架构的目标台账，按 `(app, platform, arch)` 唯一
- 封闭词表校验（平台 / 架构 / 渠道 / 交付方式 / 标准 / 提供方 / 放量状态）
- `(platform, deliveryKind) → standard` 配对校验，且每个标准都可达
- 必选平台守卫：不能悄悄停更一个已发布的平台
- 发布 / 回滚 / 暂停 / 停止 / 恢复，各自独立命令且幂等
- 单桶灰度、版本下限快照、渠道独立
- 匿名公开面：配置、清单、下载；缓存策略分级
- 客户端：配置解析优先级、退避抖动、单飞、14 类失败归纳、安装前置检查
- 双表面（运营 / 租户）共用一套业务实现

刻意不做（需要单独决策）：

| 项 | 原因 |
| --- | --- |
| 对接 Google Play / App Store / AGC 的发布 API | 需要各商店凭据与 SDK；当前只发布元数据，上传由商店完成 |
| 桌面端强制执行 `force_update` | 桌面已有独立的「强制更新策略」通道（`DesktopMandatoryUpdatePolicy`），两套强制机制不能并存；若要让目标下限驱动强制，应把 `forceUpdate` 接进那条通道而不是在更新弹窗里加硬拦 |
| 增量更新（blockmap 差分） | 生成差分包需要构建期配对；当前 `differentialPackage: false`，全量包 |

上一行第二项是本方案唯一一处「字段已发布但客户端尚未消费」的已知差距：`forceUpdate`
目前只体现在返回结构里，桌面端的更新弹窗仍允许「稍后」。这不是遗漏的实现细节，而
是一次需要显式决策的产品选择。
