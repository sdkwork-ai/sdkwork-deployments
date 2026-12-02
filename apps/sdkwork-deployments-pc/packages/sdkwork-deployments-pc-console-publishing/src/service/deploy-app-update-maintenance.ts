/**
 * Application update maintenance: the service behind the row action.
 *
 * The panel maintains one update target per `(platform, architecture)` of an
 * application. Like the rest of this directory it is UI-framework-free: it takes
 * the generated app client and returns plain data, so the console and any host
 * that can build the client share one implementation.
 *
 * Three contract rules shape this module:
 *
 * - **The path carries the target's identity.** A target is addressed by
 *   `(platform, architecture)`, not by an opaque row id, so every write names the
 *   same three segments the operator sees in the dialog.
 * - **Every write carries an `Idempotency-Key`.** The generated methods require
 *   one, so this module mints it per call; a double-clicked save retries, it does
 *   not publish twice.
 * - **The rollback address names a version.** The path segment is required, and
 *   the contract's escape hatch for "the previous release" is the literal
 *   `none`.
 */
import type {
  SdkworkDeployAppClient,
  UpdateAppSummaryResponse,
  UpdateArchitecture,
  UpdatePlatform,
  UpdateReleasePublishRequest,
  UpdateReleaseResponse,
  UpdateReleaseRollbackRequest,
  UpdateRolloutRequest,
  UpdateTargetResponse,
  UpdateTargetUpsertRequest,
} from "@sdkwork/deployments-pc-console-core/sdk";

export type DeployAppUpdateMaintenanceService = ReturnType<
  typeof createDeployAppUpdateMaintenanceService
>;

/** The target identity that addresses every endpoint of this surface. */
export interface DeployAppUpdateTargetKey {
  readonly appId: string;
  readonly platform: UpdatePlatform;
  readonly architecture: UpdateArchitecture;
}

function idempotencyParams(): { idempotencyKey: string } {
  return { idempotencyKey: crypto.randomUUID() };
}

/**
 * Binds the application update endpoints to one authenticated app client.
 * @param client - App-plane client from the console's `deployClient` prop.
 * @returns The operations the update maintenance dialog renders.
 */
export function createDeployAppUpdateMaintenanceService(client: SdkworkDeployAppClient) {
  const targets = () => client.apps.updateTargets;
  return {
    /** Per-platform rollup, used by the dialog header and a row badge. */
    summary: (appId: string): Promise<UpdateAppSummaryResponse> =>
      targets().summary.retrieve(appId),

    /** Every target of the application. */
    list: async (appId: string): Promise<UpdateTargetResponse[]> => {
      const page = await targets().list(appId);
      return page.items ?? [];
    },

    /** One target. */
    retrieve: (key: DeployAppUpdateTargetKey): Promise<UpdateTargetResponse> =>
      targets().retrieve(key.appId, key.platform, key.architecture),

    /** Creates the target when absent and patches the supplied fields otherwise. */
    save: (
      key: DeployAppUpdateTargetKey,
      body: UpdateTargetUpsertRequest,
    ): Promise<UpdateTargetResponse> =>
      targets().update(
        key.appId,
        key.platform,
        key.architecture,
        body,
        idempotencyParams(),
      ),

    /** Removes one target. */
    remove: (key: DeployAppUpdateTargetKey): Promise<void> =>
      targets().delete(key.appId, key.platform, key.architecture),

    /** The target's release history, newest first. */
    releases: async (key: DeployAppUpdateTargetKey): Promise<UpdateReleaseResponse[]> => {
      const page = await targets().releases.list(key.appId, key.platform, key.architecture);
      return page.items ?? [];
    },

    /** Publishes one version on the target's current or stated channel. */
    publish: (
      key: DeployAppUpdateTargetKey,
      body: UpdateReleasePublishRequest,
    ): Promise<UpdateReleaseResponse> =>
      targets().releases.publish(
        key.appId,
        key.platform,
        key.architecture,
        body,
        idempotencyParams(),
      ),

    /** Republishes an earlier version with the rollback flag set. */
    rollback: (
      key: DeployAppUpdateTargetKey,
      version: string,
      body: UpdateReleaseRollbackRequest,
    ): Promise<UpdateReleaseResponse> =>
      targets().releases.rollback(
        key.appId,
        key.platform,
        key.architecture,
        version,
        body,
        idempotencyParams(),
      ),

    /** Changes rollout percentage or state without publishing a version. */
    rollout: (
      key: DeployAppUpdateTargetKey,
      body: UpdateRolloutRequest,
    ): Promise<UpdateTargetResponse> =>
      targets().rollout.publish(
        key.appId,
        key.platform,
        key.architecture,
        body,
        idempotencyParams(),
      ),
  };
}
