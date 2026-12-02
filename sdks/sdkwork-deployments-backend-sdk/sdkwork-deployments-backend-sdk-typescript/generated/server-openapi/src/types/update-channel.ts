/** Release channels, independent streams ordered internal < nightly < beta < stable < ltc.
Publishing beta never moves a stable client.
 */
export type UpdateChannel = 'internal' | 'nightly' | 'beta' | 'stable' | 'ltc';
