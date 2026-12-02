import type { PackageFormat } from './package-format';

export interface RegisterPackageRequest {
  platformTargetId: string;
  buildId: string;
  packageFormat: PackageFormat;
  semanticVersion: string;
  packageSizeBytes: string;
  checksumSha256: string;
  manifestSha256: string;
  runtimeReference?: string;
  driveNodeId: string;
  /** Immutable Drive logical node-version identifier for downstream content verification. This reference does not grant read access. */
  driveNodeVersionId?: string;
  driveSpaceId?: string;
  signingIdentityId?: string;
  minPlatformVersion?: string;
  architectures?: string[];
  bundleIdentity?: Record<string, unknown>;
  validationReport?: Record<string, unknown>;
  idempotencyKey?: string;
}
