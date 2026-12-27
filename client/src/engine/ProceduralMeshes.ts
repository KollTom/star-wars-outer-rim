import * as THREE from 'three';
import {
  BUILD_PIECE_MAP,
  type CustomMiniDroid,
  type CustomShip,
  type HelmetStyle,
  type HeroSpecies,
  type PlacedBuild,
  type ShipModule,
} from '@starfront/shared';

function mat(color: string, opts: { emissive?: string; emissiveIntensity?: number; metalness?: number; roughness?: number; transparent?: boolean; opacity?: number; flatShading?: boolean } = {}): THREE.MeshStandardMaterial {
  return new THREE.MeshStandardMaterial({
    color: new THREE.Color(color),
    roughness: opts.roughness ?? 0.65,
    metalness: opts.metalness ?? 0.18,
    emissive: opts.emissive ? new THREE.Color(opts.emissive) : new THREE.Color('#000000'),
    emissiveIntensity: opts.emissiveIntensity ?? (opts.emissive ? 1.1 : 0),
    flatShading: opts.flatShading ?? true,
    transparent: opts.transparent ?? false,
    opacity: opts.opacity ?? 1,
  });
}

export function createHelmetMesh(style: HelmetStyle, color: string, visorColor: string, skinColor = '#d9a985'): THREE.Group {
  const g = new THREE.Group();

  if (style === 'holo_glasses') {
    // Sleek face + glowing translucent AR Holo-Glasses with built-in minimap & scanner!
    const head = new THREE.Mesh(new THREE.BoxGeometry(0.46, 0.46, 0.46), mat(skinColor));
    g.add(head);
    const frame = new THREE.Mesh(new THREE.BoxGeometry(0.52, 0.14, 0.24), mat('#0f172a', { metalness: 0.8, roughness: 0.25 }));
    frame.position.set(0, 0.05, -0.18);
    const lens = new THREE.Mesh(
      new THREE.BoxGeometry(0.48, 0.1, 0.06),
      mat(visorColor, { emissive: visorColor, emissiveIntensity: 1.5, transparent: true, opacity: 0.72 })
    );
    lens.position.set(0, 0.05, -0.29);
    const earPod = new THREE.Mesh(new THREE.CylinderGeometry(0.05, 0.05, 0.12, 8), mat(visorColor, { emissive: visorColor, emissiveIntensity: 1.1 }));
    earPod.rotation.z = Math.PI / 2;
    earPod.position.set(0.27, 0.05, -0.05);
    g.add(frame, lens, earPod);
    return g;
  }

  const shell = new THREE.Mesh(
    style === 'sith' ? new THREE.OctahedronGeometry(0.32, 1) : new THREE.BoxGeometry(0.56, 0.54, 0.56),
    mat(color, { metalness: 0.48, roughness: 0.35 })
  );
  g.add(shell);

  if (style === 'mando') {
    const visorBar = new THREE.Mesh(new THREE.BoxGeometry(0.48, 0.12, 0.08), mat('#111827', { emissive: visorColor, emissiveIntensity: 0.8 }));
    visorBar.position.set(0, 0.06, -0.27);
    const visorStem = new THREE.Mesh(new THREE.BoxGeometry(0.11, 0.25, 0.08), mat('#111827', { emissive: visorColor, emissiveIntensity: 0.8 }));
    visorStem.position.set(0, -0.07, -0.27);
    const rangefinder = new THREE.Mesh(new THREE.BoxGeometry(0.05, 0.28, 0.05), mat('#94a3b8'));
    rangefinder.position.set(0.3, 0.18, 0);
    const stalkTip = new THREE.Mesh(new THREE.BoxGeometry(0.14, 0.06, 0.07), mat(visorColor, { emissive: visorColor, emissiveIntensity: 1.2 }));
    stalkTip.position.set(0.25, 0.32, 0);
    g.add(visorBar, visorStem, rangefinder, stalkTip);
  } else if (style === 'commando') {
    const visor = new THREE.Mesh(new THREE.BoxGeometry(0.46, 0.15, 0.08), mat('#0a121a', { emissive: visorColor, emissiveIntensity: 1.3 }));
    visor.position.set(0, 0.04, -0.27);
    const crest = new THREE.Mesh(new THREE.BoxGeometry(0.1, 0.14, 0.5), mat(visorColor, { emissive: visorColor, emissiveIntensity: 0.45 }));
    crest.position.set(0, 0.31, 0.02);
    g.add(visor, crest);
  } else if (style === 'sith') {
    const eyeL = new THREE.Mesh(new THREE.BoxGeometry(0.16, 0.07, 0.08), mat(visorColor, { emissive: visorColor, emissiveIntensity: 1.8 }));
    eyeL.position.set(-0.11, 0.05, -0.27);
    eyeL.rotation.z = -0.2;
    const eyeR = eyeL.clone();
    eyeR.position.x = 0.11;
    eyeR.rotation.z = 0.2;
    const fin = new THREE.Mesh(new THREE.ConeGeometry(0.12, 0.26, 4), mat('#111'));
    fin.position.set(0, 0.34, 0);
    g.add(eyeL, eyeR, fin);
  } else if (style === 'temple_guard') {
    const mask = new THREE.Mesh(new THREE.BoxGeometry(0.44, 0.1, 0.09), mat(visorColor, { emissive: visorColor, emissiveIntensity: 1.0 }));
    mask.position.set(0, 0.05, -0.27);
    const trim = new THREE.Mesh(new THREE.BoxGeometry(0.58, 0.08, 0.58), mat('#f4c542', { metalness: 0.72, roughness: 0.25 }));
    trim.position.set(0, 0.25, 0);
    g.add(mask, trim);
  } else {
    const visor = new THREE.Mesh(new THREE.BoxGeometry(0.48, 0.14, 0.1), mat(visorColor, { emissive: visorColor, emissiveIntensity: 0.55 }));
    visor.position.set(0, 0.05, -0.27);
    const brim = new THREE.Mesh(new THREE.BoxGeometry(0.6, 0.06, 0.22), mat(color));
    brim.position.set(0, 0.17, -0.32);
    g.add(visor, brim);
  }

  return g;
}

