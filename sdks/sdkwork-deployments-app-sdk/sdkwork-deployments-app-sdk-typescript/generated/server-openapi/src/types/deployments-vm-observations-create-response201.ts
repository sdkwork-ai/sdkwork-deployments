import type { VmDeploymentObservationResponse } from './vm-deployment-observation-response';

export interface DeploymentsVmObservationsCreateResponse201 {
  code: 0;
  data: unknown & { item: VmDeploymentObservationResponse; };
  /** Server-owned request correlation id. */
  traceId: string;
}
