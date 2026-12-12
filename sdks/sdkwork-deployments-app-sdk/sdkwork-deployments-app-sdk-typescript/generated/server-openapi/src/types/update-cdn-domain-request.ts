export interface UpdateCdnDomainRequest {
  status?: 'PENDING' | 'ACTIVE' | 'PAUSED' | 'FAILED' | 'ARCHIVED';
  providerDomainRef?: string;
  cnameTarget?: string;
}
