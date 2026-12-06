// Runs inside the Lebensberg prototype page (browse eval). Names every material after what it is made of, drops the
// web-fetched 1K scans (Blender puts its own in) and uploads the whole board as one GLB to the export server.
(async () => {
  const { GLTFExporter } = await import('three/addons/exporters/GLTFExporter.js');
  const scene = window.DBG.W.scene;
  const scanOf = t => t?.source?.data?.src?.match(/\/1k\/([^/]+)\//)?.[1] ?? '';
  scene.getObjectByName('road').visible = false;   // the gravel strips stay behind: the build lays its own street
  const seen = new Set();
  scene.traverse(o => {
    if (!o.isMesh) return;
    for (const m of [].concat(o.material)) {
      if (seen.has(m)) continue;
      seen.add(m);
      const scan = scanOf(m.map) || scanOf(m.normalMap);
      const kind = m.customProgramCacheKey?.() === 'snowyGrass' ? 'ground' : scan || (m.map ? 'picture' : 'paint');
      const tint = '#' + (m.color?.getHexString() ?? 'ffffff');
      m.name = `lw:${kind}:${tint}:${seen.size}`;
      // extras become custom properties on the Blender material
      m.userData = {
        lw_kind: kind, lw_tint: tint, lw_mesh: o.name || '', lw_rough: m.roughness ?? 1, lw_metal: m.metalness ?? 0,
        lw_coat: m.clearcoat ?? 0, lw_opacity: m.transparent ? m.opacity : 1, lw_vertex_color: m.vertexColors ? 1 : 0,
        lw_glow: m.emissive?.getHex() ? m.emissiveIntensity : 0, lw_glow_tint: '#' + (m.emissive?.getHexString() ?? '000000'),
      };
      if (kind !== 'picture') m.map = null;   // pictures (field symbols, avatar skins) travel with the board
      m.normalMap = m.roughnessMap = null;
    }
  });
  const glb = await new GLTFExporter().parseAsync(scene, { binary: true, onlyVisible: true, maxTextureSize: 1024 });
  const response = await fetch('/out/lebensberg.glb', { method: 'PUT', body: glb });   // the export server takes this one name
  if (!response.ok) throw new Error('upload ' + response.status);
  return `${seen.size} materials, ${glb.byteLength} bytes`;
})().then(done => { document.title = 'export ok: ' + done; }, error => { document.title = 'export failed: ' + error; });
