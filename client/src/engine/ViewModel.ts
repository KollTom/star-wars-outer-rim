import * as THREE from 'three';
import type { CustomWeapon } from '@starfront/shared';
import { createBlasterMesh, createLightsaberMesh } from './ProceduralMeshes';

export type ActiveToolMode = 'weapon' | 'mining' | 'build' | 'medkit';

/**
 * First-person camera-attached hands/weapon viewmodel with crisp saber combos,
 * deflect block guard, blaster recoil, ADS centering, mining laser, and medkit.
 */
export class ViewModel {
  public readonly root = new THREE.Group();
  private weaponHolder = new THREE.Group();
  private muzzleLight = new THREE.PointLight('#ff8844', 0, 8);
  private swingTimer = 0;
  private swingCombo = 0;
  private recoil = 0;
  private adsBlend = 0;
  private bobTime = 0;
  private blockBlend = 0;
  private saberMesh: THREE.Group | null = null;
  private currentWeaponKey = '';
  private currentMode: ActiveToolMode = 'weapon';
  private miningBeam: THREE.Mesh;

  constructor(camera: THREE.Camera) {
    camera.add(this.root);
    this.weaponHolder.position.set(0.42, -0.34, -0.62);
    this.root.add(this.weaponHolder);
    this.muzzleLight.position.set(0.32, -0.22, -1.2);
    this.root.add(this.muzzleLight);

    this.miningBeam = new THREE.Mesh(
      new THREE.CylinderGeometry(0.025, 0.04, 18, 6),
      new THREE.MeshBasicMaterial({ color: '#4be1ff', transparent: true, opacity: 0.78 })
    );
    this.miningBeam.rotation.x = Math.PI / 2;
    this.miningBeam.position.set(0.34, -0.24, -9.6);
    this.miningBeam.visible = false;
    this.root.add(this.miningBeam);
  }

  public syncWeapon(weapon: CustomWeapon | null, mode: ActiveToolMode): void {
    const key = `${mode}:${weapon?.id ?? 'none'}:${weapon?.accentColor ?? ''}`;
    if (key === this.currentWeaponKey) return;
    this.currentWeaponKey = key;
    this.currentMode = mode;

    while (this.weaponHolder.children.length > 0) {
      this.weaponHolder.remove(this.weaponHolder.children[0]);
    }
    this.saberMesh = null;

    if (mode === 'weapon' && weapon) {
      if (weapon.kind === 'lightsaber') {
        const saber = createLightsaberMesh(weapon.accentColor, weapon.saberStyle ?? 'classic');
        saber.rotation.set(0.35, 0, 0.12);
        this.weaponHolder.add(saber);
        this.saberMesh = saber;
      } else {
        const blaster = createBlasterMesh(weapon.accentColor, weapon.stats.damage >= 35);
        this.weaponHolder.add(blaster);
      }
    } else if (mode === 'mining') {
      const tool = createBlasterMesh('#4be1ff', false);
      tool.scale.set(1.1, 1.1, 1.15);
      this.weaponHolder.add(tool);
    } else if (mode === 'build') {
      const pad = new THREE.Mesh(
        new THREE.BoxGeometry(0.28, 0.18, 0.12),
        new THREE.MeshStandardMaterial({ color: '#334155', metalness: 0.6, flatShading: true })
      );
      const holo = new THREE.Mesh(
        new THREE.BoxGeometry(0.14, 0.14, 0.14),
        new THREE.MeshBasicMaterial({ color: '#38ef7d', wireframe: true })
      );
      holo.position.set(0, 0.18, -0.04);
      this.weaponHolder.add(pad, holo);
    } else if (mode === 'medkit') {
      const kit = new THREE.Mesh(
        new THREE.BoxGeometry(0.26, 0.2, 0.16),
        new THREE.MeshStandardMaterial({ color: '#f1f5f9', flatShading: true })
      );
      const cross = new THREE.Mesh(
        new THREE.BoxGeometry(0.12, 0.04, 0.18),
        new THREE.MeshBasicMaterial({ color: '#ff3b5c' })
      );
      const cross2 = new THREE.Mesh(
        new THREE.BoxGeometry(0.04, 0.12, 0.18),
        new THREE.MeshBasicMaterial({ color: '#ff3b5c' })
      );
      this.weaponHolder.add(kit, cross, cross2);
    }
  }

  public triggerSwing(combo: number): void {
    this.swingTimer = 0.34;
    this.swingCombo = combo % 3;
  }

  public triggerRecoil(color = '#ff8844'): void {
    this.recoil = 0.16;
    this.muzzleLight.color.set(color);
    this.muzzleLight.intensity = 4.5;
  }

  public setMiningBeam(active: boolean): void {
    this.miningBeam.visible = active && this.currentMode === 'mining';
  }

  public update(dt: number, movingSpeed: number, blocking: boolean, ads: boolean): void {
    this.bobTime += dt * (movingSpeed > 0.5 ? 9.5 : 2.1);
    const bobAmt = movingSpeed > 0.5 ? 0.025 : 0.006;

    this.blockBlend = THREE.MathUtils.lerp(this.blockBlend, blocking ? 1 : 0, Math.min(1, dt * 14));
    this.adsBlend = THREE.MathUtils.lerp(this.adsBlend, ads ? 1 : 0, Math.min(1, dt * 14));
    this.recoil = THREE.MathUtils.lerp(this.recoil, 0, Math.min(1, dt * 18));
    this.muzzleLight.intensity = THREE.MathUtils.lerp(this.muzzleLight.intensity, 0, Math.min(1, dt * 26));

    const targetX = THREE.MathUtils.lerp(0.42, 0.02, this.adsBlend * 0.85 + this.blockBlend * 0.6);
    const targetY = THREE.MathUtils.lerp(-0.34, -0.22, this.adsBlend + this.blockBlend * 0.45);
    const targetZ = -0.62 + this.recoil;

    this.weaponHolder.position.set(
      targetX + Math.cos(this.bobTime * 0.5) * bobAmt,
      targetY + Math.abs(Math.sin(this.bobTime)) * bobAmt,
      targetZ
    );

    if (this.swingTimer > 0) {
      this.swingTimer = Math.max(0, this.swingTimer - dt);
      const p = 1 - this.swingTimer / 0.34;
      const wave = Math.sin(p * Math.PI);
      if (this.swingCombo === 0) {
        this.weaponHolder.rotation.set(0.4 + wave * 0.9, -wave * 1.15, 0.2 - wave * 0.9);
      } else if (this.swingCombo === 1) {
        this.weaponHolder.rotation.set(0.2 + wave * 0.7, wave * 1.15, -0.2 + wave * 0.95);
      } else {
        this.weaponHolder.rotation.set(-0.2 + wave * 1.5, 0, wave * 0.2);
      }
      this.weaponHolder.position.x -= wave * 0.25;
      this.weaponHolder.position.z -= wave * 0.12;
    } else if (this.saberMesh) {
      // Ready or blocking guard stance
      this.weaponHolder.rotation.set(
        THREE.MathUtils.lerp(0.18, 0.05, this.blockBlend),
        THREE.MathUtils.lerp(0.05, 0.55, this.blockBlend),
        THREE.MathUtils.lerp(0.1, 1.18, this.blockBlend)
      );
    } else {
      this.weaponHolder.rotation.set(this.recoil * 0.85, 0, 0);
    }
  }
}
