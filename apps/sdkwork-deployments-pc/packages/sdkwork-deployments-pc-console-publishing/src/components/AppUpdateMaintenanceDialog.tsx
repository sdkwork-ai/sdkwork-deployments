/**
 * AppUpdateMaintenanceDialog — 应用行上的「App 更新维护」命令。
 *
 * ## 为什么维护单位是「平台 × 架构」
 *
 * 一个应用通常同时发布 Windows、macOS、Linux 桌面端和 Android / iOS 移动端，每个
 * 平台的更新协议各不相同（electron-updater、Sparkle、Play Store、App Store…），
 * 同一平台的 x64 与 arm64 又各自有独立的安装包与版本号。所以更新台账的最小单位
 * 是 `(平台, 架构)`，而不是「应用」。把版本、渠道、灰度挂到应用上，只会得到一份
 * 对所有平台都不成立的配置。
 *
 * ## 面板暴露什么
 *
 * 面板只暴露操作员真正要维护的四件事，而不是把契约字段全部铺开：
 *
 *   1. **发布什么** —— 交付方式、更新标准、提供方、渠道；
 *   2. **这一版是什么** —— 版本号、安装包地址或商店地址、摘要、说明；
 *   3. **怎么放量** —— 灰度百分比、放量状态、检查间隔、最低支持版本；
 *   4. **历史与回滚** —— 发布台账只追加，纠正靠回滚而不是改写。
 *
 * ## 两条不做假设的地方
 *
 * - **更新标准的可选项由交付方式决定。** 契约里 `(platform, deliveryKind)` 到
 *   标准的映射是封闭表，Android 的 `store` 只能选 `play-store`。面板按同一张表
 *   生成下拉项，选不出服务端会拒绝的组合；服务端仍是权威，拒绝会显示在这里。
 * - **没发布过的目标不显示回滚。** 台账为空时回滚没有意义，按钮不出现，而不是
 *   点了才报错。
 *
 * 组件为纯 props 输入（生成式 client + locale），不依赖 console context。
 */
import { useCallback, useEffect, useMemo, useState, type ReactNode } from "react"
import type {
  AppResponse,
  SdkworkDeployAppClient,
  UpdateAppSummaryResponse,
  UpdateArchitecture,
  UpdateChannel,
  UpdateDeliveryKind,
  UpdatePlatform,
  UpdateProvider,
  UpdateReleaseResponse,
  UpdateReleasePublishRequest,
  UpdateRolloutState,
  UpdateStandard,
  UpdateTargetResponse,
  UpdateTargetUpsertRequest,
} from "@sdkwork/deployments-pc-console-core/sdk"
import type { DeploymentsLocale } from "@sdkwork/deployments-pc-commons"
import { Download, History, ListChecks, PauseCircle, RotateCcw, Save } from "lucide-react"
import css from "./create-deploy-app.module.css"
import {
  createDeployAppUpdateMaintenanceService,
  type DeployAppUpdateMaintenanceService,
  type DeployAppUpdateTargetKey,
} from "../service/deploy-app-update-maintenance.ts"
import { publishingTranslator, type PublishingTranslator } from "../i18n.ts"

/**
 * The closed vocabularies, mirrored from
 * `crates/sdkwork-deploy-contract/src/update_targets.rs`.
 *
 * They are local constants rather than imports from the contract crate because
 * this is a browser build; the Rust constants are the authority and
 * {@link standardsFor} restates the pairing table so the dialog offers only the
 * standards the server accepts. Drift shows up as a `422` this panel displays,
 * never as a silently wrong manifest.
 */
const PLATFORMS: readonly UpdatePlatform[] = [
  "windows",
  "macos",
  "linux",
  "android",
  "ios",
  "harmonyos",
  "docker",
  "helm",
  "generic",
]

const ARCHITECTURES: readonly UpdateArchitecture[] = ["x64", "arm64", "x86", "universal"]

const CHANNELS: readonly UpdateChannel[] = ["internal", "nightly", "beta", "stable", "ltc"]

