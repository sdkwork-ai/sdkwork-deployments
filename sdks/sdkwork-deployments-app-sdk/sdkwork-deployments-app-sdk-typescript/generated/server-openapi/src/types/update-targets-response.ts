import type { UpdateTargetResponse } from './update-target-response';

export interface UpdateTargetsResponse {
  code: 0;
  data: unknown & UpdateTargetResponse;
  /** Server-owned request correlation id. */
  traceId: string;
}
