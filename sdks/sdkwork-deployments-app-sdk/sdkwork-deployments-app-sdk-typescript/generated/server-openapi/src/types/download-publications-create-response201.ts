import type { DownloadCatalogResponse } from './download-catalog-response';

export interface DownloadPublicationsCreateResponse201 {
  code: 0;
  data: unknown & { item: DownloadCatalogResponse; };
  /** Server-owned request correlation id. */
  traceId: string;
}
