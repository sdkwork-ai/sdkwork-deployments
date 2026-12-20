export interface DownloadCardUpsertRequest {
  title?: string;
  description?: string;
  icon?: string;
  tone?: string;
  kind?: string;
  badge?: string;
  primary_strategy?: 'detected-platform' | 'first-available';
  hidden?: boolean;
  sort_order?: number;
}
