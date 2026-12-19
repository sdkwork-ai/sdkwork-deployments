import { useCallback, useEffect, useMemo, useRef, useState, type ReactNode } from "react";
import {
  ArrowLeft,
  Check,
  ChevronRight,
  Clock,
  Copy,
  Database,
  ExternalLink,
  Link2,
  MoreHorizontal,
  Package,
  RefreshCw,
  Settings2,
  Upload,
  Wrench,
} from "lucide-react";
import {
  Badge,
  Button,
  DataTable,
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuSeparator,
  DropdownMenuTrigger,
  EmptyState,
  StatCard,
  StatusBadge,
  StatusNotice,
  Tabs,
  TabsContent,
  TabsList,
  TabsTrigger,
  type DataTableColumn,
  type StatusBadgeVariant,
} from "@sdkwork/ui-pc-react";

import {
  TrafficTrendChart,
  formatTrendValue,
  peakTrendPoint,
  sumTrend,
  type TrafficTrendMetric,
} from "../components/UsageTrendChart";
import { useApplicationDetailMessages } from "../i18n";
import type {
  ApplicationDeliveryDetail,
  ApplicationDeploymentRecord,
  ApplicationDomainRecord,
  ApplicationReleaseRecord,
  DeployApplicationDetail,
} from "../types/application-detail";
import type { ApplicationDetailMessages } from "../types/application-detail-messages";
import type {
  ApplicationStorageQuota,
  ApplicationStorageSnapshot,
  ApplicationStorageUsage,
  ApplicationTrafficByHostname,
  ApplicationUsageAvailabilityReason,
  ApplicationUsageLedgerEntry,
  ApplicationUsageSnapshot,
  ApplicationUsageSourceFailure,
  ApplicationUsageWindow,
} from "../types/application-usage";
import { APPLICATION_USAGE_WINDOWS } from "../types/application-usage";
import type { DeployApplicationStatus } from "../types/deploy-application-kind";
import { classifyReason } from "../services/application-usage";
import {
  formatByteSize,
  formatDateTime,
  formatRatio,
  formatUsageCount,
  formatUsageMeasure,
  formatUsageWindowRange,
  formatUtcDay,
  resolveOperatorLocale,
  usageRatio,
} from "../services/application-usage-format";
import { templateMessage } from "../services/message-template";
import type {
  DeploymentApplicationDetailCapabilityPort,
  DeploymentApplicationDetailDataSource,
  DeploymentApplicationDetailPermissionPort,
  DeploymentApplicationDetailTab,
} from "../services/ports";

/**
 * Deployment-application detail surface.
 *
 * One deployment application is one resource, so the page reads like a resource
 * page and not like a report: a calm header that says what the application is,
 * three built-in views that separate the questions an operator actually asks,
 * and nothing rendered twice. A host may add views of its own through
 * `additionalTabs`, which sit beside these views rather than below the page.
 *
 * 1. **overview** — the resource sheet (address, storage, packages), the
 *    observability band (requests, egress, API calls, trend), and the quiet fact
 *    sheet below them;
 * 2. **usage detail** — per-hostname traffic, the raw metering ledger, and the
 *    storage quotas behind the resource sheet;
 * 3. **release & hostnames** — publish readiness, the bound hostnames, and the
 *    release/deployment history that explains what is live.
 *
 * The three views share one fact sheet and one usage read: switching a view never
 * re-queries, and the usage window lives above the views because it applies to
 * both the observability band and the detail tables.
 *
 * Everything console-specific arrives through props:
 * {@link DeploymentApplicationDetailDataSource} performs the reads with the
 * consumer's own SDK client, {@link DeploymentApplicationDetailPermissionPort}
 * reports what the operator may open, and
 * {@link DeploymentApplicationDetailCapabilityPort} opens the host-owned
 * commands. The page therefore carries no navigation, no route, no permission
 * constant, and no SDK client of its own, which is what lets a second console
 * reuse it unchanged.
 *
 * Every region loads independently. A meter that is not wired in this
 * installation renders as "not connected" with its reason — never as a zero.
 */