const DELIVERY_KINDS: readonly UpdateDeliveryKind[] = [
  "installer",
  "store",
  "in_app",
  "container_image",
  "remote_config",
  "unclassified",
]

const PROVIDERS: readonly UpdateProvider[] = ["deployments", "external", "store", "none"]

const ROLLOUT_STATES: readonly UpdateRolloutState[] = ["active", "paused", "halted"]

/** Platforms whose last supported target the server refuses to delete. */
const MANDATORY_PLATFORMS: readonly UpdatePlatform[] = [
  "windows",
  "macos",
  "android",
  "ios",
  "harmonyos",
]

/**
 * `(platform, deliveryKind)` → publishable standards.
 *
 * Mirrors `update_standards_for` in the contract crate. An empty list means the
 * pairing is not publishable, and the panel says so instead of offering every
 * standard for a platform that cannot carry it.
 */
const STANDARDS: Readonly<Record<string, readonly string[]>> = {
  "windows/installer": ["electron-updater", "nsis", "msi"],
  "windows/in_app": ["electron-updater", "nsis", "msi"],
  "macos/installer": ["electron-updater", "sparkle"],
  "macos/in_app": ["electron-updater", "sparkle"],
  "linux/installer": ["electron-updater", "appimage-update", "deb-apt", "rpm-yum", "flatpak"],
  "linux/in_app": ["electron-updater", "appimage-update", "deb-apt", "rpm-yum", "flatpak"],
  "android/store": ["play-store", "huawei-appgallery"],
  "android/in_app": ["apk-direct"],
  "ios/store": ["app-store", "testflight"],
  "harmonyos/store": ["appgallery"],
  "harmonyos/in_app": ["hap-direct"],
  "docker/container_image": ["oci-registry"],
  "helm/container_image": ["helm-repository"],
  "generic/in_app": ["generic-in-app", "oci-registry"],
  "generic/remote_config": ["generic-in-app", "oci-registry"],
}

function standardsFor(platform: string, deliveryKind: string): readonly string[] {
  return STANDARDS[`${platform}/${deliveryKind}`] ?? []
}

function defaultDeliveryKind(platform: string): UpdateDeliveryKind {
  if (platform === "windows" || platform === "macos" || platform === "linux") return "installer"
  if (platform === "android" || platform === "ios" || platform === "harmonyos") return "store"
  if (platform === "docker" || platform === "helm") return "container_image"
  return "unclassified"
}

/** The editor state of one target; every value is a string so inputs stay controlled. */
interface TargetDraft {
  label: string
  supported: boolean
  enabled: boolean
  deliveryKind: UpdateDeliveryKind
  updateStandard: string
  provider: UpdateProvider
  channel: UpdateChannel
  currentVersion: string
  downloadUrl: string
  storeUrl: string
  manifestUrl: string
  sha256: string
  sizeBytes: string
  minimumSupportedVersion: string
  forceUpdate: boolean
  allowPrerelease: boolean
  allowDowngrade: boolean
  checkIntervalMinutes: string
  rolloutPercentage: string
  rolloutState: UpdateRolloutState
  releaseNotesUrl: string
  releaseNotes: string
}

function draftOf(target: UpdateTargetResponse): TargetDraft {
  return {
    label: target.label,
    supported: target.supported,
    enabled: target.enabled,
    deliveryKind: target.deliveryKind,
    updateStandard: target.updateStandard ?? "",
    provider: target.provider,
    channel: target.channel,
    currentVersion: target.currentVersion ?? "",
    downloadUrl: target.downloadUrl ?? "",
    storeUrl: target.storeUrl ?? "",
    manifestUrl: target.manifestUrl ?? "",
    sha256: target.sha256 ?? "",
    sizeBytes: target.sizeBytes ?? "",
    minimumSupportedVersion: target.minimumSupportedVersion ?? "",
    forceUpdate: target.forceUpdate,
    allowPrerelease: target.allowPrerelease,
    allowDowngrade: target.allowDowngrade,
    checkIntervalMinutes: String(target.checkIntervalMinutes),
    rolloutPercentage: String(target.rolloutPercentage),
    rolloutState: target.rolloutState,
    releaseNotesUrl: target.releaseNotesUrl ?? "",
    releaseNotes: "",
  }
}

