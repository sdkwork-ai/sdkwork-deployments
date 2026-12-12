import type { CdnDomainResponse } from './cdn-domain-response';

export interface CdnDomainsUpdateResponse {
  code: 0;
  data: unknown & { item: CdnDomainResponse; };
  /** Server-owned request correlation id. */
  traceId: string;
}
