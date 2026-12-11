// Lauffeuer: one fire rising from the bottom of the answer area. It starts as a low strip and its front climbs
// as it grows towards burning the buttons down (uFire 0 → 1); ragged tongues lick upwards, with the charred
// buttons showing between them.
export const FIRE = /* glsl */ `
vec4 fire(vec2 uv, vec4 under) {
  float y = 1.0 - uv.y;
  float front = 0.06 + uFire * 1.05;
  vec2 p = vec2(uv.x * uAspect * 4.0, y * 2.5 - uTime * 2.2);
  float n = fbm(p) * 0.6 + fbm(p * 2.1 + vec2(0.0, -uTime)) * 0.4;
  float body = (front - y) / front;
  float flame = smoothstep(0.05, 0.85, clamp(body * 1.6 + (n - 0.55) * 1.4, 0.0, 1.0));
  vec3 c = mix(vec3(0.55, 0.05, 0.0), vec3(1.0, 0.42, 0.04), smoothstep(0.0, 0.5, flame));
  c = mix(c, vec3(1.0, 0.76, 0.18), smoothstep(0.55, 0.88, flame));
  c = mix(c, vec3(1.0, 0.9, 0.55), smoothstep(0.96, 1.0, flame) * 0.5);
  // the body of the fire never sits still: brighter and darker patches drift up through it
  c *= 0.8 + 0.35 * noise(p * 1.7 + vec2(0.0, -uTime * 1.3));
  float a = smoothstep(0.0, 0.35, flame);
  return vec4(mix(under.rgb, c, a * 0.92), max(under.a, a));
}
`;
