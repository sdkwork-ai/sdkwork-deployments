import type { UpdateReleaseResponse } from './update-release-response';

export interface AppsUpdateTargetReleasesPublishResponse {
  code: 0;
  data: unknown & UpdateReleaseResponse;
  /** Server-owned request correlation id. */
  traceId: string;
}