export function createLightsaberMesh(bladeColor: string, style: 'classic' | 'crossguard' | 'curved' | 'double' = 'classic'): THREE.Group {
  const g = new THREE.Group();
  const hilt = new THREE.Mesh(new THREE.CylinderGeometry(0.045, 0.05, style === 'double' ? 0.65 : 0.38, 8), mat('#b0bcc9', { metalness: 0.8, roughness: 0.28 }));
  g.add(hilt);
  const grip = new THREE.Mesh(new THREE.CylinderGeometry(0.048, 0.048, 0.16, 8), mat('#1e242b', { roughness: 0.8 }));
  grip.position.y = -0.05;
  g.add(grip);

  const bladeMat = new THREE.MeshBasicMaterial({ color: '#ffffff' });
  const glowMat = new THREE.MeshBasicMaterial({ color: new THREE.Color(bladeColor), transparent: true, opacity: 0.58 });

  const addBlade = (yOffset: number, height: number, dir = 1) => {
    const core = new THREE.Mesh(new THREE.CylinderGeometry(0.018, 0.024, height, 6), bladeMat);
    core.position.y = yOffset + (height / 2) * dir;
    const glow = new THREE.Mesh(new THREE.CylinderGeometry(0.046, 0.058, height + 0.04, 8), glowMat);
    glow.position.y = yOffset + (height / 2) * dir;
    g.add(core, glow);
  };

  addBlade(style === 'double' ? 0.32 : 0.19, 1.18, 1);

  if (style === 'crossguard') {
    const ventL = new THREE.Mesh(new THREE.CylinderGeometry(0.016, 0.018, 0.24, 6), glowMat);
    ventL.rotation.z = Math.PI / 2;
    ventL.position.set(-0.18, 0.18, 0);
    const ventR = ventL.clone();
    ventR.position.x = 0.18;
    g.add(ventL, ventR);
  }
  if (style === 'double') {
    addBlade(-0.32, 1.08, -1);
  }
  if (style === 'curved') {
    hilt.rotation.z = 0.16;
  }

  g.userData.bladeGroup = true;
  return g;
}

export function createBlasterMesh(accentColor: string, heavy = false): THREE.Group {
  const g = new THREE.Group();
  const body = new THREE.Mesh(new THREE.BoxGeometry(0.11, 0.14, heavy ? 0.7 : 0.46), mat('#2d3748', { metalness: 0.65, roughness: 0.35 }));
  g.add(body);
  const barrel = new THREE.Mesh(new THREE.CylinderGeometry(0.028, 0.032, heavy ? 0.44 : 0.26, 8), mat('#64748b', { metalness: 0.78 }));
  barrel.rotation.x = Math.PI / 2;
  barrel.position.set(0, 0.02, heavy ? -0.5 : -0.34);
  g.add(barrel);
  const cell = new THREE.Mesh(new THREE.BoxGeometry(0.13, 0.05, 0.14), mat(accentColor, { emissive: accentColor, emissiveIntensity: 1.4 }));
  cell.position.set(0, 0.06, -0.05);
  g.add(cell);
  const grip = new THREE.Mesh(new THREE.BoxGeometry(0.08, 0.18, 0.1), mat('#1f242c'));
  grip.position.set(0, -0.14, 0.12);
  grip.rotation.x = 0.22;
  g.add(grip);
  const scope = new THREE.Mesh(new THREE.CylinderGeometry(0.026, 0.026, 0.16, 8), mat('#475569'));
  scope.rotation.x = Math.PI / 2;
  scope.position.set(0, 0.11, -0.04);
  g.add(scope);
  return g;
}

export interface HumanoidRefs {
  group: THREE.Group;
  headPivot: THREE.Group;
  legL: THREE.Mesh;
  legR: THREE.Mesh;
  armL: THREE.Mesh;
  armR: THREE.Mesh;
  cape?: THREE.Mesh;
  weakspotRing: THREE.Mesh;
  weaponMount: THREE.Group;
  jetFlameL: THREE.Mesh;
  jetFlameR: THREE.Mesh;
  downedBeacon: THREE.Mesh;
}

