// Glibber: glossy green slime with lumpy edges around the wiped holes, slowly sliding down, a highlight on
// every bump.
export const SLIME = /* glsl */ `
vec4 slime(vec2 uv, vec4 under, float k) {
  vec2 p = uv * vec2(uAspect, 1.0) * 6.0 + vec2(0.0, -uTime * 0.12);
  float n = fbm(p);
  float body = smoothstep(0.25, 0.55, k + (n - 0.5) * 0.8);
  float nx = fbm(p + vec2(0.04, 0.0)) - n;
  float ny = fbm(p + vec2(0.0, 0.04)) - n;
  vec3 normal = normalize(vec3(-nx * 8.0, -ny * 8.0, 1.0));
  float spec = pow(max(dot(normal, normalize(vec3(-0.35, -0.55, 0.75))), 0.0), 14.0);
  vec3 green = mix(vec3(0.1, 0.42, 0.06), vec3(0.38, 0.8, 0.16), n) * (0.85 + 0.3 * normal.z) + spec * 0.85;
  return vec4(mix(under.rgb, green, body), max(under.a, body));
}
`;
