import type { UpdatePlatform } from './update-platform';
import type { UpdatePlatformSummaryResponse } from './update-platform-summary-response';

export interface UpdateAppSummaryResponse {
  appId: string;
  targetCount: number;
  publishedCount: number;
  missingPlatforms: UpdatePlatform[];
  platforms: UpdatePlatformSummaryResponse[];
}
