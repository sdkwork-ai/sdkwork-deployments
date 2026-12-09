import type { CertificateChallengeCheckResponse } from './certificate-challenge-check-response';

export interface CertificatesChallengeCheckResponse {
  code: 0;
  data: unknown & { item: CertificateChallengeCheckResponse; };
  /** Server-owned request correlation id. */
  traceId: string;
}