export function createHumanoidMesh(opts: {
  primaryColor: string;
  secondaryColor: string;
  skinColor: string;
  species?: HeroSpecies;
  helmetStyle?: HelmetStyle | null;
  helmetColor?: string;
  visorColor?: string;
  hasJetpack?: boolean;
  hasPauldrons?: boolean;
  hasCape?: boolean;
  capeColor?: string;
  scale?: number;
  weakspotHitbox?: boolean;
  weakspotColor?: string;
  isEnemy?: boolean;
  entityId?: string;
}): HumanoidRefs {
  const g = new THREE.Group();
  const isWookiee = opts.species === 'wookiee';
  const s = (opts.scale ?? 1) * (isWookiee ? 1.18 : 1);
  g.scale.setScalar(s);

  const legL = new THREE.Mesh(new THREE.BoxGeometry(0.24, 0.78, 0.26), mat(isWookiee ? '#5a351c' : opts.secondaryColor));
  legL.position.set(-0.16, 0.39, 0);
  legL.castShadow = true;
  const legR = legL.clone();
  legR.position.x = 0.16;
  g.add(legL, legR);

  const torso = new THREE.Mesh(
    new THREE.BoxGeometry(isWookiee ? 0.74 : 0.64, 0.76, isWookiee ? 0.44 : 0.38),
    mat(isWookiee ? '#6b4226' : opts.primaryColor, { metalness: isWookiee ? 0.05 : 0.32 })
  );
  torso.position.y = 1.15;
  torso.castShadow = true;
  g.add(torso);

  if (isWookiee) {
    const bandolier = new THREE.Mesh(new THREE.BoxGeometry(0.14, 0.88, 0.48), mat('#94a3b8', { metalness: 0.7 }));
    bandolier.position.set(0, 1.15, 0);
    bandolier.rotation.z = 0.55;
    g.add(bandolier);
  } else {
    const chestAccent = new THREE.Mesh(
      new THREE.BoxGeometry(0.32, 0.18, 0.42),
      mat(opts.visorColor ?? opts.secondaryColor, { emissive: opts.isEnemy ? opts.weakspotColor : undefined, emissiveIntensity: 0.65 })
    );
    chestAccent.position.set(0, 1.24, 0);
    g.add(chestAccent);
  }

  if (opts.hasPauldrons) {
    const pL = new THREE.Mesh(new THREE.BoxGeometry(0.28, 0.22, 0.42), mat(opts.visorColor ?? opts.secondaryColor, { metalness: 0.65 }));
    pL.position.set(-0.46, 1.46, 0);
    const pR = pL.clone();
    pR.position.x = 0.46;
    g.add(pL, pR);
  }

  let cape: THREE.Mesh | undefined;
  if (opts.hasCape) {
    cape = new THREE.Mesh(
      new THREE.BoxGeometry(0.68, 1.2, 0.08),
      mat(opts.capeColor ?? '#3b2c20', { roughness: 0.92 })
    );
    cape.position.set(0, 0.96, 0.24);
    cape.rotation.x = 0.14;
    g.add(cape);
  }

  const armL = new THREE.Mesh(new THREE.BoxGeometry(0.2, 0.68, 0.22), mat(isWookiee ? '#6b4226' : opts.primaryColor));
  armL.position.set(isWookiee ? -0.49 : -0.44, 1.14, 0);
  armL.castShadow = true;
  const armR = armL.clone();
  armR.position.x = isWookiee ? 0.49 : 0.44;
  g.add(armL, armR);

  const weaponMount = new THREE.Group();
  weaponMount.position.set(0.46, 0.96, -0.35);
  g.add(weaponMount);

  const headPivot = new THREE.Group();
  headPivot.position.set(0, 1.78, 0);
  g.add(headPivot);

  if (opts.helmetStyle) {
    const helm = createHelmetMesh(opts.helmetStyle, opts.helmetColor ?? opts.primaryColor, opts.visorColor ?? '#38bdf8', opts.skinColor);
    headPivot.add(helm);
  } else {
    const head = new THREE.Mesh(new THREE.BoxGeometry(0.46, 0.46, 0.46), mat(opts.skinColor));
    headPivot.add(head);
    const eyeL = new THREE.Mesh(new THREE.BoxGeometry(0.08, 0.06, 0.05), mat('#0f172a', { emissive: opts.species === 'droid' ? '#ff9f43' : undefined }));
    eyeL.position.set(-0.1, 0.05, -0.24);
    const eyeR = eyeL.clone();
    eyeR.position.x = 0.1;
    headPivot.add(eyeL, eyeR);

    if (opts.species === 'twilek') {
      const lekL = new THREE.Mesh(new THREE.ConeGeometry(0.11, 0.6, 5), mat(opts.skinColor));
      lekL.position.set(-0.17, -0.18, 0.24);
      lekL.rotation.x = 0.55;
      const lekR = lekL.clone();
      lekR.position.x = 0.17;
      headPivot.add(lekL, lekR);
    } else if (opts.species === 'zabrak' || opts.species === 'togruta') {
      for (let i = -2; i <= 2; i++) {
        const horn = new THREE.Mesh(new THREE.ConeGeometry(0.045, opts.species === 'togruta' ? 0.34 : 0.18, 5), mat(opts.species === 'togruta' ? '#ffffff' : '#e5dfd3'));
        horn.position.set(i * 0.09, 0.3, -0.02);
        horn.rotation.z = -i * 0.15;
        headPivot.add(horn);
      }
    }
  }

  const weakspotRing = new THREE.Mesh(
    new THREE.RingGeometry(0.32, 0.42, 16),
    new THREE.MeshBasicMaterial({ color: '#ffe14d', side: THREE.DoubleSide, transparent: true, opacity: 0.92, depthTest: false })
  );
  weakspotRing.position.set(0, 0.02, -0.35);
  weakspotRing.visible = false;
  weakspotRing.renderOrder = 10;
  headPivot.add(weakspotRing);

  if (opts.entityId) {
    g.traverse((obj) => {
      obj.userData.entityId = opts.entityId;
      obj.userData.isWeakspot = false;
    });
    headPivot.traverse((obj) => {
      obj.userData.entityId = opts.entityId;
      obj.userData.isWeakspot = Boolean(opts.weakspotHitbox);
    });
  }

  const jetPack = new THREE.Group();
  jetPack.position.set(0, 1.24, 0.28);
  const packBody = new THREE.Mesh(new THREE.BoxGeometry(0.42, 0.5, 0.2), mat('#64748b', { metalness: 0.6 }));
  jetPack.add(packBody);
  const flameMat = new THREE.MeshBasicMaterial({ color: '#58d5ff', transparent: true, opacity: 0.9 });
  const jetFlameL = new THREE.Mesh(new THREE.ConeGeometry(0.08, 0.55, 6), flameMat);
  jetFlameL.rotation.x = Math.PI;
  jetFlameL.position.set(-0.13, -0.45, 0);
  jetFlameL.visible = false;
  const jetFlameR = jetFlameL.clone();
  jetFlameR.position.x = 0.13;
  jetPack.add(jetFlameL, jetFlameR);
  jetPack.visible = Boolean(opts.hasJetpack);
  g.add(jetPack);

  const downedBeacon = new THREE.Mesh(
    new THREE.CylinderGeometry(0.06, 0.06, 6.0, 6),
    new THREE.MeshBasicMaterial({ color: '#ff3b5c', transparent: true, opacity: 0.55 })
  );
  downedBeacon.position.y = 3.2;
  downedBeacon.visible = false;
  g.add(downedBeacon);

  return { group: g, headPivot, legL, legR, armL, armR, cape, weakspotRing, weaponMount, jetFlameL, jetFlameR, downedBeacon };
}

