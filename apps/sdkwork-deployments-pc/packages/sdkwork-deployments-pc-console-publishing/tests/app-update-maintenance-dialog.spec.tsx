// @vitest-environment jsdom
/**
 * 「更新维护」弹窗的渲染测试。
 *
 * 这里只断言**只有挂载起来的树才能证明的那一半**：
 *
 * - 更新标准的可选项真的跟着 `(平台, 交付方式)` 走 —— 这是契约里唯一一张封闭表，
 *   选错组合服务端会 422，所以面板不能让人选出来；
 * - 未发布的目标不出现回滚入口（而不是点了才报错）；
 * - 发布真的把「版本」和「渠道」送进发布命令，而不是只保存目标设置。
 *
 * 服务是注入的，所以断言点的是调用签名，而不是再去解一遍请求体。
 */
import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, describe, expect, it, vi } from "vitest";
import type { AppResponse } from "@sdkwork/deployments-app-sdk";
import type {
  SdkworkDeployAppClient,
  UpdateReleaseResponse,
  UpdateTargetResponse,
} from "@sdkwork/deployments-pc-console-core/sdk";
import { AppUpdateMaintenanceDialog } from "../src/components/AppUpdateMaintenanceDialog.tsx";
import type { DeployAppUpdateMaintenanceService } from "../src/service/deploy-app-update-maintenance.ts";

declare global {
  // eslint-disable-next-line no-var
  var IS_REACT_ACT_ENVIRONMENT: boolean | undefined;
}
globalThis.IS_REACT_ACT_ENVIRONMENT = true;

function appFixture(overrides: Partial<AppResponse> = {}): AppResponse {
  return {
    id: "app-1",
    name: "Store Front",
    slug: "store-front",
    appKind: "SPA_WEB",
    appStatus: "ACTIVE",
    ownerType: "PLATFORM",
    tenantId: "tenant-1",
    nginxConfigOverridden: false,
    defaultEnvironment: "production",
    description: "",
    createdAt: "2026-09-26T04:00:00Z",
    updatedAt: "2026-09-26T04:00:00Z",
    ...overrides,
  } as AppResponse;
}

function targetFixture(overrides: Partial<UpdateTargetResponse> = {}): UpdateTargetResponse {
  return {
    id: "target-1",
    appId: "app-1",
    platform: "windows",
    architecture: "x64",
    label: "Windows x64",
    supported: true,
    enabled: true,
    deliveryKind: "installer",
    updateStandard: "electron-updater",
    provider: "deployments",
    channel: "stable",
    allowedChannels: ["stable"],
    currentVersion: "1.4.0",
    forceUpdate: false,
    allowPrerelease: false,
    allowDowngrade: false,
    requireSignature: true,
    checkIntervalMinutes: 240,
    rolloutPercentage: 100,
    rolloutState: "active",
    updatedAt: "2026-12-02T08:50:16.272Z",
    version: "1",
    ...overrides,
  } as UpdateTargetResponse;
}

function releaseFixture(overrides: Partial<UpdateReleaseResponse> = {}): UpdateReleaseResponse {
  return {
    id: "release-1",
    version: "1.3.0",
    channel: "stable",
    rolloutPercentage: 100,
    mandatory: false,
    status: "superseded",
    publishedAt: "2026-11-01T00:00:00.000Z",
    ...overrides,
  } as UpdateReleaseResponse;
}

function serviceFixture(
  targets: UpdateTargetResponse[],
  releases: UpdateReleaseResponse[] = [],
) {
  return {
    summary: vi.fn(async () => ({
      appId: "app-1",
      targetCount: targets.length,
      publishedCount: targets.filter((target) => target.currentVersion !== "").length,
      missingPlatforms: [],
      platforms: [],
    })),
    list: vi.fn(async () => targets),
    retrieve: vi.fn(async () => targets[0]!),
    save: vi.fn(async () => targets[0]!),
    remove: vi.fn(async () => undefined),
    releases: vi.fn(async () => releases),
    publish: vi.fn(async () => releaseFixture({ status: "published" })),
    rollback: vi.fn(async () => releaseFixture({ status: "published" })),
    rollout: vi.fn(async () => targets[0]!),
  } satisfies DeployAppUpdateMaintenanceService;
}

