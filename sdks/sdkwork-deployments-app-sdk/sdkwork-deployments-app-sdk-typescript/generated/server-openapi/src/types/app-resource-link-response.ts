import type { AppPublishEnvironment } from './app-publish-environment';
import type { AppResourceKind } from './app-resource-kind';
import type { AppResourceLinkStatus } from './app-resource-link-status';

export interface AppResourceLinkResponse {
  id: string;
  appId: string;
  environment: AppPublishEnvironment;
  resourceKind: AppResourceKind;
  /** The provider-side identifier: the WeChat AppID for an official account or mini program. */
  resourceRef: string;
  providerCode?: string;
  /** Deprecated and always false: each environment has one channel account, and payment account defaults are owned by the payment domain. */
  isDefault: boolean;
  bindingStatus: AppResourceLinkStatus;
  /** Display snapshot and provider facts the binding was approved with. */
  metadata: Record<string, unknown>;
  createdAt: string;
  updatedAt: string;
  version: string;
}
