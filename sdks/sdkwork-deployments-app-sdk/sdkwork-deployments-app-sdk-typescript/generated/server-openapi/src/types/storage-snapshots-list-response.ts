import type { AppStorageSnapshotResponse } from './app-storage-snapshot-response';
import type { PageInfo } from './page-info';

export interface StorageSnapshotsListResponse {
  code: 0;
  data: unknown & { items: AppStorageSnapshotResponse[]; pageInfo: PageInfo; };
  /** Server-owned request correlation id. */
  traceId: string;
}