export function DeploymentApplicationDetailPage({
  additionalTabs,
  appId,
  backTo = "",
  capabilities,
  dataSource,
  onBack,
  permissions,
}: {
  /** Host-owned views that sit beside the three deployment-domain views. */
  additionalTabs?: readonly DeploymentApplicationDetailTab[];
  /** Deploy application uuid (`AppResponse.id`) — never the decimal id. */
  appId: string;
  /** Value the copy-link action puts on the clipboard; the host supplies it. */
  backTo?: string;
  /** Host-owned commands the header opens. */
  capabilities?: DeploymentApplicationDetailCapabilityPort;
  /** The reads, backed by the consumer's injected generated SDK client. */
  dataSource: DeploymentApplicationDetailDataSource;
  /** Host navigation back to the list that opened this page. */
  onBack?: () => void;
  /** What the operator may open; absent means "not declared". */
  permissions?: DeploymentApplicationDetailPermissionPort;
}) {
  const messages = useApplicationDetailMessages();
  const dataSourceRef = useRef(dataSource);
  dataSourceRef.current = dataSource;
  const locale = useMemo(() => resolveOperatorLocale(), []);

  const canReadSource = permissions?.sourceRead ? permissions.sourceRead() : true;

  const [detailState, setDetailState] = useState<
    | { status: "loading" }
    | { error: unknown; status: "error" }
    | { delivery: ApplicationDeliveryDetail; detail: DeployApplicationDetail; status: "ready" }
  >({ status: "loading" });
  const [usageState, setUsageState] = useState<
    | { status: "loading" }
    | { error: unknown; status: "error" }
    | {
      failures: readonly ApplicationUsageSourceFailure[];
      snapshot: ApplicationUsageSnapshot;
      status: "ready";
    }
  >({ status: "loading" });
  const [reloadToken, setReloadToken] = useState(0);
  const [usageWindow, setUsageWindow] = useState<ApplicationUsageWindow>("7d");
  const [view, setView] = useState("overview");
  const [copied, setCopied] = useState<string | null>(null);

  // The fact sheet is one read per application (and per refresh).
  useEffect(() => {
    let cancelled = false;
    setDetailState({ status: "loading" });
    void dataSourceRef.current
      .loadDetail({ appId })
      .then(({ delivery, detail }) => {
        if (!cancelled) {
          setDetailState({ delivery, detail, status: "ready" });
        }
      })
      .catch((error: unknown) => {
        if (!cancelled) {
          setDetailState({ error, status: "error" });
        }
      });
    return () => {
      cancelled = true;
    };
  }, [appId, reloadToken]);

  // Usage is a second, independent read: it covers a selected window, so it
  // re-queries when the window or the refresh changes, not when the fact sheet
  // does.
  const detailHostnames = useMemo(
    () =>
      detailState.status === "ready"
        ? detailState.delivery.domains.items.map((domain) => domain.hostname).filter(Boolean)
        : [],
    [detailState],
  );
  const loadUsage = dataSource.loadUsage;
  useEffect(() => {
    const read = dataSourceRef.current.loadUsage;
    if (!read) {
      setUsageState({
        error: Object.assign(new Error("usage not connected"), { status: 501 }),
        status: "error",
      });
      return;
    }
    let cancelled = false;
    setUsageState({ status: "loading" });
    void read({ appId, hostnames: detailHostnames, window: usageWindow })
      .then((result) => {
        if (!cancelled) {
          setUsageState({ ...result, status: "ready" });
        }
      })
      .catch((error: unknown) => {
        if (!cancelled) {
          setUsageState({ error, status: "error" });
        }
      });
    return () => {
      cancelled = true;
    };
  }, [appId, detailHostnames, loadUsage, reloadToken, usageWindow]);

  const copyText = useCallback((key: string, value: string) => {
    if (typeof navigator === "undefined" || !navigator.clipboard?.writeText) {
      return;
    }
    void navigator.clipboard
      .writeText(value)
      .then(() => {
        setCopied(key);
        globalThis.setTimeout(() => setCopied(null), 2000);
      })
      .catch(() => undefined);
  }, []);

  const header = (
    <DetailHeader
      appId={appId}
      backTo={backTo}
      capabilities={capabilities}
      canReadSource={canReadSource}
      copied={copied}
      detail={detailState.status === "ready" ? detailState.detail : undefined}
      loading={detailState.status === "loading"}
      messages={messages}
      onBack={onBack}
      onCopy={copyText}
      onRefresh={() => setReloadToken((token) => token + 1)}
    />
  );

  if (detailState.status === "error") {
    const reason = classifyReason(detailState.error);
    return (
      <div className="flex h-full min-h-0 flex-col gap-5" data-deployment-application-detail={appId}>
        {header}
        <StatusNotice tone="danger">
          <span className="flex flex-wrap items-center gap-3">
            <span>
              {reason === "forbidden"
                ? messages.loadErrorForbidden
                : reason === "unavailable"
                  ? messages.loadErrorUnavailable
                  : reason === "not-found"
                    ? messages.notFound
                    : messages.loadError}
            </span>
            <Button
              onClick={() => setReloadToken((token) => token + 1)}
              size="sm"
              type="button"
              variant="outline"
            >
              {messages.retry}
            </Button>
          </span>
        </StatusNotice>
      </div>
    );
  }

  if (detailState.status === "loading") {
    return (
      <div className="flex h-full min-h-0 flex-col gap-5" data-deployment-application-detail={appId}>
        {header}
        <div aria-hidden="true" className="grid gap-4 md:grid-cols-3">
          {[0, 1, 2].map((index) => (
            <div
              className="h-28 animate-pulse rounded-[var(--sdk-radius-panel)] border border-[var(--sdk-color-border-default)] bg-[var(--sdk-color-surface-panel-muted)]"
              key={index}
            />
          ))}
        </div>
      </div>
    );
  }

  const { delivery, detail } = detailState;
  const usage = usageState.status === "ready" ? usageState.snapshot : undefined;
  const usageError = usageState.status === "error" ? usageState.error : undefined;
  const failures = usageState.status === "ready" ? usageState.failures : undefined;

  return (
    <div className="flex h-full min-h-0 flex-col gap-5" data-deployment-application-detail={appId}>
      {header}

      <Tabs className="flex min-h-0 flex-1 flex-col" onValueChange={setView} value={view}>
        <TabsList aria-label={messages.title} className="w-fit shrink-0">
          <TabsTrigger data-application-view="overview" value="overview">
            {messages.tabs.overview}
          </TabsTrigger>
          <TabsTrigger data-application-view="usage" value="usage">
            {messages.tabs.usage}
          </TabsTrigger>
          <TabsTrigger data-application-view="release" value="release">
            {messages.tabs.release}
          </TabsTrigger>
          {additionalTabs?.map((tab) => (
            <TabsTrigger
              data-application-view={tab.value}
              key={tab.value}
              value={tab.value}
            >
              {tab.label}
            </TabsTrigger>
          ))}
        </TabsList>

        <TabsContent className={TAB_CONTENT_CLASS} value="overview">
          <div className="space-y-4 pb-6">
            <ResourcesSection
              copied={copied}
              delivery={delivery}
              locale={locale}
              messages={messages}
              onCopy={copyText}
              snapshot={usage}
            />
            <ObservabilitySection
              failures={failures}
              loading={usageState.status === "loading"}
              locale={locale}
              messages={messages}
              onWindowChange={setUsageWindow}
              reloadError={usageError}
              snapshot={usage}
              window={usageWindow}
            />
            <ApplicationFactsSection detail={detail} messages={messages} />
          </div>
        </TabsContent>

        <TabsContent className={TAB_CONTENT_CLASS} value="usage">
          <UsageDetailSection
            failures={failures}
            loading={usageState.status === "loading"}
            locale={locale}
            messages={messages}
            onWindowChange={setUsageWindow}
            reloadError={usageError}
            snapshot={usage}
            window={usageWindow}
          />
        </TabsContent>

        <TabsContent className={TAB_CONTENT_CLASS} value="release">
          <div className="space-y-4 pb-6">
            <ReadinessSection delivery={delivery} messages={messages} />
            <DomainsSection copied={copied} delivery={delivery} messages={messages} onCopy={copyText} />
            <DeliveryHistorySection delivery={delivery} messages={messages} />
          </div>
        </TabsContent>

        {additionalTabs?.map((tab) => (
          <TabsContent className={TAB_CONTENT_CLASS} key={tab.value} value={tab.value}>
            {tab.content}
          </TabsContent>
        ))}
      </Tabs>
    </div>
  );
}

/* --------------------------------- header --------------------------------- */

const TAB_CONTENT_CLASS =
  "mt-4 min-h-0 flex-1 overflow-y-auto border-0 bg-transparent p-0 shadow-none focus-visible:ring-0";

function DetailHeader({
  appId,
  backTo,
  canReadSource,
  capabilities,
  copied,
  detail,
  loading,
  messages,
  onBack,
  onCopy,
  onRefresh,
}: {
  appId: string;
  backTo: string;
  canReadSource: boolean;
  capabilities?: DeploymentApplicationDetailCapabilityPort | undefined;
  copied: string | null;
  detail?: DeployApplicationDetail | undefined;
  loading: boolean;
  messages: ApplicationDetailMessages;
  onBack?: (() => void) | undefined;
  onCopy: (key: string, value: string) => void;
  onRefresh: () => void;
}) {
  const appKind = detail?.appKind ?? "";
  const hasConfiguration = Boolean(capabilities?.openConfiguration) && appKind !== "API_SERVICE";
  const secondary: ReactNode[] = [];
  if (capabilities?.openAccessToken) {
    secondary.push(
      <DropdownMenuItem
        key="access-token"
        onSelect={() => capabilities?.openAccessToken?.(appId)}
      >
        <Wrench className="h-4 w-4" />
        {messages.actions.accessToken}
      </DropdownMenuItem>,
    );
  }
  if (capabilities?.openSource && canReadSource) {
    secondary.push(
      <DropdownMenuItem key="source" onSelect={() => capabilities?.openSource?.(appId)}>
        <Clock className="h-4 w-4" />
        {messages.actions.source}
      </DropdownMenuItem>,
    );
  }
  if (capabilities?.openKindCorrection) {
    secondary.push(
      <DropdownMenuItem key="kind" onSelect={() => capabilities?.openKindCorrection?.(appId)}>
        <ChevronRight className="h-4 w-4" />
        {messages.actions.correctKind}
      </DropdownMenuItem>,
    );
  }

  return (
    <header className="flex flex-wrap items-start justify-between gap-4">
      <div className="flex min-w-0 items-start gap-3">
        {onBack ? (
          <Button aria-label={messages.back} onClick={onBack} size="sm" type="button" variant="ghost">
            <ArrowLeft className="h-4 w-4" />
          </Button>
        ) : null}
        <span
          aria-hidden="true"
          className="flex h-14 w-14 shrink-0 items-center justify-center rounded-[16px] border border-[var(--sdk-color-brand-primary-soft)] bg-[var(--sdk-color-brand-primary-soft)] text-xl font-semibold uppercase text-[var(--sdk-color-brand-primary)]"
        >
          {detail ? initialOf(detail.name) : "…"}
        </span>
        <div className="min-w-0">
          <div className="flex flex-wrap items-center gap-2">
            <h1 className="truncate text-[22px] font-semibold leading-7 tracking-[-0.01em] text-[var(--sdk-color-text-primary)]">
              {detail ? detail.name : messages.title}
            </h1>
            {detail ? (
              <StatusBadge
                label={appStatusLabel(messages, detail.appStatus)}
                showIcon
                status={detail.appStatus.toLowerCase()}
                variant={appStatusVariant(detail.appStatus)}
              />
            ) : null}
          </div>
          <p className="mt-1 truncate text-[13px] text-[var(--sdk-color-text-muted)]">
            {detail
              ? templateMessage(messages.subtitle, {
                id: detail.deployApplicationId ?? detail.id,
                kind: appKindLabel(messages, detail.appKind),
              })
              : messages.title}
          </p>
        </div>
      </div>
      <div className="flex shrink-0 items-center gap-2">
        <Button
          aria-busy={loading || undefined}
          aria-label={messages.refresh}
          className="h-9 w-9 px-0"
          disabled={loading}
          onClick={onRefresh}
          size="sm"
          title={messages.refresh}
          type="button"
          variant="ghost"
        >
          <RefreshCw className={`h-4 w-4 ${loading ? "animate-spin" : ""}`} />
        </Button>
        {hasConfiguration ? (
          <Button
            className="h-9"
            onClick={() => capabilities?.openConfiguration?.(appId)}
            size="sm"
            type="button"
            variant="outline"
          >
            <Settings2 className="h-4 w-4" />
            {messages.actions.configure}
          </Button>
        ) : null}
        {secondary.length > 0 || backTo ? (
          <DropdownMenu>
            <DropdownMenuTrigger asChild>
              <Button
                aria-label={messages.actions.more}
                className="h-9 w-9 px-0"
                size="sm"
                title={messages.actions.more}
                type="button"
                variant="ghost"
              >
                <MoreHorizontal className="h-4 w-4" />
              </Button>
            </DropdownMenuTrigger>
            <DropdownMenuContent align="end" className="w-52">
              {secondary}
              {backTo ? (
                <>
                  {secondary.length > 0 ? <DropdownMenuSeparator /> : null}
                  <DropdownMenuItem onSelect={() => onCopy("page-link", backTo)}>
                    <Link2 className="h-4 w-4" />
                    {copied === "page-link" ? messages.actions.copied : messages.actions.copyLink}
                  </DropdownMenuItem>
                </>
              ) : null}
            </DropdownMenuContent>
          </DropdownMenu>
        ) : null}
      </div>
    </header>
  );
}

