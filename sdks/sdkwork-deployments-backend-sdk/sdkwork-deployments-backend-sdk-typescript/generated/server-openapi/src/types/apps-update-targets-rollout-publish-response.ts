import type { UpdateTargetResponse } from './update-target-response';

export interface AppsUpdateTargetsRolloutPublishResponse {
  code: 0;
  data: unknown & UpdateTargetResponse;
  /** Server-owned request correlation id. */
  traceId: string;
}
