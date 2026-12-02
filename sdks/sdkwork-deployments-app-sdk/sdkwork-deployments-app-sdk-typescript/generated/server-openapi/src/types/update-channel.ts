/** Release channels are independent streams; publishing beta never moves a stable client.
 */
export type UpdateChannel = 'internal' | 'nightly' | 'beta' | 'stable' | 'ltc';
