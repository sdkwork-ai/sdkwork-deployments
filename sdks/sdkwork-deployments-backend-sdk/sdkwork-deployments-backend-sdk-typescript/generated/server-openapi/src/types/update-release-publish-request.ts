import type { UpdateChannel } from './update-channel';

export interface UpdateReleasePublishRequest {
  /** Semantic version this publication advances the channel to. */
  version: string;
  /** Monotonic integer for platforms that require one (Android versionCode, iOS build number). */
  versionCode?: string;
  channel?: UpdateChannel;
  releaseNotes?: string;
  releaseNotesUrl?: string;
  downloadUrl?: string;
  manifestUrl?: string;
  sha256?: string;
  sha512?: string;
  sizeBytes?: string;
  rolloutPercentage?: number;
  minimumSupportedVersion?: string;
  mandatory?: boolean;
}
