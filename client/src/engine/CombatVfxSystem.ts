import * as THREE from 'three';
import { createLightsaberMesh } from './ProceduralMeshes';

export interface Projectile {
  mesh: THREE.Mesh;
  pos: THREE.Vector3;
  vel: THREE.Vector3;
  fromPlayer: boolean;
  isTrainingBolt?: boolean;
  damage: number;
  critMultiplier: number;
  color: string;
  life: number;
  deflected?: boolean;
  ownerEnemyId?: string;
}

export interface SaberThrowProj {
  mesh: THREE.Group;
  pos: THREE.Vector3;
  dir: THREE.Vector3;
  phase: 'out' | 'return';
  distTraveled: number;
  damage: number;
  color: string;
  hitIds: Set<string>;
}

export interface ParticleBurst {
  points: THREE.Points;
  velocities: Float32Array;
  life: number;
  maxLife: number;
}

export interface ExpandingRing {
  mesh: THREE.Mesh;
  life: number;
  maxLife: number;
  maxScale: number;
}

export interface SwingArc {
  mesh: THREE.Mesh;
  life: number;
  maxLife: number;
}

export class CombatVfxSystem {
  public readonly root = new THREE.Group();
  public projectiles: Projectile[] = [];
  public saberThrows: SaberThrowProj[] = [];
  private bursts: ParticleBurst[] = [];
  private rings: ExpandingRing[] = [];
  private arcs: SwingArc[] = [];
  private boltGeo = new THREE.CylinderGeometry(0.055, 0.055, 1.35, 6);

  constructor() {
    this.boltGeo.rotateX(Math.PI / 2);
  }

  public spawnBolt(params: {
    origin: THREE.Vector3;
    dir: THREE.Vector3;
    speed: number;
    color: string;
    fromPlayer: boolean;
    damage: number;
    critMultiplier?: number;
    life?: number;
    isTrainingBolt?: boolean;
    ownerEnemyId?: string;
  }): Projectile {
    const mat = new THREE.MeshBasicMaterial({ color: params.color });
    const mesh = new THREE.Mesh(this.boltGeo, mat);
    mesh.position.copy(params.origin);
    const nDir = params.dir.clone().normalize();
    mesh.lookAt(params.origin.clone().add(nDir));
    this.root.add(mesh);

    const proj: Projectile = {
      mesh,
      pos: params.origin.clone(),
      vel: nDir.multiplyScalar(params.speed),
      fromPlayer: params.fromPlayer,
      isTrainingBolt: params.isTrainingBolt,
      damage: params.damage,
      critMultiplier: params.critMultiplier ?? 2.0,
      color: params.color,
      life: params.life ?? 2.6,
      ownerEnemyId: params.ownerEnemyId,
    };
    this.projectiles.push(proj);
    return proj;
  }

  public spawnSaberThrow(origin: THREE.Vector3, dir: THREE.Vector3, color: string, style: 'classic' | 'crossguard' | 'curved' | 'double' = 'classic', damage = 48): void {
    const mesh = createLightsaberMesh(color, style);
    mesh.rotation.x = Math.PI / 2;
    mesh.position.copy(origin);
    this.root.add(mesh);
    this.saberThrows.push({
      mesh,
      pos: origin.clone(),
      dir: dir.clone().normalize(),
      phase: 'out',
      distTraveled: 0,
      damage,
      color,
      hitIds: new Set(),
    });
  }

  public spawnSwingArc(origin: THREE.Vector3, forward: THREE.Vector3, color: string, combo = 0): void {
    const mesh = new THREE.Mesh(
      new THREE.RingGeometry(1.15, 1.85, 18, 1, -1.1, 2.2),
      new THREE.MeshBasicMaterial({ color, side: THREE.DoubleSide, transparent: true, opacity: 0.72 })
    );
    mesh.position.copy(origin).add(forward.clone().multiplyScalar(1.3));
    mesh.lookAt(origin.clone().add(forward.clone().multiplyScalar(5)));
    mesh.rotation.z = combo === 0 ? 0.6 : combo === 1 ? -0.6 : Math.PI / 2;
    this.root.add(mesh);
    this.arcs.push({ mesh, life: 0.18, maxLife: 0.18 });
  }

