import type { UpdateAppSummaryResponse } from './update-app-summary-response';

export interface AppsUpdateTargetsSummaryRetrieveResponse {
  code: 0;
  data: unknown & UpdateAppSummaryResponse;
  /** Server-owned request correlation id. */
  traceId: string;
}
