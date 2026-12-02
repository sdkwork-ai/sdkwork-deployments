import type { VmRuntimeProfile } from './vm-runtime-profile';

export interface VmDeploymentArtifactTarget {
  appId: string;
  platformTargetId: string;
  deploymentId: string;
  releaseId: string;
  packageId: string;
  packageFormat: 'OCI_IMAGE' | 'TAR_GZ';
  runtimeProfile: VmRuntimeProfile;
  driveNodeId: string;
  driveNodeVersionId: string;
  driveSpaceId?: string;
  digestSha256: string;
  manifestSha256: string;
  runtimeReference?: string;
  contentLengthBytes: string;
}
