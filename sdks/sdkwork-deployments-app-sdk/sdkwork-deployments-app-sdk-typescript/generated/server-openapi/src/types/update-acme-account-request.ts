/** 修改一个已有 CA 账号；未提供的字段保持原值。至少提供一项。 */
export interface UpdateAcmeAccountRequest {
  /** `DISABLED` 是受支持的退役方式。置为 `ACTIVE` 时，若同 profile 已有其它 活动账号则拒绝，避免出现两个候选。 */
  status?: 'ACTIVE' | 'DISABLED';
  /** 更正到期提醒的接收地址，不影响已签发的证书。 */
  contactEmail?: string;
}
