/** 租户的一个证书颁发机构账号。 */
export interface AcmeAccountResponse {
  id: string;
  tenantId: string;
  caProfile: 'LETS_ENCRYPT_STAGING' | 'LETS_ENCRYPT_PRODUCTION';
  /** 该账号所属 CA 的 ACME directory。 */
  directoryUrl: string;
  contactEmail: string;
  /** 需要 EAB 的 CA 所提供的账户摘要；Let's Encrypt 不需要。 */
  externalAccountDigest?: string;
  status: 'ACTIVE' | 'DISABLED' | 'INVALID';
  createdAt: string;
  updatedAt: string;
  version: string;
}
