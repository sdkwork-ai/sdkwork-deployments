import type { AcmeAccountResponse } from './acme-account-response';

export interface AcmeAccountsUpdateResponse {
  code: 0;
  data: unknown & { item: AcmeAccountResponse; };
  /** Server-owned request correlation id. */
  traceId: string;
}
