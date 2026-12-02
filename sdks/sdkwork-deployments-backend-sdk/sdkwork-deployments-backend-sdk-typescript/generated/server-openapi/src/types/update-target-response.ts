import type { UpdateArchitecture } from './update-architecture';
import type { UpdateChannel } from './update-channel';
import type { UpdateDeliveryKind } from './update-delivery-kind';
import type { UpdatePlatform } from './update-platform';
import type { UpdateProvider } from './update-provider';
import type { UpdateRolloutState } from './update-rollout-state';
import type { UpdateStandard } from './update-standard';

export interface UpdateTargetResponse {
  id: string;
  appId: string;
  platform: UpdatePlatform;
  architecture: UpdateArchitecture;
  label: string;
  /** FALSE records that the application does not ship this platform, which is
what allows a mandatory platform to have no published target.
 */
  supported: boolean;
  enabled: boolean;
  deliveryKind: UpdateDeliveryKind;
  updateStandard: UpdateStandard;
  provider: UpdateProvider;
  manifestUrl?: string;
  channel: UpdateChannel;
  allowedChannels: UpdateChannel[];
  currentVersion?: string;
  versionCode?: string;
  downloadUrl?: string;
  storeUrl?: string;
  minOsVersion?: string;
  sha256?: string;
  sha512?: string;
  sizeBytes?: string;
  minimumSupportedVersion?: string;
  forceUpdate: boolean;
  allowPrerelease: boolean;
  allowDowngrade: boolean;
  requireSignature: boolean;
  checkIntervalMinutes: number;
  rolloutPercentage: number;
  rolloutState: UpdateRolloutState;
  releaseNotesUrl?: string;
  publishedAt?: string;
  updatedAt: string;
  version: string;
}
