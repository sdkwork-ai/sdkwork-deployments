import type { DownloadConfigDocument } from './download-config-document';
import type { SdkWorkResourceData } from './sdk-work-resource-data';

export interface DownloadConfigPublicRetrieveResponse {
  code: 0;
  data: unknown & SdkWorkResourceData & { item: DownloadConfigDocument; };
  /** Server-owned request correlation id. */
  traceId: string;
}