export function createMiniDroidMesh(droid: CustomMiniDroid): THREE.Group {
  const g = new THREE.Group();
  const primary = droid.primaryColor || '#e2e8f0';
  const sensor = droid.sensorColor || '#38bdf8';

  if (droid.chassis === 'astromech_r') {
    const body = new THREE.Mesh(new THREE.CylinderGeometry(0.32, 0.34, 0.56, 12), mat(primary, { metalness: 0.6 }));
    const dome = new THREE.Mesh(new THREE.SphereGeometry(0.32, 12, 8, 0, Math.PI * 2, 0, Math.PI / 2), mat('#cbd5e1', { metalness: 0.78 }));
    dome.position.y = 0.28;
    const stripe = new THREE.Mesh(new THREE.BoxGeometry(0.24, 0.16, 0.1), mat(sensor, { emissive: sensor, emissiveIntensity: 1.6 }));
    stripe.position.set(0, 0.4, -0.26);
    const legL = new THREE.Mesh(new THREE.BoxGeometry(0.1, 0.5, 0.18), mat('#94a3b8'));
    legL.position.set(-0.36, -0.1, 0);
    const legR = legL.clone();
    legR.position.x = 0.36;
    g.add(body, dome, stripe, legL, legR);
  } else if (droid.chassis === 'probe_recon') {
    const head = new THREE.Mesh(new THREE.SphereGeometry(0.34, 10, 8), mat('#1f2937', { metalness: 0.75 }));
    const ring = new THREE.Mesh(new THREE.TorusGeometry(0.36, 0.04, 6, 16), mat(sensor, { emissive: sensor, emissiveIntensity: 1.3 }));
    ring.rotation.x = Math.PI / 2;
    const eye = new THREE.Mesh(new THREE.SphereGeometry(0.1, 8, 8), mat(sensor, { emissive: sensor, emissiveIntensity: 2.2 }));
    eye.position.set(0, 0.04, -0.32);
    for (let i = 0; i < 4; i++) {
      const ant = new THREE.Mesh(new THREE.CylinderGeometry(0.02, 0.02, 0.5, 4), mat('#64748b'));
      const a = (i / 4) * Math.PI * 2;
      ant.position.set(Math.cos(a) * 0.22, -0.34, Math.sin(a) * 0.22);
      g.add(ant);
    }
    g.add(head, ring, eye);
  } else if (droid.chassis === 'ig_micro') {
    const torso = new THREE.Mesh(new THREE.CylinderGeometry(0.18, 0.22, 0.65, 8), mat(primary, { metalness: 0.8 }));
    const head = new THREE.Mesh(new THREE.CylinderGeometry(0.15, 0.16, 0.3, 8), mat('#334155', { metalness: 0.85 }));
    head.position.y = 0.48;
    const eye = new THREE.Mesh(new THREE.BoxGeometry(0.22, 0.07, 0.12), mat(sensor, { emissive: sensor, emissiveIntensity: 2.2 }));
    eye.position.set(0, 0.52, -0.14);
    const blaster = new THREE.Mesh(new THREE.CylinderGeometry(0.03, 0.03, 0.42, 6), mat('#94a3b8'));
    blaster.rotation.x = Math.PI / 2;
    blaster.position.set(0.26, 0.12, -0.2);
    g.add(torso, head, eye, blaster);
  } else {
    // BD-Explorer cute biped head droid!
    const head = new THREE.Mesh(new THREE.BoxGeometry(0.48, 0.28, 0.34), mat(primary, { metalness: 0.5 }));
    head.position.y = 0.25;
    const eye = new THREE.Mesh(new THREE.CylinderGeometry(0.1, 0.1, 0.08, 10), mat(sensor, { emissive: sensor, emissiveIntensity: 2.2 }));
    eye.rotation.x = Math.PI / 2;
    eye.position.set(-0.1, 0.25, -0.17);
    const legL = new THREE.Mesh(new THREE.BoxGeometry(0.08, 0.36, 0.1), mat('#475569'));
    legL.position.set(-0.12, -0.05, 0);
    const legR = legL.clone();
    legR.position.x = 0.12;
    const ant = new THREE.Mesh(new THREE.CylinderGeometry(0.015, 0.015, 0.32, 4), mat('#64748b'));
    ant.position.set(0.18, 0.5, 0.05);
    g.add(head, eye, legL, legR, ant);
  }

  return g;
}

export function createAmbientFlyerMesh(accent = '#ff3b3b'): THREE.Group {
  const g = new THREE.Group();
  const body = new THREE.Mesh(new THREE.BoxGeometry(1.4, 0.7, 3.8), mat('#94a3b8', { metalness: 0.7 }));
  const wingL = new THREE.Mesh(new THREE.BoxGeometry(3.8, 0.16, 1.4), mat('#cbd5e1', { metalness: 0.5 }));
  wingL.position.set(-2.2, 0, 0.3);
  const wingR = wingL.clone();
  wingR.position.x = 2.2;
  const eng = new THREE.Mesh(new THREE.BoxGeometry(1.0, 0.4, 0.4), mat(accent, { emissive: accent, emissiveIntensity: 2.4 }));
  eng.position.z = 2.0;
  g.add(body, wingL, wingR, eng);
  return g;
}

