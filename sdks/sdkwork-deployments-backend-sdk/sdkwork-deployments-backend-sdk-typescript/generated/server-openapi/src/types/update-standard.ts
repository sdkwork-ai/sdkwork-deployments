/** The vendor protocol Deploy emits for a target. Only pairings in the published
(platform, deliveryKind) table are accepted.
 */
export type UpdateStandard = 'electron-updater' | 'nsis' | 'msi' | 'sparkle' | 'appimage-update' | 'deb-apt' | 'rpm-yum' | 'flatpak' | 'oci-registry' | 'helm-repository' | 'play-store' | 'apk-direct' | 'huawei-appgallery' | 'app-store' | 'testflight' | 'appgallery' | 'hap-direct' | 'generic-in-app';
