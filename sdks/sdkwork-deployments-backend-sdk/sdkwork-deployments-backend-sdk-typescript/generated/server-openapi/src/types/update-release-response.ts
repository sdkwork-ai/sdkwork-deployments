import type { UpdateChannel } from './update-channel';

export interface UpdateReleaseResponse {
  id: string;
  version: string;
  versionCode?: string;
  channel: UpdateChannel;
  releaseNotes?: string;
  releaseNotesUrl?: string;
  downloadUrl?: string;
  manifestUrl?: string;
  sha256?: string;
  sha512?: string;
  sizeBytes?: string;
  rolloutPercentage: number;
  minimumSupportedVersion?: string;
  mandatory: boolean;
  status: 'published' | 'superseded' | 'rolled_back';
  publishedAt: string;
  publishedBy?: string;
}
