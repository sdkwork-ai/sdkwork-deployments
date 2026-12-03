import type { UpdateArchitecture } from './update-architecture';
import type { UpdateChannel } from './update-channel';
import type { UpdateDeliveryKind } from './update-delivery-kind';
import type { UpdatePlatform } from './update-platform';
import type { UpdateProvider } from './update-provider';
import type { UpdateRolloutState } from './update-rollout-state';
import type { UpdateStandard } from './update-standard';

export interface UpdateTargetDocument {
  /** Version token the client must know. An unknown token means "refuse and fall back to the packaged manifest", which is what lets a field change meaning without silently misreading an old client.
 */
  schemaVersion: string;
  productKey: string;
  appId: string;
  platform: UpdatePlatform;
  architecture: UpdateArchitecture;
  supported: boolean;
  enabled: boolean;
  comingSoon: boolean;
  comingSoonNote?: string;
  deliveryKind: UpdateDeliveryKind;
  updateStandard: UpdateStandard;
  provider: UpdateProvider;
  channel: UpdateChannel;
  allowedChannels: UpdateChannel[];
  currentVersion?: string;
  versionCode?: string;
  releaseNotes?: string;
  releaseNotesUrl?: string;
  downloadUrl?: string;
  manifestUrl?: string;
  storeUrl?: string;
  minOsVersion?: string;
  sha256?: string;
  sizeBytes?: string;
  minimumSupportedVersion?: string;
  forceUpdate: boolean;
  allowPrerelease: boolean;
  allowDowngrade: boolean;
  checkIntervalMinutes: number;
  rolloutPercentage: number;
  rolloutState: UpdateRolloutState;
  publishedAt?: string;
  revision: string;
}
