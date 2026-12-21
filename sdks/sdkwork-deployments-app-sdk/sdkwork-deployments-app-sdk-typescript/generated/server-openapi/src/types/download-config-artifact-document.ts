export interface DownloadConfigArtifactDocument {
  id: string;
  os: 'macos' | 'windows' | 'harmonyos_pc' | 'harmonyos_mobile' | 'linux' | 'ios' | 'android' | 'miniprogram';
  arch: 'arm64' | 'x64' | 'universal';
  format: string;
  pkgName: string;
  sha256: string;
  /** Explicit installer address. Omitted when the portal derives it from release.downloadBaseUrl and pkgName. */
  url?: string;
  deliveryType: 'binary' | 'store' | 'qr';
  deviceForm?: 'phone' | 'tablet' | 'all' | 'desktop';
  installChannel?: 'store' | 'tablet' | 'direct' | 'beta' | 'enterprise' | 'qr';
  qrUrl?: string;
  notes?: string;
}
