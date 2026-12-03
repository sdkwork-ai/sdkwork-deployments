import type { UpdateChannel } from './update-channel';
import type { UpdateDeliveryKind } from './update-delivery-kind';
import type { UpdateProvider } from './update-provider';
import type { UpdateStandard } from './update-standard';

/** Absent fields keep their stored value on an existing target and take the
documented default on a create.
 */
export interface UpdateTargetUpsertRequest {
  label?: string;
  supported?: boolean;
  enabled?: boolean;
  comingSoon?: boolean;
  comingSoonNote?: string;
  deliveryKind?: UpdateDeliveryKind;
  updateStandard?: UpdateStandard;
  provider?: UpdateProvider;
  manifestUrl?: string;
  channel?: UpdateChannel;
  allowedChannels?: UpdateChannel[];
  currentVersion?: string;
  versionCode?: string;
  downloadUrl?: string;
  storeUrl?: string;
  minOsVersion?: string;
  sha256?: string;
  sha512?: string;
  sizeBytes?: string;
  minimumSupportedVersion?: string;
  forceUpdate?: boolean;
  allowPrerelease?: boolean;
  allowDowngrade?: boolean;
  requireSignature?: boolean;
  checkIntervalMinutes?: number;
  rolloutPercentage?: number;
  releaseNotesUrl?: string;
}
