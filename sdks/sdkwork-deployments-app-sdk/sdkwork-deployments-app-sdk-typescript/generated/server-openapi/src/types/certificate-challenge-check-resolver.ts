/** 一个解析器对某条 TXT 的查询结果。返回给控制台是为了让“不可见”能说明 “谁查了、看到了什么”，区分解析尚未传播与平台侧解析器不可达。 */
export interface CertificateChallengeCheckResolver {
  resolver: string;
  observed: string[];
  error?: string;
}