  public spawnSparks(origin: THREE.Vector3, color: string, count = 16, speed = 8): void {
    const pos = new Float32Array(count * 3);
    const vels = new Float32Array(count * 3);
    for (let i = 0; i < count; i++) {
      pos[i * 3] = origin.x;
      pos[i * 3 + 1] = origin.y;
      pos[i * 3 + 2] = origin.z;
      vels[i * 3] = (Math.random() - 0.5) * speed * 2;
      vels[i * 3 + 1] = (Math.random() * 0.8 + 0.2) * speed;
      vels[i * 3 + 2] = (Math.random() - 0.5) * speed * 2;
    }
    const geo = new THREE.BufferGeometry();
    geo.setAttribute('position', new THREE.BufferAttribute(pos, 3));
    const pts = new THREE.Points(
      geo,
      new THREE.PointsMaterial({ color, size: 0.28, transparent: true, opacity: 1 })
    );
    this.root.add(pts);
    this.bursts.push({ points: pts, velocities: vels, life: 0.45, maxLife: 0.45 });
  }

  public spawnShockwave(origin: THREE.Vector3, color: string, maxScale = 11): void {
    const mesh = new THREE.Mesh(
      new THREE.RingGeometry(0.45, 0.72, 24),
      new THREE.MeshBasicMaterial({ color, side: THREE.DoubleSide, transparent: true, opacity: 0.9 })
    );
    mesh.position.copy(origin);
    mesh.rotation.x = -Math.PI / 2;
    this.root.add(mesh);
    this.rings.push({ mesh, life: 0.45, maxLife: 0.45, maxScale });
  }

  public removeProjectile(index: number): void {
    const p = this.projectiles[index];
    if (!p) return;
    this.root.remove(p.mesh);
    (p.mesh.material as THREE.Material).dispose();
    this.projectiles.splice(index, 1);
  }

  public removeSaberThrow(index: number): void {
    const st = this.saberThrows[index];
    if (!st) return;
    this.root.remove(st.mesh);
    this.saberThrows.splice(index, 1);
  }

  public update(dt: number): void {
    for (let i = this.bursts.length - 1; i >= 0; i--) {
      const b = this.bursts[i];
      b.life -= dt;
      if (b.life <= 0) {
        this.root.remove(b.points);
        b.points.geometry.dispose();
        (b.points.material as THREE.Material).dispose();
        this.bursts.splice(i, 1);
        continue;
      }
      const attr = b.points.geometry.attributes.position as THREE.BufferAttribute;
      for (let j = 0; j < attr.count; j++) {
        b.velocities[j * 3 + 1] -= 16 * dt;
        attr.setXYZ(
          j,
          attr.getX(j) + b.velocities[j * 3] * dt,
          attr.getY(j) + b.velocities[j * 3 + 1] * dt,
          attr.getZ(j) + b.velocities[j * 3 + 2] * dt
        );
      }
      attr.needsUpdate = true;
      (b.points.material as THREE.PointsMaterial).opacity = b.life / b.maxLife;
    }

    for (let i = this.rings.length - 1; i >= 0; i--) {
      const r = this.rings[i];
      r.life -= dt;
      if (r.life <= 0) {
        this.root.remove(r.mesh);
        r.mesh.geometry.dispose();
        (r.mesh.material as THREE.Material).dispose();
        this.rings.splice(i, 1);
        continue;
      }
      const progress = 1 - r.life / r.maxLife;
      r.mesh.scale.setScalar(1 + progress * r.maxScale);
      (r.mesh.material as THREE.MeshBasicMaterial).opacity = (1 - progress) * 0.85;
    }

    for (let i = this.arcs.length - 1; i >= 0; i--) {
      const a = this.arcs[i];
      a.life -= dt;
      if (a.life <= 0) {
        this.root.remove(a.mesh);
        a.mesh.geometry.dispose();
        (a.mesh.material as THREE.Material).dispose();
        this.arcs.splice(i, 1);
        continue;
      }
      (a.mesh.material as THREE.MeshBasicMaterial).opacity = (a.life / a.maxLife) * 0.72;
      a.mesh.scale.setScalar(1 + (1 - a.life / a.maxLife) * 0.35);
    }
  }

  public clearAll(): void {
    while (this.projectiles.length > 0) this.removeProjectile(0);
    while (this.saberThrows.length > 0) this.removeSaberThrow(0);
    for (const b of this.bursts) {
      this.root.remove(b.points);
      b.points.geometry.dispose();
      (b.points.material as THREE.Material).dispose();
    }
    this.bursts = [];
    for (const r of this.rings) {
      this.root.remove(r.mesh);
      r.mesh.geometry.dispose();
      (r.mesh.material as THREE.Material).dispose();
    }
    this.rings = [];
    for (const a of this.arcs) {
      this.root.remove(a.mesh);
      a.mesh.geometry.dispose();
      (a.mesh.material as THREE.Material).dispose();
    }
    this.arcs = [];
  }
}
