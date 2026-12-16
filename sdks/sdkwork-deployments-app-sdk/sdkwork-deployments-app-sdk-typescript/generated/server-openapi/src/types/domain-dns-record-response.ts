export interface DomainDnsRecordResponse {
  id: string;
  /** zone 内记录的绝对 owner，例如 `www.example.com`。 */
  recordName: string;
  /** zone 相对主机记录（`@` 为 apex，`www`，`*`）。 */
  host: string;
  /** 记录类型，沿用服务商拼写（A、AAAA、CNAME、TXT、MX）。 */
  recordType: string;
  /** 记录值 —— A/AAAA 为解析 IP，CNAME/MX 为目标。 */
  recordValue: string;
  ttlSeconds?: number;
  /** MX/SRV 等携带优先级的记录类型的优先级。 */
  priority?: number;
  /** 服务商解析线路；按线路拆分记录时为该行所属线路。 */
  recordLine?: string;
  /** 服务商侧解析状态；DISABLED 为已暂停。 */
  recordStatus: 'ENABLED' | 'DISABLED';
  /** 该记录解析到的已登记 hostname；owner 未匹配任何 hostname 时省略。 */
  hostnameId?: string;
  /** When this TXT represents an issued verification-file content proof, its exact DNS owner. */
  txtRecordName?: string;
  /** Binding of the verification file to its local registry identifier; not a platform verification secret. */
  txtRecordValue?: string;
  /** Expiry of the local TXT content challenge, when issued. */
  txtExpiresAt?: string;
  /** 快照读取自的服务商家族。 */
  dnsProvider: string;
  /** 读取快照所用的云账号；部署级凭据应答时为 `deployment-config`。 */
  providerAccountId: string;
  /** 服务商返回的记录标识（如有）。 */
  providerRecordRef?: string;
  /** 该行从服务商读取的时间。 */
  syncedAt: string;
  /** 公共 DNS 验证状态，与 `recordStatus` 是两条独立维度：`recordStatus` 是服务商侧的暂停开关，本字段是外部解析器能否真正解析到该记录。 新建记录为 `UNVERIFIED`；只有 `domainZones.dnsRecords.verify` 会写入其他取值。 */
  verificationStatus: 'UNVERIFIED' | 'VERIFIED' | 'MISMATCHED' | 'UNREACHABLE';
  /** 最近一次公共 DNS 验证时间；从未验证时省略。 */
  verifiedAt?: string;
  /** 最近一次验证未通过时解析器返回的原因摘要；通过时省略。 */
  verificationMessage?: string;
}
