import type { VmRuntimeProfile } from './vm-runtime-profile';

export interface VmDeploymentDispatchRequest {
  subjectId: string;
  projectId?: string;
  taskId: string;
  operationId: string;
  idempotencyKey: string;
  fencingGeneration: string;
  deadlineUnixMs: string;
  runtimeProfile: VmRuntimeProfile;
}
