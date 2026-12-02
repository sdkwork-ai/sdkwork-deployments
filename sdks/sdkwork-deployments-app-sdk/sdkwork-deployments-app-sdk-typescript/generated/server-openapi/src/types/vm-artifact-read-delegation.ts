export interface VmArtifactReadDelegation {
  issuer: string;
  tenantId: string;
  subjectId: string;
  projectId?: string;
  appId: string;
  platformTargetId: string;
  deploymentId: string;
  releaseId: string;
  packageId: string;
  driveNodeId: string;
  driveNodeVersionId: string;
  format: 'OCI_IMAGE' | 'TAR_GZ';
  runtimeReference?: string;
  digestSha256: string;
  manifestSha256?: string;
  operationId: string;
  audience: 'sdkwork-vm';
  issuedAtUnixMs: string;
  expiresAtUnixMs: string;
  replayId: string;
  contentLengthBytes: string;
  signedToken: string;
}
