import type { SdkWorkPageData } from './sdk-work-page-data';
import type { UpdateReleaseResponse } from './update-release-response';

export interface AppsUpdateTargetReleasesListResponse {
  code: 0;
  data: unknown & SdkWorkPageData & { items?: UpdateReleaseResponse[]; };
  /** Server-owned request correlation id. */
  traceId: string;
}