function messageOf(error: unknown): string {
  return error instanceof Error ? error.message : String(error)
}

/** An empty string means "leave the field absent" for the patch body. */
function optional(value: string): string | undefined {
  const trimmed = value.trim()
  return trimmed === "" ? undefined : trimmed
}

/**
 * Writes a field only when it carries a value.
 *
 * The wire types are built with `exactOptionalPropertyTypes`, so an absent field
 * must be an omitted key rather than an explicit `undefined` (which would
 * serialize as JSON `null` and mean "clear this field" to the service).
 */
function assign<T extends object, K extends keyof T>(
  target: T,
  key: K,
  value: T[K] | undefined,
): void {
  if (value !== undefined) target[key] = value
}

function formatTime(value: string): string {
  const parsed = new Date(value)
  return Number.isNaN(parsed.getTime()) ? value : parsed.toLocaleString()
}

/** The row summary shown once per application, independent of the selected target. */
function summaryLine(
  t: PublishingTranslator,
  summary: UpdateAppSummaryResponse | undefined,
): string {
  if (summary === undefined) return ""
  return t("appsUpdateSummary", {
    targets: String(summary.targetCount),
    published: String(summary.publishedCount),
  })
}

export interface AppUpdateMaintenanceDialogProps {
  readonly app: AppResponse
  readonly client: SdkworkDeployAppClient
  readonly locale: DeploymentsLocale
  readonly onClose: () => void
  readonly onChanged?: ((summary: string) => void) | undefined
  readonly service?: DeployAppUpdateMaintenanceService | undefined
}

/**
 * Renders the update maintenance dialog.
 * @param props - the application, the backend client, and the shell locale.
 * @returns The dialog tree.
 */
