import * as THREE from 'three';
import {
  PLANETS,
  type PlanetId,
  type ResourceKey,
  type SettlementNpcRole,
} from '@starfront/shared';
import {
  createAmbientFlyerMesh,
  createBuildPieceMesh,
  createHumanoidMesh,
  type HumanoidRefs,
} from './ProceduralMeshes';

export interface ResourceNode {
  id: string;
  resource: ResourceKey;
  amount: number;
  hp: number;
  maxHp: number;
  position: THREE.Vector3;
  mesh: THREE.Group;
  respawnAt: number;
}

export interface NpcEntity {
  id: string;
  name: string;
  role: SettlementNpcRole;
  title: string;
  settlementId: string;
  settlementName: string;
  tier: 1 | 2 | 3;
  priceMultiplier: number;
  specialty: string;
  position: THREE.Vector3;
  homePosition: THREE.Vector3;
  mesh: THREE.Group;
  refs: HumanoidRefs;
  wanderPhase: number;
}

export interface AmbientShip {
  mesh: THREE.Group;
  radius: number;
  height: number;
  speed: number;
  angle: number;
}

export interface GeneratedPlanet {
  planetId: PlanetId;
  root: THREE.Group;
  resourceNodes: ResourceNode[];
  npcs: NpcEntity[];
  ambientShips: AmbientShip[];
  weatherPoints: THREE.Points;
  stations: {
    type: 'crafting' | 'armor_forge' | 'droid_fab' | 'shipyard' | 'force_mat' | 'medbay';
    position: THREE.Vector3;
    settlementName: string;
    tier: 1 | 2 | 3;
  }[];
}

function hash2D(x: number, z: number, seed: number): number {
  const n = Math.sin(x * 127.1 + z * 311.7 + seed * 74.7) * 43758.5453123;
  return n - Math.floor(n);
}

const PLANET_SEEDS: Record<PlanetId, number> = {
  tatooine: 11,
  naboo: 29,
  hoth: 47,
  mustafar: 73,
  coruscant: 97,
  kashyyyk: 131,
  mandalore: 157,
  endor: 191,
};

/**
 * Deterministic 600x600m terrain heightmap flattening cleanly around EVERY settlement!
 */
export function getTerrainHeight(planetId: PlanetId, x: number, z: number): number {
  const planet = PLANETS[planetId];
  let flatBlend = 1;
  for (const s of planet.settlements) {
    const d = Math.hypot(x - s.x, z - s.z);
    const localBlend = THREE.MathUtils.clamp((d - 28) / 28, 0, 1);
    if (localBlend < flatBlend) flatBlend = localBlend;
  }

  if (planetId === 'coruscant') {
    return Math.sin(x * 0.025) * Math.cos(z * 0.025) * 1.6 * flatBlend;
  }

  const seed = PLANET_SEEDS[planetId];
  const h1 = Math.sin(x * 0.018 + seed) * Math.cos(z * 0.016 - seed * 0.5) * 8.5;
  const h2 = Math.sin(x * 0.048 - z * 0.038 + seed) * 2.8;
  const h3 = Math.cos(x * 0.1 + z * 0.085) * 0.8;

  let amp = 1.0;
  if (planetId === 'hoth') amp = 1.35;
  if (planetId === 'mustafar') amp = 1.45;
  if (planetId === 'naboo') amp = 0.72;
  if (planetId === 'mandalore') amp = 0.85;

  return (h1 + h2 + h3) * amp * flatBlend;
}

