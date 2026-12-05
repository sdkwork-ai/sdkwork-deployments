/** 证书当前的实际开启状态，与 Drive 中的 `state.json` 一致。 */
export interface CertificateActivationResponse {
  certificateId: string;
  enabled: boolean;
  /** 当前生效的证书版本；缺省表示取最新版本。 */
  activeVersionId?: string;
  updatedAt: string;
  /** 最近一次改动该开关的主体，例如 `user:377816760880988160`。 */
  updatedBy: string;
}
