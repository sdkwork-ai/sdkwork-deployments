import type { VmArtifactReadDelegation } from './vm-artifact-read-delegation';
import type { VmDeploymentArtifactTarget } from './vm-deployment-artifact-target';

export interface VmDeploymentDispatchResponse {
  accepted: true;
  tenantId: string;
  subjectId: string;
  projectId?: string;
  taskId: string;
  operationId: string;
  idempotencyKey: string;
  fencingGeneration: string;
  deadlineUnixMs: string;
  target: VmDeploymentArtifactTarget;
  artifactDelegation: VmArtifactReadDelegation;
}
