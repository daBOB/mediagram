// Eiszeit: frosted glass over the buttons. They show through bent by the ice and blurred, more where it is
// thick, with bright crystals on top; where it is wiped they are sharp again.
export const FROST = /* glsl */ `
vec4 frost(vec2 uv, vec4 under, float k) {
  vec2 q = uv * vec2(uAspect, 1.0) * 16.0;
  float n = fbm(q);
  vec2 bend = vec2(fbm(q + vec2(0.05, 0.0)) - n, fbm(q + vec2(0.0, 0.05)) - n) * 0.35 * k;
  vec4 seen = vec4(0.0);
  for (int i = 0; i < 8; i++) {
    float a = float(i) * 0.785398;
    seen += texture2D(uScene, uv + bend + vec2(cos(a), sin(a)) * 0.014 * k);
  }
  seen /= 8.0;
  float crystals = smoothstep(0.58, 0.85, fbm(uv * vec2(uAspect, 1.0) * 42.0));
  vec3 ice = mix(vec3(0.8, 0.89, 0.96), vec3(1.0), crystals);
  vec3 col = mix(mix(under.rgb, seen.rgb, k), ice, k * (0.5 + 0.35 * crystals));
  return vec4(col, max(max(under.a, seen.a), k * 0.93));
}
`;
