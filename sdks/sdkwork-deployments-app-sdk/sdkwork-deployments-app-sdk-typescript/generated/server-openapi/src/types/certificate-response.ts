export interface CertificateResponse {
  id: string;
  certName: string;
  certificateSource: 'MANAGED' | 'CUSTOM';
  caProfile: 'LETS_ENCRYPT_STAGING' | 'LETS_ENCRYPT_PRODUCTION' | 'CUSTOM';
  certificateScope: 'SINGLE_DOMAIN' | 'WILDCARD';
  /** The resolved method the challenge orchestrator must present. A `WILDCARD` certificate always reports `DNS_01`. */
  validationMethod: 'AUTO' | 'HTTP_01' | 'DNS_01';
  /** Who presents this certificate's challenge responses. `MANUAL` means the order is parked until an operator publishes the TXT records and releases it through `certificates.challenge.verify`; `MANAGED` means the platform drives the whole issuance. Reported per certificate because both modes look identical in `status`, and only this field says whether the operator has work to do. Always present: rows written before the switch read as `MANAGED`, which is what they were. */
  presentationMode: 'MANAGED' | 'MANUAL';
  /** The cloud account pinned to present this certificate's DNS-01 challenges, absent when the certificate defers to its zone or to the deployment-level provider configuration. */
  providerAccountId?: string;
  preferredKeyAlgorithm: 'RSA' | 'ECDSA';
  identifiers: string[];
  currentVersionId?: string;
  issuer?: string;
  notBefore?: string;
  notAfter?: string;
  autoRenew: boolean;
  renewalStatus: 'NONE' | 'PLANNED' | 'PROCESSING' | 'FAILED';
  status: 'PENDING' | 'ISSUING' | 'ACTIVE' | 'EXPIRED' | 'FAILED' | 'REVOKED';
  /** Lead time before expiry at which renewal starts. The server sends the derived instants below so every surface agrees on one window rule instead of each re-implementing it. */
  renewBeforeDays: number;
  /** When renewal work becomes due for the version being served: `max(notBefore + lifetime/3, notAfter - renewBeforeDays)`. The lifetime floor keeps a lead time longer than a short-lived certificate's own life from making a fresh certificate immediately due. */
  renewalDueAt?: string;
  /** Whole days until the served version expires, floored; negative once past. Floored so that a certificate with twelve hours left and one that expired yesterday cannot both render as `0`. */
  daysUntilExpiry?: number;
  /** Where the served version sits in its validity window right now. Computed at read time, never stored: a persisted phase would be wrong from the instant the clock crossed a boundary. */
  validityPhase?: 'NOT_YET_VALID' | 'VALID' | 'EXPIRING_SOON' | 'EXPIRED';
  /** When renewal last ran to completion, successfully or not. */
  lastRenewalAt?: string;
  /** Consecutive failed renewal attempts, reset to zero by a success. Exposed because the retry backoff hides repetition from the schedule: without it a certificate failing every day is indistinguishable from one that has never been tried. */
  renewalFailureCount: number;
  /** 边缘是否正在用该证书解析其域名/IP。它来自运维控制的开关（Drive 中的 `state.json`），而不是由状态推导：一张 `ACTIVE` 证书可以同时被撤出解析， 用状态推断会让控制台声称域名有证书，而实际上握手会失败。缺省表示当前 API 未对该证书建模该开关，按“正在提供”处理。 */
  enabled?: boolean;
  /** Whether this certificate's issued material has been archived to Drive. `NONE` means never issued and never attempted (the default, so a row written before the archive feature existed reads honestly); `PENDING` and `STORING` are queued and uploading; `ARCHIVED` means the material is in Drive and `archiveSpaceId`/`archiveFolderNodeId` name where; `FAILED` is the state `certificates.archive.retry` exists for; and `SKIPPED` means archiving is switched off on this deployment, which is a security-adjacent setting and must not read as a failure. */
  archiveStatus: 'NONE' | 'PENDING' | 'STORING' | 'ARCHIVED' | 'FAILED' | 'SKIPPED';
  /** Drive space holding the archived certificate material. An opaque string, not a numeric id. Present only once the archive row names one. */
  archiveSpaceId?: string;
  /** Drive folder node holding the archived certificate material. An opaque string, not a numeric id. */
  archiveFolderNodeId?: string;
  /** 吊销时间。主列表按设计隐藏已吊销的证书，因此不提供该字段就无法回答 「这张证书是否被吊销、何时」。与 `revocationReason` 成对写入。 */
  revokedAt?: string;
  /** 吊销原因，会作为 reason code 转给颁发机构。封闭集合：刻意不含 `UNSPECIFIED`（引擎无法发送），并包含 `AFFILIATION_CHANGED`。 */
  revocationReason?: 'KEY_COMPROMISE' | 'AFFILIATION_CHANGED' | 'SUPERSEDED' | 'CESSATION_OF_OPERATION' | 'PRIVILEGE_WITHDRAWN';
  createdAt: string;
  updatedAt: string;
  version: string;
}
