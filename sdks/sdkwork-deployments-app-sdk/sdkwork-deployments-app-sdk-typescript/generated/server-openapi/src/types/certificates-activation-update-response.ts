import type { CertificateActivationResponse } from './certificate-activation-response';

export interface CertificatesActivationUpdateResponse {
  code: 0;
  data: unknown & { item: CertificateActivationResponse; };
  /** Server-owned request correlation id. */
  traceId: string;
}
