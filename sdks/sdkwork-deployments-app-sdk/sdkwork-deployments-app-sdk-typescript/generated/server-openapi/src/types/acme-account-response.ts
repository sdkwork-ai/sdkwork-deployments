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
  /** 账户归属：`PLATFORM` 为平台默认账户（管理端签发使用），`ORGANIZATION` 为组织共享， `USER` 为个人。控制台据此分组，并标出实际生效的那一个。 */
  ownerKind: 'PLATFORM' | 'ORGANIZATION' | 'USER';
  /** 归属组织；`ownerKind=ORGANIZATION` 时存在。 */
  ownerOrganizationId?: string;
  /** 归属用户；`ownerKind=USER` 时存在。 */
  ownerUserId?: string;
  /** 是否为该颁发机构的默认账户。仅 `PLATFORM` 可为真，且每个 profile 至多一个。 */
  isDefault: boolean;
}
