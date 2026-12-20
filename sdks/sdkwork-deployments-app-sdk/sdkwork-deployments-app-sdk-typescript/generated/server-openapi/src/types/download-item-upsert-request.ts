export interface DownloadItemUpsertRequest {
  platform?: 'windows' | 'macos' | 'linux' | 'android' | 'ios' | 'harmonyos' | 'docker' | 'helm' | 'generic';
  architecture?: 'x64' | 'arm64' | 'universal';
  label?: string;
  file_name?: string;
  version?: string;
  release_tag?: string;
  package_id?: string;
  artifact_id?: string;
  download_source?: Record<string, unknown>;
  size_bytes?: string;
  checksum_sha256?: string;
  primary_action?: boolean;
  disabled?: boolean;
  unavailable_label?: string;
  sort_order?: number;
}
