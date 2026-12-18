export interface DomainVerificationHostScopeTxt {
  /** Expected host-scoped TXT owner reported by self-check. This value does not publish a record. */
  recordName: string;
  /** Expected TXT value reported by self-check. This value does not publish a record. */
  recordValue: string;
}
