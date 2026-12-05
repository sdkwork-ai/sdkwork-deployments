/** 签发引擎实际生效的 CA 配置。 */
export interface AcmeAccountEnvironment {
  /** 订单未指明账号时引擎回退使用的 ACME directory。缺省表示该部署不托管签发。 */
  deploymentDirectoryUrl?: string;
  /** 账号凭据是否跨重启保留。`false` 时每次重启都会向 CA 注册新账号。 */
  accountCredentialsPersisted: boolean;
}