export function generatePlanetScene(planetId: PlanetId): GeneratedPlanet {
  const planet = PLANETS[planetId];
  const seed = PLANET_SEEDS[planetId];
  const root = new THREE.Group();

  // Massive 600x600m terrain
  const size = planet.worldRadius * 2;
  const segs = 92;
  const geo = new THREE.PlaneGeometry(size, size, segs, segs);
  geo.rotateX(-Math.PI / 2);
  const posAttr = geo.attributes.position;
  const colors: number[] = [];
  const baseCol = new THREE.Color(planet.groundColor);
  const accentCol = new THREE.Color(planet.accentColor);
  const darkCol = baseCol.clone().multiplyScalar(0.72);
  const lightCol = baseCol.clone().lerp(new THREE.Color('#ffffff'), 0.16);

  for (let i = 0; i < posAttr.count; i++) {
    const x = posAttr.getX(i);
    const z = posAttr.getZ(i);
    const y = getTerrainHeight(planetId, x, z);
    posAttr.setY(i, y);

    const mix = THREE.MathUtils.clamp((y + 8) / 18, 0, 1);
    const c = darkCol.clone().lerp(lightCol, mix);
    if (planetId === 'mustafar' && y < -2.6) {
      c.copy(accentCol); // glowing magma rivers!
    }
    if (planetId === 'coruscant' && (Math.abs(x % 32) < 1.5 || Math.abs(z % 32) < 1.5)) {
      c.lerp(accentCol, 0.35);
    }
    colors.push(c.r, c.g, c.b);
  }
  geo.setAttribute('color', new THREE.Float32BufferAttribute(colors, 3));
  geo.computeVertexNormals();

  const terrain = new THREE.Mesh(
    geo,
    new THREE.MeshStandardMaterial({
      vertexColors: true,
      roughness: planetId === 'hoth' ? 0.42 : planetId === 'coruscant' ? 0.32 : 0.88,
      metalness: planetId === 'coruscant' ? 0.48 : 0.08,
      flatShading: true,
    })
  );
  terrain.receiveShadow = true;
  terrain.userData.isTerrain = true;
  root.add(terrain);

  // Sky Sun(s) & Atmospheric landmarks
  const sun1 = new THREE.Mesh(
    new THREE.SphereGeometry(20, 16, 12),
    new THREE.MeshBasicMaterial({ color: planet.sunColor })
  );
  sun1.position.set(220, 165, -260);
  root.add(sun1);

  if (planetId === 'tatooine') {
    const sun2 = new THREE.Mesh(new THREE.SphereGeometry(12, 14, 10), new THREE.MeshBasicMaterial({ color: '#ff8e53' }));
    sun2.position.set(170, 118, -280);
    root.add(sun2);
  }
  if (planetId === 'endor') {
    // Gas giant Endor hovering majestically in the sky
    const giant = new THREE.Mesh(new THREE.SphereGeometry(52, 20, 14), new THREE.MeshBasicMaterial({ color: '#9bb5a8', transparent: true, opacity: 0.72 }));
    giant.position.set(-180, 190, -290);
    root.add(giant);
  }
  if (planetId === 'hoth') {
    for (let i = 0; i < 4; i++) {
      const band = new THREE.Mesh(
        new THREE.PlaneGeometry(240, 22),
        new THREE.MeshBasicMaterial({ color: i % 2 === 0 ? '#39ffca' : '#58a6ff', transparent: true, opacity: 0.16, side: THREE.DoubleSide })
      );
      band.position.set(-60 + i * 45, 92 + i * 10, -190 - i * 18);
      band.rotation.y = 0.25 - i * 0.12;
      root.add(band);
    }
  }

  // Build ALL Settlements & Civilizations across the planet!
  const npcs: NpcEntity[] = [];
  const stations: GeneratedPlanet['stations'] = [];

  for (const s of planet.settlements) {
    const sg = new THREE.Group();
    sg.position.set(s.x, 0, s.z);
    root.add(sg);

    // Central plaza deck
    const deck = createBuildPieceMesh('durasteel_floor', planetId === 'naboo' ? '#dfd6c2' : planetId === 'mandalore' ? '#4a5568' : '#526273');
    deck.scale.set(4.5, 1, 4.5);
    deck.position.set(0, 0.01, 0);
    sg.add(deck);

    // Perimeter civilization domes / buildings
    const buildingOffsets = [
      { x: -13, z: -11, h: 6.5 },
      { x: 13, z: -12, h: 7.5 },
      { x: -14, z: 10, h: 5.5 },
    ];
    for (const bo of buildingOffsets) {
      const bColor = planetId === 'tatooine' ? '#d4b48a' : planetId === 'naboo' ? '#e8e0cf' : planetId === 'coruscant' ? '#1e223d' : '#5d6b7a';
      const box = new THREE.Mesh(
        new THREE.BoxGeometry(7.2, bo.h, 6.2),
        new THREE.MeshStandardMaterial({ color: bColor, roughness: 0.72, flatShading: true })
      );
      box.position.set(bo.x, bo.h / 2, bo.z);
      box.castShadow = true;
      box.receiveShadow = true;
      sg.add(box);
      const roof = new THREE.Mesh(
        new THREE.SphereGeometry(3.4, 8, 6, 0, Math.PI * 2, 0, Math.PI / 2),
        new THREE.MeshStandardMaterial({ color: planet.accentColor, roughness: 0.5, flatShading: true })
      );
      roof.position.set(bo.x, bo.h, bo.z);
      sg.add(roof);
    }

    if (s.hasLandingPad) {
      const pad = createBuildPieceMesh('landing_pad', '#3d4a59');
      pad.position.set(24, 0.02, 18);
      sg.add(pad);
    }

    // Settlement Crafting Machines & Services!
    const wBench = createBuildPieceMesh('crafting_bench');
    wBench.position.set(-6.0, 0.36, -6.0);
    sg.add(wBench);
    stations.push({ type: 'crafting', position: new THREE.Vector3(s.x - 6.0, 0.36, s.z - 6.0), settlementName: s.name, tier: s.tier });

    const aForge = createBuildPieceMesh('armor_forge');
    aForge.position.set(-2.2, 0.36, -7.2);
    sg.add(aForge);
    stations.push({ type: 'armor_forge', position: new THREE.Vector3(s.x - 2.2, 0.36, s.z - 7.2), settlementName: s.name, tier: s.tier });

    const dFab = createBuildPieceMesh('droid_fab');
    dFab.position.set(2.2, 0.36, -7.2);
    sg.add(dFab);
    stations.push({ type: 'droid_fab', position: new THREE.Vector3(s.x + 2.2, 0.36, s.z - 7.2), settlementName: s.name, tier: s.tier });

    const shipyard = createBuildPieceMesh('shipyard_console');
    shipyard.position.set(6.2, 0.36, -5.0);
    sg.add(shipyard);
    stations.push({ type: 'shipyard', position: new THREE.Vector3(s.x + 6.2, 0.36, s.z - 5.0), settlementName: s.name, tier: s.tier });

    const forceMat = createBuildPieceMesh('force_mat');
    forceMat.position.set(0, 0.36, -11.5);
    sg.add(forceMat);
    stations.push({ type: 'force_mat', position: new THREE.Vector3(s.x, 0.36, s.z - 11.5), settlementName: s.name, tier: s.tier });

    const medbay = createBuildPieceMesh('medbay_pod');
    medbay.position.set(6.5, 0.36, 1.5);
    sg.add(medbay);
    stations.push({ type: 'medbay', position: new THREE.Vector3(s.x + 6.5, 0.36, s.z + 1.5), settlementName: s.name, tier: s.tier });

    const lamp1 = createBuildPieceMesh('holo_lamp', planet.accentColor);
    lamp1.position.set(-8.2, 0.36, 8.2);
    const lamp2 = createBuildPieceMesh('holo_lamp', planet.accentColor);
    lamp2.position.set(8.2, 0.36, 8.2);
    sg.add(lamp1, lamp2);

    const relay = createBuildPieceMesh('comm_relay');
    relay.position.set(-9.5, 0, -10.5);
    sg.add(relay);

    // Spawn Settlement NPCs
    s.npcs.forEach((n, idx) => {
      const ang = (idx / Math.max(1, s.npcs.length)) * Math.PI * 1.4 - 0.7;
      const nx = s.x + Math.cos(ang) * 5.2;
      const nz = s.z + Math.sin(ang) * 4.2 + 1.2;
      const ny = 0.36;
      const id = `${s.id}_npc_${idx}`;
      const refs = createHumanoidMesh({
        primaryColor: n.color,
        secondaryColor: '#2d3748',
        skinColor: n.skin,
        species: n.species,
        helmetStyle: n.helm ?? null,
        helmetColor: n.color,
        visorColor: planet.accentColor,
        hasPauldrons: n.role === 'armorsmith',
        hasCape: n.role === 'force_master' || n.tier === 3,
        capeColor: '#27272a',
        entityId: id,
      });
      refs.group.position.set(nx, ny, nz);
      refs.group.lookAt(s.x, ny, s.z + 12);
      root.add(refs.group);

      npcs.push({
        id,
        name: n.name,
        role: n.role,
        title: n.title,
        settlementId: s.id,
        settlementName: s.name,
        tier: n.tier,
        priceMultiplier: s.priceMultiplier,
        specialty: s.specialty,
        position: new THREE.Vector3(nx, ny, nz),
        homePosition: new THREE.Vector3(nx, ny, nz),
        mesh: refs.group,
        refs,
        wanderPhase: idx * 1.7 + s.x * 0.03,
      });
    });
  }

  // HIGH-PERFORMANCE INSTANCED BIOME PROPS (240+ props in just 2 GPU draw calls!)
  const isForest = planetId === 'kashyyyk' || planetId === 'endor' || planetId === 'naboo';
  const isCity = planetId === 'coruscant' || planetId === 'mandalore';
  const propCount = 240;

  const trunkGeo = isCity
    ? new THREE.BoxGeometry(1, 1, 1)
    : isForest
    ? new THREE.CylinderGeometry(0.55, 0.9, 1, 6)
    : planetId === 'hoth'
    ? new THREE.ConeGeometry(2.2, 1, 5)
    : new THREE.DodecahedronGeometry(2.4, 0);

  const trunkColor =
    planetId === 'tatooine' ? '#b88154' :
    planetId === 'mustafar' ? '#241b1b' :
    planetId === 'hoth' ? '#9fdcf7' :
    planetId === 'coruscant' ? '#1b1d36' :
    planetId === 'mandalore' ? '#4a5568' :
    '#5c4033';

  const trunkMesh = new THREE.InstancedMesh(
    trunkGeo,
    new THREE.MeshStandardMaterial({ color: trunkColor, roughness: isCity ? 0.35 : 0.85, metalness: isCity ? 0.6 : 0.05, flatShading: true }),
    propCount
  );
  trunkMesh.receiveShadow = true;

  const crownGeo = isForest
    ? new THREE.ConeGeometry(4.4, 9.5, 6)
    : new THREE.BoxGeometry(1.06, 0.14, 1.06);
  const crownColor = isForest
    ? (planetId === 'naboo' ? '#3d9955' : '#297a46')
    : planet.accentColor;
  const crownMesh = new THREE.InstancedMesh(
    crownGeo,
    isCity
      ? new THREE.MeshBasicMaterial({ color: crownColor })
      : new THREE.MeshStandardMaterial({ color: crownColor, flatShading: true }),
    isForest || isCity ? propCount : 1
  );

  const dummy = new THREE.Object3D();
  let placed = 0;
  let crownIdx = 0;
  for (let i = 0; i < propCount * 2 && placed < propCount; i++) {
    const angle = hash2D(i, 1, seed) * Math.PI * 2;
    const dist = 34 + hash2D(i, 2, seed) * 245;
    const x = Math.cos(angle) * dist;
    const z = Math.sin(angle) * dist;

    // Avoid spawning props inside any settlement!
    if (planet.settlements.some((s) => Math.hypot(x - s.x, z - s.z) < 30)) continue;

    const y = getTerrainHeight(planetId, x, z);
    const sx = isCity ? 6 + hash2D(i, 3, seed) * 10 : 0.8 + hash2D(i, 3, seed) * 1.8;
    const sy = isCity ? 20 + hash2D(i, 4, seed) * 58 : isForest ? 9 + hash2D(i, 4, seed) * 9 : 1.5 + hash2D(i, 4, seed) * 4.2;

    dummy.position.set(x, y + sy * (isCity || isForest ? 0.5 : 0.35), z);
    dummy.rotation.set(0, hash2D(i, 5, seed) * Math.PI * 2, 0);
    dummy.scale.set(sx, sy, sx);
    dummy.updateMatrix();
    trunkMesh.setMatrixAt(placed, dummy.matrix);

    if (isForest) {
      dummy.position.set(x, y + sy + 3.2, z);
      dummy.scale.set(0.9 + hash2D(i, 6, seed) * 0.6, 0.9 + hash2D(i, 7, seed) * 0.5, 0.9 + hash2D(i, 6, seed) * 0.6);
      dummy.updateMatrix();
      crownMesh.setMatrixAt(crownIdx++, dummy.matrix);
    } else if (isCity) {
      dummy.position.set(x, y + sy * 0.82, z);
      dummy.scale.set(sx, 2.2, sx);
      dummy.updateMatrix();
      crownMesh.setMatrixAt(crownIdx++, dummy.matrix);
    }
    placed++;
  }
  trunkMesh.count = placed;
  crownMesh.count = isForest || isCity ? crownIdx : 0;
  root.add(trunkMesh);
  if (crownMesh.count > 0) root.add(crownMesh);

  // Ambient cruising sky starships so the world feels vibrantly alive!
  const ambientShips: AmbientShip[] = [];
  for (let i = 0; i < 6; i++) {
    const flyer = createAmbientFlyerMesh(i % 2 === 0 ? '#38bdf8' : '#ff4757');
    root.add(flyer);
    ambientShips.push({
      mesh: flyer,
      radius: 95 + i * 32,
      height: 55 + (i % 3) * 24,
      speed: (i % 2 === 0 ? 1 : -1) * (0.09 + i * 0.015),
      angle: (i / 6) * Math.PI * 2,
    });
  }

  // Mineable Resource Nodes across the 600x600m world
  const resourceNodes: ResourceNode[] = [];
  const resColors: Record<ResourceKey, string> = {
    durasteel: '#8da4be', scrap: '#b5926b', kyber: '#39f3ff', tibanna: '#ffa94d',
    beskar: '#dce6f2', microchip: '#5ef29d', cryo_crystal: '#86e8ff', plasma_core: '#d07bff', medkit: '#ff5d73',
  };

  for (let i = 0; i < 52; i++) {
    const angle = hash2D(i, 10, seed) * Math.PI * 2;
    const dist = 28 + hash2D(i, 11, seed) * 220;
    const x = Math.cos(angle) * dist;
    const z = Math.sin(angle) * dist;
    if (planet.settlements.some((s) => Math.hypot(x - s.x, z - s.z) < 22)) continue;
    const y = getTerrainHeight(planetId, x, z);
    const resKey = planet.primaryResources[i % planet.primaryResources.length];
    const col = resColors[resKey];
    const nodeGroup = new THREE.Group();
    const isCrystal = resKey === 'kyber' || resKey === 'cryo_crystal' || resKey === 'plasma_core';

    const rockBase = new THREE.Mesh(
      new THREE.DodecahedronGeometry(1.0, 0),
      new THREE.MeshStandardMaterial({ color: '#4c5461', flatShading: true })
    );
    rockBase.position.y = 0.5;
    nodeGroup.add(rockBase);

    for (let j = 0; j < 3; j++) {
      const gem = new THREE.Mesh(
        isCrystal ? new THREE.OctahedronGeometry(0.45) : new THREE.BoxGeometry(0.45, 0.72, 0.45),
        new THREE.MeshStandardMaterial({
          color: col,
          emissive: isCrystal ? col : '#000000',
          emissiveIntensity: isCrystal ? 1.5 : 0,
          metalness: isCrystal ? 0.2 : 0.75,
          flatShading: true,
        })
      );
      gem.position.set((j - 1) * 0.45, 1.0 + (j % 2) * 0.25, (j - 1) * 0.2);
      gem.rotation.set(0.2 * j, 0.5 * j, 0.25 * (j - 1));
      nodeGroup.add(gem);
    }

    const id = `node_${planetId}_${i}`;
    nodeGroup.position.set(x, y, z);
    nodeGroup.traverse((o) => {
      o.userData.resourceNodeId = id;
    });
    root.add(nodeGroup);

    resourceNodes.push({
      id,
      resource: resKey,
      amount: isCrystal ? 2 : 4,
      hp: 40,
      maxHp: 40,
      position: new THREE.Vector3(x, y + 0.9, z),
      mesh: nodeGroup,
      respawnAt: 0,
    });
  }

  // Atmospheric Weather Particles
  const pCount = 700;
  const pPos = new Float32Array(pCount * 3);
  for (let i = 0; i < pCount; i++) {
    pPos[i * 3] = (Math.random() - 0.5) * 180;
    pPos[i * 3 + 1] = Math.random() * 48;
    pPos[i * 3 + 2] = (Math.random() - 0.5) * 180;
  }
  const wpGeo = new THREE.BufferGeometry();
  wpGeo.setAttribute('position', new THREE.BufferAttribute(pPos, 3));
  const wpColor =
    planet.weatherType === 'snow' ? '#ffffff' :
    planet.weatherType === 'fireflies' ? '#a7ff83' :
    planet.weatherType === 'pollen' ? '#fff3a1' :
    planet.weatherType === 'ash' ? '#ff7c4d' :
    planet.weatherType === 'neon_rain' ? '#63f5ff' :
    '#ffd1a1';
  const weatherPoints = new THREE.Points(
    wpGeo,
    new THREE.PointsMaterial({ color: wpColor, size: planet.weatherType === 'fireflies' ? 0.48 : 0.32, transparent: true, opacity: 0.72 })
  );
  root.add(weatherPoints);

  return { planetId, root, resourceNodes, npcs, ambientShips, weatherPoints, stations };
}
