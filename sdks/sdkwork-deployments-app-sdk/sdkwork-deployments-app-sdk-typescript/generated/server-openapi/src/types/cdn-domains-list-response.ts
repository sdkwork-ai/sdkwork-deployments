import type { CdnDomainResponse } from './cdn-domain-response';
import type { PageInfo } from './page-info';

export interface CdnDomainsListResponse {
  code: 0;
  data: unknown & { items: CdnDomainResponse[]; pageInfo: PageInfo; };
  /** Server-owned request correlation id. */
  traceId: string;
}
