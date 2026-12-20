import type { DownloadCardUpsertRequest } from './download-card-upsert-request';
import type { DownloadCatalogUpsertRequest } from './download-catalog-upsert-request';
import type { DownloadPublicationItem } from './download-publication-item';

export interface DownloadPublicationRequest {
  catalog: DownloadCatalogUpsertRequest;
  cardKey: string;
  card: DownloadCardUpsertRequest;
  items: DownloadPublicationItem[];
}
