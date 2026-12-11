// Lichtkegel: black, except a soft circle of light around the finger. A fire on the same phone lights every
// button dimly and flickers.
export const DARK = /* glsl */ `
vec4 dark(vec2 uv, vec4 under) {
  float lit = 0.0;
  if (uLight.z > 0.0) {
    float d = length((uv - uLight.xy) * vec2(uAspect, 1.0));
    lit = 1.0 - smoothstep(uLight.z * 0.4, uLight.z, d);
  }
  float glow = uFire >= 0.0 ? 0.62 + 0.08 * sin(uTime * 13.0) : 0.0;
  return vec4(under.rgb * max(lit, glow), 1.0);
}
`;
