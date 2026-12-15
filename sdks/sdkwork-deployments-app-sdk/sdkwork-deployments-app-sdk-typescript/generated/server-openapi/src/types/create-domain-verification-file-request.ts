export interface CreateDomainVerificationFileRequest {
  /** 签发平台 */
  platform: 'WECHAT_OFFICIAL_ACCOUNT' | 'WECHAT_MINI_PROGRAM' | 'ALIPAY' | 'BYTEDANCE' | 'APPLE' | 'GOOGLE' | 'CUSTOM';
  /** 平台发放的文件名，单段 ASCII，以 .txt / .html / .xml 结尾 */
  fileName: string;
  content: string;
  /** Exact registered hostname to bind; omit for zone-level publication. */
  hostnameId?: string;
  /** Exact relative or fully qualified DNS owner. Registered hostnames reuse their id; DNS-only names stay isolated without creating a hostname. */
  hostname?: string;
}