/* -------------------------------- resources ------------------------------- */

function ResourcesSection({
  copied,
  delivery,
  locale,
  messages,
  onCopy,
  snapshot,
}: {
  copied: string | null;
  delivery: ApplicationDeliveryDetail;
  locale: string | undefined;
  messages: ApplicationDetailMessages;
  onCopy: (key: string, value: string) => void;
  snapshot: ApplicationUsageSnapshot | undefined;
}) {
  const copy = messages.resources;
  const { domains } = delivery;
  const canonical =
    delivery.domains.items.find((domain) => domain.isCanonical) ?? delivery.domains.items[0];
  const unavailable = messages.usage.unavailable;
  const storageSnapshot = snapshot?.storage;
  const storageUsage = summarizeStorage(snapshot);

  return (
    <SectionCard description={copy.description} title={copy.title}>
      <ul className="-mx-5 mt-1 divide-y divide-[var(--sdk-color-border-default)] border-t border-[var(--sdk-color-border-default)]">
        <ResourceRow icon={<Link2 className="h-4 w-4" />} label={copy.url} hint={copy.urlHint}>
          {canonical && domains.availability === "available" ? (
            <>
              <a
                className="max-w-[280px] truncate font-mono text-[13px] text-[var(--sdk-color-text-primary)] underline-offset-2 hover:underline"
                href={`https://${canonical.hostname}${canonical.pathPrefix ?? ""}`}
                rel="noreferrer"
                target="_blank"
                title={canonical.hostname}
              >
                {canonical.hostname}
              </a>
              <IconAction
                label={`${copy.copy} ${canonical.hostname}`}
                onClick={() => onCopy("resource-url", canonical.hostname)}
              >
                {copied === "resource-url" ? (
                  <Check className="h-3.5 w-3.5 text-[var(--sdk-color-state-success)]" />
                ) : (
                  <Copy className="h-3.5 w-3.5" />
                )}
              </IconAction>
              <IconAction
                href={`https://${canonical.hostname}${canonical.pathPrefix ?? ""}`}
                label={`${copy.open} ${canonical.hostname}`}
              >
                <ExternalLink className="h-3.5 w-3.5" />
              </IconAction>
            </>
          ) : (
            <ResourceValue unavailable={domains.availability !== "available"}>
              {domains.availability !== "available"
                ? reasonText(unavailable, domains.availabilityReason)
                : copy.urlEmpty}
            </ResourceValue>
          )}
        </ResourceRow>

        <ResourceRow
          icon={<Database className="h-4 w-4" />}
          label={copy.storage}
          hint={copy.storageHint}
        >
          {storageUsage.available ? (
            <span className="tabular-nums text-[var(--sdk-color-text-primary)]">
              {formatByteSize(String(storageUsage.usedBytes), locale)}
              {storageUsage.limitBytes ? (
                <span className="text-[var(--sdk-color-text-muted)]">
                  {" / "}
                  {formatByteSize(String(storageUsage.limitBytes), locale)}
                </span>
              ) : null}
            </span>
          ) : (
            <ResourceValue unavailable>
              {reasonText(unavailable, storageSnapshot?.availabilityReason)}
            </ResourceValue>
          )}
        </ResourceRow>

        <ResourceRow
          icon={<Upload className="h-4 w-4" />}
          label={copy.singleFile}
          hint={copy.singleFileHint}
        >
          {!storageUsage.available ? (
            <ResourceValue unavailable>
              {reasonText(unavailable, storageSnapshot?.availabilityReason)}
            </ResourceValue>
          ) : storageUsage.singleFileLimitBytes ? (
            <span className="tabular-nums text-[var(--sdk-color-text-primary)]">
              {formatByteSize(String(storageUsage.singleFileLimitBytes), locale)}
            </span>
          ) : (
            <span className="text-[var(--sdk-color-text-muted)]">{copy.noLimit}</span>
          )}
        </ResourceRow>

        <ResourceRow
          icon={<Package className="h-4 w-4" />}
          label={copy.packages}
          hint={copy.packagesHint}
        >
          {storageUsage.available ? (
            <span className="tabular-nums text-[var(--sdk-color-text-primary)]">
              {templateMessage(copy.packagesValue, {
                count: formatUsageCount(String(storageUsage.packageCount), locale),
                size: formatByteSize(String(storageUsage.packageBytes), locale),
              })}
            </span>
          ) : (
            <ResourceValue unavailable>
              {reasonText(unavailable, storageSnapshot?.availabilityReason)}
            </ResourceValue>
          )}
        </ResourceRow>
      </ul>
    </SectionCard>
  );
}

function summarizeStorage(snapshot: ApplicationUsageSnapshot | undefined): {
  available: boolean;
  limitBytes: number;
  packageBytes: number;
  packageCount: number;
  singleFileLimitBytes: number;
  usedBytes: number;
} {
  const storage: ApplicationStorageSnapshot | undefined = snapshot?.storage;
  if (!storage) {
    return {
      available: false,
      limitBytes: 0,
      packageBytes: 0,
      packageCount: 0,
      singleFileLimitBytes: 0,
      usedBytes: 0,
    };
  }
  const usedBytes = storage.items.reduce((total, item) => total + toNumber(item.usedBytes), 0);
  const limits = storage.quotas.map((quota) => toNumber(quota.limitBytes)).filter((value) => value > 0);
  const singleFileLimits = storage.quotas
    .map((quota) => toNumber(quota.singleFileLimitBytes))
    .filter((value) => value > 0);
  return {
    available: storage.availability === "available",
    limitBytes: limits.length === 0 ? 0 : Math.max(...limits),
    packageBytes: storage.packages.reduce((total, item) => total + toNumber(item.sizeBytes), 0),
    packageCount: storage.packages.length,
    singleFileLimitBytes: singleFileLimits.length === 0 ? 0 : Math.max(...singleFileLimits),
    usedBytes,
  };
}

/* ------------------------------ observability ----------------------------- */