export function createBuildPieceMesh(pieceId: string, colorOverride?: string): THREE.Group {
  const def = BUILD_PIECE_MAP[pieceId];
  const color = colorOverride || def?.defaultColor || '#64748b';
  const g = new THREE.Group();

  switch (pieceId) {
    case 'durasteel_floor':
    case 'roof_panel': {
      const m = new THREE.Mesh(new THREE.BoxGeometry(4, 0.35, 4), mat(color, { metalness: 0.45 }));
      m.position.y = 0.175;
      m.receiveShadow = true;
      m.castShadow = true;
      const trim = new THREE.Mesh(new THREE.BoxGeometry(4.06, 0.1, 4.06), mat('#2d3748'));
      trim.position.y = 0.32;
      g.add(m, trim);
      break;
    }
    case 'stone_foundation': {
      const m = new THREE.Mesh(new THREE.BoxGeometry(4, 1.5, 4), mat(color, { roughness: 0.9 }));
      m.position.y = 0.75;
      m.castShadow = true;
      m.receiveShadow = true;
      g.add(m);
      break;
    }
    case 'landing_pad': {
      const pad = new THREE.Mesh(new THREE.BoxGeometry(10, 0.5, 10), mat(color, { metalness: 0.4 }));
      pad.position.y = 0.25;
      pad.receiveShadow = true;
      g.add(pad);
      const ring = new THREE.Mesh(new THREE.RingGeometry(3.4, 3.85, 24), new THREE.MeshBasicMaterial({ color: '#ffbe3d', side: THREE.DoubleSide }));
      ring.rotation.x = -Math.PI / 2;
      ring.position.y = 0.52;
      g.add(ring);
      for (const sx of [-4.5, 4.5]) {
        for (const sz of [-4.5, 4.5]) {
          const beacon = new THREE.Mesh(new THREE.CylinderGeometry(0.16, 0.22, 0.55, 6), mat('#38bdf8', { emissive: '#38bdf8', emissiveIntensity: 1.8 }));
          beacon.position.set(sx, 0.65, sz);
          g.add(beacon);
        }
      }
      break;
    }
    case 'wall': {
      const w = new THREE.Mesh(new THREE.BoxGeometry(4, 3, 0.4), mat(color, { metalness: 0.35 }));
      w.position.y = 1.5;
      w.castShadow = true;
      w.receiveShadow = true;
      g.add(w);
      break;
    }
    case 'window_wall': {
      const bottom = new THREE.Mesh(new THREE.BoxGeometry(4, 1.1, 0.4), mat(color));
      bottom.position.y = 0.55;
      const top = new THREE.Mesh(new THREE.BoxGeometry(4, 0.6, 0.4), mat(color));
      top.position.y = 2.7;
      const sideL = new THREE.Mesh(new THREE.BoxGeometry(0.5, 1.3, 0.4), mat(color));
      sideL.position.set(-1.75, 1.75, 0);
      const sideR = sideL.clone();
      sideR.position.x = 1.75;
      const glass = new THREE.Mesh(new THREE.BoxGeometry(3.0, 1.3, 0.12), mat('#6ee7ff', { transparent: true, opacity: 0.38, emissive: '#22d3ee', emissiveIntensity: 0.35 }));
      glass.position.y = 1.75;
      g.add(bottom, top, sideL, sideR, glass);
      break;
    }
    case 'doorway': {
      const sideL = new THREE.Mesh(new THREE.BoxGeometry(1.0, 3, 0.5), mat(color));
      sideL.position.set(-1.5, 1.5, 0);
      const sideR = sideL.clone();
      sideR.position.x = 1.5;
      const lintel = new THREE.Mesh(new THREE.BoxGeometry(4, 0.7, 0.5), mat(color));
      lintel.position.y = 2.65;
      g.add(sideL, sideR, lintel);
      break;
    }
    case 'ramp': {
      const ramp = new THREE.Mesh(new THREE.BoxGeometry(3.5, 0.35, 5), mat(color, { metalness: 0.4 }));
      ramp.position.set(0, 1.0, 0);
      ramp.rotation.x = 0.4;
      ramp.castShadow = true;
      ramp.receiveShadow = true;
      g.add(ramp);
      break;
    }
    case 'pillar': {
      const p = new THREE.Mesh(new THREE.BoxGeometry(0.8, 3.6, 0.8), mat(color));
      p.position.y = 1.8;
      p.castShadow = true;
      g.add(p);
      break;
    }
    case 'barricade': {
      const b = new THREE.Mesh(new THREE.BoxGeometry(3.2, 1.2, 0.6), mat(color));
      b.position.y = 0.6;
      b.castShadow = true;
      g.add(b);
      break;
    }
    case 'crafting_bench': {
      const table = new THREE.Mesh(new THREE.BoxGeometry(2.6, 0.95, 1.2), mat(color, { metalness: 0.5 }));
      table.position.y = 0.48;
      const holoPad = new THREE.Mesh(new THREE.BoxGeometry(2.1, 0.08, 0.85), mat('#22d3ee', { emissive: '#22d3ee', emissiveIntensity: 1.4 }));
      holoPad.position.y = 0.99;
      const holoWeapon = new THREE.Mesh(new THREE.BoxGeometry(1.1, 0.22, 0.16), mat('#58f3ff', { transparent: true, opacity: 0.72, emissive: '#58f3ff', emissiveIntensity: 1.8 }));
      holoWeapon.position.y = 1.45;
      holoWeapon.userData.spin = true;
      g.add(table, holoPad, holoWeapon);
      break;
    }
    case 'armor_forge': {
      const base = new THREE.Mesh(new THREE.BoxGeometry(2.2, 0.95, 1.4), mat(color, { metalness: 0.6 }));
      base.position.y = 0.48;
      const glow = new THREE.Mesh(new THREE.BoxGeometry(1.6, 0.12, 0.9), mat('#ff9248', { emissive: '#ff6b2b', emissiveIntensity: 1.8 }));
      glow.position.y = 1.0;
      const armorHolo = new THREE.Mesh(new THREE.BoxGeometry(0.65, 0.8, 0.35), mat('#ffbe3d', { transparent: true, opacity: 0.78, emissive: '#ff9f43', emissiveIntensity: 1.5 }));
      armorHolo.position.y = 1.6;
      armorHolo.userData.spin = true;
      g.add(base, glow, armorHolo);
      break;
    }
    case 'droid_fab': {
      const base = new THREE.Mesh(new THREE.BoxGeometry(2.2, 0.8, 1.5), mat(color, { metalness: 0.55 }));
      base.position.y = 0.4;
      const gantryL = new THREE.Mesh(new THREE.BoxGeometry(0.2, 1.6, 0.2), mat('#94a3b8'));
      gantryL.position.set(-0.9, 1.1, 0);
      const gantryR = gantryL.clone();
      gantryR.position.x = 0.9;
      const topBar = new THREE.Mesh(new THREE.BoxGeometry(2.1, 0.2, 0.3), mat('#64748b'));
      topBar.position.y = 1.9;
      const droidHolo = new THREE.Mesh(new THREE.SphereGeometry(0.32, 10, 8), mat('#52ff9c', { transparent: true, opacity: 0.82, emissive: '#52ff9c', emissiveIntensity: 1.7 }));
      droidHolo.position.y = 1.2;
      droidHolo.userData.spin = true;
      g.add(base, gantryL, gantryR, topBar, droidHolo);
      break;
    }
    case 'shipyard_console': {
      const base = new THREE.Mesh(new THREE.BoxGeometry(1.5, 1.2, 1.1), mat(color, { metalness: 0.55 }));
      base.position.y = 0.6;
      const screen = new THREE.Mesh(new THREE.BoxGeometry(1.3, 0.8, 0.1), mat('#38bdf8', { emissive: '#38bdf8', emissiveIntensity: 1.4, transparent: true, opacity: 0.85 }));
      screen.position.set(0, 1.55, -0.15);
      screen.rotation.x = -0.25;
      g.add(base, screen);
      break;
    }
    case 'force_mat': {
      const matMesh = new THREE.Mesh(new THREE.CylinderGeometry(1.4, 1.5, 0.18, 8), mat(color, { roughness: 0.8 }));
      matMesh.position.y = 0.09;
      const rune = new THREE.Mesh(new THREE.RingGeometry(0.85, 1.05, 8), new THREE.MeshBasicMaterial({ color: '#c084fc', side: THREE.DoubleSide }));
      rune.rotation.x = -Math.PI / 2;
      rune.position.y = 0.2;
      const holocron = new THREE.Mesh(new THREE.OctahedronGeometry(0.32), mat('#6ee7ff', { emissive: '#4be1ff', emissiveIntensity: 1.8, transparent: true, opacity: 0.88 }));
      holocron.position.y = 1.15;
      holocron.userData.spin = true;
      g.add(matMesh, rune, holocron);
      break;
    }
    case 'medbay_pod': {
      const base = new THREE.Mesh(new THREE.CylinderGeometry(1.0, 1.1, 0.4, 12), mat('#cbd5e1', { metalness: 0.6 }));
      base.position.y = 0.2;
      const tank = new THREE.Mesh(new THREE.CylinderGeometry(0.75, 0.75, 2.0, 12), mat('#38ef7d', { transparent: true, opacity: 0.48, emissive: '#34d399', emissiveIntensity: 0.9 }));
      tank.position.y = 1.4;
      const cap = new THREE.Mesh(new THREE.CylinderGeometry(0.9, 0.95, 0.35, 12), mat('#cbd5e1', { metalness: 0.6 }));
      cap.position.y = 2.55;
      const cross = new THREE.Mesh(new THREE.BoxGeometry(0.6, 0.16, 0.12), mat('#ff4d6d', { emissive: '#ff4d6d', emissiveIntensity: 1.5 }));
      cross.position.set(0, 2.55, -0.92);
      g.add(base, tank, cap, cross);
      break;
    }
    case 'auto_turret': {
      const stand = new THREE.Mesh(new THREE.CylinderGeometry(0.45, 0.65, 1.2, 8), mat('#475569', { metalness: 0.6 }));
      stand.position.y = 0.6;
      const head = new THREE.Group();
      head.position.y = 1.45;
      const box = new THREE.Mesh(new THREE.BoxGeometry(0.7, 0.55, 0.8), mat(color, { metalness: 0.7 }));
      const barrel = new THREE.Mesh(new THREE.CylinderGeometry(0.08, 0.09, 1.1, 6), mat('#94a3b8'));
      barrel.rotation.x = Math.PI / 2;
      barrel.position.set(0, 0, -0.65);
      const eye = new THREE.Mesh(new THREE.BoxGeometry(0.28, 0.14, 0.08), mat('#ff4757', { emissive: '#ff4757', emissiveIntensity: 1.8 }));
      eye.position.set(0, 0.08, -0.42);
      head.add(box, barrel, eye);
      g.add(stand, head);
      break;
    }
    case 'holo_lamp': {
      const pole = new THREE.Mesh(new THREE.CylinderGeometry(0.08, 0.12, 2.4, 6), mat('#475569', { metalness: 0.6 }));
      pole.position.y = 1.2;
      const bulb = new THREE.Mesh(new THREE.OctahedronGeometry(0.28), mat(color, { emissive: color, emissiveIntensity: 2.0 }));
      bulb.position.y = 2.55;
      g.add(pole, bulb);
      break;
    }
    case 'shield_generator': {
      const base = new THREE.Mesh(new THREE.CylinderGeometry(0.95, 1.15, 0.7, 8), mat('#334155', { metalness: 0.65 }));
      base.position.y = 0.35;
      const orb = new THREE.Mesh(new THREE.IcosahedronGeometry(0.5, 0), mat('#60a5fa', { emissive: '#3b82f6', emissiveIntensity: 1.9, transparent: true, opacity: 0.85 }));
      orb.position.y = 1.5;
      orb.userData.spin = true;
      const dome = new THREE.Mesh(new THREE.SphereGeometry(7.5, 16, 10), new THREE.MeshBasicMaterial({ color: '#60a5fa', transparent: true, opacity: 0.08, wireframe: true }));
      dome.position.y = 0.2;
      g.add(base, orb, dome);
      break;
    }
    case 'trophy_pedestal': {
      const ped = new THREE.Mesh(new THREE.BoxGeometry(0.9, 1.2, 0.9), mat(color));
      ped.position.y = 0.6;
      const crystal = new THREE.Mesh(new THREE.OctahedronGeometry(0.32), mat('#38bdf8', { emissive: '#38bdf8', emissiveIntensity: 1.9 }));
      crystal.position.y = 1.65;
      crystal.userData.spin = true;
      g.add(ped, crystal);
      break;
    }
    case 'comm_relay': {
      const mast = new THREE.Mesh(new THREE.CylinderGeometry(0.12, 0.35, 5.2, 6), mat(color, { metalness: 0.65 }));
      mast.position.y = 2.6;
      const dish = new THREE.Mesh(new THREE.ConeGeometry(0.85, 0.45, 8, 1, true), mat('#94a3b8'));
      dish.position.set(0, 4.4, -0.35);
      dish.rotation.x = Math.PI * 0.6;
      const beacon = new THREE.Mesh(new THREE.SphereGeometry(0.16), mat('#ff3b5c', { emissive: '#ff3b5c', emissiveIntensity: 2.0 }));
      beacon.position.y = 5.3;
      g.add(mast, dish, beacon);
      break;
    }
    case 'cantina_table': {
      const stem = new THREE.Mesh(new THREE.CylinderGeometry(0.2, 0.4, 0.9, 8), mat('#475569'));
      stem.position.y = 0.45;
      const top = new THREE.Mesh(new THREE.CylinderGeometry(1.0, 1.0, 0.14, 12), mat(color));
      top.position.y = 0.94;
      const holoRing = new THREE.Mesh(new THREE.RingGeometry(0.45, 0.55, 16), new THREE.MeshBasicMaterial({ color: '#ffbe3d', side: THREE.DoubleSide }));
      holoRing.rotation.x = -Math.PI / 2;
      holoRing.position.y = 1.02;
      g.add(stem, top, holoRing);
      break;
    }
    case 'speeder_pad': {
      const base = new THREE.Mesh(new THREE.BoxGeometry(4.5, 0.3, 2.8), mat(color, { metalness: 0.5 }));
      base.position.y = 0.15;
      const stripe = new THREE.Mesh(new THREE.BoxGeometry(3.8, 0.04, 0.25), mat('#ffcc4d', { emissive: '#ffcc4d', emissiveIntensity: 0.8 }));
      stripe.position.y = 0.32;
      g.add(base, stripe);
      break;
    }
    default: {
      const crate = new THREE.Mesh(new THREE.BoxGeometry(1.4, 1.1, 1.4), mat(color));
      crate.position.y = 0.55;
      crate.castShadow = true;
      g.add(crate);
    }
  }

  g.userData.pieceId = pieceId;
  return g;
}

