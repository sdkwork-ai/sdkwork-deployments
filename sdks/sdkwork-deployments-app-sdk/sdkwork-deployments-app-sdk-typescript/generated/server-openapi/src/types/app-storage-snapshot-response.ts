export interface AppStorageSnapshotResponse {
  id: string;
  appId: string;
  environment: 'development' | 'test' | 'staging' | 'demo' | 'production';
  snapshotDate: string;
  driveSpaceId?: string;
  providerResourceUuid?: string;
  storageScope: 'DEPLOYMENT_SPACE' | 'WEBSITE_SPACE' | 'APP_UPLOAD' | 'PACKAGE_REGISTRY' | 'TOTAL';
  usedBytes: string;
  objectCount: string;
  fileCount: string;
  source: 'DRIVE_QUERY' | 'DRIVE_SNAPSHOT' | 'DEPLOY_PACKAGE_REGISTRY';
  sourceRevision?: string;
  capturedAt: string;
  createdAt: string;
  updatedAt: string;
  version: string;
}
