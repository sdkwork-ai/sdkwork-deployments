import type { CertificateChallengeCheckResolver } from './certificate-challenge-check-resolver';

/** 一条 TXT 值及平台当前是否可见。通配符证书会同时覆盖 `*.example.com` 与 `example.com`，CA 为两者各开一个授权，两条值共用同一个 `_acme-challenge.example.com` 记录名但值不同，因此检查按“值”进行。 */
export interface CertificateChallengeCheckItem {
  identifier: string;
  recordName: string;
  recordType: string;
  recordValue: string;
  visible: boolean;
  resolvers: CertificateChallengeCheckResolver[];
}