function ObservabilitySection({
  failures,
  loading,
  locale,
  messages,
  onWindowChange,
  reloadError,
  snapshot,
  window,
}: {
  failures: readonly ApplicationUsageSourceFailure[] | undefined;
  loading: boolean;
  locale: string | undefined;
  messages: ApplicationDetailMessages;
  onWindowChange: (window: ApplicationUsageWindow) => void;
  reloadError: unknown;
  snapshot: ApplicationUsageSnapshot | undefined;
  window: ApplicationUsageWindow;
}) {
  const copy = messages.usage;
  const [metric, setMetric] = useState<TrafficTrendMetric>("requests");
  const traffic = snapshot?.traffic;
  const service = snapshot?.service;
  const trend = traffic?.trend ?? [];
  const peak = peakTrendPoint(trend, metric);
  const trendTotal = sumTrend(trend, metric);
  const tenantApi = service?.usage.apiAttribution === "tenant";

  const requestsValue = loading
    ? "…"
    : traffic?.availability !== "available" || !traffic.measured
      ? copy.noData
      : formatUsageCount(traffic.totals.requests?.quantity, locale);
  const egressValue = loading
    ? "…"
    : traffic?.availability !== "available" || !traffic.measured
      ? copy.noData
      : formatUsageMeasure(traffic.totals.egressBytes?.quantity, "BYTE", locale);
  const apiValue = loading
    ? "…"
    : service?.availability !== "available"
      ? reasonText(copy.unavailable, service?.availabilityReason)
      : formatUsageCount(service?.usage.apiRequests?.quantity, locale);

  return (
    <section aria-label={messages.observability.title} className="space-y-3">
      <div className="flex flex-wrap items-end justify-between gap-3">
        <div className="min-w-0">
          <h2 className="text-[15px] font-semibold leading-6 text-[var(--sdk-color-text-primary)]">
            {messages.observability.title}
          </h2>
          <p className="mt-0.5 text-xs text-[var(--sdk-color-text-muted)]">
            {messages.observability.description}
          </p>
        </div>
        <Tabs onValueChange={(value) => onWindowChange(value as ApplicationUsageWindow)} value={window}>
          <TabsList aria-label={copy.window} className="h-9">
            {APPLICATION_USAGE_WINDOWS.map((option) => (
              <TabsTrigger
                className="min-w-0 px-3 text-xs"
                data-usage-window={option}
                key={option}
                value={option}
              >
                {copy.windows[option]}
              </TabsTrigger>
            ))}
          </TabsList>
        </Tabs>
      </div>

      {reloadError ? (
        <StatusNotice tone="danger">
          {reasonText(copy.unavailable, classifyReason(reloadError))}
        </StatusNotice>
      ) : null}
      {failures?.length ? (
        <StatusNotice tone="warning">
          {failures.map((failure) => `${failure.source}: ${reasonText(copy.unavailable, failure.reason)}`).join(" · ")}
        </StatusNotice>
      ) : null}
      {snapshot && !snapshot.traffic.attributed ? (
        <StatusNotice tone="warning">{copy.attribution.tenantHint}</StatusNotice>
      ) : null}

      <div className="grid gap-3 sm:grid-cols-3">
        <StatCard
          label={copy.kpi.requests}
          title={copy.kpi.requestsHint}
          value={<span className="tabular-nums">{requestsValue}</span>}
        />
        <StatCard
          label={copy.kpi.egress}
          title={copy.kpi.egressHint}
          value={<span className="tabular-nums">{egressValue}</span>}
        />
        <StatCard
          change={tenantApi ? copy.kpi.apiCallsTenant : undefined}
          label={copy.kpi.apiCalls}
          title={copy.kpi.apiCallsHint}
          value={<span className="tabular-nums">{apiValue}</span>}
        />
      </div>

      {traffic?.cdn ? (
        <div
          className="flex flex-wrap items-center gap-x-6 gap-y-2 rounded-[var(--sdk-radius-panel)] border border-[var(--sdk-color-border-default)] bg-[var(--sdk-color-surface-panel)] px-5 py-3 text-xs text-[var(--sdk-color-text-muted)]"
          data-usage-cdn-strip
        >
          <span className="font-medium text-[var(--sdk-color-text-primary)]">{copy.cdn.title}</span>
          {traffic.cdn.egressBytes ? (
            <span>
              {copy.cdn.egress}:{" "}
              <strong className="font-medium tabular-nums text-[var(--sdk-color-text-primary)]">
                {formatUsageMeasure(traffic.cdn.egressBytes.quantity, "BYTE", locale)}
              </strong>
            </span>
          ) : null}
          {traffic.cdn.requests ? (
            <span>
              {copy.cdn.requests}:{" "}
              <strong className="font-medium tabular-nums text-[var(--sdk-color-text-primary)]">
                {formatUsageCount(traffic.cdn.requests.quantity, locale)}
              </strong>
            </span>
          ) : null}
          {traffic.cdn.cacheHitBytes ? (
            <span>
              {copy.cdn.cacheHit}:{" "}
              <strong className="font-medium tabular-nums text-[var(--sdk-color-text-primary)]">
                {formatUsageMeasure(traffic.cdn.cacheHitBytes.quantity, "BYTE", locale)}
              </strong>
            </span>
          ) : null}
          {traffic.cdn.originBytes ? (
            <span>
              {copy.cdn.origin}:{" "}
              <strong className="font-medium tabular-nums text-[var(--sdk-color-text-primary)]">
                {formatUsageMeasure(traffic.cdn.originBytes.quantity, "BYTE", locale)}
              </strong>
            </span>
          ) : null}
        </div>
      ) : null}

      <div className="rounded-[var(--sdk-radius-panel)] border border-[var(--sdk-color-border-default)] bg-[var(--sdk-color-surface-panel)] p-5">
        <div className="flex flex-wrap items-start justify-between gap-3">
          <div className="min-w-0">
            <h3 className="text-sm font-medium text-[var(--sdk-color-text-primary)]">
              {copy.trend.title}
            </h3>
            <p className="mt-0.5 text-xs text-[var(--sdk-color-text-muted)]">
              {formatUsageWindowRange(snapshot?.windowStart, snapshot?.windowEnd, locale)}
            </p>
          </div>
          <Tabs onValueChange={(value) => setMetric(value as TrafficTrendMetric)} value={metric}>
            <TabsList aria-label={copy.trend.title} className="h-9">
              <TabsTrigger className="min-w-0 px-3 text-xs" data-trend-metric="requests" value="requests">
                {copy.trend.requests}
              </TabsTrigger>
              <TabsTrigger className="min-w-0 px-3 text-xs" data-trend-metric="egressBytes" value="egressBytes">
                {copy.trend.egress}
              </TabsTrigger>
            </TabsList>
          </Tabs>
        </div>

        <div className="mt-4" data-usage-trend-chart>
          {trend.length === 0 ? (
            <EmptyState description={copy.trend.empty} />
          ) : (
            <>
              <TrafficTrendChart metric={metric} points={trend} />
              <div className="mt-3 flex flex-wrap items-center gap-4 text-xs text-[var(--sdk-color-text-muted)]">
                <span>
                  {copy.trend.total}:{" "}
                  <strong className="font-medium tabular-nums text-[var(--sdk-color-text-primary)]">
                    {formatTrendValue(trendTotal, metric, locale)}
                  </strong>
                </span>
                {peak ? (
                  <span>
                    {copy.trend.maxDay}: {formatUtcDay(peak.date, locale)} (
                    {formatTrendValue(peak.value, metric, locale)})
                  </span>
                ) : null}
              </div>
            </>
          )}
        </div>
      </div>
    </section>
  );
}

/* -------------------------------- fact sheet ------------------------------- */

