export interface CreateCdnDomainRequest {
  hostname: string;
  cdnProvider: 'ALIYUN_CDN' | 'TENCENT_CDN' | 'CLOUDFLARE';
  providerAccountId: string;
  bindingId?: string;
  providerDomainRef?: string;
  cnameTarget?: string;
  environment?: 'development' | 'test' | 'staging' | 'demo' | 'production';
}
