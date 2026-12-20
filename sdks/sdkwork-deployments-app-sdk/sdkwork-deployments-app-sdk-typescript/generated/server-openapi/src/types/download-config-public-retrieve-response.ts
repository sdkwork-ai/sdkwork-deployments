import type { DownloadConfigDocument } from './download-config-document';

export interface DownloadConfigPublicRetrieveResponse {
  code: 0;
  data: unknown & DownloadConfigDocument;
  /** Server-owned request correlation id. */
  traceId: string;
}