function ApplicationFactsSection({
  detail,
  messages,
}: {
  detail: DeployApplicationDetail;
  messages: ApplicationDetailMessages;
}) {
  const copy = messages.overview;
  const organizationId =
    detail.organizationId && detail.organizationId !== "0" ? detail.organizationId : undefined;
  const revisionPending =
    Boolean(detail.desiredRevisionId) && detail.desiredRevisionId !== detail.currentRevisionId;
  return (
    <SectionCard description={copy.description} title={copy.title}>
      <dl className="mt-1 grid gap-x-8 gap-y-4 sm:grid-cols-2 xl:grid-cols-3">
        <Fact label={copy.fields.applicationId}>
          <span className="select-all break-all font-mono text-[13px]">
            {detail.deployApplicationId ?? "—"}
          </span>
        </Fact>
        <Fact label={copy.fields.slug}>{detail.slug ?? "—"}</Fact>
        <Fact label={copy.fields.kind}>{appKindLabel(messages, detail.appKind)}</Fact>
        <Fact label={copy.fields.ownership}>
          <span className="flex flex-wrap items-center gap-2">
            <Badge variant="secondary">{ownershipLabel(detail, messages)}</Badge>
            {organizationId ? (
              <span className="text-xs text-[var(--sdk-color-text-muted)]">#{organizationId}</span>
            ) : null}
          </span>
        </Fact>
        <Fact label={copy.fields.environment}>{detail.defaultEnvironment ?? "—"}</Fact>
        <Fact label={copy.fields.platformTargets}>{detail.platformTargetCount ?? "—"}</Fact>
        <Fact label={copy.fields.latestRelease}>{detail.latestReleaseTag ?? "—"}</Fact>
        <Fact label={copy.fields.revision}>
          {revisionPending ? (
            <span className="flex items-center gap-1.5 text-[var(--sdk-color-state-warning)]">
              {copy.fields.revisionPending}
            </span>
          ) : (
            <span className="font-mono text-[13px]">{shortId(detail.currentRevisionId) ?? "—"}</span>
          )}
        </Fact>
        <Fact label={copy.fields.webConfig}>
          <Badge variant={detail.nginxConfigOverridden ? "warning" : "outline"}>
            {detail.nginxConfigOverridden
              ? copy.fields.webConfigOverridden
              : copy.fields.webConfigGenerated}
          </Badge>
        </Fact>
        <Fact label={copy.fields.createdAt}>{formatDateTime(detail.createdAt)}</Fact>
        <Fact label={copy.fields.updatedAt}>{formatDateTime(detail.updatedAt)}</Fact>
        <Fact label={copy.fields.tenant}>
          <span className="font-mono text-[13px]">{detail.tenantId ?? "—"}</span>
        </Fact>
      </dl>
    </SectionCard>
  );
}

function Fact({ children, label }: { children: ReactNode; label: string }) {
  return (
    <div className="min-w-0">
      <dt className="text-xs text-[var(--sdk-color-text-muted)]">{label}</dt>
      <dd className="mt-1 truncate text-sm text-[var(--sdk-color-text-primary)]">{children}</dd>
    </div>
  );
}

/* ------------------------------- usage detail ------------------------------ */

function UsageDetailSection({
  failures,
  loading,
  locale,
  messages,
  onWindowChange,
  reloadError,
  snapshot,
  window,
}: {
  failures: readonly ApplicationUsageSourceFailure[] | undefined;
  loading: boolean;
  locale: string | undefined;
  messages: ApplicationDetailMessages;
  onWindowChange: (window: ApplicationUsageWindow) => void;
  reloadError: unknown;
  snapshot: ApplicationUsageSnapshot | undefined;
  window: ApplicationUsageWindow;
}) {
  const copy = messages.usage;
  const traffic = snapshot?.traffic;
  const byHostname = traffic?.byHostname ?? [];
  const totalEgress = traffic?.totals.egressBytes?.quantity;
  const ledger = snapshot?.ledger ?? [];

  const hostnameColumns: DataTableColumn<ApplicationTrafficByHostname>[] = [
    {
      cell: (row) => (
        <span className="block max-w-[260px] truncate font-mono text-xs" title={row.hostname}>
          {row.hostname}
        </span>
      ),
      header: copy.hostnames.hostname,
      id: "hostname",
    },
    {
      align: "right",
      cell: (row) => formatUsageCount(row.requests, locale),
      header: copy.hostnames.requests,
      id: "requests",
    },
    {
      align: "right",
      cell: (row) => formatByteSize(row.egressBytes, locale),
      header: copy.hostnames.egress,
      id: "egress",
    },
    {
      align: "right",
      cell: (row) => formatRatio(usageRatio(row.egressBytes, totalEgress), locale),
      header: copy.hostnames.share,
      id: "share",
    },
  ];

  const ledgerColumns: DataTableColumn<ApplicationUsageLedgerEntry>[] = [
    {
      cell: (row) => (
        <BriefCell
          compact
          primary={dimensionLabel(copy.ledger.dimensions, row.dimension)}
          secondary={row.dimension}
        />
      ),
      header: copy.ledger.dimension,
      id: "dimension",
    },
    {
      align: "right",
      cell: (row) => formatUsageCount(row.quantity, locale),
      header: copy.ledger.quantity,
      id: "quantity",
    },
    { cell: (row) => row.unit || "—", header: copy.ledger.unit, id: "unit" },
    {
      cell: (row) => formatDateTime(row.periodStart ?? row.observedAt ?? row.createdAt, locale),
      header: copy.ledger.period,
      id: "period",
    },
    {
      cell: (row) => (
        <span
          className="block max-w-[220px] truncate font-mono text-[11px] text-[var(--sdk-color-text-muted)]"
          title={row.deduplicationKey ?? ""}
        >
          {row.deduplicationKey ?? "—"}
        </span>
      ),
      header: copy.ledger.source,
      id: "source",
    },
  ];

  return (
    <div className="space-y-4 pb-6">
      <SectionCard
        action={
          <div className="flex flex-wrap items-center gap-2">
            <Tabs onValueChange={(value) => onWindowChange(value as ApplicationUsageWindow)} value={window}>
              <TabsList aria-label={copy.window} className="h-9">
                {APPLICATION_USAGE_WINDOWS.map((option) => (
                  <TabsTrigger
                    className="min-w-0 px-3 text-xs"
                    data-usage-window={`detail-${option}`}
                    key={option}
                    value={option}
                  >
                    {copy.windows[option]}
                  </TabsTrigger>
                ))}
              </TabsList>
            </Tabs>
          </div>
        }
        description={copy.hostnames.description}
        title={copy.hostnames.title}
      >
        <div className="mb-3 flex flex-wrap items-center gap-2 text-xs text-[var(--sdk-color-text-muted)]">
          <Badge variant="outline">
            {templateMessage(copy.windowRange, {
              range: formatUsageWindowRange(snapshot?.windowStart, snapshot?.windowEnd, locale),
            })}
          </Badge>
          {snapshot ? (
            <Badge variant={snapshot.traffic.attributed ? "outline" : "warning"}>
              {snapshot.traffic.attributed ? copy.attribution.application : copy.attribution.tenant}
            </Badge>
          ) : null}
          {traffic ? (
            <Badge variant={traffic.completeness === "complete" ? "outline" : "warning"}>
              {copy.completeness[traffic.completeness]}
            </Badge>
          ) : null}
          {snapshot && snapshot.sources.length > 0 ? (
            <span data-usage-sources>
              {copy.sources}: {snapshot.sources.join(" · ")}
            </span>
          ) : null}
        </div>

        {reloadError ? (
          <StatusNotice tone="danger">
            {reasonText(copy.unavailable, classifyReason(reloadError))}
          </StatusNotice>
        ) : null}
        {failures?.length ? (
          <StatusNotice tone="warning">
            {failures.map((failure) => `${failure.source}: ${reasonText(copy.unavailable, failure.reason)}`).join(" · ")}
          </StatusNotice>
        ) : null}
        {traffic?.completeness === "partial" ? (
          <StatusNotice tone="warning">{copy.completeness.partialHint}</StatusNotice>
        ) : null}

        <DataTable
          className="mt-2 max-h-80"
          columns={hostnameColumns}
          density="compact"
          emptyDescription={copy.hostnames.empty}
          getRowId={(row) => row.hostname}
          loading={loading}
          rows={[...byHostname]}
          stickyHeader
        />
      </SectionCard>

      <SectionCard description={copy.ledger.description} title={copy.ledger.title}>
        <DataTable
          className="max-h-96"
          columns={ledgerColumns}
          density="compact"
          emptyDescription={copy.ledger.empty}
          getRowId={(row) => row.id}
          loading={loading}
          rows={[...ledger]}
          stickyHeader
        />
        <p className="mt-3 text-xs leading-5 text-[var(--sdk-color-text-muted)]">{copy.billingHint}</p>
      </SectionCard>

      <StorageSection locale={locale} messages={messages} snapshot={snapshot} />
    </div>
  );
}