export function createShipModuleMesh(mod: ShipModule, primary: string, accent: string): THREE.Group {
  const g = new THREE.Group();
  g.scale.setScalar(mod.scale ?? 1);

  switch (mod.type) {
    case 'fuselage': {
      const body = new THREE.Mesh(new THREE.BoxGeometry(3.2, 1.6, 5.2), mat(primary, { metalness: 0.55, roughness: 0.38 }));
      body.castShadow = true;
      const deckStrip = new THREE.Mesh(new THREE.BoxGeometry(3.3, 0.16, 4.6), mat(accent, { metalness: 0.4 }));
      deckStrip.position.y = 0.8;
      g.add(body, deckStrip);
      break;
    }
    case 'cockpit': {
      const nose = new THREE.Mesh(new THREE.ConeGeometry(1.3, 2.6, 6), mat(primary, { metalness: 0.55 }));
      nose.rotation.x = -Math.PI / 2;
      nose.scale.set(1.1, 1, 0.72);
      const glass = new THREE.Mesh(new THREE.BoxGeometry(1.65, 0.72, 1.45), mat('#4fd1ff', { transparent: true, opacity: 0.65, emissive: '#1e90ff', emissiveIntensity: 0.45, metalness: 0.8 }));
      glass.position.set(0, 0.42, 0.2);
      g.add(nose, glass);
      break;
    }
    case 'wing_x': {
      const top = new THREE.Mesh(new THREE.BoxGeometry(3.8, 0.2, 1.9), mat(primary, { metalness: 0.5 }));
      top.position.set(-1.3, 0.48, 0);
      top.rotation.z = -0.18;
      const bot = top.clone();
      bot.position.y = -0.48;
      bot.rotation.z = 0.18;
      const tip = new THREE.Mesh(new THREE.BoxGeometry(0.4, 0.28, 2.0), mat(accent));
      tip.position.set(-3.1, 0.82, 0);
      g.add(top, bot, tip);
      break;
    }
    case 'wing_delta': {
      const w = new THREE.Mesh(new THREE.BoxGeometry(4.2, 0.28, 2.9), mat(primary, { metalness: 0.52 }));
      w.position.set(-1.4, 0, 0.2);
      const stripe = new THREE.Mesh(new THREE.BoxGeometry(3.8, 0.31, 0.45), mat(accent));
      stripe.position.set(-1.4, 0, 0.9);
      g.add(w, stripe);
      break;
    }
    case 'wing_swept': {
      const w = new THREE.Mesh(new THREE.BoxGeometry(4.5, 0.18, 1.45), mat(primary, { metalness: 0.58 }));
      w.position.set(-1.6, 0, 0.3);
      w.rotation.y = 0.35;
      const edge = new THREE.Mesh(new THREE.BoxGeometry(4.2, 0.22, 0.25), mat(accent, { emissive: accent, emissiveIntensity: 0.35 }));
      edge.position.set(-1.6, 0, -0.35);
      edge.rotation.y = 0.35;
      g.add(w, edge);
      break;
    }
    case 'engine_ion': {
      const cowling = new THREE.Mesh(new THREE.CylinderGeometry(0.46, 0.56, 1.7, 10), mat('#3f4c5a', { metalness: 0.72 }));
      cowling.rotation.x = Math.PI / 2;
      const glow = new THREE.Mesh(new THREE.CylinderGeometry(0.36, 0.36, 0.2, 10), mat('#4be1ff', { emissive: '#4be1ff', emissiveIntensity: 2.2 }));
      glow.rotation.x = Math.PI / 2;
      glow.position.z = 0.85;
      g.add(cowling, glow);
      break;
    }
    case 'engine_quad': {
      for (const ox of [-0.36, 0.36]) {
        for (const oy of [-0.28, 0.28]) {
          const tube = new THREE.Mesh(new THREE.CylinderGeometry(0.24, 0.28, 1.85, 8), mat('#334155', { metalness: 0.78 }));
          tube.rotation.x = Math.PI / 2;
          tube.position.set(ox, oy, 0);
          const glow = new THREE.Mesh(new THREE.SphereGeometry(0.2, 8, 8), mat('#ffb347', { emissive: '#ff9d2e', emissiveIntensity: 2.3 }));
          glow.position.set(ox, oy, 0.92);
          g.add(tube, glow);
        }
      }
      break;
    }
    case 'cannon_twin': {
      const mount = new THREE.Mesh(new THREE.BoxGeometry(1.1, 0.28, 0.8), mat('#334155', { metalness: 0.7 }));
      const b1 = new THREE.Mesh(new THREE.CylinderGeometry(0.08, 0.08, 2.2, 6), mat(accent, { metalness: 0.6 }));
      b1.rotation.x = Math.PI / 2;
      b1.position.set(-0.38, 0, -1.0);
      const b2 = b1.clone();
      b2.position.x = 0.38;
      g.add(mount, b1, b2);
      break;
    }
    case 'hyperdrive': {
      const ring = new THREE.Mesh(new THREE.TorusGeometry(1.75, 0.18, 8, 20), mat(accent, { emissive: accent, emissiveIntensity: 0.75, metalness: 0.7 }));
      g.add(ring);
      break;
    }
    case 'cargo_pod': {
      const pod = new THREE.Mesh(new THREE.BoxGeometry(2.6, 1.1, 2.8), mat('#9e7448', { roughness: 0.7 }));
      g.add(pod);
      break;
    }
    case 'dorsal_fin': {
      const fin = new THREE.Mesh(new THREE.BoxGeometry(0.22, 1.8, 2.6), mat(accent, { metalness: 0.55 }));
      fin.position.y = 0.9;
      g.add(fin);
      break;
    }
  }

  g.position.set(mod.x, mod.y, mod.z);
  g.rotation.y = mod.rotY;
  return g;
}

