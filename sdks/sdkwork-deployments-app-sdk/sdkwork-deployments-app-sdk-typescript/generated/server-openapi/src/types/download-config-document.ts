import type { DownloadConfigArtifactDocument } from './download-config-artifact-document';
import type { DownloadConfigReleaseDocument } from './download-config-release-document';

/** Portal download configuration, structurally identical to the portal config/downloads.config.json (schemaVersion 1, release, artifacts). Field names, optionality and value types are the portal document contract; do not add a field here without the portal normalizer accepting it. */
export interface DownloadConfigDocument {
  schemaVersion: number;
  release: DownloadConfigReleaseDocument;
  artifacts: DownloadConfigArtifactDocument[];
}