/* --------------------------------- storage -------------------------------- */

function StorageSection({
  locale,
  messages,
  snapshot,
}: {
  locale: string | undefined;
  messages: ApplicationDetailMessages;
  snapshot: ApplicationUsageSnapshot | undefined;
}) {
  const copy = messages.usage.storage;
  if (!snapshot) {
    return (
      <SectionCard title={copy.title}>
        <p className="text-sm text-[var(--sdk-color-text-muted)]">{messages.usage.noData}</p>
      </SectionCard>
    );
  }
  const { storage } = snapshot;
  const quotaColumns: DataTableColumn<ApplicationStorageQuota>[] = [
    {
      cell: (row) => <span className="font-mono text-xs">{row.label}</span>,
      header: copy.quotaScope,
      id: "scope",
    },
    {
      align: "right",
      cell: (row) => formatByteSize(row.usedBytes, locale),
      header: copy.quotaUsed,
      id: "used",
    },
    {
      align: "right",
      cell: (row) => formatByteSize(row.limitBytes, locale),
      header: copy.quotaLimit,
      id: "limit",
    },
    {
      align: "right",
      cell: (row) => formatByteSize(row.singleFileLimitBytes, locale),
      header: copy.quotaSingleFile,
      id: "single",
    },
  ];
  const scopes: readonly ApplicationStorageUsage[] = storage.items;
  return (
    <SectionCard description={copy.description} title={copy.title}>
      {storage.availability !== "available" ? (
        <StatusNotice tone="warning">
          {reasonText(messages.usage.unavailable, storage.availabilityReason)}
        </StatusNotice>
      ) : (
        <ul className="space-y-2" data-usage-storage>
          {scopes.length === 0 ? (
            <li className="text-sm text-[var(--sdk-color-text-muted)]">
              {copy.scopes}: {messages.usage.noData}
            </li>
          ) : (
            scopes.map((item) => (
              <li
                className="flex items-center justify-between gap-3 rounded-[var(--sdk-radius-control)] bg-[var(--sdk-color-surface-panel-muted)] px-3 py-2"
                key={`${item.sourceLabel}:${item.label}`}
              >
                <span
                  className="min-w-0 truncate text-xs text-[var(--sdk-color-text-secondary)]"
                  title={item.label}
                >
                  {item.label}
                </span>
                <span className="shrink-0 text-sm font-medium tabular-nums text-[var(--sdk-color-text-primary)]">
                  {formatByteSize(item.usedBytes, locale)}
                </span>
              </li>
            ))
          )}
        </ul>
      )}

      <div className="mt-4 space-y-2">
        <h3 className="text-xs font-medium text-[var(--sdk-color-text-secondary)]">
          {copy.packages}
          <span className="ml-2 font-normal text-[var(--sdk-color-text-muted)]">
            {templateMessage(copy.packageCount, { count: String(storage.packages.length) })}
          </span>
        </h3>
        {storage.packages.length === 0 ? (
          <p className="text-xs text-[var(--sdk-color-text-muted)]">{copy.packageEmpty}</p>
        ) : (
          <ul className="space-y-1">
            {storage.packages.slice(0, 6).map((item) => (
              <li className="flex items-center justify-between gap-3 text-xs" key={item.id}>
                <span className="flex min-w-0 items-center gap-2">
                  <span className="truncate font-mono">{item.semanticVersion}</span>
                  {item.packageFormat ? <Badge variant="outline">{item.packageFormat}</Badge> : null}
                  {item.status ? <Badge variant="secondary">{item.status}</Badge> : null}
                </span>
                <span className="shrink-0 tabular-nums text-[var(--sdk-color-text-secondary)]">
                  {formatByteSize(item.sizeBytes, locale)}
                </span>
              </li>
            ))}
          </ul>
        )}
      </div>

      <div className="mt-4 space-y-2">
        <h3 className="text-xs font-medium text-[var(--sdk-color-text-secondary)]">{copy.quotas}</h3>
        <DataTable
          columns={quotaColumns}
          density="compact"
          emptyDescription={copy.quotaEmpty}
          getRowId={(row) => row.id}
          rows={[...storage.quotas]}
        />
      </div>
    </SectionCard>
  );
}

/* -------------------------------- readiness -------------------------------- */

function ReadinessSection({
  delivery,
  messages,
}: {
  delivery: ApplicationDeliveryDetail;
  messages: ApplicationDetailMessages;
}) {
  const copy = messages.readiness;
  const { readiness } = delivery;
  if (readiness.availability !== "available") {
    return (
      <SectionCard title={copy.title}>
        <StatusNotice tone="warning">
          {reasonText(messages.usage.unavailable, readiness.availabilityReason)}
        </StatusNotice>
      </SectionCard>
    );
  }
  const done = readiness.items.filter(
    (check) => check.status === "READY" || check.status === "NOT_APPLICABLE",
  ).length;
  return (
    <SectionCard
      action={
        <span className="flex items-center gap-2">
          <span className="text-xs tabular-nums text-[var(--sdk-color-text-muted)]">
            {done}/{readiness.items.length}
          </span>
          <StatusBadge
            label={readinessStatusLabel(copy.status, readiness.status)}
            showIcon
            status={(readiness.status ?? "PENDING").toLowerCase()}
            variant={readinessStatusVariant(readiness.status)}
          />
        </span>
      }
      description={copy.description}
      title={copy.title}
    >
      {readiness.blockingStep ? (
        <p className="text-xs text-[var(--sdk-color-state-warning)]">
          {copy.blocking}:{" "}
          {copy.steps[readiness.blockingStep as keyof typeof copy.steps] ?? readiness.blockingStep}
        </p>
      ) : null}
      {readiness.items.length === 0 ? (
        <p className="mt-3 text-sm text-[var(--sdk-color-text-muted)]">{copy.empty}</p>
      ) : (
        <ul className="mt-3 divide-y divide-[var(--sdk-color-border-default)]" data-readiness-checks>
          {readiness.items.map((check) => (
            <li
              className="flex items-center justify-between gap-3 py-2.5"
              data-readiness-step={check.step}
              key={check.step}
            >
              <span className="min-w-0">
                <span className="block text-sm text-[var(--sdk-color-text-primary)]">
                  {check.step === "UNKNOWN" ? check.step : copy.steps[check.step]}
                </span>
                {check.reason || check.detail ? (
                  <span className="block text-xs text-[var(--sdk-color-text-muted)]">
                    {check.reason ?? check.detail}
                  </span>
                ) : null}
              </span>
              {/* A ready step is the expected state; it is marked with a check
                  instead of a badge so the one blocked step is the thing that
                  draws the eye. */}
              {check.status === "READY" ? (
                <span className="shrink-0 text-[var(--sdk-color-state-success)]">
                  <Check aria-hidden="true" className="h-4 w-4" />
                  <span className="sr-only">{readinessStepLabel(copy.stepStatuses, check.status)}</span>
                </span>
              ) : (
                <Badge variant={readinessStepVariant(check.status)}>
                  {readinessStepLabel(copy.stepStatuses, check.status)}
                </Badge>
              )}
            </li>
          ))}
        </ul>
      )}
    </SectionCard>
  );
}

/* --------------------------------- domains -------------------------------- */

