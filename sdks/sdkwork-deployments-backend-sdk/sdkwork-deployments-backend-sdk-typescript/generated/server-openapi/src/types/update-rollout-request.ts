import type { UpdateRolloutState } from './update-rollout-state';

export interface UpdateRolloutRequest {
  rolloutPercentage?: number;
  state?: UpdateRolloutState;
}
