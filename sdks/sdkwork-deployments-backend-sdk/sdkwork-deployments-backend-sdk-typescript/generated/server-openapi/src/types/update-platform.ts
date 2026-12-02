/** Closed platform vocabulary. A client reporting any other value is rejected
rather than silently falling back to another platform.
 */
export type UpdatePlatform = 'windows' | 'macos' | 'linux' | 'android' | 'ios' | 'harmonyos' | 'docker' | 'helm' | 'generic';
