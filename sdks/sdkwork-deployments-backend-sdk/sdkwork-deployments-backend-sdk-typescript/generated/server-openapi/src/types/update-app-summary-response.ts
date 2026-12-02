import type { UpdatePlatform } from './update-platform';
import type { UpdatePlatformSummaryResponse } from './update-platform-summary-response';

export interface UpdateAppSummaryResponse {
  appId: string;
  targetCount: number;
  publishedCount: number;
  /** Mandatory platforms with no supported target. */
  missingPlatforms: UpdatePlatform[];
  platforms: UpdatePlatformSummaryResponse[];
}
