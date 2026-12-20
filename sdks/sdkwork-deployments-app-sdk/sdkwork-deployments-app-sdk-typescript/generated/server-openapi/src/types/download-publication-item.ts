import type { DownloadItemUpsertRequest } from './download-item-upsert-request';
import type { DownloadUpdateUpsertRequest } from './download-update-upsert-request';

export interface DownloadPublicationItem {
  itemKey: string;
  item: DownloadItemUpsertRequest;
  update?: DownloadUpdateUpsertRequest;
}
