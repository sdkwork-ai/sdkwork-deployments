export interface DownloadCatalogUpsertRequest {
  app_id?: string;
  product_key?: string;
  product_name?: string;
  product_version?: string;
  default_channel_key?: 'nightly' | 'stable';
}