export function AppUpdateMaintenanceDialog({
  app,
  client,
  locale,
  onClose,
  onChanged,
  service: injectedService,
}: AppUpdateMaintenanceDialogProps) {
  const t = useMemo(() => publishingTranslator(locale), [locale])
  const service = useMemo(
    () => injectedService ?? createDeployAppUpdateMaintenanceService(client),
    [injectedService, client],
  )

  const [targets, setTargets] = useState<UpdateTargetResponse[]>([])
  const [summary, setSummary] = useState<UpdateAppSummaryResponse>()
  const [selected, setSelected] = useState<string>()
  const [draft, setDraft] = useState<TargetDraft>()
  const [releases, setReleases] = useState<UpdateReleaseResponse[]>([])
  const [loading, setLoading] = useState(true)
  const [busy, setBusy] = useState(false)
  const [error, setError] = useState<string>()
  const [notice, setNotice] = useState<string>()
  const [adding, setAdding] = useState(false)

  const reload = useCallback(async () => {
    const [nextTargets, nextSummary] = await Promise.all([
      service.list(app.id),
      service.summary(app.id),
    ])
    setTargets(nextTargets)
    setSummary(nextSummary)
    return nextTargets
  }, [service, app.id])

  useEffect(() => {
    let active = true
    setLoading(true)
    void reload()
      .then((loaded) => {
        if (active) setSelected((currentId) => currentId ?? loaded[0]?.id)
      })
      .catch((cause: unknown) => {
        if (active) setError(t("appsUpdateLoadFailed", { message: messageOf(cause) }))
      })
      .finally(() => {
        if (active) setLoading(false)
      })
    return () => {
      active = false
    }
  }, [reload, t])

  const current = useMemo(
    () => targets.find((target) => target.id === selected),
    [targets, selected],
  )

  useEffect(() => {
    if (current === undefined) {
      setDraft(undefined)
      setReleases([])
      return
    }
    let active = true
    setDraft(draftOf(current))
    const key: DeployAppUpdateTargetKey = {
      appId: app.id,
      platform: current.platform,
      architecture: current.architecture,
    }
    void service
      .releases(key)
      .then((loaded) => {
        if (active) setReleases(loaded)
      })
      .catch(() => {
        // History is supporting evidence: a failed read leaves the editor usable.
        if (active) setReleases([])
      })
    return () => {
      active = false
    }
  }, [current, app.id, service])

  const run = useCallback(
    async (operation: () => Promise<unknown>, describe?: (() => string) | undefined) => {
      setBusy(true)
      setError(undefined)
      setNotice(undefined)
      try {
        await operation()
        await reload()
        setNotice(describe === undefined ? t("appsUpdateSaved") : describe())
      } catch (cause: unknown) {
        setError(messageOf(cause))
      } finally {
        setBusy(false)
      }
    },
    [reload, t],
  )

  const patch = (change: Partial<TargetDraft>) =>
    setDraft((currentDraft) =>
      currentDraft === undefined ? currentDraft : { ...currentDraft, ...change },
    )

  const keyOf = (target: UpdateTargetResponse): DeployAppUpdateTargetKey => ({
    appId: app.id,
    platform: target.platform,
    architecture: target.architecture,
  })

  /** Saves the settings half of the draft (everything except the version). */
  const saveSettings = () => {
    if (draft === undefined || current === undefined) return
    // Built imperatively rather than with spreads: the wire type uses
    // `exactOptionalPropertyTypes`, so an absent field must be an omitted key,
    // and a conditional spread makes the object's inferred type a union the call
    // site then rejects.
    const body: UpdateTargetUpsertRequest = {
      supported: draft.supported,
      enabled: draft.enabled,
      deliveryKind: draft.deliveryKind,
      provider: draft.provider,
      channel: draft.channel,
      forceUpdate: draft.forceUpdate,
      allowPrerelease: draft.allowPrerelease,
      allowDowngrade: draft.allowDowngrade,
      rolloutPercentage: Number(draft.rolloutPercentage),
    }
    assign(body, "label", optional(draft.label))
    // `updateStandard` is a contract enum; the draft keeps it as a plain string
    // because it is edited through a `<select>` whose option list is built from
    // the same closed table.
    assign(body, "updateStandard", optional(draft.updateStandard) as UpdateStandard | undefined)
    assign(body, "downloadUrl", optional(draft.downloadUrl))
    assign(body, "storeUrl", optional(draft.storeUrl))
    assign(body, "manifestUrl", optional(draft.manifestUrl))
    assign(body, "sha256", optional(draft.sha256))
    assign(body, "sizeBytes", optional(draft.sizeBytes))
    assign(body, "minimumSupportedVersion", optional(draft.minimumSupportedVersion))
    assign(body, "releaseNotesUrl", optional(draft.releaseNotesUrl))
    const interval = Number(draft.checkIntervalMinutes)
    if (Number.isFinite(interval) && interval > 0) body.checkIntervalMinutes = interval
    void run(async () => {
      const saved = await service.save(keyOf(current), body)
      onChanged?.(`${saved.platform}/${saved.architecture}`)
    })
  }

  /**
   * Publishing is its own command so the ledger records the version, not just
   * the target's current state. The editor's version field is what is published.
   */
  const publish = () => {
    if (draft === undefined || current === undefined) return
    const version = draft.currentVersion.trim()
    if (version === "") {
      setError(t("appsUpdateVersionRequired"))
      return
    }
    const body: UpdateReleasePublishRequest = {
      version,
      rolloutPercentage: Number(draft.rolloutPercentage),
      mandatory: draft.forceUpdate,
    }
    assign(body, "releaseNotes", optional(draft.releaseNotes))
    assign(body, "releaseNotesUrl", optional(draft.releaseNotesUrl))
    assign(body, "downloadUrl", optional(draft.downloadUrl))
    assign(body, "manifestUrl", optional(draft.manifestUrl))
    assign(body, "sha256", optional(draft.sha256))
    assign(body, "sizeBytes", optional(draft.sizeBytes))
    assign(body, "minimumSupportedVersion", optional(draft.minimumSupportedVersion))
    void run(
      async () => {
        await service.publish(keyOf(current), body)
      },
      () => t("appsUpdatePublished", { version }),
    )
    onChanged?.(`${current.platform}/${current.architecture} ${version}`)
  }

  const changeRollout = (state: UpdateRolloutState) => {
    if (current === undefined) return
    void run(async () => {
      await service.rollout(keyOf(current), {
        state,
        rolloutPercentage: Number(draft?.rolloutPercentage ?? current.rolloutPercentage),
      })
    })
  }

  const rollbackTo = (release: UpdateReleaseResponse) => {
    if (current === undefined) return
    void run(
      async () => {
        await service.rollback(keyOf(current), release.version, {
          releaseNotes: `Rolled back to ${release.version}`,
        })
      },
      () => t("appsUpdateRolledBack", { version: release.version }),
    )
    onChanged?.(`${current.platform}/${current.architecture} ${release.version}`)
  }

  const deleteTarget = (target: UpdateTargetResponse) => {
    const label = `${target.platform}/${target.architecture}`
    if (!window.confirm(t("appsUpdateDeleteConfirm", { target: label }))) return
    void run(async () => {
      await service.remove(keyOf(target))
      setSelected(undefined)
    })
  }

  const addTarget = (platform: UpdatePlatform, architecture: UpdateArchitecture) => {
    setAdding(false)
    void run(async () => {
      const created = await service.save({ appId: app.id, platform, architecture }, {
        label: `${platform}-${architecture}`,
        deliveryKind: defaultDeliveryKind(platform),
      })
      setSelected(created.id)
    })
  }

  const standards = draft === undefined ? [] : standardsFor(current?.platform ?? "", draft.deliveryKind)
  const missing = summary?.missingPlatforms ?? []

  return (
    <div className={css.specOverlay} role="presentation">
      <div className={`${css.specPanel} ${css.specPanel}`} role="dialog" aria-modal="true" aria-labelledby="app-update-title">
        <header className={css.specPanelHeader}>
          <div>
            <h3 id="app-update-title">{t("appsUpdateTitle")}</h3>
            <p className={css.fieldHint}>{t("appsUpdateSubtitle", { name: app.name })}</p>
          </div>
          <button type="button" className={css.closeButton} onClick={onClose} aria-label={t("close")}>
            ×
          </button>
        </header>

        <div className={css.specPanelBody}>
          {error !== undefined ? (
            <p className={css.errorBanner} role="alert">{error}</p>
          ) : null}
          {notice !== undefined ? <p className={css.successBanner}>{notice}</p> : null}
          {summary !== undefined ? (
            <p className={css.fieldHint}>
              {summaryLine(t, summary)}
              {missing.length > 0 ? ` · ${t("appsUpdateMissingPlatforms", { platforms: missing.join(", ") })}` : ""}
            </p>
          ) : null}

          <div className={css.specToolbar}>
            <div className={css.specList}>
              {targets.map((target) => (
                <div key={target.id} className={css.specRow}>
                  <div className={css.specRowMain}>
                    <button
                      type="button"
                      className={target.id === selected ? css.specRouteChipDefault : css.specRouteChip}
                      onClick={() => setSelected(target.id)}
                    >
                      {target.platform} / {target.architecture}
                      <em>
                        {(target.currentVersion ?? "").trim() === ""
                          ? t("appsUpdateNotPublished")
                          : `${target.currentVersion ?? ""} · ${target.channel}`}
                      </em>
                    </button>
                  </div>
                  <div className={css.specRowActions}>
                    <span className={target.rolloutState === "active" ? css.statusOk : css.statusWarn}>
                      {target.rolloutState}
                    </span>
                  </div>
                </div>
              ))}
            </div>
            {targets.length === 0 && !loading ? (
              <p className={css.fieldHint}>{t("appsUpdateNoTargets")}</p>
            ) : null}
            {adding ? (
              <AddTargetForm
                t={t}
                existing={targets}
                onCancel={() => setAdding(false)}
                onConfirm={addTarget}
              />
            ) : (
              <button
                type="button"
                className={css.secondaryButton}
                disabled={busy}
                onClick={() => setAdding(true)}
              >
                + {t("appsUpdateAddTarget")}
              </button>
            )}
          </div>

          {draft === undefined || current === undefined ? null : (
            <>
              <section className={css.fieldSection}>
                <div className={css.fieldSectionTitle}>
                  <ListChecks size={14} aria-hidden="true" /> {t("appsUpdatePublish")}
                </div>
                <div className={css.fieldGrid}>
                  <Field label={t("appsUpdateDeliveryKind")}>
                    <select
                      className={css.select}
                      value={draft.deliveryKind}
                      onChange={(event) => {
                        const deliveryKind = event.target.value as UpdateDeliveryKind
                        const options = standardsFor(current.platform, deliveryKind)
                        patch({
                          deliveryKind,
                          updateStandard: options.includes(draft.updateStandard)
                            ? draft.updateStandard
                            : (options[0] ?? ""),
                        })
                      }}
                    >
                      {DELIVERY_KINDS.map((kind) => (
                        <option key={kind} value={kind}>{kind}</option>
                      ))}
                    </select>
                  </Field>
                  <Field label={t("appsUpdateStandard")} hint={t("appsUpdateStandardHint")}>
                    <select
                      className={css.select}
                      value={draft.updateStandard}
                      disabled={standards.length === 0}
                      onChange={(event) => patch({ updateStandard: event.target.value })}
                    >
                      {standards.length === 0 ? (
                        <option value="">{t("appsUpdateStandardUnavailable")}</option>
                      ) : (
                        standards.map((standard) => (
                          <option key={standard} value={standard}>{standard}</option>
                        ))
                      )}
                    </select>
                  </Field>
                  <Field label={t("appsUpdateProvider")}>
                    <select
                      className={css.select}
                      value={draft.provider}
                      onChange={(event) => patch({ provider: event.target.value as UpdateProvider })}
                    >
                      {PROVIDERS.map((provider) => (
                        <option key={provider} value={provider}>{provider}</option>
                      ))}
                    </select>
                  </Field>
                  <Field label={t("appsUpdateChannel")}>
                    <select
                      className={css.select}
                      value={draft.channel}
                      onChange={(event) => patch({ channel: event.target.value as UpdateChannel })}
                    >
                      {CHANNELS.map((channel) => (
                        <option key={channel} value={channel}>{channel}</option>
                      ))}
                    </select>
                  </Field>
                  <Field label={t("appsUpdateVersion")} hint={t("appsUpdateVersionHint")}>
                    <input
                      className={css.input}
                      value={draft.currentVersion}
                      placeholder="1.4.0"
                      onChange={(event) => patch({ currentVersion: event.target.value })}
                    />
                  </Field>
                  <Field label={t("appsUpdateDownloadUrl")}>
                    <input
                      className={css.input}
                      value={draft.downloadUrl}
                      placeholder="https://"
                      onChange={(event) => patch({ downloadUrl: event.target.value })}
                    />
                  </Field>
                  <Field label={t("appsUpdateStoreUrl")}>
                    <input
                      className={css.input}
                      value={draft.storeUrl}
                      placeholder="https://"
                      onChange={(event) => patch({ storeUrl: event.target.value })}
                    />
                  </Field>
                  <Field label={t("appsUpdateChecksum")}>
                    <input
                      className={css.input}
                      value={draft.sha256}
                      onChange={(event) => patch({ sha256: event.target.value })}
                    />
                  </Field>
                  <Field label={t("appsUpdateSizeBytes")}>
                    <input
                      className={css.input}
                      value={draft.sizeBytes}
                      onChange={(event) => patch({ sizeBytes: event.target.value })}
                    />
                  </Field>
                  <Field label={t("appsUpdateReleaseNotes")}>
                    <input
                      className={css.input}
                      value={draft.releaseNotes}
                      onChange={(event) => patch({ releaseNotes: event.target.value })}
                    />
                  </Field>
                </div>
                <div className={css.actions}>
                  <button type="button" className={css.primaryButton} disabled={busy} onClick={publish}>
                    <Download size={14} aria-hidden="true" /> {t("appsUpdatePublishAction")}
                  </button>
                  <button type="button" className={css.secondaryButton} disabled={busy} onClick={saveSettings}>
                    <Save size={14} aria-hidden="true" /> {t("appsUpdateSaveSettings")}
                  </button>
                </div>
              </section>

              <section className={css.fieldSection}>
                <div className={css.fieldSectionTitle}>{t("appsUpdateRollout")}</div>
                <div className={css.fieldGrid}>
                  <Field label={t("appsUpdateRolloutPercentage")}>
                    <input
                      className={css.input}
                      type="number"
                      min={0}
                      max={100}
                      value={draft.rolloutPercentage}
                      onChange={(event) => patch({ rolloutPercentage: event.target.value })}
                    />
                  </Field>
                  <Field label={t("appsUpdateRolloutState")}>
                    <select
                      className={css.select}
                      value={draft.rolloutState}
                      onChange={(event) =>
                        patch({ rolloutState: event.target.value as UpdateRolloutState })
                      }
                    >
                      {ROLLOUT_STATES.map((state) => (
                        <option key={state} value={state}>{state}</option>
                      ))}
                    </select>
                  </Field>
                  <Field label={t("appsUpdateCheckInterval")}>
                    <input
                      className={css.input}
                      type="number"
                      min={15}
                      max={1440}
                      value={draft.checkIntervalMinutes}
                      onChange={(event) => patch({ checkIntervalMinutes: event.target.value })}
                    />
                  </Field>
                  <Field label={t("appsUpdateMinimumVersion")}>
                    <input
                      className={css.input}
                      value={draft.minimumSupportedVersion}
                      onChange={(event) => patch({ minimumSupportedVersion: event.target.value })}
                    />
                  </Field>
                </div>
                <div className={css.specFormToggles}>
                  <Toggle
                    label={t("appsUpdateForceUpdate")}
                    checked={draft.forceUpdate}
                    onChange={(forceUpdate) => patch({ forceUpdate })}
                  />
                  <Toggle
                    label={t("appsUpdateAllowPrerelease")}
                    checked={draft.allowPrerelease}
                    onChange={(allowPrerelease) => patch({ allowPrerelease })}
                  />
                  <Toggle
                    label={t("appsUpdateAllowDowngrade")}
                    checked={draft.allowDowngrade}
                    onChange={(allowDowngrade) => patch({ allowDowngrade })}
                  />
                  <Toggle
                    label={t("appsUpdateSupported")}
                    checked={draft.supported}
                    onChange={(supported) => patch({ supported })}
                  />
                  <Toggle
                    label={t("appsUpdateEnabled")}
                    checked={draft.enabled}
                    onChange={(enabled) => patch({ enabled })}
                  />
                </div>
                <div className={css.actions}>
                  <button
                    type="button"
                    className={css.secondaryButton}
                    disabled={busy}
                    onClick={() => changeRollout("paused")}
                  >
                    <PauseCircle size={14} aria-hidden="true" /> {t("appsUpdatePause")}
                  </button>
                  <button
                    type="button"
                    className={css.secondaryButton}
                    disabled={busy}
                    onClick={() => changeRollout("halted")}
                  >
                    {t("appsUpdateHalt")}
                  </button>
                  <button
                    type="button"
                    className={css.secondaryButton}
                    disabled={busy}
                    onClick={() => changeRollout("active")}
                  >
                    {t("appsUpdateResume")}
                  </button>
                  <button
                    type="button"
                    className={css.dangerGhostButton}
                    disabled={busy}
                    onClick={() => deleteTarget(current)}
                  >
                    {t("appsUpdateDeleteTarget")}
                  </button>
                </div>
              </section>

              <section className={css.fieldSection}>
                <div className={css.fieldSectionTitle}>
                  <History size={14} aria-hidden="true" /> {t("appsUpdateHistory")}
                </div>
                {releases.length === 0 ? (
                  <p className={css.fieldHint}>{t("appsUpdateNoReleases")}</p>
                ) : (
                  <div className={css.historyList}>
                    {releases.map((release) => (
                      <div key={release.id} className={css.historyEntry}>
                        <div className={css.historyEntryHead}>
                          <span className={css.historyVersion}>{release.version}</span>
                          <span className={css.markerChip}>{release.channel}</span>
                          <span className={css.markerChip}>{release.rolloutPercentage}%</span>
                          <span
                            className={
                              release.status === "published"
                                ? css.historyToneOk
                                : release.status === "rolled_back"
                                  ? css.historyToneBad
                                  : css.historyToneNeutral
                            }
                          >
                            {release.status}
                          </span>
                          {release.status === "published" ? null : (
                            <button
                              type="button"
                              className={css.historyRollbackButton}
                              disabled={busy}
                              onClick={() => rollbackTo(release)}
                            >
                              <RotateCcw size={14} aria-hidden="true" /> {t("appsUpdateRollback")}
                            </button>
                          )}
                        </div>
                        <div className={css.historyEntryMeta}>
                          {formatTime(release.publishedAt)}
                          {(release.releaseNotes ?? "").trim() === ""
                            ? ""
                            : ` · ${release.releaseNotes}`}
                        </div>
                      </div>
                    ))}
                  </div>
                )}
              </section>
            </>
          )}
        </div>

        <footer className={css.specPanelFooter}>
          <button type="button" className={css.secondaryButton} onClick={onClose}>
            {t("close")}
          </button>
        </footer>
      </div>
    </div>
  )
}

