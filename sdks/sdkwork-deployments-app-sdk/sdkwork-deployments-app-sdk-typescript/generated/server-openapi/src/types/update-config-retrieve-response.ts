import type { UpdateTargetDocument } from './update-target-document';

export interface UpdateConfigRetrieveResponse {
  code: 0;
  data: unknown & UpdateTargetDocument;
  /** Server-owned request correlation id. */
  traceId: string;
}