export function createStarshipMesh(ship: CustomShip): THREE.Group {
  const root = new THREE.Group();
  root.userData.shipId = ship.id;

  const deck = new THREE.Mesh(
    new THREE.BoxGeometry(5.6, 0.2, 6.2),
    mat(ship.paintPrimary, { metalness: 0.45, roughness: 0.55 })
  );
  deck.position.set(0, 0.95, 0);
  deck.receiveShadow = true;
  root.add(deck);

  for (const mod of ship.modules) {
    root.add(createShipModuleMesh(mod, ship.paintPrimary, ship.paintAccent));
  }

  const ramp = new THREE.Mesh(new THREE.BoxGeometry(1.8, 0.16, 3.2), mat('#64748b', { metalness: 0.55 }));
  ramp.position.set(0, -0.35, -3.5);
  ramp.rotation.x = 0.34;
  root.add(ramp);

  for (const lx of [-1.8, 1.8]) {
    for (const lz of [-1.6, 1.6]) {
      const strut = new THREE.Mesh(new THREE.CylinderGeometry(0.1, 0.18, 1.3, 6), mat('#475569'));
      strut.position.set(lx, -1.0, lz);
      root.add(strut);
    }
  }

  for (const b of ship.interiorBuilds ?? []) {
    if (b.deleted) continue;
    const pm = createBuildPieceMesh(b.pieceId, b.color);
    pm.position.set(b.x, b.y, b.z);
    pm.rotation.y = b.rotY;
    pm.scale.setScalar(b.scale || 1);
    pm.userData.buildId = b.id;
    pm.userData.isShipBuild = true;
    root.add(pm);
  }

  return root;
}

