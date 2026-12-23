import type { AppPublishEnvironment } from './app-publish-environment';
import type { AppResourceKind } from './app-resource-kind';
import type { AppResourceLinkStatus } from './app-resource-link-status';

export interface UpsertAppResourceLinkRequest {
  environment: AppPublishEnvironment;
  resourceKind: AppResourceKind;
  resourceRef: string;
  /** Optional provider code for the official account or mini program. */
  providerCode?: string;
  /** Deprecated and must be false. Payment account defaults are owned by the payment domain. */
  isDefault?: boolean;
  bindingStatus?: AppResourceLinkStatus;
  /** Display snapshot and provider facts to store with the binding. */
  metadata?: Record<string, unknown>;
}
