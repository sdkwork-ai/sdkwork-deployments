/** 把证书迁到另一个 CA 账号。 */
export interface RebindCertificateAccountRequest {
  /** 目标账号的 uuid，必须是本租户的活动账号。 */
  accountId: string;
}
