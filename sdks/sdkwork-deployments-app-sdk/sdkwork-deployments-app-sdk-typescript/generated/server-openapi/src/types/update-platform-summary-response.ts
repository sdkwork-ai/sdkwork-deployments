import type { UpdatePlatform } from './update-platform';
import type { UpdateRolloutState } from './update-rollout-state';

export interface UpdatePlatformSummaryResponse {
  platform: UpdatePlatform;
  targetCount: number;
  publishedCount: number;
  currentVersion?: string;
  rolloutState: UpdateRolloutState;
  rolloutPercentage: number;
  supported: boolean;
}
