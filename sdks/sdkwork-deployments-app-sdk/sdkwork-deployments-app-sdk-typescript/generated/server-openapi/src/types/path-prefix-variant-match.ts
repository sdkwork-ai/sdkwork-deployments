export interface PathPrefixVariantMatch {
  type: 'PATH_PREFIX';
  /** 文件原文，逐字节保存与返回 */
  pathPrefix: string;
}
