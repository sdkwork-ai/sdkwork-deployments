import type { SdkWorkPageData } from './sdk-work-page-data';
import type { UpdateTargetResponse } from './update-target-response';

export interface UpdateTargetsListResponse {
  code: 0;
  data: unknown & SdkWorkPageData & { items?: UpdateTargetResponse[]; };
  /** Server-owned request correlation id. */
  traceId: string;
}