function DomainsSection({
  copied,
  delivery,
  messages,
  onCopy,
}: {
  copied: string | null;
  delivery: ApplicationDeliveryDetail;
  messages: ApplicationDetailMessages;
  onCopy: (key: string, value: string) => void;
}) {
  const copy = messages.domains;
  const { domains } = delivery;
  const canonicalOf = (domain: ApplicationDomainRecord): boolean => domain.isCanonical;

  return (
    <SectionCard description={copy.description} title={copy.title}>
      {domains.availability !== "available" ? (
        <StatusNotice tone="warning">
          {reasonText(messages.usage.unavailable, domains.availabilityReason)}
        </StatusNotice>
      ) : domains.items.length === 0 ? (
        <p className="text-sm text-[var(--sdk-color-text-muted)]">{copy.empty}</p>
      ) : (
        <ul className="divide-y divide-[var(--sdk-color-border-default)]" data-application-domains>
          {domains.items.map((domain) => (
            <li
              className="space-y-1.5 py-3 first:pt-0 last:pb-0"
              data-domain-hostname={domain.hostname}
              key={`${domain.hostname}:${domain.environment}`}
            >
              <div className="flex flex-wrap items-center justify-between gap-2">
                <span className="flex min-w-0 items-center gap-1.5">
                  <a
                    className="truncate font-mono text-[13px] text-[var(--sdk-color-text-primary)] underline-offset-2 hover:underline"
                    href={`https://${domain.hostname}${domain.pathPrefix ?? ""}`}
                    rel="noreferrer"
                    target="_blank"
                  >
                    {domain.hostname}
                  </a>
                  <IconAction
                    label={`${copy.copy} ${domain.hostname}`}
                    onClick={() => onCopy(`domain:${domain.hostname}`, domain.hostname)}
                  >
                    <Copy className="h-3.5 w-3.5" />
                  </IconAction>
                  {copied === `domain:${domain.hostname}` ? (
                    <span className="text-[11px] text-[var(--sdk-color-state-success)]">
                      {copy.copied}
                    </span>
                  ) : null}
                </span>
                <span className="flex shrink-0 items-center gap-1">
                  {canonicalOf(domain) ? <Badge variant="default">{copy.canonical}</Badge> : null}
                  <Badge variant="outline">
                    {copy.kinds[domain.kind as keyof typeof copy.kinds] ?? domain.kind}
                  </Badge>
                </span>
              </div>
              <div className="flex flex-wrap items-center gap-1.5 text-[11px]">
                <Badge variant="secondary">{domain.environment}</Badge>
                {/* A healthy binding is the norm; printing it on every row turns
                    the one row that needs attention into wallpaper. */}
                {bindingVariant(domain.bindingStatus) !== "success" ? (
                  <StatusBadge
                    label={domain.bindingStatus}
                    status={domain.bindingStatus.toLowerCase()}
                    variant={bindingVariant(domain.bindingStatus)}
                  />
                ) : null}
                {verificationVariant(domain.verificationStatus) !== "success" ? (
                  <StatusBadge
                    label={domain.verificationStatus}
                    status={domain.verificationStatus.toLowerCase()}
                    variant={verificationVariant(domain.verificationStatus)}
                  />
                ) : null}
              </div>
              {domain.dnsRecordName || domain.dnsRecordValue ? (
                <p className="break-all font-mono text-[11px] text-[var(--sdk-color-text-muted)]">
                  {copy.dnsHint}: {domain.dnsRecordName} = {domain.dnsRecordValue}
                </p>
              ) : null}
              {domain.cnameTarget ? (
                <p className="break-all font-mono text-[11px] text-[var(--sdk-color-text-muted)]">
                  {copy.cnameHint}: {domain.cnameTarget}
                </p>
              ) : null}
            </li>
          ))}
        </ul>
      )}
    </SectionCard>
  );
}

/* ------------------------------ delivery history --------------------------- */

function DeliveryHistorySection({
  delivery,
  messages,
}: {
  delivery: ApplicationDeliveryDetail;
  messages: ApplicationDetailMessages;
}) {
  const copy = messages.history;
  const deploymentColumns: DataTableColumn<ApplicationDeploymentRecord>[] = [
    {
      cell: (row) => (
        <span className="flex items-center gap-1.5 whitespace-nowrap">
          <StatusBadge
            label={row.deploymentStatus}
            status={row.deploymentStatus.toLowerCase()}
            variant={deploymentVariant(row.deploymentStatus)}
          />
          {row.rollbackFromDeploymentId ? <Badge variant="warning">{copy.rollbackBadge}</Badge> : null}
        </span>
      ),
      header: copy.columnsDeployment.status,
      id: "status",
    },
    { cell: (row) => row.environment, header: copy.columnsDeployment.environment, id: "environment" },
    {
      cell: (row) => (
        <BriefCell
          compact
          primary={row.deploymentKind ?? "—"}
          {...(row.deploymentTarget ? { secondary: row.deploymentTarget } : {})}
        />
      ),
      header: copy.columnsDeployment.kind,
      id: "kind",
    },
    {
      cell: (row) => (
        <span className="whitespace-nowrap">{formatDateTime(row.startedAt ?? row.createdAt)}</span>
      ),
      header: copy.columnsDeployment.startedAt,
      id: "startedAt",
    },
    {
      cell: (row) => <span className="whitespace-nowrap">{formatDateTime(row.completedAt)}</span>,
      header: copy.columnsDeployment.completedAt,
      id: "completedAt",
    },
  ];
  const releaseColumns: DataTableColumn<ApplicationReleaseRecord>[] = [
    {
      cell: (row) => (
        <span className="font-mono text-xs">
          {row.semanticVersion}
          {row.buildNumber ? `+${row.buildNumber}` : ""}
        </span>
      ),
      header: copy.columnsRelease.version,
      id: "version",
    },
    {
      cell: (row) => <Badge variant={releaseVariant(row.releaseStatus)}>{row.releaseStatus}</Badge>,
      header: copy.columnsRelease.status,
      id: "status",
    },
    {
      cell: (row) => <span className="whitespace-nowrap">{formatDateTime(row.createdAt)}</span>,
      header: copy.columnsRelease.createdAt,
      id: "createdAt",
    },
  ];
  return (
    <SectionCard description={copy.description} title={copy.title}>
      <div className="grid gap-6">
        <div className="space-y-2">
          <h3 className="text-xs font-medium text-[var(--sdk-color-text-secondary)]">
            {copy.deployments}
          </h3>
          {delivery.deployments.availability !== "available" ? (
            <StatusNotice tone="warning">
              {reasonText(messages.usage.unavailable, delivery.deployments.availabilityReason)}
            </StatusNotice>
          ) : (
            <DataTable
              className="max-h-64"
              columns={deploymentColumns}
              density="compact"
              emptyDescription={copy.empty}
              getRowId={(row) => row.id}
              rows={[...delivery.deployments.items]}
              stickyHeader
            />
          )}
        </div>
        <div className="space-y-2">
          <h3 className="text-xs font-medium text-[var(--sdk-color-text-secondary)]">
            {copy.releases}
          </h3>
          {delivery.releases.availability !== "available" ? (
            <StatusNotice tone="warning">
              {reasonText(messages.usage.unavailable, delivery.releases.availabilityReason)}
            </StatusNotice>
          ) : (
            <DataTable
              className="max-h-64"
              columns={releaseColumns}
              density="compact"
              emptyDescription={copy.empty}
              getRowId={(row) => row.id}
              rows={[...delivery.releases.items]}
              stickyHeader
            />
          )}
        </div>
      </div>
    </SectionCard>
  );
}

/* -------------------------------- primitives ------------------------------- */

function SectionCard({
  action,
  children,
  description,
  title,
}: {
  action?: ReactNode;
  children: ReactNode;
  description?: string | undefined;
  title: string;
}) {
  return (
    <section className="rounded-[var(--sdk-radius-panel)] border border-[var(--sdk-color-border-default)] bg-[var(--sdk-color-surface-panel)] px-5 pb-4 pt-4">
      <div className="flex flex-wrap items-start justify-between gap-3">
        <div className="min-w-0">
          <h2 className="text-[15px] font-semibold leading-6 text-[var(--sdk-color-text-primary)]">
            {title}
          </h2>
          {description ? (
            <p className="mt-0.5 text-xs text-[var(--sdk-color-text-muted)]">{description}</p>
          ) : null}
        </div>
        {action}
      </div>
      <div className="mt-2">{children}</div>
    </section>
  );
}

