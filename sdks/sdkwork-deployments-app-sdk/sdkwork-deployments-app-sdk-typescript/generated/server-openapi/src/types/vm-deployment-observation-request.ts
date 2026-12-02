import type { VmDeploymentObservationStatus } from './vm-deployment-observation-status';

export interface VmDeploymentObservationRequest {
  subjectId: string;
  projectId?: string;
  taskId: string;
  operationId: string;
  idempotencyKey: string;
  fencingGeneration: string;
  sequence: string;
  observationIdempotencyKey: string;
  status: VmDeploymentObservationStatus;
  executionRef: string;
  resultDigestSha256: string;
  observedAt: string;
}
