/** 登记一个证书颁发机构账号所需的字段。 */
export interface CreateAcmeAccountRequest {
  caProfile: 'LETS_ENCRYPT_STAGING' | 'LETS_ENCRYPT_PRODUCTION';
  /** 必须与该 CA profile 的 directory 一致，否则签发出的证书来源与界面声明不符。 */
  directoryUrl: string;
  contactEmail: string;
  /** 需要 EAB 的 CA 才填写；Let's Encrypt 留空。 */
  externalAccountDigest?: string;
  /** 账户归属。缺省为 `PLATFORM`（管理端登记的默认账户）；用户自助登记应显式给 `USER` 与 `ownerUserId`。 */
  ownerKind?: 'PLATFORM' | 'ORGANIZATION' | 'USER';
  /** ownerKind 为 ORGANIZATION 时必填。 */
  ownerOrganizationId?: string;
  /** ownerKind 为 USER 时必填。 */
  ownerUserId?: string;
  /** 设为该 profile 的默认账户。仅 `PLATFORM` 允许；设为真时同 profile 的原默认账户 会被降级（同一事务内完成）。 */
  isDefault?: boolean;
}
