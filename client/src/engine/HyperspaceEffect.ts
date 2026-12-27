import * as THREE from 'three';

/**
 * Dramatic 3D hyperspace jump star-streak tunnel played when jumping between planets.
 */
export class HyperspaceEffect {
  public readonly root = new THREE.Group();
  private lines: THREE.LineSegments;
  private cone: THREE.Mesh;
  private active = false;
  private timer = 0;
  private duration = 2.6;
  private onComplete: (() => void) | null = null;

  constructor(scene: THREE.Scene) {
    this.root.visible = false;
    scene.add(this.root);

    const count = 260;
    const positions = new Float32Array(count * 6);
    for (let i = 0; i < count; i++) {
      const ang = Math.random() * Math.PI * 2;
      const rad = 3.5 + Math.random() * 24;
      const z = -Math.random() * 110;
      const x = Math.cos(ang) * rad;
      const y = Math.sin(ang) * rad;
      positions[i * 6] = x;
      positions[i * 6 + 1] = y;
      positions[i * 6 + 2] = z;
      positions[i * 6 + 3] = x;
      positions[i * 6 + 4] = y;
      positions[i * 6 + 5] = z - 12 - Math.random() * 18;
    }
    const geo = new THREE.BufferGeometry();
    geo.setAttribute('position', new THREE.BufferAttribute(positions, 3));
    this.lines = new THREE.LineSegments(
      geo,
      new THREE.LineBasicMaterial({ color: '#9be7ff', transparent: true, opacity: 0.92 })
    );
    this.root.add(this.lines);

    this.cone = new THREE.Mesh(
      new THREE.CylinderGeometry(28, 3.5, 130, 18, 1, true),
      new THREE.MeshBasicMaterial({
        color: '#2979ff',
        side: THREE.BackSide,
        transparent: true,
        opacity: 0.34,
      })
    );
    this.cone.rotation.x = Math.PI / 2;
    this.cone.position.z = -55;
    this.root.add(this.cone);
  }

  public isActive(): boolean {
    return this.active;
  }

  public start(durationSeconds: number, onComplete: () => void): void {
    this.active = true;
    this.timer = durationSeconds;
    this.duration = durationSeconds;
    this.onComplete = onComplete;
    this.root.visible = true;
  }

  public update(dt: number, camera: THREE.Camera): void {
    if (!this.active) return;
    this.root.position.copy(camera.position);
    this.root.quaternion.copy(camera.quaternion);

    const attr = this.lines.geometry.attributes.position as THREE.BufferAttribute;
    for (let i = 0; i < attr.count; i += 2) {
      let z1 = attr.getZ(i) + dt * 135;
      let z2 = attr.getZ(i + 1) + dt * 135;
      if (z1 > 10) {
        z1 -= 120;
        z2 -= 120;
      }
      attr.setZ(i, z1);
      attr.setZ(i + 1, z2);
    }
    attr.needsUpdate = true;

    const p = 1 - this.timer / this.duration;
    (this.cone.material as THREE.MeshBasicMaterial).opacity = 0.25 + Math.sin(p * Math.PI) * 0.38;

    this.timer -= dt;
    if (this.timer <= 0) {
      this.active = false;
      this.root.visible = false;
      const cb = this.onComplete;
      this.onComplete = null;
      cb?.();
    }
  }
}