function ResourceRow({
  children,
  hint,
  icon,
  label,
}: {
  children: ReactNode;
  hint: string;
  icon: ReactNode;
  label: string;
}) {
  return (
    <li className="flex items-center gap-3 py-3.5">
      <span
        aria-hidden="true"
        className="flex h-9 w-9 shrink-0 items-center justify-center rounded-[10px] border border-[var(--sdk-color-border-default)] bg-[var(--sdk-color-surface-panel-muted)] text-[var(--sdk-color-text-secondary)]"
      >
        {icon}
      </span>
      <div className="min-w-0">
        <p className="text-sm text-[var(--sdk-color-text-primary)]">{label}</p>
        <p className="truncate text-xs text-[var(--sdk-color-text-muted)]">{hint}</p>
      </div>
      <div className="ml-auto flex min-w-0 items-center justify-end gap-1 text-sm">{children}</div>
    </li>
  );
}

function ResourceValue({ children, unavailable }: { children: ReactNode; unavailable?: boolean }) {
  return (
    <span
      className={
        unavailable
          ? "text-xs text-[var(--sdk-color-text-muted)]"
          : "text-[13px] text-[var(--sdk-color-text-secondary)]"
      }
    >
      {children}
    </span>
  );
}

function IconAction({
  children,
  href,
  label,
  onClick,
}: {
  children: ReactNode;
  href?: string | undefined;
  label: string;
  onClick?: (() => void) | undefined;
}) {
  const className =
    "inline-flex h-7 w-7 items-center justify-center rounded-[var(--sdk-radius-control)] text-[var(--sdk-color-text-muted)] transition-colors hover:bg-[var(--sdk-color-brand-primary-soft)] hover:text-[var(--sdk-color-text-primary)] focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-[var(--sdk-color-border-focus)]";
  if (href) {
    return (
      <a aria-label={label} className={className} href={href} rel="noreferrer" target="_blank" title={label}>
        {children}
      </a>
    );
  }
  return (
    <button aria-label={label} className={className} onClick={onClick} title={label} type="button">
      {children}
    </button>
  );
}

function BriefCell({
  compact = false,
  primary,
  secondary,
}: {
  compact?: boolean;
  primary: ReactNode;
  secondary?: string;
}) {
  return (
    <div className="min-w-0">
      <div
        className={[
          "truncate text-[var(--sdk-color-text-primary)]",
          compact ? "text-xs" : "text-sm font-medium",
        ].join(" ")}
      >
        {primary}
      </div>
      {secondary ? (
        <div className="truncate font-mono text-[11px] text-[var(--sdk-color-text-muted)]">
          {secondary}
        </div>
      ) : null}
    </div>
  );
}

/* --------------------------------- helpers -------------------------------- */

function toNumber(value: string | undefined): number {
  if (!value) {
    return 0;
  }
  const parsed = Number(value);
  return Number.isFinite(parsed) ? parsed : 0;
}

function initialOf(name: string): string {
  const trimmed = name.trim();
  return trimmed.length > 0 ? trimmed.charAt(0).toUpperCase() : "?";
}

function ownershipScopeOf(detail: DeployApplicationDetail): string {
  const scope = detail.ownershipScope ?? detail.ownerType;
  if (scope === "PLATFORM" || scope === "TENANT" || scope === "ORGANIZATION" || scope === "USER") {
    return scope;
  }
  return detail.organizationId && detail.organizationId !== "0" ? "ORGANIZATION" : "TENANT";
}

function ownershipLabel(detail: DeployApplicationDetail, messages: ApplicationDetailMessages): string {
  const copy = messages.overview;
  switch (ownershipScopeOf(detail)) {
    case "ORGANIZATION":
      return copy.fields.organization;
    case "TENANT":
      return copy.fields.tenant;
    default:
      return copy.ownershipFallback;
  }
}

function appKindLabel(messages: ApplicationDetailMessages, kind: string): string {
  const kinds = messages.overview.kinds as Record<string, string>;
  return kinds[kind] ?? kinds["UNKNOWN"] ?? kind;
}

function appStatusLabel(messages: ApplicationDetailMessages, status: string): string {
  const statuses = messages.overview.statuses as Record<string, string>;
  return statuses[status] ?? statuses["UNKNOWN"] ?? status;
}

function appStatusVariant(status: string): StatusBadgeVariant {
  switch (status as DeployApplicationStatus) {
    case "ACTIVE":
      return "success";
    case "READY":
    case "PAUSED":
      return "warning";
    case "FAILED":
      return "danger";
    case "ARCHIVED":
      return "secondary";
    default:
      return "default";
  }
}

function readinessStatusLabel(
  labels: ApplicationDetailMessages["readiness"]["status"],
  status: string | undefined,
): string {
  const record = labels as Record<string, string>;
  return record[status ?? "UNKNOWN"] ?? record["UNKNOWN"] ?? status ?? "UNKNOWN";
}

function readinessStatusVariant(status: string | undefined): StatusBadgeVariant {
  switch (status) {
    case "READY":
      return "success";
    case "BLOCKED":
      return "danger";
    case "PENDING":
      return "warning";
    default:
      return "default";
  }
}

function readinessStepLabel(
  labels: ApplicationDetailMessages["readiness"]["stepStatuses"],
  status: string,
): string {
  const record = labels as Record<string, string>;
  return record[status] ?? record["UNKNOWN"] ?? status;
}

function readinessStepVariant(
  status: string,
): "success" | "warning" | "danger" | "secondary" | "outline" {
  switch (status) {
    case "READY":
      return "success";
    case "PENDING":
      return "warning";
    case "BLOCKED":
      return "danger";
    case "EXTERNAL":
      return "outline";
    default:
      return "secondary";
  }
}

function bindingVariant(status: string): StatusBadgeVariant {
  switch (status.toUpperCase()) {
    case "ACTIVE":
    case "VERIFIED":
      return "success";
    case "PENDING":
    case "PAUSED":
      return "warning";
    case "FAILED":
      return "danger";
    case "ARCHIVED":
      return "secondary";
    default:
      return "default";
  }
}

function verificationVariant(status: string): StatusBadgeVariant {
  switch (status.toUpperCase()) {
    case "NOT_REQUIRED":
    case "VERIFIED":
      return "success";
    case "PENDING":
      return "warning";
    case "FAILED":
    case "EXPIRED":
      return "danger";
    default:
      return "default";
  }
}

function deploymentVariant(status: string): StatusBadgeVariant {
  switch (status.toUpperCase()) {
    case "LIVE":
    case "ACTIVE":
    case "APPROVED":
      return "success";
    case "FAILED":
    case "ROLLED_BACK":
    case "REJECTED":
      return "danger";
    case "DEGRADED":
    case "PENDING_REVIEW":
    case "IN_REVIEW":
    case "SUBMITTING":
      return "warning";
    case "CANCELLED":
      return "secondary";
    default:
      return "default";
  }
}

function releaseVariant(
  status: string,
): "default" | "secondary" | "success" | "warning" | "danger" | "outline" {
  switch (status.toUpperCase()) {
    case "ACTIVE":
      return "success";
    case "DRAFT":
      return "warning";
    case "RETIRED":
      return "danger";
    case "ARCHIVED":
    case "SUPERSEDED":
    case "DEPRECATED":
      return "secondary";
    default:
      return "outline";
  }
}

function dimensionLabel(labels: Record<string, string>, dimension: string): string {
  return labels[dimension] ?? dimension;
}

function reasonText(
  labels: Record<ApplicationUsageAvailabilityReason, string>,
  reason: ApplicationUsageAvailabilityReason | undefined,
): string {
  return reason ? labels[reason] : labels.unavailable;
}

function shortId(value: string | undefined): string | undefined {
  if (!value) {
    return undefined;
  }
  return value.length > 12 ? `${value.slice(0, 8)}…` : value;
}
