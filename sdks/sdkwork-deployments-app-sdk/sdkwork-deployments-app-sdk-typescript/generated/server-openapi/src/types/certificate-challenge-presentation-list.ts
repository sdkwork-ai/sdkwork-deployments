import type { CertificateChallengePresentationResponse } from './certificate-challenge-presentation-response';

/** The manual presentation of one certificate's current order. */
export interface CertificateChallengePresentationList {
  /** `MANAGED` or `MANUAL`. A managed certificate has no instructions to show, so `items` is empty; the mode is still reported so the console can tell "nothing to publish" apart from "not prepared yet". */
  presentationMode: 'MANAGED' | 'MANUAL';
  /** Whether the operator's release has already been recorded. `true` means the order is queued for CA validation and waiting on the CA, not on the operator. */
  presentationReleased: boolean;
  /** Why `items` is empty, when the platform can say so and waiting would not help. `NO_ACME_ACCOUNT` means the tenant has no active CA account, so no order can be opened; `NO_ORDER` means the certificate carries no order at all. Absent means the order simply has not been prepared yet. */
  pendingReason?: 'NO_ACME_ACCOUNT' | 'NO_ORDER';
  /** The last failure code recorded on the order (or its challenge), when there is one. It lets the console tell "preparing" apart from "the CA or the control plane rejected this order" instead of showing an empty panel. */
  error?: string;
  items: CertificateChallengePresentationResponse[];
}
