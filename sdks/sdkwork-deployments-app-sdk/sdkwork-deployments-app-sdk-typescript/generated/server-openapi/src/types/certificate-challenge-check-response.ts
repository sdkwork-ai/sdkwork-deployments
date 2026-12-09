import type { CertificateChallengeCheckItem } from './certificate-challenge-check-item';

/** 平台 DNS 自查的只读结果：不写状态、不要求 CA 校验，可反复调用。 */
export interface CertificateChallengeCheckResponse {
  checkedAt: string;
  /** 仅当每一条 TXT 值都可见时为 `true`；放行要求全部可见。 */
  allVisible: boolean;
  items: CertificateChallengeCheckItem[];
}
