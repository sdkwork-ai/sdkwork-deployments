import type { AppDeploymentResponse } from './app-deployment-response';

export interface VmDeploymentObservationResponse {
  accepted: true;
  deployment: AppDeploymentResponse;
  sequence: string;
  executionRef: string;
  resultDigestSha256: string;
  observedAt: string;
}
