import * as THREE from 'three';
import {
  BUILD_PIECES,
  BUILD_PIECE_MAP,
  type PlacedBuild,
} from '@starfront/shared';
import { createBuildPieceMesh } from './ProceduralMeshes';

/**
 * Interactive placement hologram for planetary AND spacecraft-deck building.
 * Pieces placed while targeting near/on your parked ship attach in ship-local
 * space and travel across hyperspace with the ship!
 */
export class BuildSystem {
  public enabled = false;
  public selectedIndex = 0;
  public rotationY = 0;
  public ghostGroup = new THREE.Group();
  public currentShipTarget = false;
  private ghostPieceId = '';

  constructor(scene: THREE.Scene) {
    this.ghostGroup.visible = false;
    scene.add(this.ghostGroup);
    this.rebuildGhost();
  }

  public getSelectedPiece() {
    return BUILD_PIECES[this.selectedIndex % BUILD_PIECES.length];
  }

  public cyclePiece(delta: number): void {
    this.selectedIndex = (this.selectedIndex + delta + BUILD_PIECES.length) % BUILD_PIECES.length;
    this.rebuildGhost();
  }

  public rotate(): void {
    this.rotationY += Math.PI / 4;
    this.ghostGroup.rotation.y = this.rotationY;
  }

  public setEnabled(on: boolean): void {
    this.enabled = on;
    this.ghostGroup.visible = on;
    if (on) this.rebuildGhost();
  }

  private rebuildGhost(): void {
    const piece = this.getSelectedPiece();
    if (this.ghostPieceId === piece.id && this.ghostGroup.children.length > 0) return;
    this.ghostPieceId = piece.id;
    while (this.ghostGroup.children.length > 0) {
      this.ghostGroup.remove(this.ghostGroup.children[0]);
    }
    const preview = createBuildPieceMesh(piece.id, '#39ff9f');
    preview.traverse((obj) => {
      if ((obj as THREE.Mesh).isMesh) {
        const mesh = obj as THREE.Mesh;
        mesh.material = new THREE.MeshBasicMaterial({
          color: '#39ff9f',
          transparent: true,
          opacity: 0.45,
          wireframe: false,
        });
      }
    });
    this.ghostGroup.add(preview);
  }

  public updateGhostTransform(
    worldPos: THREE.Vector3,
    canAfford: boolean,
    snappedToShip: boolean
  ): void {
    this.currentShipTarget = snappedToShip;
    this.ghostGroup.visible = this.enabled;
    this.ghostGroup.position.copy(worldPos);
    this.ghostGroup.rotation.y = this.rotationY;

    const color = !canAfford ? '#ff4757' : snappedToShip ? '#58f3ff' : '#39ff9f';
    this.ghostGroup.traverse((obj) => {
      if ((obj as THREE.Mesh).isMesh) {
        const mat = (obj as THREE.Mesh).material as THREE.MeshBasicMaterial;
        mat.color.set(color);
      }
    });
  }

  public getCostLabel(pieceId: string): string {
    const def = BUILD_PIECE_MAP[pieceId];
    if (!def) return '';
    return Object.entries(def.cost)
      .map(([k, v]) => `${v} ${k.replace('_', ' ')}`)
      .join(' · ');
  }

  public computeSnappedPosition(raw: THREE.Vector3, snapSize = 1.0): THREE.Vector3 {
    return new THREE.Vector3(
      Math.round(raw.x / snapSize) * snapSize,
      Math.round(raw.y * 4) / 4,
      Math.round(raw.z / snapSize) * snapSize
    );
  }

  public toLocalShipBuild(
    build: PlacedBuild,
    shipPos: THREE.Vector3,
    shipRotY: number,
    shipId: string
  ): PlacedBuild {
    const rel = new THREE.Vector3(build.x - shipPos.x, build.y - shipPos.y, build.z - shipPos.z);
    rel.applyAxisAngle(new THREE.Vector3(0, 1, 0), -shipRotY);
    return {
      ...build,
      shipId,
      x: Number(rel.x.toFixed(3)),
      y: Number(rel.y.toFixed(3)),
      z: Number(rel.z.toFixed(3)),
      rotY: build.rotY - shipRotY,
    };
  }
}
