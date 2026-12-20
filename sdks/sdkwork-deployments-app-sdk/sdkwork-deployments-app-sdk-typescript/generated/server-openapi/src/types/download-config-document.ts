import type { DownloadConfigArtifactDocument } from './download-config-artifact-document';
import type { DownloadConfigReleaseDocument } from './download-config-release-document';

/** Portal download configuration, structurally identical to the portal config/downloads.config.json (schemaVersion 1, release, artifacts). */
export interface DownloadConfigDocument {
  schemaVersion: number;
  release: DownloadConfigReleaseDocument;
  artifacts: DownloadConfigArtifactDocument[];
}
