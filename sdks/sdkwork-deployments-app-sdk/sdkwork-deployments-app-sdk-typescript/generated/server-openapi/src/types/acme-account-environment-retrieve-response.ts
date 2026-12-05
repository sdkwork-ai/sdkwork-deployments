import type { AcmeAccountEnvironment } from './acme-account-environment';

export interface AcmeAccountEnvironmentRetrieveResponse {
  code: 0;
  data: unknown & { item: AcmeAccountEnvironment; };
  /** Server-owned request correlation id. */
  traceId: string;
}
