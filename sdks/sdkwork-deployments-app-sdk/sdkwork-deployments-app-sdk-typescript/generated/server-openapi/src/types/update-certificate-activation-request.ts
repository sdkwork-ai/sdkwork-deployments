/** 开启或关闭一张证书的域名解析。 */
export interface UpdateCertificateActivationRequest {
  /** `true` 让该证书参与其域名/IP 的解析，`false` 将其撤出解析。关闭后同一 域名若有其它已开启证书则由其接管；全部关闭则握手失败。 */
  enabled: boolean;
}
