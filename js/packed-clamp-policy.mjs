// Pure rollout policy. The unmasked renderer is used locally once per
// solver initialization; it is neither persisted nor sent anywhere.
export function allowDefaultPackedClamp(renderer) {
  return typeof renderer==="string"
    && /^ANGLE \(Intel,/i.test(renderer)
    && /\bUHD Graphics 630\b/i.test(renderer)
    && /\bDirect3D11\b/i.test(renderer);
}
