export interface DownloadUpdateUpsertRequest {
  enabled?: boolean;
  provider?: 'deployments' | 'generic' | 'github' | 'none';
  feed_url?: string;
  github_owner?: string;
  github_repo?: string;
  channel_id?: string;
  channel_key?: 'nightly' | 'stable';
  channel_file?: string;
  allowed_channels?: ('nightly' | 'stable')[];
  allow_prerelease?: boolean;
  allow_downgrade?: boolean;
  minimum_supported_version?: string;
  check_interval_minutes?: number;
  rollout_percentage?: number;
  release_notes_url?: string;
}
