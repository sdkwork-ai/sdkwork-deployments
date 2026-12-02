export interface UpdateReleaseRollbackRequest {
  /** Optional echo of the version being republished; the path segment addresses it. */
  version?: string;
  releaseNotes?: string;
}
