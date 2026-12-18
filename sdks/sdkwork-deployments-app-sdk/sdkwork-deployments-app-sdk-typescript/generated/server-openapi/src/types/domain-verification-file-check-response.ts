import type { DomainVerificationHostScopeTxt } from './domain-verification-host-scope-txt';

export interface DomainVerificationFileCheckResponse {
  hostScopeTxt?: DomainVerificationHostScopeTxt;
  /** Registered exact hostname id bound to this file, when applicable. */
  hostnameId?: string;
  /** Host where the matching response was observed. */
  hostname?: string;
  /** Local registry id when a TXT challenge binding is available. */
  fileName?: string;
  /** Exact issued DNS owner for the content ownership proof. */
  txtRecordName?: string;
  /** Expected value binding the published file to its registry id. */
  txtRecordValue?: string;
  txtExpiresAt?: string;
  /** 是否有任一协议取回了 2xx 响应 */
  reachable: boolean;
  /** 取回内容是否与保存的文件逐字节一致 */
  matched: boolean;
  /** 命中方案的 HTTP 状态码 */
  statusCode?: number;
  /** 命中方案(https 或 http) */
  scheme?: string;
  /** 未通过时的一句话事实(各协议的结果) */
  detail?: string;
  /** 自检时间 */
  checkedAt: string;
}