export function createTrainingDroneMesh(): THREE.Group {
  const g = new THREE.Group();
  const sphere = new THREE.Mesh(new THREE.IcosahedronGeometry(0.45, 1), mat('#9aa7b8', { metalness: 0.72, roughness: 0.3 }));
  const ring = new THREE.Mesh(new THREE.TorusGeometry(0.47, 0.045, 6, 16), mat('#2d3748'));
  const lens = new THREE.Mesh(new THREE.SphereGeometry(0.12, 8, 8), mat('#ff3b3b', { emissive: '#ff3b3b', emissiveIntensity: 2.2 }));
  lens.position.set(0, 0, -0.44);
  g.add(sphere, ring, lens);
  return g;
}

export function createSpeederMesh(accent = '#ff9f43'): THREE.Group {
  const g = new THREE.Group();
  const body = new THREE.Mesh(new THREE.BoxGeometry(1.1, 0.48, 3.0), mat('#7a5b47', { metalness: 0.45 }));
  body.position.y = 0.7;
  const prongL = new THREE.Mesh(new THREE.BoxGeometry(0.16, 0.22, 2.0), mat(accent, { metalness: 0.5 }));
  prongL.position.set(-0.36, 0.7, -2.0);
  const prongR = prongL.clone();
  prongR.position.x = 0.36;
  const glow = new THREE.Mesh(new THREE.BoxGeometry(0.8, 0.22, 0.16), mat('#4be1ff', { emissive: '#4be1ff', emissiveIntensity: 2.2 }));
  glow.position.set(0, 0.65, 1.54);
  g.add(body, prongL, prongR, glow);
  return g;
}

export function buildPlacedBuildMesh(build: PlacedBuild): THREE.Group {
  const mesh = createBuildPieceMesh(build.pieceId, build.color);
  mesh.position.set(build.x, build.y, build.z);
  mesh.rotation.y = build.rotY;
  mesh.scale.setScalar(build.scale || 1);
  mesh.userData.buildId = build.id;
  mesh.traverse((child) => {
    child.userData.buildId = build.id;
  });
  return mesh;
}
