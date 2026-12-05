/** 吊销证书所需的字段。 */
export interface RevokeCertificateRequest {
  /** 会作为 reason code 转给 CA 的封闭集合。刻意不含 `UNSPECIFIED`（引擎无法 发送），并包含 `AFFILIATION_CHANGED`（引擎可发送）——存下引擎无法映射的 原因，会让吊销永远无法完成。 */
  reason: 'KEY_COMPROMISE' | 'AFFILIATION_CHANGED' | 'SUPERSEDED' | 'CESSATION_OF_OPERATION' | 'PRIVILEGE_WITHDRAWN';
}