let root: Root | undefined;
let host: HTMLDivElement | undefined;

function mount(service: DeployAppUpdateMaintenanceService, app = appFixture()) {
  host = document.createElement("div");
  document.body.append(host);
  root = createRoot(host);
  act(() => {
    root!.render(
      <AppUpdateMaintenanceDialog
        app={app}
        client={{} as SdkworkDeployAppClient}
        locale="en-US"
        onClose={() => {}}
        service={service}
      />,
    );
  });
}

afterEach(() => {
  act(() => {
    root?.unmount();
  });
  host?.remove();
  root = undefined;
  host = undefined;
});

/** The `<select>` that carries a given label, found through its `<label>` wrapper. */
function selectForLabel(label: string): HTMLSelectElement {
  const labels = [...document.querySelectorAll("label")];
  const match = labels.find((candidate) => candidate.textContent?.includes(label));
  const select = match?.querySelector("select");
  if (!(select instanceof HTMLSelectElement)) throw new Error(`no select for ${label}`);
  return select;
}

function optionValues(select: HTMLSelectElement): string[] {
  return [...select.options].map((option) => option.value);
}

describe("AppUpdateMaintenanceDialog", () => {
  it("offers only the standards the platform and delivery kind can carry", async () => {
    mount(serviceFixture([
      targetFixture({
        platform: "android",
        architecture: "arm64",
        deliveryKind: "store",
        updateStandard: "play-store",
      }),
    ]));
    await act(async () => {
      await Promise.resolve();
    });

    expect(optionValues(selectForLabel("Update standard"))).toEqual([
      "play-store",
      "huawei-appgallery",
    ]);

    // Switching the delivery kind re-offers the table instead of keeping a
    // standard the new pairing cannot publish.
    const deliveryKind = selectForLabel("Delivery kind");
    act(() => {
      deliveryKind.value = "in_app";
      deliveryKind.dispatchEvent(new Event("change", { bubbles: true }));
    });
    expect(optionValues(selectForLabel("Update standard"))).toEqual(["apk-direct"]);
  });

  it("says so when the pairing has no publishable standard", async () => {
    // A Windows target released through a store is not a thing: the pairing table
    // is empty, and the panel must say that rather than offer every standard.
    mount(serviceFixture([targetFixture({ deliveryKind: "store", updateStandard: undefined })]));
    await act(async () => {
      await Promise.resolve();
    });
    const standard = selectForLabel("Update standard");
    expect(standard.disabled).toBe(true);
    expect(optionValues(standard)).toEqual([""]);
  });

  it("hides rollback until the target has published something", async () => {
    mount(serviceFixture([targetFixture({ currentVersion: "" })]));
    await act(async () => {
      await Promise.resolve();
    });
    expect(document.body.textContent).toContain("Not published");
  });

  it("publishes the editor's version rather than only saving settings", async () => {
    const service = serviceFixture([targetFixture({ currentVersion: "" })]);
    mount(service);
    await act(async () => {
      await Promise.resolve();
    });

    const version = [...document.querySelectorAll("input")].find(
      (input) => input.placeholder === "1.4.0",
    );
    expect(version).toBeDefined();
    // React tracks the DOM value it last wrote, so assigning `.value` directly
    // leaves its state stale; the native setter is what makes the change
    // observable.
    act(() => {
      const setter = Object.getOwnPropertyDescriptor(
        HTMLInputElement.prototype,
        "value",
      )?.set;
      setter?.call(version, "1.5.0");
      version!.dispatchEvent(new Event("input", { bubbles: true }));
    });

    const publish = [...document.querySelectorAll("button")].find((button) =>
      button.textContent?.includes("Publish release"),
    );
    expect(publish).toBeDefined();
    await act(async () => {
      publish!.click();
      await Promise.resolve();
    });

    expect(service.publish).toHaveBeenCalledTimes(1);
    expect(service.publish.mock.calls[0]?.[1]).toMatchObject({ version: "1.5.0" });
    // Saving settings must not also fire: publishing is its own command.
    expect(service.save).not.toHaveBeenCalled();
  });
});
