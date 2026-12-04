/** 操作者可修改的证书设置；未提供的字段保持原值。 */
export interface UpdateCertificateRequest {
  autoRenew?: boolean;
  renewBeforeDays?: number;
  caProfile?: 'LETS_ENCRYPT_STAGING' | 'LETS_ENCRYPT_PRODUCTION';
  preferredKeyAlgorithm?: 'RSA' | 'ECDSA';
}