function Field({
  children,
  label,
  hint,
}: {
  children: ReactNode
  label: string
  hint?: string
}) {
  return (
    <label className={css.field}>
      <span className={css.fieldLabel}>{label}</span>
      {children}
      {hint === undefined ? null : <span className={css.fieldHint}>{hint}</span>}
    </label>
  )
}

function Toggle({
  label,
  checked,
  onChange,
}: {
  label: string
  checked: boolean
  onChange: (checked: boolean) => void
}) {
  return (
    <label className={css.checkbox}>
      <input type="checkbox" checked={checked} onChange={(event) => onChange(event.target.checked)} />
      {label}
    </label>
  )
}

function AddTargetForm({
  t,
  existing,
  onCancel,
  onConfirm,
}: {
  t: PublishingTranslator
  existing: readonly UpdateTargetResponse[]
  onCancel: () => void
  onConfirm: (platform: UpdatePlatform, architecture: UpdateArchitecture) => void
}) {
  const [platform, setPlatform] = useState<UpdatePlatform>("windows")
  const [architecture, setArchitecture] = useState<UpdateArchitecture>("x64")
  // A pair that already exists would be an upsert of the existing target, which
  // reads as "the add did nothing". Refuse it here instead of silently saving.
  const taken = existing.some(
    (target) => target.platform === platform && target.architecture === architecture,
  )
  return (
    <div className={css.specFormRow}>
      <select
        className={css.select}
        value={platform}
        onChange={(event) => setPlatform(event.target.value as UpdatePlatform)}
      >
        {PLATFORMS.map((value) => (
          <option key={value} value={value}>{value}</option>
        ))}
      </select>
      <select
        className={css.select}
        value={architecture}
        onChange={(event) => setArchitecture(event.target.value as UpdateArchitecture)}
      >
        {ARCHITECTURES.map((value) => (
          <option key={value} value={value}>{value}</option>
        ))}
      </select>
      <button
        type="button"
        className={css.primaryButton}
        disabled={taken}
        onClick={() => onConfirm(platform, architecture)}
      >
        {t("appsUpdateAddConfirm")}
      </button>
      <button type="button" className={css.secondaryButton} onClick={onCancel}>
        {t("cancel")}
      </button>
      <span className={css.fieldHint}>
        {taken
          ? t("appsUpdateTargetExists")
          : MANDATORY_PLATFORMS.includes(platform)
            ? ""
            : t("appsUpdateOptionalPlatform")}
      </span>
    </div>
  )
}
