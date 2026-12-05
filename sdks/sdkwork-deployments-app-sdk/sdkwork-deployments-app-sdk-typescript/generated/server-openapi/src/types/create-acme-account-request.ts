/** 登记一个证书颁发机构账号所需的字段。 */
export interface CreateAcmeAccountRequest {
  caProfile: 'LETS_ENCRYPT_STAGING' | 'LETS_ENCRYPT_PRODUCTION';
  /** 必须与该 CA profile 的 directory 一致，否则签发出的证书来源与界面声明不符。 */
  directoryUrl: string;
  contactEmail: string;
  /** 需要 EAB 的 CA 才填写；Let's Encrypt 留空。 */
  externalAccountDigest?: string;
}
