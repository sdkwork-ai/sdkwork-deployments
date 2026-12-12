export interface CdnDomainResponse {
  id: string;
  tenantId: string;
  appId: string;
  bindingId?: string;
  hostname: string;
  cdnProvider: 'ALIYUN_CDN' | 'TENCENT_CDN' | 'CLOUDFLARE';
  providerAccountId: string;
  providerDomainRef?: string;
  cnameTarget?: string;
  environment: 'development' | 'test' | 'staging' | 'demo' | 'production';
  status: 'PENDING' | 'ACTIVE' | 'PAUSED' | 'FAILED' | 'ARCHIVED';
  verifiedAt?: string;
  lastSyncAt?: string;
  createdAt: string;
  updatedAt: string;
  version: string;
}
