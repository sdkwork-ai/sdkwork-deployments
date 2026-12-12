import type { CdnDomainResponse } from './cdn-domain-response';

export interface CdnDomainsCreateResponse201 {
  code: 0;
  data: unknown & { item: CdnDomainResponse; };
  /** Server-owned request correlation id. */
  traceId: string;
}
