import type { VmDeploymentDispatchResponse } from './vm-deployment-dispatch-response';

export interface DeploymentsVmDispatchCreateResponse {
  code: 0;
  data: unknown & { item: VmDeploymentDispatchResponse; };
  /** Server-owned request correlation id. */
  traceId: string;
}
