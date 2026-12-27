import * as THREE from 'three';
import {
  BUILD_PIECE_MAP,
  ENEMY_TEMPLATES,
  OPTIONAL_MISSIONS,
  PLANETS,
  RESOURCE_META,
  addForceXp,
  addHeroXp,
  addTechXp,
  computeDamage,
  getForceUnlocks,
  hasResources,
  makeId,
  resetMissionSubSteps,
  spendResources,
  type CustomMiniDroid,
  type CustomShip,
  type CustomWeapon,
  type EnemyTemplate,
  type HeroProfile,
  type OnlinePeerSummary,
  type PeerStateSnapshot,
  type PlacedBuild,
  type PlanetId,
  type ResourceKey,
  type ServerWsMessage,
  type VisorMode,
} from '@starfront/shared';
import { MusicEngine } from '../audio/MusicEngine';
import { SoundEngine } from '../audio/SoundEngine';
import { BuildSystem } from './BuildSystem';
import { CombatVfxSystem } from './CombatVfxSystem';
import { HyperspaceEffect } from './HyperspaceEffect';
import { generatePlanetScene, getTerrainHeight, type GeneratedPlanet, type NpcEntity } from './PlanetGenerator';
import {
  buildPlacedBuildMesh,
  createBlasterMesh,
  createHumanoidMesh,
  createLightsaberMesh,
  createMiniDroidMesh,
  createSpeederMesh,
  createStarshipMesh,
  createTrainingDroneMesh,
  type HumanoidRefs,
} from './ProceduralMeshes';
import { ViewModel, type ActiveToolMode } from './ViewModel';

export type GraphicsQuality = 'low' | 'medium' | 'high';

export interface ProjectedMarker {
  id: string;
  label: string;
  kind: 'enemy' | 'marked' | 'peer' | 'downed' | 'rescue' | 'ship' | 'waypoint';
  x: number;
  y: number;
  dist: number;
  hpRatio?: number;
  weakspot?: { x: number; y: number; name: string };
  sub?: string;
}

export interface DamagePopup {
  id: string;
  text: string;
  x: number;
  y: number;
  crit: boolean;
  alpha: number;
}

export interface MinimapData {
  playerX: number;
  playerZ: number;
  playerYaw: number;
  worldRadius: number;
  hasMinimap: boolean;
  groundColor: string;
  accentColor: string;
  settlements: { name: string; x: number; z: number; tier: number; specialty: string }[];
  shipPos: { x: number; z: number } | null;
  enemies: { x: number; z: number; marked: boolean }[];
  peers: { x: number; z: number; name: string; downed: boolean }[];
  rescueBeacons: { x: number; z: number; name: string; note: string }[];
  waypoint: { x: number; z: number; label: string } | null;
}

export interface HudSnapshot {
  hero: HeroProfile;
  planetName: string;
  outpostName: string;
  toolMode: ActiveToolMode;
  activeWeapon: CustomWeapon | null;
  forceEnergy: number;
  maxForceEnergy: number;
  forceCooldowns: Record<string, number>;
  jetpackFuel: number;
  blasterHeat: number;
  overheated: boolean;
  visorMode: VisorMode;
  hasWeakspotVisor: boolean;
  canMarkEnemies: boolean;
  thirdPerson: boolean;
  inShip: boolean;
  onSpeeder: boolean;
  buildEnabled: boolean;
  buildPieceName: string;
  buildCost: string;
  buildOnShip: boolean;
  downed: boolean;
  downedTimer: number;
  reviveProgress: number;
  nearPrompt: string | null;
  fpsLocked: boolean;
  fps: number;
  markers: ProjectedMarker[];
  damagePopups: DamagePopup[];
  minimap: MinimapData;
  speed: number;
  trainingDroneActive: boolean;
  forceSenseActive: boolean;
  toast: string | null;
  hasDoubleJump: boolean;
  activeStationTier: 1 | 2 | 3;
}

interface EnemyRuntime {
  id: string;
  template: EnemyTemplate;
  hp: number;
  maxHp: number;
  pos: THREE.Vector3;
  spawnPos: THREE.Vector3;
  vel: THREE.Vector3;
  yaw: number;
  fireCooldown: number;
  hitFlash: number;
  stasisTimer: number;
  spinTimer: number;
  walkPhase: number;
  markedUntil: number;
  markedBy: string;
  refs: HumanoidRefs;
  alive: boolean;
  respawnAt: number;
}

interface PeerRuntime {
  heroId: string;
  state: PeerStateSnapshot;
  targetPos: THREE.Vector3;
  walkPhase: number;
  refs: HumanoidRefs;
}

interface DamagePopupWorld {
  id: string;
  text: string;
  pos: THREE.Vector3;
  crit: boolean;
  life: number;
  maxLife: number;
}

export interface GameCallbacks {
  onSaveHero: (hero: HeroProfile) => void;
  onBuildPlace: (build: PlacedBuild) => void;
  onBuildRemove: (buildId: string, planetId: PlanetId) => void;
  onShipUpdate: (ship: CustomShip) => void;
  onWsAction: (action: 'saber_swing' | 'saber_throw' | 'blaster_shot' | 'force_push' | 'force_pull' | 'force_lightning' | 'force_heal' | 'force_stasis' | 'mining', origin: THREE.Vector3, dir: THREE.Vector3, color?: string) => void;
  onWsState: (state: PeerStateSnapshot) => void;
  onWsMarkEnemy: (enemyKey: string, label: string, pos: THREE.Vector3, weakspotHint?: string) => void;
  onWsDowned: (downed: boolean) => void;
  onWsReviveStart: (targetHeroId: string) => void;
  onWsReviveComplete: (targetHeroId: string) => void;
  onWsChangePlanet: (planetId: PlanetId) => void;
  onWsRespawnHome: (planetId: PlanetId, pos: THREE.Vector3) => void;
  onOpenModal: (modal: 'craft' | 'armor' | 'droid' | 'ship' | 'galaxy' | 'npc' | 'force' | 'missions' | 'map' | 'ai' | 'phone' | 'pause' | 'help', context?: NpcEntity) => void;
  onHudUpdate: (snap: HudSnapshot) => void;
  onChatReceived?: (from: string, text: string, archetype: string) => void;
  onRosterUpdate?: (roster: OnlinePeerSummary[]) => void;
  onPlanetArrival?: (planetId: PlanetId) => void;
  onVoiceSignal?: (msg: ServerWsMessage) => void;
}

export class GameWorld {
  public readonly renderer: THREE.WebGLRenderer;
  public readonly scene: THREE.Scene;
  public readonly camera: THREE.PerspectiveCamera;
  public readonly sound = new SoundEngine();
  public readonly music = new MusicEngine();
  public hero: HeroProfile;
  public quality: GraphicsQuality = 'medium';

  private container: HTMLElement;
  private cb: GameCallbacks;
  private planet: GeneratedPlanet | null = null;
  private vfx = new CombatVfxSystem();
  private buildSys: BuildSystem;
  private viewModel: ViewModel;
  private hyperspace: HyperspaceEffect;

  private placedBuilds: PlacedBuild[] = [];
  private buildMeshes = new Map<string, THREE.Group>();
  private shipMesh: THREE.Group | null = null;
  private playerAvatar: HumanoidRefs | null = null;
  private droidMesh: THREE.Group | null = null;
  private droidModelKey = '';
  private droidActionCooldown = 1.8;
  private speederMesh: THREE.Group | null = null;
  private trainingDroneMesh: THREE.Group | null = null;
  private trainingDroneActive = false;
  private trainingDroneAngle = 0;
  private trainingDroneCooldown = 1.4;

  private enemies: EnemyRuntime[] = [];
  private peers = new Map<string, PeerRuntime>();
  private squadMarks = new Map<string, { label: string; pos: THREE.Vector3; weakspotHint?: string; expiresAt: number }>();
  public rescueBeacons = new Map<string, { fromName: string; planetId: PlanetId; pos: THREE.Vector3; note: string; expiresAt: number }>();
  public waypoint: { x: number; z: number; label: string } | null = null;
  private popups: DamagePopupWorld[] = [];

  private playerPos = new THREE.Vector3(0, 0, 12);
  private playerVel = new THREE.Vector3();
  private playerWalkPhase = 0;
  private yaw = 0;
  private pitch = -0.05;
  private grounded = true;
  private airJumpsUsed = 0;
  private dashCooldown = 0;
  private fovKick = 0;
  private screenShake = 0;
  private saberThrowCooldown = 0;

  private keys = new Set<string>();
  private mouseLeft = false;
  private mouseRight = false;
  private draggingLook = false;
  private lastDragX = 0;
  private lastDragY = 0;
  private pointerLocked = false;

  private toolMode: ActiveToolMode = 'weapon';
  private thirdPerson = false;
  private visorMode: VisorMode = 'normal';
  private inShip = false;
  private shipVel = new THREE.Vector3();
  private shipPos = new THREE.Vector3(24, 1.5, 18);
  private shipRotY = -0.6;
  private onSpeeder = false;

  private forceEnergy = 100;
  private maxForceEnergy = 100;
  private forceCooldowns: Record<string, number> = {};
  private forceSenseTimer = 0;
  private jetpackFuel = 100;
  private blasterHeat = 0;
  private overheated = false;
  private fireCooldown = 0;
  private swingCombo = 0;
  private hitstopTimer = 0;

  private downed = false;
  private downedTimer = 0;
  private reviveProgress = 0;
  private droidReviveCooldown = 0;
  private activeStationTier: 1 | 2 | 3 = 2;

  private toastMsg: string | null = null;
  private toastTimer = 0;
  private nearPrompt: string | null = null;
  private nearAction: (() => void) | null = null;

  private rafId = 0;
  private lastTime = 0;
  private hudTick = 0;
  private netTick = 0;
  private saveTick = 0;
  private fpsFrames = 0;
  private fpsAccum = 0;
  private currentFps = 60;
  private running = false;
  private raycaster = new THREE.Raycaster();
  private hemiLight: THREE.HemisphereLight;
  private dirLight: THREE.DirectionalLight;
  private cleanupFns: (() => void)[] = [];

  constructor(
    container: HTMLElement,
    hero: HeroProfile,
    initialBuilds: PlacedBuild[],
    cb: GameCallbacks,
    opts: { spawnAtHome?: boolean } = {}
  ) {
    this.container = container;
    this.hero = structuredClone(hero);
    this.ensureHeroDefaults();
    this.placedBuilds = initialBuilds.filter((b) => !b.deleted);
    this.cb = cb;

    this.scene = new THREE.Scene();
    this.camera = new THREE.PerspectiveCamera(72, Math.max(1, container.clientWidth) / Math.max(1, container.clientHeight), 0.15, 760);
    this.scene.add(this.camera);

    this.renderer = new THREE.WebGLRenderer({ antialias: true, powerPreference: 'high-performance' });
    this.renderer.setPixelRatio(Math.min(window.devicePixelRatio || 1, 1.75));
    this.renderer.setSize(container.clientWidth || window.innerWidth, container.clientHeight || window.innerHeight);
    this.renderer.shadowMap.enabled = true;
    this.renderer.shadowMap.type = THREE.PCFSoftShadowMap;
    this.renderer.toneMapping = THREE.ACESFilmicToneMapping;
    this.renderer.toneMappingExposure = 1.08;
    container.innerHTML = '';
    container.appendChild(this.renderer.domElement);

    this.hemiLight = new THREE.HemisphereLight('#c4e0ff', '#6a5b4b', 0.92);
    this.dirLight = new THREE.DirectionalLight('#fff2d6', 1.45);
    this.dirLight.position.set(65, 95, 45);
    this.dirLight.castShadow = true;
    this.dirLight.shadow.mapSize.set(1024, 1024);
    this.dirLight.shadow.camera.near = 10;
    this.dirLight.shadow.camera.far = 260;
    const d = 85;
    this.dirLight.shadow.camera.left = -d;
    this.dirLight.shadow.camera.right = d;
    this.dirLight.shadow.camera.top = d;
    this.dirLight.shadow.camera.bottom = -d;
    this.scene.add(this.hemiLight, this.dirLight);

    this.scene.add(this.vfx.root);
    this.viewModel = new ViewModel(this.camera);
    this.buildSys = new BuildSystem(this.scene);
    this.hyperspace = new HyperspaceEffect(this.scene);

    this.rebuildPlayerAvatar();
    const targetPlanet = opts.spawnAtHome ? (this.hero.homeSpawn.planetId || this.hero.planetId) : this.hero.planetId;
    this.loadPlanet(PLANETS[targetPlanet] ? targetPlanet : 'tatooine', false);

    // Anti-strand rejoin rule: start safely at Home Spawn on fresh join/rejoin!
    if (opts.spawnAtHome) {
      const hs = this.hero.homeSpawn;
      this.playerPos.set(hs.x, getTerrainHeight(this.hero.planetId, hs.x, hs.z) + 1.0, hs.z);
    } else {
      this.playerPos.set(this.hero.position.x, getTerrainHeight(this.hero.planetId, this.hero.position.x, this.hero.position.z) + 1.0, this.hero.position.z);
    }
    this.yaw = this.hero.rotationY || 0;

    this.bindEvents();
    this.running = true;
    this.lastTime = performance.now();
    this.loop(this.lastTime);
  }

  private ensureHeroDefaults(): void {
    if (!PLANETS[this.hero.planetId]) this.hero.planetId = 'tatooine';
    if (!this.hero.armors) this.hero.armors = [];
    if (!this.hero.droids) this.hero.droids = [];
    if (!this.hero.unlockedLoreIds) this.hero.unlockedLoreIds = [];
    if (!this.hero.visitedPlanets) this.hero.visitedPlanets = [this.hero.planetId];
    if (!PLANETS[this.hero.homeSpawn.planetId]) {
      this.hero.homeSpawn = { type: 'outpost', planetId: this.hero.planetId, x: 0, y: 0, z: 8 };
    }
  }

  public setQuality(q: GraphicsQuality): void {
    this.quality = q;
    if (q === 'low') {
      this.renderer.setPixelRatio(1);
      this.renderer.shadowMap.enabled = false;
      this.camera.far = 420;
    } else if (q === 'medium') {
      this.renderer.setPixelRatio(Math.min(window.devicePixelRatio || 1, 1.5));
      this.renderer.shadowMap.enabled = true;
      this.camera.far = 650;
    } else {
      this.renderer.setPixelRatio(Math.min(window.devicePixelRatio || 1, 2));
      this.renderer.shadowMap.enabled = true;
      this.camera.far = 850;
    }
    this.camera.updateProjectionMatrix();
    this.showToast(`Graphics preset: ${q.toUpperCase()}`);
  }

  public showToast(msg: string, duration = 3.2): void {
    this.toastMsg = msg;
    this.toastTimer = duration;
  }

  public setWaypoint(x: number, z: number, label: string): void {
    this.waypoint = { x, z, label };
    this.showToast(`Navigation Beacon set: ${label}`);
  }

  public getActiveStationTier(): 1 | 2 | 3 {
    return this.activeStationTier;
  }

  public getPlayerPosition(): { x: number; y: number; z: number } {
    return {
      x: Number((this.inShip ? this.shipPos.x : this.playerPos.x).toFixed(1)),
      y: Number((this.inShip ? this.shipPos.y : this.playerPos.y).toFixed(1)),
      z: Number((this.inShip ? this.shipPos.z : this.playerPos.z).toFixed(1)),
    };
  }

  public setToolMode(mode: ActiveToolMode): void {
    this.toolMode = mode;
    this.buildSys.setEnabled(mode === 'build');
    this.viewModel.setMiningBeam(false);
    this.sound.playUiClick();
  }

  public selectHotbarSlot(slot: number): void {
    this.sound.unlock();
    this.music.unlock();
    if (slot === 1) {
      const idx = this.hero.weapons.findIndex((w) => w.kind === 'lightsaber');
      if (idx >= 0) this.hero.equippedWeaponIndex = idx;
      this.setToolMode('weapon');
      this.sound.playSaberIgnite();
    } else if (slot === 2) {
      const idx = this.hero.weapons.findIndex((w) => w.kind === 'blaster');
      if (idx >= 0) this.hero.equippedWeaponIndex = idx;
      this.setToolMode('weapon');
    } else if (slot === 3) {
      this.setToolMode('mining');
    } else if (slot === 4) {
      this.setToolMode(this.toolMode === 'build' ? 'weapon' : 'build');
    } else if (slot === 5) {
      this.useMedkitOnSelf();
    } else if (slot === 6) {
      this.toggleSpeeder();
    }
    this.saveHeroSoon();
  }

  public useMedkitOnSelf(): void {
    if (this.downed) {
      if ((this.hero.inventory.medkit ?? 0) > 0) {
        this.hero.inventory.medkit -= 1;
        this.completeRevive(Math.round(this.hero.maxHp * 0.6));
        this.showToast('Emergency Bacta Injector used! Back in the fight!');
        return;
      }
      this.showToast('No Bacta Medkit! Wait for teammate/Droid or use Esc -> Return Home.');
      return;
    }
    if ((this.hero.inventory.medkit ?? 0) <= 0) {
      this.showToast('Out of Bacta Medkits! Buy or craft one at any settlement.');
      return;
    }
    if (this.hero.hp >= this.hero.maxHp) {
      this.showToast('Already at full health.');
      return;
    }
    this.hero.inventory.medkit -= 1;
    this.hero.hp = Math.min(this.hero.maxHp, this.hero.hp + 70);
    this.sound.playForceChime();
    this.vfx.spawnSparks(this.playerPos.clone().add(new THREE.Vector3(0, 1.2, 0)), '#38ef7d', 14, 4);
    this.showToast('+70 HP from Bacta Medkit!');
    this.saveHeroSoon();
  }

  public toggleSpeeder(): void {
    if (!this.hero.hasSpeeder) {
      this.showToast('Craft or buy a Hover Speeder first (K -> Machines & Gear).');
      return;
    }
    if (this.inShip) return;
    this.onSpeeder = !this.onSpeeder;
    if (this.speederMesh) this.speederMesh.visible = this.onSpeeder;
    this.sound.playUiClick();
    this.showToast(this.onSpeeder ? 'Mounted Hover Speeder — fast terrain travel!' : 'Dismounted Hover Speeder.');
  }

  public toggleVisor(): void {
    const modes: VisorMode[] = ['normal', 'tactical', 'recon'];
    this.visorMode = modes[(modes.indexOf(this.visorMode) + 1) % modes.length];
    this.sound.playMarkPing();
    const label = this.visorMode === 'normal' ? 'Standard View' : this.visorMode === 'tactical' ? 'Tactical Weakspot Scanner' : 'Recon Threat Radar';
    this.showToast(`Visor / Holo-Glasses: ${label}`);
  }

  public toggleCameraView(): void {
    this.thirdPerson = !this.thirdPerson;
    if (this.playerAvatar) this.playerAvatar.group.visible = this.thirdPerson;
    this.viewModel.root.visible = !this.thirdPerson && !this.inShip;
    this.sound.playUiClick();
  }

  public toggleTrainingDrone(): void {
    this.trainingDroneActive = !this.trainingDroneActive;
    if (!this.trainingDroneMesh) {
      this.trainingDroneMesh = createTrainingDroneMesh();
      this.scene.add(this.trainingDroneMesh);
    }
    this.trainingDroneMesh.visible = this.trainingDroneActive;
    this.trainingDroneCooldown = 1.2;
    this.sound.playForceChime();
    this.showToast(
      this.trainingDroneActive
        ? 'Marksman-H Drone deployed! Hold RMB with Lightsaber to deflect stun bolts & earn Force XP!'
        : 'Training Drone stowed.'
    );
  }

  public isTrainingDroneActive(): boolean {
    return this.trainingDroneActive;
  }

  public completeMeditationSession(alignmentDelta: number, xpGain: number): void {
    this.hero.alignment = Math.max(-100, Math.min(100, this.hero.alignment + alignmentDelta));
    this.hero.stats.forceTrainings += 1;
    const res = addForceXp(this.hero, xpGain);
    addHeroXp(this.hero, 45);
    this.progressMissions('force_train', 1);
    this.sound.playForceChime();
    this.vfx.spawnShockwave(this.playerPos.clone().add(new THREE.Vector3(0, 0.2, 0)), alignmentDelta < 0 ? '#ff3b5c' : '#38bdf8', 10);
    if (res.unlockedDoubleJump) {
      this.showToast('FORCE LEAP UNLOCKED! Press Space twice to Double Jump!');
    } else if (res.leveledUp) {
      this.showToast(`Force Level ${this.hero.forceLevel} reached! (+${xpGain} Force XP)`);
    } else {
      this.showToast(`Meditation complete: +${xpGain} Force XP`);
    }
    this.saveHeroSoon();
  }

  public applyHeroUpdate(updatedHero: HeroProfile, rebuildShip = false): void {
    this.hero = structuredClone(updatedHero);
    this.ensureHeroDefaults();
    this.rebuildPlayerAvatar();
    if (rebuildShip) this.rebuildShipMesh();
    this.syncDroidPresence(true);
    this.saveHeroSoon();
  }

  public engageHyperspace(targetPlanet: PlanetId): void {
    if (this.hyperspace.isActive()) return;
    if (targetPlanet === this.hero.planetId) {
      this.showToast(`Already on ${PLANETS[targetPlanet].name}.`);
      return;
    }
    const ship = this.getActiveShip();
    const jumpDuration = Math.max(1.8, 3.2 / (ship?.stats.hyperdriveSpeed ?? 1.0));
    this.sound.playHyperspace();
    this.showToast(`Engaging Hyperspace -> ${PLANETS[targetPlanet].name}...`, jumpDuration);
    this.hyperspace.start(jumpDuration, () => {
      this.loadPlanet(targetPlanet, true);
      if (ship) {
        ship.parkedPlanet = targetPlanet;
        ship.parkedPosition = { x: 24, y: getTerrainHeight(targetPlanet, 24, 18) + 1.5, z: 18 };
        ship.updatedAt = new Date().toISOString();
        this.cb.onShipUpdate(ship);
      }
      this.hero.planetId = targetPlanet;
      if (!this.hero.visitedPlanets.includes(targetPlanet)) this.hero.visitedPlanets.push(targetPlanet);
      this.hero.stats.jumpsCompleted += 1;
      this.progressMissions('jump', 1);
      if (this.inShip) {
        this.shipPos.set(0, 28, 30);
        this.shipRotY = 0;
        this.shipVel.set(0, 0, 0);
      } else {
        this.playerPos.set(0, getTerrainHeight(targetPlanet, 0, 12) + 1.1, 12);
      }
      this.cb.onWsChangePlanet(targetPlanet);
      this.cb.onPlanetArrival?.(targetPlanet);
      this.sound.playArrivalBoom();
      this.saveHeroSoon();
    });
  }

  public performSaberThrow(): void {
    if (this.downed || this.inShip || this.saberThrowCooldown > 0) return;
    const w = this.getActiveWeapon();
    if (!w || w.kind !== 'lightsaber') {
      this.showToast('Equip a Lightsaber (Slot 1) to Saber Throw [U]!');
      return;
    }
    this.saberThrowCooldown = 2.6;
    const fwd = new THREE.Vector3();
    this.camera.getWorldDirection(fwd);
    const origin = this.camera.position.clone().add(fwd.clone().multiplyScalar(1.2));
    this.vfx.spawnSaberThrow(origin, fwd, w.accentColor, w.saberStyle ?? 'classic', Math.round(w.stats.damage * 1.2));
    this.sound.playSaberThrow();
    this.hero.stats.saberThrows = (this.hero.stats.saberThrows ?? 0) + 1;
    this.cb.onWsAction('saber_throw', origin, fwd, w.accentColor);
    this.fovKick = 3.5;
  }

  public performDodgeDash(): void {
    if (this.downed || this.inShip || this.dashCooldown > 0) return;
    this.dashCooldown = 1.2;
    const fwd = new THREE.Vector3(-Math.sin(this.yaw), 0, -Math.cos(this.yaw));
    const right = new THREE.Vector3(Math.cos(this.yaw), 0, -Math.sin(this.yaw));
    const dir = new THREE.Vector3();
    if (this.keys.has('KeyS')) dir.sub(fwd);
    else if (this.keys.has('KeyA')) dir.sub(right);
    else if (this.keys.has('KeyD')) dir.add(right);
    else dir.add(fwd);
    dir.normalize();
    this.playerVel.x = dir.x * 32;
    this.playerVel.z = dir.z * 32;
    this.playerVel.y = Math.max(this.playerVel.y, 4.2);
    this.fovKick = 7.5;
    this.sound.playDodgeDash();
    this.vfx.spawnSparks(this.playerPos.clone().add(new THREE.Vector3(0, 0.3, 0)), '#cbd5e1', 10, 5);
  }

  public triggerForceAbility(slot: 'push' | 'pull' | 'sense' | 'ultimate'): void {
    if (this.downed || this.inShip) return;
    const unlocks = getForceUnlocks(this.hero.forceLevel, this.hero.alignment);
    const has = (id: string) => unlocks.some((u) => u.id === id);

    if (!this.hero.forceAwakened) {
      this.showToast('Visit a Force Keeper or Force Meditation Mat to awaken the Force!');
      return;
    }

    const forward = new THREE.Vector3();
    this.camera.getWorldDirection(forward);

    if (slot === 'push') {
      if (!has('force_push')) return;
      if ((this.forceCooldowns.push ?? 0) > 0 || this.forceEnergy < 22) return;
      this.forceEnergy -= 22;
      this.forceCooldowns.push = 2.2;
      this.sound.playForcePush();
      this.screenShake = 0.25;
      this.vfx.spawnShockwave(this.playerPos.clone().add(new THREE.Vector3(0, 1.0, 0)), '#58f3ff', 14);
      for (const e of this.enemies) {
        if (!e.alive) continue;
        const toE = e.pos.clone().sub(this.playerPos);
        if (toE.length() < 18 && toE.clone().normalize().dot(forward) > 0.2) {
          e.vel.add(toE.normalize().multiplyScalar(28)).add(new THREE.Vector3(0, 10, 0));
          e.spinTimer = 0.9;
          this.damageEnemy(e, 32, false);
        }
      }
      this.cb.onWsAction('force_push', this.playerPos, forward, '#58f3ff');
      addForceXp(this.hero, 10);
    } else if (slot === 'pull') {
      if (!has('force_pull')) {
        this.showToast('Force Pull unlocks at Force Lv 4 — keep training!');
        return;
      }
      if ((this.forceCooldowns.pull ?? 0) > 0 || this.forceEnergy < 24) return;
      this.forceEnergy -= 24;
      this.forceCooldowns.pull = 3.0;
      this.sound.playForcePush();
      for (const e of this.enemies) {
        if (!e.alive) continue;
        const toE = e.pos.clone().sub(this.playerPos);
        if (toE.length() < 28 && toE.clone().normalize().dot(forward) > 0.35) {
          e.vel.add(toE.normalize().multiplyScalar(-26)).add(new THREE.Vector3(0, 6, 0));
          e.spinTimer = 0.6;
          this.damageEnemy(e, 20, false);
        }
      }
      this.cb.onWsAction('force_pull', this.playerPos, forward, '#c084fc');
      addForceXp(this.hero, 12);
    } else if (slot === 'sense') {
      if (!has('force_sense')) {
        this.showToast('Force Sense unlocks at Force Lv 2!');
        return;
      }
      if ((this.forceCooldowns.sense ?? 0) > 0 || this.forceEnergy < 18) return;
      this.forceEnergy -= 18;
      this.forceCooldowns.sense = 5.5;
      this.forceSenseTimer = 10.0;
      this.sound.playForceChime();
      this.vfx.spawnShockwave(this.playerPos.clone().add(new THREE.Vector3(0, 0.3, 0)), '#c084fc', 26);
      this.showToast('Force Sense active: hostiles & weakspots revealed!');
      addForceXp(this.hero, 10);
    } else if (slot === 'ultimate') {
      if (this.hero.forceLevel < 6) {
        this.showToast('Alignment Ultimate unlocks at Force Lv 6!');
        return;
      }
      if ((this.forceCooldowns.ultimate ?? 0) > 0 || this.forceEnergy < 38) return;
      this.forceEnergy -= 38;
      this.forceCooldowns.ultimate = 6.5;
      this.screenShake = 0.4;
      if (this.hero.alignment >= 20) {
        this.hero.hp = Math.min(this.hero.maxHp, this.hero.hp + 85);
        this.sound.playForceChime();
        this.vfx.spawnShockwave(this.playerPos.clone().add(new THREE.Vector3(0, 0.4, 0)), '#38ef7d', 18);
        this.cb.onWsAction('force_heal', this.playerPos, forward, '#38ef7d');
        this.showToast('Force Heal Wave! +85 HP restored.');
      } else if (this.hero.alignment <= -20) {
        this.sound.playForceLightning();
        this.vfx.spawnSparks(this.playerPos.clone().add(forward.clone().multiplyScalar(6)), '#9b5cff', 38, 12);
        for (const e of this.enemies) {
          if (!e.alive) continue;
          const toE = e.pos.clone().sub(this.playerPos);
          if (toE.length() < 20 && toE.clone().normalize().dot(forward) > 0.28) {
            this.damageEnemy(e, 82, true);
          }
        }
        this.cb.onWsAction('force_lightning', this.playerPos, forward, '#9b5cff');
        this.showToast('Force Lightning unleashed!');
      } else {
        this.sound.playForcePush();
        this.vfx.spawnShockwave(this.playerPos.clone().add(new THREE.Vector3(0, 0.5, 0)), '#ffd166', 20);
        for (const e of this.enemies) {
          if (!e.alive) continue;
          if (e.pos.distanceTo(this.playerPos) < 20) {
            e.stasisTimer = 5.0;
            this.damageEnemy(e, 38, false);
          }
        }
        this.cb.onWsAction('force_stasis', this.playerPos, forward, '#ffd166');
        this.showToast('Force Stasis Wave! Nearby hostiles frozen.');
      }
    }
  }

  public markTargetedEnemy(): void {
    const helmet = this.getEquippedHelmet();
    if (!helmet?.canMarkEnemies) {
      this.showToast('Equip a Tactical Helmet or Holo-Glasses to mark enemies.');
      return;
    }
    this.raycaster.setFromCamera(new THREE.Vector2(0, 0), this.camera);
    const meshes = this.enemies.filter((e) => e.alive).map((e) => e.refs.group);
    const hits = this.raycaster.intersectObjects(meshes, true);
    let targetEnemy: EnemyRuntime | null = null;

    if (hits.length > 0 && hits[0].object.userData.entityId) {
      targetEnemy = this.enemies.find((e) => e.id === hits[0].object.userData.entityId) ?? null;
    } else {
      const forward = new THREE.Vector3();
      this.camera.getWorldDirection(forward);
      let bestDot = 0.85;
      for (const e of this.enemies) {
        if (!e.alive) continue;
        const d = e.pos.clone().add(new THREE.Vector3(0, 1.3, 0)).sub(this.camera.position);
        if (d.length() > (helmet.radarRange || 120)) continue;
        const dot = d.normalize().dot(forward);
        if (dot > bestDot) {
          bestDot = dot;
          targetEnemy = e;
        }
      }
    }

    if (!targetEnemy) {
      this.showToast('Aim at a hostile to Mark them for your squad (F).');
      return;
    }

    targetEnemy.markedUntil = performance.now() + 20000;
    targetEnemy.markedBy = this.hero.identity.name;
    this.sound.playMarkPing();
    this.progressMissions('mark', 1);
    this.cb.onWsMarkEnemy(
      targetEnemy.id,
      targetEnemy.template.name,
      targetEnemy.pos.clone().add(new THREE.Vector3(0, 2.2, 0)),
      targetEnemy.template.weakspotName
    );
    this.showToast(`Marked ${targetEnemy.template.name} — Weakspot: ${targetEnemy.template.weakspotName}!`);
  }

  public setPlanetBuilds(builds: PlacedBuild[]): void {
    this.placedBuilds = builds.filter((b) => !b.deleted);
    this.rebuildPlanetBuildMeshes();
  }

  public handleWsMessage(msg: ServerWsMessage): void {
    switch (msg.type) {
      case 'welcome': {
        this.placedBuilds = msg.builds.filter((b) => !b.deleted);
        this.rebuildPlanetBuildMeshes();
        for (const p of msg.peers) this.upsertPeer(p);
        this.cb.onRosterUpdate?.(msg.galaxyRoster);
        break;
      }
      case 'galaxy_roster':
        this.cb.onRosterUpdate?.(msg.roster);
        break;
      case 'peer_joined':
        this.upsertPeer(msg.peer);
        this.cb.onRosterUpdate?.(msg.galaxyRoster);
        this.showToast(`${msg.peer.name} entered ${PLANETS[this.hero.planetId].name}!`);
        break;
      case 'peer_left':
        this.removePeer(msg.heroId);
        this.cb.onRosterUpdate?.(msg.galaxyRoster);
        break;
      case 'peer_state':
        this.upsertPeer(msg.state);
        break;
      case 'peer_action': {
        const origin = new THREE.Vector3(msg.origin.x, msg.origin.y, msg.origin.z);
        const dir = new THREE.Vector3(msg.dir.x, msg.dir.y, msg.dir.z);
        if (msg.action === 'blaster_shot') {
          this.vfx.spawnBolt({ origin, dir, speed: 68, color: msg.color || '#ff4242', fromPlayer: true, damage: 0, life: 1.5 });
        } else if (msg.action === 'saber_throw') {
          this.vfx.spawnSaberThrow(origin, dir, msg.color || '#38bdf8', 'classic', 0);
        } else if (msg.action === 'force_push' || msg.action === 'force_heal' || msg.action === 'force_stasis') {
          this.vfx.spawnShockwave(origin, msg.color || '#58f3ff', 12);
        } else if (msg.action === 'force_lightning') {
          this.vfx.spawnSparks(origin.clone().add(dir.multiplyScalar(5)), '#a855f7', 24, 10);
        }
        break;
      }
      case 'mark_enemy': {
        const enemy = this.enemies.find((e) => e.id === msg.enemyKey);
        if (enemy) {
          enemy.markedUntil = msg.expiresAt;
          enemy.markedBy = msg.fromName;
        } else {
          this.squadMarks.set(msg.enemyKey, {
            label: msg.label,
            pos: new THREE.Vector3(msg.position.x, msg.position.y, msg.position.z),
            weakspotHint: msg.weakspotHint,
            expiresAt: msg.expiresAt,
          });
        }
        this.sound.playMarkPing();
        break;
      }
      case 'share_coords': {
        this.rescueBeacons.set(msg.fromHeroId, {
          fromName: msg.fromName,
          planetId: msg.planetId,
          pos: new THREE.Vector3(msg.position.x, msg.position.y, msg.position.z),
          note: msg.note,
          expiresAt: msg.expiresAt,
        });
        this.sound.playPhoneRing();
        this.showToast(`RESCUE PING: ${msg.fromName} on ${PLANETS[msg.planetId]?.name ?? msg.planetId} (${msg.note})`, 6.0);
        break;
      }
      case 'build_place': {
        if (msg.build.planetId === this.hero.planetId && !msg.build.shipId) {
          const idx = this.placedBuilds.findIndex((b) => b.id === msg.build.id);
          if (idx >= 0) this.placedBuilds[idx] = msg.build;
          else this.placedBuilds.push(msg.build);
          this.rebuildPlanetBuildMeshes();
        }
        break;
      }
      case 'build_remove': {
        this.placedBuilds = this.placedBuilds.filter((b) => b.id !== msg.buildId);
        const m = this.buildMeshes.get(msg.buildId);
        if (m) {
          this.scene.remove(m);
          this.buildMeshes.delete(msg.buildId);
        }
        break;
      }
      case 'peer_downed': {
        const pr = this.peers.get(msg.heroId);
        if (pr) {
          pr.state.downed = msg.downed;
          pr.refs.downedBeacon.visible = msg.downed;
        }
        if (msg.downed) this.showToast(`${msg.name} is DOWN! Run near them & press E with a Medkit to revive!`);
        break;
      }
      case 'revive_complete': {
        if (msg.targetHeroId === this.hero.id && this.downed) {
          this.completeRevive(Math.round(this.hero.maxHp * 0.65));
          this.showToast(`${msg.fromName} revived you with a Bacta Medkit!`);
        }
        break;
      }
      case 'squad_wipe': {
        this.showToast(msg.message, 5.0);
        this.returnHomeAntiStrand();
        break;
      }
      case 'chat': {
        this.cb.onChatReceived?.(msg.fromName, msg.text, msg.archetype);
        break;
      }
      case 'voice_peers':
      case 'voice_peer_joined':
      case 'voice_peer_left':
      case 'voice_call_invite':
      case 'voice_call_accept':
      case 'voice_call_decline':
      case 'voice_offer':
      case 'voice_answer':
      case 'voice_ice': {
        this.cb.onVoiceSignal?.(msg);
        break;
      }
    }
  }

  public requestPointerLock(): void {
    try {
      this.renderer.domElement.requestPointerLock?.();
    } catch {
      // Headless safe
    }
  }

  /**
   * Anti-strand Return Home: restores hero to Home Spawn, heals full,
   * resets ALL planet enemy HP & aggro, and resets active sub-mission steps.
   * ALL permanent hero progress, builds, weapons, armor, droids & ships stay intact!
   */
  public returnHomeAntiStrand(): void {
    const hs = this.hero.homeSpawn;
    const targetPlanet = PLANETS[hs.planetId] ? hs.planetId : this.hero.planetId;
    if (targetPlanet !== this.hero.planetId) {
      this.loadPlanet(targetPlanet, false);
      this.hero.planetId = targetPlanet;
    }

    const spawnPos = new THREE.Vector3(hs.x, hs.y, hs.z);
    if (hs.type === 'ship') {
      const ship = this.getActiveShip();
      if (ship && ship.parkedPlanet === targetPlanet) {
        spawnPos.set(ship.parkedPosition.x, ship.parkedPosition.y + 2.2, ship.parkedPosition.z);
      }
    }
    spawnPos.y = Math.max(spawnPos.y, getTerrainHeight(targetPlanet, spawnPos.x, spawnPos.z) + 1.1);

    this.playerPos.copy(spawnPos);
    this.playerVel.set(0, 0, 0);
    this.inShip = false;
    this.downed = false;
    this.downedTimer = 0;
    this.reviveProgress = 0;
    this.hero.hp = this.hero.maxHp;

    const resetMissions = resetMissionSubSteps(this.hero);

    for (const e of this.enemies) {
      e.hp = e.maxHp;
      e.pos.copy(e.spawnPos);
      e.vel.set(0, 0, 0);
      e.alive = true;
      e.spinTimer = 0;
      e.refs.group.visible = true;
      e.refs.group.position.copy(e.spawnPos);
      e.refs.group.rotation.set(0, e.yaw, 0);
    }

    this.sound.playForceChime();
    this.cb.onWsRespawnHome(targetPlanet, spawnPos);
    this.showToast(
      `Returned Home (${hs.type.toUpperCase()}). Enemies reset${resetMissions > 0 ? ` · ${resetMissions} sub-mission step reset` : ''} · All permanent progress kept!`,
      4.8
    );
    this.saveHeroSoon();
  }

  public getActiveWeapon(): CustomWeapon | null {
    return this.hero.weapons[this.hero.equippedWeaponIndex] ?? this.hero.weapons[0] ?? null;
  }

  public getEquippedHelmet() {
    return this.hero.helmets.find((h) => h.id === this.hero.equippedHelmetId) ?? this.hero.helmets[0] ?? null;
  }

  public getEquippedArmor() {
    return this.hero.armors?.find((a) => a.id === this.hero.equippedArmorId) ?? this.hero.armors?.[0] ?? null;
  }

  public getActiveDroid(): CustomMiniDroid | null {
    return this.hero.droids?.find((d) => d.id === this.hero.activeDroidId) ?? this.hero.droids?.[0] ?? null;
  }

  public getActiveShip(): CustomShip | null {
    return this.hero.ownedShips.find((s) => s.id === this.hero.activeShipId) ?? this.hero.ownedShips[0] ?? null;
  }

  private loadPlanet(planetId: PlanetId, clearSquad: boolean): void {
    const def = PLANETS[planetId];
    this.hero.planetId = planetId;
    this.vfx.clearAll();
    this.waypoint = null;

    if (this.planet) this.scene.remove(this.planet.root);
    this.clearEnemies();
    if (clearSquad) {
      for (const id of Array.from(this.peers.keys())) this.removePeer(id);
      this.squadMarks.clear();
    }

    this.scene.background = new THREE.Color(def.skyHorizon);
    this.scene.fog = new THREE.FogExp2(def.fogColor, def.fogDensity);
    this.hemiLight.color.set(def.skyTop).lerp(new THREE.Color('#ffffff'), 0.5);
    this.hemiLight.groundColor.set(def.groundColor);
    this.dirLight.color.set(def.sunColor);

    this.planet = generatePlanetScene(planetId);
    this.scene.add(this.planet.root);

    this.rebuildPlanetBuildMeshes();
    this.rebuildShipMesh();
    this.spawnPlanetEnemies(planetId);
    this.syncDroidPresence(true);
  }

  private rebuildPlanetBuildMeshes(): void {
    for (const m of this.buildMeshes.values()) this.scene.remove(m);
    this.buildMeshes.clear();
    for (const b of this.placedBuilds) {
      if (b.deleted || b.planetId !== this.hero.planetId || b.shipId) continue;
      const mesh = buildPlacedBuildMesh(b);
      this.scene.add(mesh);
      this.buildMeshes.set(b.id, mesh);
    }
  }

  private rebuildShipMesh(): void {
    if (this.shipMesh) {
      this.scene.remove(this.shipMesh);
      this.shipMesh = null;
    }
    const ship = this.getActiveShip();
    if (!ship) return;
    if (ship.parkedPlanet !== this.hero.planetId) {
      ship.parkedPlanet = this.hero.planetId;
      ship.parkedPosition = { x: 24, y: getTerrainHeight(this.hero.planetId, 24, 18) + 1.5, z: 18 };
    }
    const mesh = createStarshipMesh(ship);
    const groundY = getTerrainHeight(this.hero.planetId, ship.parkedPosition.x, ship.parkedPosition.z);
    this.shipPos.set(ship.parkedPosition.x, Math.max(ship.parkedPosition.y, groundY + 1.55), ship.parkedPosition.z);
    this.shipRotY = ship.parkedRotationY || -0.6;
    mesh.position.copy(this.shipPos);
    mesh.rotation.y = this.shipRotY;
    this.scene.add(mesh);
    this.shipMesh = mesh;
  }

  private rebuildPlayerAvatar(): void {
    if (this.playerAvatar) this.scene.remove(this.playerAvatar.group);
    const helm = this.getEquippedHelmet();
    const armor = this.getEquippedArmor();
    this.playerAvatar = createHumanoidMesh({
      primaryColor: armor?.primaryColor ?? this.hero.identity.primaryColor,
      secondaryColor: armor?.accentColor ?? this.hero.identity.secondaryColor,
      skinColor: this.hero.identity.skinColor,
      species: this.hero.identity.species,
      helmetStyle: helm?.style ?? null,
      helmetColor: helm?.color,
      visorColor: helm?.visorColor,
      hasJetpack: this.hero.hasJetpack,
      hasPauldrons: armor?.hasPauldrons,
      hasCape: armor?.hasCape,
      capeColor: armor?.capeColor,
    });
    this.playerAvatar.group.visible = this.thirdPerson;
    this.scene.add(this.playerAvatar.group);

    if (!this.speederMesh) {
      this.speederMesh = createSpeederMesh(armor?.accentColor ?? this.hero.identity.primaryColor);
      this.speederMesh.visible = this.onSpeeder;
      this.scene.add(this.speederMesh);
    }
  }

  private syncDroidPresence(forceRebuild = false): void {
    const activeDroid = this.getActiveDroid();
    const shouldShow = Boolean(activeDroid || this.hero.hasCompanionDroid);
    if (!shouldShow) {
      if (this.droidMesh) {
        this.scene.remove(this.droidMesh);
        this.droidMesh = null;
      }
      this.droidModelKey = '';
      return;
    }
    const droidSpec: CustomMiniDroid = activeDroid ?? {
      id: 'default_bd',
      name: 'BD-1',
      chassis: 'bd_explorer',
      role: 'medic',
      primaryColor: '#e2e8f0',
      sensorColor: this.hero.identity.primaryColor,
      damage: 10,
      healRate: 4,
      miningPower: 8,
      scanRange: 45,
      craftedAt: '',
    };
    const key = `${droidSpec.id}:${droidSpec.chassis}:${droidSpec.primaryColor}:${droidSpec.sensorColor}`;
    if (forceRebuild || key !== this.droidModelKey || !this.droidMesh) {
      if (this.droidMesh) this.scene.remove(this.droidMesh);
      this.droidMesh = createMiniDroidMesh(droidSpec);
      this.droidMesh.position.copy(this.playerPos).add(new THREE.Vector3(1.5, 1.8, 1));
      this.scene.add(this.droidMesh);
      this.droidModelKey = key;
    }
  }

  private spawnPlanetEnemies(planetId: PlanetId): void {
    const candidates = Object.values(ENEMY_TEMPLATES).filter((t) => t.planets.includes(planetId));
    if (candidates.length === 0) return;

    const planet = PLANETS[planetId];
    const total = planetId === 'mustafar' ? 12 : 10;
    for (let i = 0; i < total; i++) {
      const tpl = i === total - 1 && candidates.some((c) => c.isBoss)
        ? candidates.find((c) => c.isBoss)!
        : candidates.filter((c) => !c.isBoss)[i % Math.max(1, candidates.filter((c) => !c.isBoss).length)] ?? candidates[0];

      const angle = (i / total) * Math.PI * 2 + 0.35;
      const dist = tpl.isBoss ? 92 : 52 + (i % 4) * 32;
      let x = Math.cos(angle) * dist;
      let z = Math.sin(angle) * dist;
      // Keep patrols outside settlement safe zones
      if (planet.settlements.some((s) => Math.hypot(x - s.x, z - s.z) < 34)) {
        x += 40;
        z += 40;
      }
      const y = getTerrainHeight(planetId, x, z);
      const id = `enemy_${planetId}_${i}`;

      const refs = createHumanoidMesh({
        primaryColor: tpl.color,
        secondaryColor: '#1f2937',
        skinColor: tpl.color,
        helmetStyle: tpl.isBoss ? 'sith' : tpl.weaponKind === 'melee' ? null : 'scout',
        helmetColor: tpl.color,
        visorColor: tpl.accentColor,
        hasCape: Boolean(tpl.isBoss),
        capeColor: '#111827',
        hasPauldrons: Boolean(tpl.isBoss),
        scale: tpl.scale,
        weakspotHitbox: true,
        weakspotColor: '#ffe14d',
        isEnemy: true,
        entityId: id,
      });

      if (tpl.weaponKind === 'lightsaber') {
        const s = createLightsaberMesh('#ff1f3d', 'crossguard');
        s.rotation.x = 0.5;
        refs.weaponMount.add(s);
      } else if (tpl.weaponKind === 'blaster') {
        refs.weaponMount.add(createBlasterMesh(tpl.accentColor, false));
      }

      refs.group.position.set(x, y, z);
      this.scene.add(refs.group);

      this.enemies.push({
        id,
        template: tpl,
        hp: tpl.maxHp,
        maxHp: tpl.maxHp,
        pos: new THREE.Vector3(x, y, z),
        spawnPos: new THREE.Vector3(x, y, z),
        vel: new THREE.Vector3(),
        yaw: 0,
        fireCooldown: 1.0 + Math.random(),
        hitFlash: 0,
        stasisTimer: 0,
        spinTimer: 0,
        walkPhase: Math.random() * 6,
        markedUntil: 0,
        markedBy: '',
        refs,
        alive: true,
        respawnAt: 0,
      });
    }
  }

  private clearEnemies(): void {
    for (const e of this.enemies) this.scene.remove(e.refs.group);
    this.enemies = [];
  }

  private upsertPeer(state: PeerStateSnapshot): void {
    let pr = this.peers.get(state.heroId);
    if (!pr) {
      const refs = createHumanoidMesh({
        primaryColor: state.primaryColor,
        secondaryColor: state.secondaryColor,
        skinColor: state.skinColor,
        species: state.species,
        helmetStyle: state.helmetStyle,
        helmetColor: state.helmetColor,
        visorColor: state.visorColor,
        hasJetpack: true,
        hasCape: state.hasCape,
        capeColor: state.capeColor,
        hasPauldrons: state.hasPauldrons,
      });
      this.scene.add(refs.group);
      pr = { heroId: state.heroId, state, targetPos: new THREE.Vector3(state.x, state.y, state.z), walkPhase: 0, refs };
      this.peers.set(state.heroId, pr);
    }
    pr.state = state;
    pr.targetPos.set(state.x, state.y, state.z);
    pr.refs.downedBeacon.visible = state.downed;
    pr.refs.jetFlameL.visible = state.jetpackActive;
    pr.refs.jetFlameR.visible = state.jetpackActive;
  }

  private removePeer(heroId: string): void {
    const pr = this.peers.get(heroId);
    if (!pr) return;
    this.scene.remove(pr.refs.group);
    this.peers.delete(heroId);
  }

  private bindEvents(): void {
    const onResize = () => {
      const w = this.container.clientWidth || window.innerWidth;
      const h = this.container.clientHeight || window.innerHeight;
      this.camera.aspect = w / h;
      this.camera.updateProjectionMatrix();
      this.renderer.setSize(w, h);
    };
    window.addEventListener('resize', onResize);

    const onKeyDown = (e: KeyboardEvent) => {
      const tag = (e.target as HTMLElement | null)?.tagName;
      if (tag === 'INPUT' || tag === 'TEXTAREA' || tag === 'SELECT') return;
      if (e.code === 'Escape' && !document.querySelector('dialog[open]')) {
        e.preventDefault();
        this.cb.onOpenModal('pause');
        return;
      }
      if (document.querySelector('dialog[open]')) return;

      const code = e.code;
      const firstPress = !this.keys.has(code);
      this.keys.add(code);
      this.sound.unlock();
      this.music.unlock();

      if (firstPress) {
        if (code === 'Space' && !this.inShip && !this.downed && !this.grounded) this.tryDoubleJump();
        if (code === 'Digit1') this.selectHotbarSlot(1);
        if (code === 'Digit2') this.selectHotbarSlot(2);
        if (code === 'Digit3') this.selectHotbarSlot(3);
        if (code === 'Digit4') this.selectHotbarSlot(4);
        if (code === 'Digit5') this.selectHotbarSlot(5);
        if (code === 'Digit6') this.selectHotbarSlot(6);
        if (code === 'KeyB') this.setToolMode(this.toolMode === 'build' ? 'weapon' : 'build');
        if (code === 'KeyR') {
          if (this.toolMode === 'build') this.buildSys.rotate();
          else {
            this.blasterHeat = Math.max(0, this.blasterHeat - 38);
            this.overheated = false;
            this.showToast('Vented blaster cooling cell.');
          }
        }
        if (code === 'KeyQ') {
          if (this.toolMode === 'build') this.buildSys.cyclePiece(-1);
          else this.performDodgeDash();
        }
        if (code === 'AltLeft') {
          e.preventDefault();
          this.performDodgeDash();
        }
        if (code === 'KeyU') this.performSaberThrow();
        if (code === 'KeyE') {
          if (this.toolMode === 'build') this.buildSys.cyclePiece(1);
          else if (this.downed) this.returnHomeAntiStrand();
          else this.handleInteract();
        }
        if (code === 'KeyT') this.toggleVisor();
        if (code === 'KeyF') this.markTargetedEnemy();
        if (code === 'KeyV') this.toggleCameraView();
        if (code === 'KeyZ') this.triggerForceAbility('push');
        if (code === 'KeyX') this.triggerForceAbility('pull');
        if (code === 'KeyC') this.triggerForceAbility('sense');
        if (code === 'KeyG') this.triggerForceAbility('ultimate');
        if (code === 'KeyH') this.cb.onOpenModal('galaxy');
        if (code === 'KeyJ') this.cb.onOpenModal('ship');
        if (code === 'KeyK') this.cb.onOpenModal('craft');
        if (code === 'KeyM') this.cb.onOpenModal('missions');
        if (code === 'KeyN') this.cb.onOpenModal('map');
        if (code === 'KeyI') this.cb.onOpenModal('ai');
        if (code === 'KeyP') this.cb.onOpenModal('phone');
        if (code === 'KeyL' && this.inShip) this.exitOrLandShip();
        if (code === 'F1') {
          e.preventDefault();
          this.cb.onOpenModal('help');
        }
      }
    };
    const onKeyUp = (e: KeyboardEvent) => this.keys.delete(e.code);

    const canvas = this.renderer.domElement;
    const onMouseDown = (e: MouseEvent) => {
      if (document.querySelector('dialog[open]')) return;
      this.sound.unlock();
      this.music.unlock();
      if (e.button === 0) {
        this.mouseLeft = true;
        if (!this.pointerLocked) {
          this.draggingLook = true;
          this.lastDragX = e.clientX;
          this.lastDragY = e.clientY;
        }
        if (this.toolMode === 'build') this.tryPlaceBuild();
        else this.tryPrimaryAction();
      } else if (e.button === 1) {
        e.preventDefault();
        this.performSaberThrow();
      } else if (e.button === 2) {
        this.mouseRight = true;
        if (this.toolMode === 'build') this.tryRemoveBuild();
      }
    };
    const onMouseUp = (e: MouseEvent) => {
      if (e.button === 0) {
        this.mouseLeft = false;
        this.draggingLook = false;
      }
      if (e.button === 2) this.mouseRight = false;
    };
    const onMouseMove = (e: MouseEvent) => {
      if (document.querySelector('dialog[open]')) return;
      const sens = 0.0024;
      if (this.pointerLocked) {
        this.yaw -= e.movementX * sens;
        this.pitch = THREE.MathUtils.clamp(this.pitch - e.movementY * sens, -1.25, 1.25);
      } else if (this.draggingLook) {
        const dx = e.clientX - this.lastDragX;
        const dy = e.clientY - this.lastDragY;
        this.lastDragX = e.clientX;
        this.lastDragY = e.clientY;
        this.yaw -= dx * sens * 1.4;
        this.pitch = THREE.MathUtils.clamp(this.pitch - dy * sens * 1.4, -1.25, 1.25);
      }
    };
    const onWheel = (e: WheelEvent) => {
      if (this.toolMode === 'build') this.buildSys.cyclePiece(e.deltaY > 0 ? 1 : -1);
    };
    const onContext = (e: MouseEvent) => e.preventDefault();
    const onPlChange = () => {
      this.pointerLocked = document.pointerLockElement === canvas;
    };

    window.addEventListener('keydown', onKeyDown);
    window.addEventListener('keyup', onKeyUp);
    canvas.addEventListener('mousedown', onMouseDown);
    window.addEventListener('mouseup', onMouseUp);
    window.addEventListener('mousemove', onMouseMove);
    canvas.addEventListener('wheel', onWheel, { passive: true });
    canvas.addEventListener('contextmenu', onContext);
    document.addEventListener('pointerlockchange', onPlChange);
    canvas.addEventListener('dblclick', () => this.requestPointerLock());

    this.cleanupFns.push(() => {
      window.removeEventListener('resize', onResize);
      window.removeEventListener('keydown', onKeyDown);
      window.removeEventListener('keyup', onKeyUp);
      window.removeEventListener('mouseup', onMouseUp);
      window.removeEventListener('mousemove', onMouseMove);
      document.removeEventListener('pointerlockchange', onPlChange);
    });
  }

  private tryDoubleJump(): void {
    if (this.airJumpsUsed >= 1) return;
    const hasForceLeap = this.hero.forceAwakened && this.hero.forceLevel >= 3;
    if (hasForceLeap && this.forceEnergy >= 14) {
      this.forceEnergy -= 14;
      this.airJumpsUsed += 1;
      this.playerVel.y = 15.2;
      this.fovKick = 5.0;
      this.sound.playDoubleJump();
      this.vfx.spawnShockwave(this.playerPos.clone(), '#4be1ff', 6);
      addForceXp(this.hero, 4);
    } else if (this.hero.hasJetpack && this.jetpackFuel >= 15) {
      this.airJumpsUsed += 1;
      this.playerVel.y = 11.0;
      this.sound.playDoubleJump();
    }
  }

  private handleInteract(): void {
    if (this.inShip) {
      this.exitOrLandShip();
      return;
    }
    this.nearAction?.();
  }

  private exitOrLandShip(): void {
    const ship = this.getActiveShip();
    const groundY = getTerrainHeight(this.hero.planetId, this.shipPos.x, this.shipPos.z);
    if (this.shipPos.y > groundY + 12) {
      this.shipPos.y = groundY + 1.55;
      this.showToast(`Landed ${ship?.name ?? 'ship'} gently!`);
    }
    this.inShip = false;
    this.viewModel.root.visible = !this.thirdPerson;
    this.shipVel.set(0, 0, 0);
    if (ship) {
      ship.parkedPlanet = this.hero.planetId;
      ship.parkedPosition = { x: this.shipPos.x, y: groundY + 1.55, z: this.shipPos.z };
      ship.parkedRotationY = this.shipRotY;
      ship.updatedAt = new Date().toISOString();
      this.cb.onShipUpdate(ship);
    }
    this.playerPos.set(this.shipPos.x - 4.2, groundY + 1.1, this.shipPos.z - 2.0);
    this.sound.playUiClick();
    this.saveHeroSoon();
  }

  private tryPrimaryAction(): void {
    if (this.downed) return;
    if (this.inShip) {
      if (this.fireCooldown > 0) return;
      this.fireCooldown = 0.22;
      const forward = new THREE.Vector3(0, 0, -1).applyAxisAngle(new THREE.Vector3(0, 1, 0), this.shipRotY);
      const right = new THREE.Vector3(1, 0, 0).applyAxisAngle(new THREE.Vector3(0, 1, 0), this.shipRotY);
      const ship = this.getActiveShip();
      const dmg = ship?.stats.firepower ?? 28;
      for (const side of [-1.6, 1.6]) {
        const origin = this.shipPos.clone().add(right.clone().multiplyScalar(side)).add(forward.clone().multiplyScalar(3.5));
        this.vfx.spawnBolt({ origin, dir: forward, speed: 98, color: '#39ff9f', fromPlayer: true, damage: dmg, life: 2.2 });
      }
      this.sound.playBlaster(true);
      return;
    }

    if (this.toolMode === 'mining') {
      this.performMiningPulse();
      return;
    }
    if (this.toolMode !== 'weapon') return;

    const weapon = this.getActiveWeapon();
    if (!weapon || this.fireCooldown > 0) return;

    const forward = new THREE.Vector3();
    this.camera.getWorldDirection(forward);

    if (weapon.kind === 'lightsaber') {
      this.fireCooldown = Math.max(0.24, 1 / weapon.stats.fireRate);
      this.viewModel.triggerSwing(this.swingCombo);
      this.vfx.spawnSwingArc(this.camera.position.clone().add(new THREE.Vector3(0, -0.15, 0)), forward, weapon.accentColor, this.swingCombo);
      this.sound.playSaberSwing(this.swingCombo);
      this.swingCombo = (this.swingCombo + 1) % 3;
      this.cb.onWsAction('saber_swing', this.playerPos, forward, weapon.accentColor);

      for (const e of this.enemies) {
        if (!e.alive) continue;
        const toE = e.pos.clone().add(new THREE.Vector3(0, 1.1, 0)).sub(this.camera.position);
        if (toE.length() <= weapon.stats.range + 1.4 && toE.clone().normalize().dot(forward) > 0.25) {
          this.hitstopTimer = 0.036;
          this.screenShake = 0.16;
          this.sound.playSaberClash();
          this.vfx.spawnSparks(e.pos.clone().add(new THREE.Vector3(0, 1.2, 0)), weapon.accentColor, 22, 11);
          const isHead = this.pitch > -0.15 && toE.length() < weapon.stats.range + 0.6;
          this.damageEnemy(e, weapon.stats.damage, isHead && this.visorMode === 'tactical');
        }
      }
    } else {
      if (this.overheated) return;
      this.fireCooldown = Math.max(0.08, 1 / weapon.stats.fireRate);
      this.blasterHeat = Math.min(100, this.blasterHeat + weapon.stats.heatPerShot);
      if (this.blasterHeat >= 100) {
        this.overheated = true;
        this.showToast('Blaster overheated! Press R to vent.');
      }

      this.viewModel.triggerRecoil(weapon.accentColor);
      this.screenShake = 0.06;
      this.sound.playBlaster(weapon.stats.damage >= 35);

      const muzzle = this.camera.position.clone().add(forward.clone().multiplyScalar(1.2)).add(new THREE.Vector3(0, -0.12, 0));
      this.vfx.spawnBolt({
        origin: muzzle, dir: forward, speed: 80, color: weapon.accentColor,
        fromPlayer: true, damage: weapon.stats.damage, critMultiplier: weapon.stats.critMultiplier,
      });
      this.cb.onWsAction('blaster_shot', muzzle, forward, weapon.accentColor);

      this.raycaster.setFromCamera(new THREE.Vector2(0, 0), this.camera);
      const meshes = this.enemies.filter((e) => e.alive).map((e) => e.refs.group);
      const hits = this.raycaster.intersectObjects(meshes, true);
      if (hits.length > 0 && hits[0].distance <= weapon.stats.range) {
        const hitObj = hits[0].object;
        const enemy = this.enemies.find((e) => e.id === hitObj.userData.entityId);
        if (enemy) {
          const isWeak = Boolean(hitObj.userData.isWeakspot);
          const dmgRes = computeDamage({
            baseDamage: weapon.stats.damage,
            isWeakspot: isWeak,
            critMultiplier: weapon.stats.critMultiplier,
          });
          this.vfx.spawnSparks(hits[0].point, isWeak ? '#ffe14d' : weapon.accentColor, isWeak ? 24 : 12, 9);
          this.damageEnemy(enemy, dmgRes.damage, dmgRes.isCrit);
        }
      }
    }
  }

  private performMiningPulse(power = 12): void {
    if (!this.planet) return;
    this.raycaster.setFromCamera(new THREE.Vector2(0, 0), this.camera);
    const nodeMeshes = this.planet.resourceNodes.filter((n) => n.mesh.visible).map((n) => n.mesh);
    const hits = this.raycaster.intersectObjects(nodeMeshes, true);
    if (hits.length > 0 && hits[0].distance < 20) {
      const nodeId = hits[0].object.userData.resourceNodeId;
      const node = this.planet.resourceNodes.find((n) => n.id === nodeId);
      if (!node) return;
      node.hp -= power;
      this.vfx.spawnSparks(hits[0].point, RESOURCE_META[node.resource].color, 8, 5);
      if (node.hp <= 0) {
        node.mesh.visible = false;
        node.respawnAt = performance.now() + 40000;
        this.hero.inventory[node.resource] = (this.hero.inventory[node.resource] ?? 0) + node.amount;
        this.sound.playCraftSuccess();
        addHeroXp(this.hero, 24);
        this.progressMissions('mine', 1);
        this.showToast(`+${node.amount} ${RESOURCE_META[node.resource].name}!`);
        this.saveHeroSoon();
      }
    }
  }

  private tryPlaceBuild(): void {
    const piece = this.buildSys.getSelectedPiece();
    if (!hasResources(this.hero.inventory, piece.cost)) {
      this.showToast(`Missing materials for ${piece.name} (${this.buildSys.getCostLabel(piece.id)})`);
      return;
    }
    const worldPos = this.buildSys.ghostGroup.position.clone();
    const rawBuild: PlacedBuild = {
      id: makeId('bld'),
      ownerHeroId: this.hero.id,
      ownerName: this.hero.identity.name,
      planetId: this.hero.planetId,
      pieceId: piece.id,
      x: Number(worldPos.x.toFixed(2)),
      y: Number(worldPos.y.toFixed(2)),
      z: Number(worldPos.z.toFixed(2)),
      rotY: this.buildSys.rotationY,
      scale: 1,
      color: piece.defaultColor,
      createdAt: new Date().toISOString(),
      updatedAt: new Date().toISOString(),
    };

    this.hero.inventory = spendResources(this.hero.inventory, piece.cost);
    this.hero.stats.buildsPlaced += 1;
    addHeroXp(this.hero, 15);
    addTechXp(this.hero, 10);
    this.progressMissions('build', 1);
    this.sound.playBuildPlace();

    if (this.buildSys.currentShipTarget && piece.canPlaceOnShip) {
      const ship = this.getActiveShip();
      if (ship) {
        const localBuild = this.buildSys.toLocalShipBuild(rawBuild, this.shipPos, this.shipRotY, ship.id);
        ship.interiorBuilds.push(localBuild);
        ship.updatedAt = new Date().toISOString();
        this.rebuildShipMesh();
        this.cb.onShipUpdate(ship);
        this.showToast(`Attached ${piece.name} to ${ship.name}! It travels across planets with your ship.`);
        this.saveHeroSoon();
        return;
      }
    }

    if (piece.stationType === 'medbay') {
      this.hero.homeSpawn = {
        type: 'base', planetId: this.hero.planetId, buildId: rawBuild.id,
        x: rawBuild.x, y: rawBuild.y + 1.0, z: rawBuild.z + 2.2,
      };
      this.showToast('Bacta Medbay Pod built & set as your Home Spawn!');
    } else {
      this.showToast(`Placed ${piece.name}!`);
    }

    this.placedBuilds.push(rawBuild);
    const mesh = buildPlacedBuildMesh(rawBuild);
    this.scene.add(mesh);
    this.buildMeshes.set(rawBuild.id, mesh);
    this.cb.onBuildPlace(rawBuild);
    this.saveHeroSoon();
  }

  private tryRemoveBuild(): void {
    this.raycaster.setFromCamera(new THREE.Vector2(0, 0), this.camera);
    const hits = this.raycaster.intersectObjects(Array.from(this.buildMeshes.values()), true);
    if (hits.length === 0 || hits[0].distance > 30) return;
    const id = hits[0].object.userData.buildId;
    if (!id) return;
    const idx = this.placedBuilds.findIndex((b) => b.id === id);
    if (idx < 0) return;
    const removed = this.placedBuilds[idx];
    const def = BUILD_PIECE_MAP[removed.pieceId];
    if (def) {
      for (const [k, v] of Object.entries(def.cost) as [ResourceKey, number][]) {
        this.hero.inventory[k] = (this.hero.inventory[k] ?? 0) + v;
      }
    }
    this.placedBuilds.splice(idx, 1);
    const m = this.buildMeshes.get(id);
    if (m) {
      this.scene.remove(m);
      this.buildMeshes.delete(id);
    }
    this.cb.onBuildRemove(id, this.hero.planetId);
    this.showToast(`Dismantled ${def?.name ?? 'structure'} (100% refunded).`);
    this.saveHeroSoon();
  }

  private damageEnemy(enemy: EnemyRuntime, amount: number, isCrit: boolean): void {
    if (!enemy.alive) return;
    enemy.hp -= amount;
    enemy.hitFlash = 0.16;
    this.popups.push({
      id: makeId('dmg'),
      text: isCrit ? `CRIT ${amount}!` : `${amount}`,
      pos: enemy.pos.clone().add(new THREE.Vector3((Math.random() - 0.5) * 0.6, 2.4 * enemy.template.scale, (Math.random() - 0.5) * 0.6)),
      crit: isCrit,
      life: 0.9,
      maxLife: 0.9,
    });
    if (isCrit) {
      this.sound.playCritPing();
      this.hero.stats.weakspotCrits += 1;
    }
    if (enemy.hp <= 0) {
      enemy.alive = false;
      enemy.refs.group.visible = false;
      enemy.respawnAt = performance.now() + 28000;
      const credMult = this.hero.identity.archetype === 'mandalorian_hunter' ? 1.25 : 1.0;
      const rewardCreds = Math.round(enemy.template.rewardCredits * credMult);
      this.hero.credits += rewardCreds;
      this.hero.stats.kills += 1;
      for (const [k, v] of Object.entries(enemy.template.drops) as [ResourceKey, number][]) {
        this.hero.inventory[k] = (this.hero.inventory[k] ?? 0) + v;
      }
      const lvl = addHeroXp(this.hero, enemy.template.rewardXp);
      this.progressMissions('kill', 1);
      this.vfx.spawnSparks(enemy.pos.clone().add(new THREE.Vector3(0, 1.2, 0)), enemy.template.accentColor, 26, 11);
      this.showToast(`${enemy.template.name} defeated! +${rewardCreds} CR${isCrit ? ' (WEAKSPOT!)' : ''}${lvl.leveledUp ? ` · LEVEL ${this.hero.level}!` : ''}`);
      this.saveHeroSoon();
    }
  }

  private damagePlayer(amount: number): void {
    if (this.downed || this.inShip) return;
    const helm = this.getEquippedHelmet();
    const armor = this.getEquippedArmor();
    const res = computeDamage({
      baseDamage: amount,
      isWeakspot: false,
      critMultiplier: 1,
      armorBonus: (helm?.armorBonus ?? 0) + (armor?.armorBonus ?? 0),
    });
    this.hero.hp = Math.max(0, this.hero.hp - res.damage);
    this.screenShake = 0.18;
    if (this.hero.hp <= 0) {
      this.downed = true;
      this.downedTimer = 0;
      this.reviveProgress = 0;
      this.cb.onWsDowned(true);
      this.showToast('YOU ARE DOWN! Wait for teammate/Droid revive, share coords [P], or press E to Return Home.', 6.0);
    }
  }

  private completeRevive(newHp: number): void {
    this.downed = false;
    this.downedTimer = 0;
    this.reviveProgress = 0;
    this.hero.hp = Math.max(25, Math.min(this.hero.maxHp, newHp));
    this.cb.onWsDowned(false);
    this.sound.playForceChime();
    this.saveHeroSoon();
  }

  public progressMissions(type: string, delta: number): void {
    for (const active of [...this.hero.activeMissions]) {
      const def = OPTIONAL_MISSIONS.find((m) => m.id === active.missionId);
      if (!def || def.goalType !== type) continue;
      active.progress += delta;
      active.subStep += 1;
      if (active.progress >= active.target) {
        this.hero.activeMissions = this.hero.activeMissions.filter((m) => m.missionId !== active.missionId);
        this.hero.completedMissionIds.push(active.missionId);
        this.hero.credits += def.rewardCredits;
        addHeroXp(this.hero, def.rewardXp);
        if (def.rewardForceXp) addForceXp(this.hero, def.rewardForceXp);
        if (def.rewardTechXp) addTechXp(this.hero, def.rewardTechXp);
        if (def.unlockLoreId && !this.hero.unlockedLoreIds.includes(def.unlockLoreId)) {
          this.hero.unlockedLoreIds.push(def.unlockLoreId);
        }
        if (def.rewardResources) {
          for (const [k, v] of Object.entries(def.rewardResources) as [ResourceKey, number][]) {
            this.hero.inventory[k] = (this.hero.inventory[k] ?? 0) + v;
          }
        }
        this.sound.playForceChime();
        this.showToast(`Lore Mission Complete: "${def.title}" (+${def.rewardCredits} CR!)`, 5.0);
        this.saveHeroSoon();
      }
    }
  }

  private saveHeroSoon(): void {
    this.hero.position = {
      x: Number(this.playerPos.x.toFixed(2)),
      y: Number(this.playerPos.y.toFixed(2)),
      z: Number(this.playerPos.z.toFixed(2)),
    };
    this.hero.rotationY = Number(this.yaw.toFixed(3));
    this.hero.revision += 1;
    this.hero.updatedAt = new Date().toISOString();
    this.cb.onSaveHero(this.hero);
  }

  private loop = (now: number): void => {
    if (!this.running) return;
    this.rafId = requestAnimationFrame(this.loop);

    let dt = (now - this.lastTime) / 1000;
    this.lastTime = now;
    dt = Math.min(dt, 0.05);

    this.fpsFrames += 1;
    this.fpsAccum += dt;
    if (this.fpsAccum >= 0.5) {
      this.currentFps = Math.round(this.fpsFrames / this.fpsAccum);
      this.fpsFrames = 0;
      this.fpsAccum = 0;
    }

    if (this.hitstopTimer > 0) {
      this.hitstopTimer -= dt;
      this.renderer.render(this.scene, this.camera);
      return;
    }

    this.updateTimers(dt, now);
    this.updatePlayer(dt);
    this.updateEnemies(dt, now);
    this.updateProjectiles(dt);
    this.updateSaberThrows(dt);
    this.updateDroidAndDrone(dt, now);
    this.updateBuildGhost();
    this.updateAnimations(dt, now);
    this.hyperspace.update(dt, this.camera);
    this.vfx.update(dt);
    this.updatePeers(dt);
    this.updateProximityPrompt();
    this.updateAdaptiveMusic();

    this.renderer.render(this.scene, this.camera);

    this.hudTick += dt;
    if (this.hudTick >= 0.06) {
      this.hudTick = 0;
      this.emitHud();
    }
    this.netTick += dt;
    if (this.netTick >= 0.065) {
      this.netTick = 0;
      this.emitNetState();
    }
    this.saveTick += dt;
    if (this.saveTick >= 10) {
      this.saveTick = 0;
      this.saveHeroSoon();
    }
  };

  private updateAdaptiveMusic(): void {
    const nearHostile = this.enemies.some((e) => e.alive && e.pos.distanceTo(this.playerPos) < 36);
    const nearForce = this.planet?.stations.some((s) => s.type === 'force_mat' && s.position.distanceTo(this.playerPos) < 10);
    if (nearHostile && !this.isInsideSafeSettlement()) this.music.setMood('combat');
    else if (nearForce || this.trainingDroneActive) this.music.setMood('force');
    else this.music.setMood('explore');
  }

  private isInsideSafeSettlement(): boolean {
    const p = PLANETS[this.hero.planetId];
    return p.settlements.some((s) => Math.hypot(this.playerPos.x - s.x, this.playerPos.z - s.z) < 22);
  }

  private updateTimers(dt: number, now: number): void {
    this.fireCooldown = Math.max(0, this.fireCooldown - dt);
    this.dashCooldown = Math.max(0, this.dashCooldown - dt);
    this.saberThrowCooldown = Math.max(0, this.saberThrowCooldown - dt);
    this.toastTimer = Math.max(0, this.toastTimer - dt);
    if (this.toastTimer <= 0) this.toastMsg = null;
    this.forceSenseTimer = Math.max(0, this.forceSenseTimer - dt);
    this.droidReviveCooldown = Math.max(0, this.droidReviveCooldown - dt);
    this.fovKick = THREE.MathUtils.lerp(this.fovKick, 0, Math.min(1, dt * 8));
    this.screenShake = THREE.MathUtils.lerp(this.screenShake, 0, Math.min(1, dt * 12));

    for (const k of Object.keys(this.forceCooldowns)) {
      this.forceCooldowns[k] = Math.max(0, this.forceCooldowns[k] - dt);
    }

    for (let i = this.popups.length - 1; i >= 0; i--) {
      this.popups[i].life -= dt;
      this.popups[i].pos.y += dt * 1.9;
      if (this.popups[i].life <= 0) this.popups.splice(i, 1);
    }

    this.forceEnergy = Math.min(this.maxForceEnergy, this.forceEnergy + dt * 12);
    this.blasterHeat = Math.max(0, this.blasterHeat - dt * (this.overheated ? 28 : 22));
    if (this.overheated && this.blasterHeat <= 20) this.overheated = false;

    if (this.planet) {
      for (const n of this.planet.resourceNodes) {
        if (!n.mesh.visible && n.respawnAt > 0 && now > n.respawnAt) {
          n.mesh.visible = true;
          n.hp = n.maxHp;
        }
      }
    }

    if (this.mouseLeft && !document.querySelector('dialog[open]')) {
      if (this.toolMode === 'mining') {
        this.viewModel.setMiningBeam(true);
        if (this.fireCooldown <= 0) {
          this.fireCooldown = 0.2;
          this.performMiningPulse();
        }
      } else if (this.toolMode === 'weapon') {
        const w = this.getActiveWeapon();
        if (w?.kind === 'blaster' && this.fireCooldown <= 0) this.tryPrimaryAction();
      }
    } else {
      this.viewModel.setMiningBeam(false);
    }
  }

  private updatePlayer(dt: number): void {
    const planetDef = PLANETS[this.hero.planetId];
    const gravity = planetDef.gravity;
    const bound = planetDef.worldRadius - 15;

    if (this.inShip) {
      const ship = this.getActiveShip();
      const baseSpeed = ship?.stats.speed ?? 46;
      const boost = this.keys.has('ShiftLeft') || this.keys.has('ShiftRight') ? 1.85 : 1.0;
      const fwd = new THREE.Vector3(0, 0, -1).applyAxisAngle(new THREE.Vector3(0, 1, 0), this.shipRotY);
      const right = new THREE.Vector3(1, 0, 0).applyAxisAngle(new THREE.Vector3(0, 1, 0), this.shipRotY);

      if (this.keys.has('KeyA')) this.shipRotY += dt * 1.5;
      if (this.keys.has('KeyD')) this.shipRotY -= dt * 1.5;
      const targetVel = new THREE.Vector3();
      if (this.keys.has('KeyW')) targetVel.add(fwd.multiplyScalar(baseSpeed * boost));
      if (this.keys.has('KeyS')) targetVel.add(fwd.multiplyScalar(-baseSpeed * 0.45));
      if (this.keys.has('Space')) targetVel.y += 26;
      if (this.keys.has('ControlLeft')) targetVel.y -= 20;
      if (this.keys.has('KeyQ')) targetVel.add(right.multiplyScalar(-22));

      this.shipVel.lerp(targetVel, Math.min(1, dt * 3.8));
      this.shipPos.addScaledVector(this.shipVel, dt);
      const minY = getTerrainHeight(this.hero.planetId, this.shipPos.x, this.shipPos.z) + 2.5;
      if (this.shipPos.y < minY) this.shipPos.y = minY;
      this.shipPos.x = THREE.MathUtils.clamp(this.shipPos.x, -bound, bound);
      this.shipPos.z = THREE.MathUtils.clamp(this.shipPos.z, -bound, bound);

      if (this.shipMesh) {
        this.shipMesh.position.copy(this.shipPos);
        this.shipMesh.rotation.y = this.shipRotY;
      }
      const camOffset = new THREE.Vector3(0, 6.2, 16.5).applyAxisAngle(new THREE.Vector3(0, 1, 0), this.shipRotY);
      this.camera.position.lerp(this.shipPos.clone().add(camOffset), Math.min(1, dt * 7));
      this.camera.lookAt(this.shipPos.clone().add(new THREE.Vector3(0, 1.5, 0)));
      this.sound.setSaberHum(false);
      this.sound.setJetpack(false);
      return;
    }

    if (this.downed) {
      this.downedTimer += dt;
      const droid = this.getActiveDroid();
      if ((this.hero.hasCompanionDroid || droid) && this.droidReviveCooldown <= 0) {
        const rate = droid?.role === 'medic' ? 0.45 : 0.28;
        this.reviveProgress = Math.min(1, this.reviveProgress + dt * rate);
        if (this.reviveProgress >= 1) {
          this.droidReviveCooldown = 60;
          this.completeRevive(Math.round(this.hero.maxHp * 0.6));
          this.showToast(`${droid?.name ?? 'Companion Droid'} revived you with a Bacta surge!`);
        }
      }
      this.sound.setSaberHum(false);
      this.sound.setJetpack(false);
    } else {
      const forward = new THREE.Vector3(-Math.sin(this.yaw), 0, -Math.cos(this.yaw));
      const right = new THREE.Vector3(Math.cos(this.yaw), 0, -Math.sin(this.yaw));
      const move = new THREE.Vector3();
      if (this.keys.has('KeyW')) move.add(forward);
      if (this.keys.has('KeyS')) move.sub(forward);
      if (this.keys.has('KeyD')) move.add(right);
      if (this.keys.has('KeyA')) move.sub(right);
      if (move.lengthSq() > 0) move.normalize();

      const sprint = this.keys.has('ShiftLeft') || this.keys.has('ShiftRight');
      const archSpeed = this.hero.identity.archetype === 'corellian_smuggler' ? 1.15 : 1.0;
      const armorSpeed = 1 + (this.getEquippedArmor()?.speedBonus ?? 0);
      const moveSpeed = (this.onSpeeder ? 28 : sprint ? 15.2 : 9.6) * archSpeed * armorSpeed;

      this.playerVel.x = THREE.MathUtils.lerp(this.playerVel.x, move.x * moveSpeed, Math.min(1, dt * 10));
      this.playerVel.z = THREE.MathUtils.lerp(this.playerVel.z, move.z * moveSpeed, Math.min(1, dt * 10));

      const holdingSpace = this.keys.has('Space');
      let jetActive = false;
      if (this.grounded && holdingSpace) {
        this.playerVel.y = this.onSpeeder ? 9.8 : 10.8;
        this.grounded = false;
        this.airJumpsUsed = 0;
      } else if (!this.grounded && holdingSpace && this.hero.hasJetpack && this.jetpackFuel > 0 && this.playerVel.y < 10.5) {
        this.playerVel.y = Math.min(10.8, this.playerVel.y + (gravity + 16) * dt);
        this.jetpackFuel = Math.max(0, this.jetpackFuel - dt * 32);
        jetActive = true;
      }
      if (this.grounded) this.jetpackFuel = Math.min(100, this.jetpackFuel + dt * 32);
      this.sound.setJetpack(jetActive);
      if (this.playerAvatar) {
        this.playerAvatar.jetFlameL.visible = jetActive;
        this.playerAvatar.jetFlameR.visible = jetActive;
      }

      this.playerVel.y -= gravity * dt;
      this.playerPos.addScaledVector(this.playerVel, dt);
      this.playerPos.x = THREE.MathUtils.clamp(this.playerPos.x, -bound, bound);
      this.playerPos.z = THREE.MathUtils.clamp(this.playerPos.z, -bound, bound);

      const groundY = getTerrainHeight(this.hero.planetId, this.playerPos.x, this.playerPos.z);
      const rideOffset = this.onSpeeder ? 0.65 : 0;
      if (this.playerPos.y <= groundY + rideOffset) {
        this.playerPos.y = groundY + rideOffset;
        this.playerVel.y = 0;
        this.grounded = true;
        this.airJumpsUsed = 0;
      }
    }

    // Shield generator passive heal
    for (const b of this.placedBuilds) {
      if (b.pieceId === 'shield_generator' && Math.hypot(b.x - this.playerPos.x, b.z - this.playerPos.z) < 8) {
        this.hero.hp = Math.min(this.hero.maxHp, this.hero.hp + dt * 5);
      }
    }

    const horizSpeed = Math.hypot(this.playerVel.x, this.playerVel.z);
    const eyeY = this.downed ? 0.55 : this.onSpeeder ? 2.1 : 1.72;
    const activeW = this.getActiveWeapon();
    const isSaber = this.toolMode === 'weapon' && activeW?.kind === 'lightsaber';
    this.sound.setSaberHum(isSaber && !this.downed, horizSpeed / 20);
    this.viewModel.syncWeapon(activeW, this.toolMode);
    this.viewModel.update(dt, horizSpeed, isSaber && this.mouseRight, !isSaber && this.mouseRight);

    if (this.playerAvatar) {
      this.playerAvatar.group.position.copy(this.playerPos);
      this.playerAvatar.group.rotation.y = this.yaw;
      this.playerAvatar.group.visible = this.thirdPerson;
      this.playerWalkPhase += dt * horizSpeed * 0.9;
      const swing = horizSpeed > 0.6 ? Math.sin(this.playerWalkPhase) * 0.6 : 0;
      this.playerAvatar.legL.rotation.x = swing;
      this.playerAvatar.legR.rotation.x = -swing;
      this.playerAvatar.armL.rotation.x = -swing * 0.7;
      this.playerAvatar.armR.rotation.x = swing * 0.5;
    }
    if (this.speederMesh) {
      this.speederMesh.visible = this.onSpeeder;
      this.speederMesh.position.copy(this.playerPos).add(new THREE.Vector3(0, -0.55, 0));
      this.speederMesh.rotation.y = this.yaw;
    }

    // Dynamic FOV kick & hit camera shake
    const targetFov = 72 + this.fovKick + (this.onSpeeder ? 8 : 0);
    if (Math.abs(this.camera.fov - targetFov) > 0.1) {
      this.camera.fov = THREE.MathUtils.lerp(this.camera.fov, targetFov, Math.min(1, dt * 10));
      this.camera.updateProjectionMatrix();
    }
    const shakeX = (Math.random() - 0.5) * this.screenShake;
    const shakeY = (Math.random() - 0.5) * this.screenShake;

    if (this.thirdPerson) {
      const back = new THREE.Vector3(Math.sin(this.yaw) * 5.8, 2.7 - this.pitch * 2.2, Math.cos(this.yaw) * 5.8);
      this.camera.position.copy(this.playerPos).add(back);
      this.camera.lookAt(this.playerPos.x + shakeX, this.playerPos.y + 1.5 + shakeY, this.playerPos.z);
    } else {
      this.camera.position.set(this.playerPos.x + shakeX, this.playerPos.y + eyeY + shakeY, this.playerPos.z);
      const qYaw = new THREE.Quaternion().setFromAxisAngle(new THREE.Vector3(0, 1, 0), this.yaw);
      const qPitch = new THREE.Quaternion().setFromAxisAngle(new THREE.Vector3(1, 0, 0), this.pitch);
      this.camera.quaternion.copy(qYaw).multiply(qPitch);
    }
  }

  private updateEnemies(dt: number, now: number): void {
    const helm = this.getEquippedHelmet();
    const showWeakspot = Boolean((this.visorMode === 'tactical' && helm?.canHighlightWeakspots) || this.forceSenseTimer > 0);
    const inSafe = this.isInsideSafeSettlement();
    const modalOpen = Boolean(document.querySelector('dialog[open]'));

    for (const e of this.enemies) {
      if (!e.alive) {
        if (e.respawnAt > 0 && now > e.respawnAt) {
          e.alive = true;
          e.hp = e.maxHp;
          e.pos.copy(e.spawnPos);
          e.refs.group.visible = true;
        }
        continue;
      }

      e.refs.weakspotRing.visible = showWeakspot;
      if (showWeakspot) e.refs.weakspotRing.lookAt(this.camera.position);

      if (e.stasisTimer > 0) {
        e.stasisTimer -= dt;
        continue;
      }

      e.vel.y -= 20 * dt;
      e.pos.addScaledVector(e.vel, dt);
      e.vel.x *= Math.pow(0.08, dt);
      e.vel.z *= Math.pow(0.08, dt);
      const gy = getTerrainHeight(this.hero.planetId, e.pos.x, e.pos.z);
      if (e.pos.y < gy) {
        e.pos.y = gy;
        e.vel.y = 0;
      }

      if (e.spinTimer > 0) {
        e.spinTimer -= dt;
        e.refs.group.rotation.x = Math.sin(e.spinTimer * 12) * 0.65;
      } else {
        e.refs.group.rotation.x = 0;
      }

      const toPlayer = this.playerPos.clone().sub(e.pos);
      const dist = toPlayer.length();
      const aggroRange = e.template.isBoss ? 72 : 44;

      if (!this.downed && !this.inShip && !modalOpen && !inSafe && dist < aggroRange) {
        const dir = toPlayer.clone().setY(0).normalize();
        e.yaw = Math.atan2(-dir.x, -dir.z);
        if (dist > (e.template.weaponKind === 'blaster' ? 15 : 2.6)) {
          e.pos.addScaledVector(dir, e.template.speed * dt * 0.72);
          e.walkPhase += dt * 7;
          e.refs.legL.rotation.x = Math.sin(e.walkPhase) * 0.55;
          e.refs.legR.rotation.x = -Math.sin(e.walkPhase) * 0.55;
        }
        e.fireCooldown -= dt;
        if (e.fireCooldown <= 0 && dist <= e.template.attackRange) {
          e.fireCooldown = 1 / e.template.fireRate;
          if (e.template.weaponKind === 'blaster') {
            const origin = e.pos.clone().add(new THREE.Vector3(0, 1.35, 0));
            const aim = this.playerPos.clone().add(new THREE.Vector3(0, 1.2, 0)).sub(origin).normalize();
            this.vfx.spawnBolt({ origin, dir: aim, speed: 38, color: e.template.accentColor, fromPlayer: false, damage: e.template.damage, ownerEnemyId: e.id });
          } else {
            this.damagePlayer(e.template.damage);
            this.vfx.spawnSparks(this.playerPos.clone().add(new THREE.Vector3(0, 1.2, 0)), '#ff3b3b', 10, 6);
          }
        }
      } else {
        const patrolX = e.spawnPos.x + Math.sin(now * 0.0007 + e.spawnPos.z) * 5;
        e.pos.x = THREE.MathUtils.lerp(e.pos.x, patrolX, dt * 0.7);
      }

      e.refs.group.position.copy(e.pos);
      e.refs.group.rotation.y = e.yaw;
    }
  }

  private updateProjectiles(dt: number): void {
    const activeW = this.getActiveWeapon();
    const blocking = this.toolMode === 'weapon' && activeW?.kind === 'lightsaber' && this.mouseRight && !this.downed;

    for (let i = this.vfx.projectiles.length - 1; i >= 0; i--) {
      const p = this.vfx.projectiles[i];
      p.life -= dt;
      if (p.life <= 0) {
        this.vfx.removeProjectile(i);
        continue;
      }
      p.pos.addScaledVector(p.vel, dt);
      p.mesh.position.copy(p.pos);

      if (!p.fromPlayer) {
        const distToPlayer = p.pos.distanceTo(this.playerPos.clone().add(new THREE.Vector3(0, 1.3, 0)));
        if (blocking && distToPlayer < 2.8) {
          const fwd = new THREE.Vector3();
          this.camera.getWorldDirection(fwd);
          p.vel.copy(fwd.multiplyScalar(70));
          p.fromPlayer = true;
          p.deflected = true;
          p.damage = Math.max(p.damage * 1.8, 36);
          p.color = activeW?.accentColor ?? '#38bdf8';
          (p.mesh.material as THREE.MeshBasicMaterial).color.set(p.color);
          this.sound.playSaberClash();
          this.screenShake = 0.08;
          this.vfx.spawnSparks(p.pos, p.color, 18, 9);
          this.hero.stats.boltsDeflected += 1;
          if (p.isTrainingBolt) {
            const res = addForceXp(this.hero, 28);
            this.progressMissions('force_train', 1);
            this.showToast(res.unlockedDoubleJump ? 'DEFLECTED! FORCE LEAP (Double Jump) UNLOCKED!' : 'Perfect Training Deflect! +28 Force XP!');
          } else {
            addForceXp(this.hero, 12);
          }
          continue;
        }
        if (distToPlayer < 1.15 && !this.inShip) {
          if (!p.isTrainingBolt) this.damagePlayer(p.damage);
          else this.showToast('Stun bolt grazed you! Hold RMB with Lightsaber to deflect.');
          this.vfx.spawnSparks(p.pos, p.color, 10, 5);
          this.vfx.removeProjectile(i);
          continue;
        }
      } else if (p.damage > 0) {
        for (const e of this.enemies) {
          if (!e.alive) continue;
          if (p.pos.distanceTo(e.pos.clone().add(new THREE.Vector3(0, 1.2, 0))) < 1.35 * e.template.scale) {
            this.damageEnemy(e, p.damage, Boolean(p.deflected));
            this.vfx.spawnSparks(p.pos, p.color, 14, 7);
            this.vfx.removeProjectile(i);
            break;
          }
        }
      }
    }
  }

  private updateSaberThrows(dt: number): void {
    for (let i = this.vfx.saberThrows.length - 1; i >= 0; i--) {
      const st = this.vfx.saberThrows[i];
      st.mesh.rotation.z += dt * 26;
      const step = 34 * dt;
      if (st.phase === 'out') {
        st.pos.addScaledVector(st.dir, step);
        st.distTraveled += step;
        if (st.distTraveled >= 22) {
          st.phase = 'return';
          st.hitIds.clear();
        }
      } else {
        const back = this.playerPos.clone().add(new THREE.Vector3(0, 1.3, 0)).sub(st.pos);
        if (back.length() < 1.8) {
          this.vfx.removeSaberThrow(i);
          continue;
        }
        st.pos.addScaledVector(back.normalize(), step * 1.15);
      }
      st.mesh.position.copy(st.pos);

      if (st.damage > 0) {
        for (const e of this.enemies) {
          if (!e.alive || st.hitIds.has(e.id)) continue;
          if (st.pos.distanceTo(e.pos.clone().add(new THREE.Vector3(0, 1.2, 0))) < 1.9) {
            st.hitIds.add(e.id);
            this.sound.playSaberClash();
            this.vfx.spawnSparks(st.pos, st.color, 18, 9);
            this.damageEnemy(e, st.damage, false);
          }
        }
      }
    }
  }

  private updateDroidAndDrone(dt: number, now: number): void {
    const droid = this.getActiveDroid();
    if (this.droidMesh) {
      const target = this.playerPos.clone().add(new THREE.Vector3(Math.cos(this.yaw) * 1.8, 2.0 + Math.sin(now * 0.004) * 0.25, -Math.sin(this.yaw) * 1.8));
      this.droidMesh.position.lerp(target, Math.min(1, dt * 4.5));
      this.droidMesh.rotation.y += dt * 1.3;

      this.droidActionCooldown -= dt;
      if (this.droidActionCooldown <= 0 && droid && !this.downed && !this.inShip) {
        if (droid.role === 'medic' && this.hero.hp < this.hero.maxHp) {
          this.droidActionCooldown = 3.0;
          this.hero.hp = Math.min(this.hero.maxHp, this.hero.hp + droid.healRate);
          this.vfx.spawnSparks(this.playerPos.clone().add(new THREE.Vector3(0, 1.4, 0)), '#52ff9c', 6, 3);
        } else if (droid.role === 'combat') {
          const targetEnemy = this.enemies.find((e) => e.alive && e.pos.distanceTo(this.playerPos) < 28);
          if (targetEnemy && !this.isInsideSafeSettlement()) {
            this.droidActionCooldown = 1.6;
            const aim = targetEnemy.pos.clone().add(new THREE.Vector3(0, 1.2, 0)).sub(this.droidMesh.position).normalize();
            this.vfx.spawnBolt({ origin: this.droidMesh.position.clone(), dir: aim, speed: 58, color: droid.sensorColor, fromPlayer: true, damage: droid.damage });
          }
        } else if (droid.role === 'miner' && this.planet) {
          const node = this.planet.resourceNodes.find((n) => n.mesh.visible && n.position.distanceTo(this.playerPos) < 16);
          if (node) {
            this.droidActionCooldown = 2.4;
            node.hp -= droid.miningPower * 2;
            this.vfx.spawnSparks(node.position, RESOURCE_META[node.resource].color, 6, 4);
            if (node.hp <= 0) {
              node.mesh.visible = false;
              node.respawnAt = now + 40000;
              this.hero.inventory[node.resource] = (this.hero.inventory[node.resource] ?? 0) + node.amount;
              this.showToast(`${droid.name} harvested +${node.amount} ${RESOURCE_META[node.resource].short}!`);
            }
          }
        }
      }
    }

    if (this.trainingDroneActive && this.trainingDroneMesh) {
      this.trainingDroneAngle += dt * 1.15;
      const target = new THREE.Vector3(
        this.playerPos.x + Math.cos(this.trainingDroneAngle) * 7.2,
        this.playerPos.y + 2.3 + Math.sin(this.trainingDroneAngle * 2.1) * 0.5,
        this.playerPos.z + Math.sin(this.trainingDroneAngle) * 7.2
      );
      this.trainingDroneMesh.position.lerp(target, Math.min(1, dt * 6));
      this.trainingDroneMesh.lookAt(this.playerPos.clone().add(new THREE.Vector3(0, 1.3, 0)));
      this.trainingDroneCooldown -= dt;
      if (this.trainingDroneCooldown <= 0 && !this.downed) {
        this.trainingDroneCooldown = 2.0;
        const aim = this.playerPos.clone().add(new THREE.Vector3(0, 1.35, 0)).sub(this.trainingDroneMesh.position).normalize();
        this.vfx.spawnBolt({ origin: this.trainingDroneMesh.position.clone(), dir: aim, speed: 19, color: '#ff9d2e', fromPlayer: false, damage: 0, isTrainingBolt: true });
        this.sound.playBlaster(false);
      }
    }
  }

  private updateBuildGhost(): void {
    if (!this.buildSys.enabled || this.inShip) return;
    const fwd = new THREE.Vector3();
    this.camera.getWorldDirection(fwd);
    const raw = this.camera.position.clone().add(fwd.multiplyScalar(7.5));
    const groundY = getTerrainHeight(this.hero.planetId, raw.x, raw.z);
    const piece = this.buildSys.getSelectedPiece();

    let snappedToShip = false;
    const distToShip = this.shipMesh ? Math.hypot(raw.x - this.shipPos.x, raw.z - this.shipPos.z) : 999;
    if (distToShip < 6.5 && piece.canPlaceOnShip) {
      raw.y = this.shipPos.y + 1.05;
      snappedToShip = true;
    } else {
      raw.y = Math.max(groundY, raw.y);
      if (Math.abs(raw.y - groundY) < 2.8) raw.y = groundY;
    }
    const snapped = this.buildSys.computeSnappedPosition(raw, snappedToShip ? 0.5 : 1.0);
    this.buildSys.updateGhostTransform(snapped, hasResources(this.hero.inventory, piece.cost), snappedToShip);
  }

  private updateAnimations(dt: number, now: number): void {
    if (this.planet) {
      for (const ship of this.planet.ambientShips) {
        ship.angle += ship.speed * dt;
        const x = Math.cos(ship.angle) * ship.radius;
        const z = Math.sin(ship.angle) * ship.radius;
        ship.mesh.position.set(x, ship.height, z);
        ship.mesh.lookAt(Math.cos(ship.angle + 0.08 * Math.sign(ship.speed)) * ship.radius, ship.height, Math.sin(ship.angle + 0.08 * Math.sign(ship.speed)) * ship.radius);
      }
      for (const npc of this.planet.npcs) {
        const w = Math.sin(now * 0.001 + npc.wanderPhase) * 1.1;
        npc.mesh.position.x = npc.homePosition.x + w;
        npc.refs.legL.rotation.x = Math.sin(now * 0.003 + npc.wanderPhase) * 0.12;
        npc.refs.legR.rotation.x = -Math.sin(now * 0.003 + npc.wanderPhase) * 0.12;
      }
      if (this.planet.weatherPoints) {
        this.planet.weatherPoints.position.x = this.playerPos.x;
        this.planet.weatherPoints.position.z = this.playerPos.z;
        this.planet.weatherPoints.rotation.y += dt * 0.035;
      }
    }

    const spinObjs: THREE.Object3D[] = [];
    this.scene.traverse((o) => {
      if (o.userData.spin) spinObjs.push(o);
    });
    for (const o of spinObjs) o.rotation.y += dt * 1.4;
  }

  private updatePeers(dt: number): void {
    for (const pr of this.peers.values()) {
      const moved = pr.refs.group.position.distanceTo(pr.targetPos);
      pr.refs.group.position.lerp(pr.targetPos, Math.min(1, dt * 12));
      pr.refs.group.rotation.y = pr.state.yaw;
      if (moved > 0.08) {
        pr.walkPhase += dt * 9;
        pr.refs.legL.rotation.x = Math.sin(pr.walkPhase) * 0.55;
        pr.refs.legR.rotation.x = -Math.sin(pr.walkPhase) * 0.55;
      }
    }
  }

  private updateProximityPrompt(): void {
    this.nearPrompt = null;
    this.nearAction = null;
    if (this.inShip) {
      this.nearPrompt = 'L: Land & Exit Ship · H: Hyperspace Jump · J: Ship Designer';
      return;
    }

    for (const pr of this.peers.values()) {
      if (pr.state.downed && pr.refs.group.position.distanceTo(this.playerPos) < 4.5) {
        this.nearPrompt = `Press E: Revive ${pr.state.name} (uses 1 Bacta Medkit)`;
        this.nearAction = () => {
          if ((this.hero.inventory.medkit ?? 0) <= 0) {
            this.showToast('You need a Bacta Medkit to revive a teammate!');
            return;
          }
          this.hero.inventory.medkit -= 1;
          this.hero.stats.revives += 1;
          this.cb.onWsReviveStart(pr.heroId);
          this.cb.onWsReviveComplete(pr.heroId);
          this.sound.playForceChime();
          addHeroXp(this.hero, 65);
          this.showToast(`Revived ${pr.state.name}! +65 XP`);
          this.saveHeroSoon();
        };
        return;
      }
    }

    if (this.shipMesh && this.playerPos.distanceTo(this.shipPos) < 7.5) {
      const ship = this.getActiveShip();
      this.nearPrompt = `Press E: Board & Pilot ${ship?.name ?? 'Starship'} · J: Customize · B: Build on Deck`;
      this.nearAction = () => {
        this.inShip = true;
        this.onSpeeder = false;
        this.viewModel.root.visible = false;
        this.shipVel.set(0, 0, 0);
        this.sound.playUiClick();
        this.showToast('Ship Systems Online! WASD fly · Space up · H Hyperspace · L Land.');
      };
      return;
    }

    if (this.planet) {
      for (const s of this.planet.stations) {
        if (this.playerPos.distanceTo(s.position) < 4.0) {
          this.activeStationTier = s.tier;
          if (s.type === 'crafting') {
            this.nearPrompt = `Press E: Weapon Forge Machine (${s.settlementName} T${s.tier})`;
            this.nearAction = () => this.cb.onOpenModal('craft');
          } else if (s.type === 'armor_forge') {
            this.nearPrompt = `Press E: Armorsmith Forge (${s.settlementName} T${s.tier}${s.tier === 3 ? ' ★MASTER' : ''})`;
            this.nearAction = () => this.cb.onOpenModal('armor');
          } else if (s.type === 'droid_fab') {
            this.nearPrompt = `Press E: Mini-Droid Fabricator (${s.settlementName} T${s.tier})`;
            this.nearAction = () => this.cb.onOpenModal('droid');
          } else if (s.type === 'shipyard') {
            this.nearPrompt = `Press E: Modular Shipyard Console [J]`;
            this.nearAction = () => this.cb.onOpenModal('ship');
          } else if (s.type === 'force_mat') {
            this.nearPrompt = `Press E: Force Meditation & Training`;
            this.nearAction = () => this.cb.onOpenModal('force');
          } else if (s.type === 'medbay') {
            this.nearPrompt = `Press E: Bacta Medbay (Heal & Set Home Spawn)`;
            this.nearAction = () => {
              this.hero.hp = this.hero.maxHp;
              this.hero.homeSpawn = {
                type: 'outpost', planetId: this.hero.planetId,
                x: s.position.x - 1.5, y: s.position.y + 0.8, z: s.position.z + 2.5,
              };
              this.sound.playForceChime();
              this.showToast(`Healed 100% & Home Spawn set to ${s.settlementName}!`);
              this.saveHeroSoon();
            };
          }
          return;
        }
      }

      for (const n of this.planet.npcs) {
        if (this.playerPos.distanceTo(n.position) < 4.4) {
          this.activeStationTier = n.tier;
          this.nearPrompt = `Press E: Speak to ${n.name} (${n.title} · T${n.tier})`;
          this.nearAction = () => this.cb.onOpenModal('npc', n);
          return;
        }
      }
    }
  }

  private projectPoint(worldPos: THREE.Vector3): { x: number; y: number; visible: boolean } {
    const v = worldPos.clone().project(this.camera);
    const w = this.container.clientWidth || window.innerWidth;
    const h = this.container.clientHeight || window.innerHeight;
    return { x: (v.x * 0.5 + 0.5) * w, y: (-v.y * 0.5 + 0.5) * h, visible: v.z > -1 && v.z < 1 };
  }

  private emitHud(): void {
    const markers: ProjectedMarker[] = [];
    const helm = this.getEquippedHelmet();
    const droid = this.getActiveDroid();
    const now = performance.now();
    const radarRange = (this.forceSenseTimer > 0 ? 180 : helm?.radarRange ?? 100) + (droid?.role === 'slicer' ? 40 : 0);

    for (const e of this.enemies) {
      if (!e.alive) continue;
      const dist = e.pos.distanceTo(this.playerPos);
      const marked = e.markedUntil > now;
      if (!marked && this.visorMode === 'normal' && this.forceSenseTimer <= 0 && dist > 42) continue;
      if (dist > radarRange && !marked) continue;
      const p = this.projectPoint(e.pos.clone().add(new THREE.Vector3(0, 2.35 * e.template.scale, 0)));
      if (!p.visible) continue;
      const wp = this.projectPoint(e.pos.clone().add(new THREE.Vector3(0, 1.8 * e.template.scale, 0)));
      markers.push({
        id: e.id, label: e.template.name, kind: marked ? 'marked' : 'enemy',
        x: p.x, y: p.y, dist: Math.round(dist), hpRatio: Math.max(0, e.hp / e.maxHp),
        weakspot: (this.visorMode === 'tactical' && helm?.canHighlightWeakspots) || marked
          ? { x: wp.x, y: wp.y, name: e.template.weakspotName }
          : undefined,
        sub: marked ? `MARKED · ${e.template.weakspotName}` : undefined,
      });
    }

    for (const pr of this.peers.values()) {
      const dist = pr.refs.group.position.distanceTo(this.playerPos);
      const p = this.projectPoint(pr.refs.group.position.clone().add(new THREE.Vector3(0, 2.4, 0)));
      if (!p.visible) continue;
      markers.push({
        id: pr.heroId, label: pr.state.downed ? `${pr.state.name} [DOWN!]` : pr.state.name,
        kind: pr.state.downed ? 'downed' : 'peer', x: p.x, y: p.y, dist: Math.round(dist),
        hpRatio: pr.state.hp / Math.max(1, pr.state.maxHp),
      });
    }

    for (const [id, rb] of this.rescueBeacons) {
      if (rb.expiresAt < Date.now()) {
        this.rescueBeacons.delete(id);
        continue;
      }
      if (rb.planetId !== this.hero.planetId) continue;
      const dist = rb.pos.distanceTo(this.playerPos);
      const p = this.projectPoint(rb.pos.clone().add(new THREE.Vector3(0, 4, 0)));
      if (p.visible) {
        markers.push({ id: `rescue_${id}`, label: `SOS: ${rb.fromName}`, kind: 'rescue', x: p.x, y: p.y, dist: Math.round(dist), sub: rb.note });
      }
    }

    if (this.waypoint) {
      const wy = getTerrainHeight(this.hero.planetId, this.waypoint.x, this.waypoint.z) + 5;
      const wPos = new THREE.Vector3(this.waypoint.x, wy, this.waypoint.z);
      const p = this.projectPoint(wPos);
      if (p.visible) {
        markers.push({ id: 'nav_wp', label: this.waypoint.label, kind: 'waypoint', x: p.x, y: p.y, dist: Math.round(wPos.distanceTo(this.playerPos)) });
      }
    }

    if (this.shipMesh && !this.inShip) {
      const dist = this.shipPos.distanceTo(this.playerPos);
      if (dist < 220) {
        const p = this.projectPoint(this.shipPos.clone().add(new THREE.Vector3(0, 3.8, 0)));
        if (p.visible) markers.push({ id: 'player_ship', label: this.getActiveShip()?.name ?? 'Starship', kind: 'ship', x: p.x, y: p.y, dist: Math.round(dist) });
      }
    }

    const damagePopups: DamagePopup[] = [];
    for (const d of this.popups) {
      const p = this.projectPoint(d.pos);
      if (p.visible) {
        damagePopups.push({ id: d.id, text: d.text, x: p.x, y: p.y, crit: d.crit, alpha: d.life / d.maxLife });
      }
    }

    const planet = PLANETS[this.hero.planetId];
    const activeWeapon = this.getActiveWeapon();
    const piece = this.buildSys.getSelectedPiece();

    this.cb.onHudUpdate({
      hero: this.hero,
      planetName: planet.name,
      outpostName: planet.outpostName,
      toolMode: this.toolMode,
      activeWeapon,
      forceEnergy: this.forceEnergy,
      maxForceEnergy: this.maxForceEnergy,
      forceCooldowns: { ...this.forceCooldowns },
      jetpackFuel: this.jetpackFuel,
      blasterHeat: this.blasterHeat,
      overheated: this.overheated,
      visorMode: this.visorMode,
      hasWeakspotVisor: Boolean(helm?.canHighlightWeakspots),
      canMarkEnemies: Boolean(helm?.canMarkEnemies),
      thirdPerson: this.thirdPerson,
      inShip: this.inShip,
      onSpeeder: this.onSpeeder,
      buildEnabled: this.buildSys.enabled,
      buildPieceName: piece.name,
      buildCost: this.buildSys.getCostLabel(piece.id),
      buildOnShip: this.buildSys.currentShipTarget,
      downed: this.downed,
      downedTimer: this.downedTimer,
      reviveProgress: this.reviveProgress,
      nearPrompt: this.nearPrompt,
      fpsLocked: this.pointerLocked,
      fps: this.currentFps,
      markers,
      damagePopups,
      minimap: {
        playerX: this.inShip ? this.shipPos.x : this.playerPos.x,
        playerZ: this.inShip ? this.shipPos.z : this.playerPos.z,
        playerYaw: this.inShip ? this.shipRotY : this.yaw,
        worldRadius: planet.worldRadius,
        hasMinimap: Boolean(helm?.hasMinimap ?? true),
        groundColor: planet.groundColor,
        accentColor: planet.accentColor,
        settlements: planet.settlements.map((s) => ({ name: s.name, x: s.x, z: s.z, tier: s.tier, specialty: s.specialty })),
        shipPos: this.shipMesh ? { x: this.shipPos.x, z: this.shipPos.z } : null,
        enemies: this.enemies
          .filter((e) => e.alive && (e.markedUntil > now || this.visorMode !== 'normal' || e.pos.distanceTo(this.playerPos) < 95))
          .map((e) => ({ x: e.pos.x, z: e.pos.z, marked: e.markedUntil > now })),
        peers: Array.from(this.peers.values()).map((pr) => ({ x: pr.state.x, z: pr.state.z, name: pr.state.name, downed: pr.state.downed })),
        rescueBeacons: Array.from(this.rescueBeacons.values())
          .filter((rb) => rb.planetId === this.hero.planetId)
          .map((rb) => ({ x: rb.pos.x, z: rb.pos.z, name: rb.fromName, note: rb.note })),
        waypoint: this.waypoint,
      },
      speed: Math.round(this.inShip ? this.shipVel.length() : Math.hypot(this.playerVel.x, this.playerVel.z)),
      trainingDroneActive: this.trainingDroneActive,
      forceSenseActive: this.forceSenseTimer > 0,
      toast: this.toastMsg,
      hasDoubleJump: this.hero.forceAwakened && this.hero.forceLevel >= 3,
      activeStationTier: this.activeStationTier,
    });
  }

  private emitNetState(): void {
    const helm = this.getEquippedHelmet();
    const armor = this.getEquippedArmor();
    const w = this.getActiveWeapon();
    this.cb.onWsState({
      heroId: this.hero.id,
      name: this.hero.identity.name,
      archetype: this.hero.identity.archetype,
      species: this.hero.identity.species,
      primaryColor: armor?.primaryColor ?? this.hero.identity.primaryColor,
      secondaryColor: armor?.accentColor ?? this.hero.identity.secondaryColor,
      skinColor: this.hero.identity.skinColor,
      helmetStyle: helm?.style ?? null,
      helmetColor: helm?.color ?? this.hero.identity.primaryColor,
      visorColor: helm?.visorColor ?? '#38bdf8',
      hasCape: armor?.hasCape,
      capeColor: armor?.capeColor,
      hasPauldrons: armor?.hasPauldrons,
      planetId: this.hero.planetId,
      x: this.inShip ? this.shipPos.x : this.playerPos.x,
      y: this.inShip ? this.shipPos.y : this.playerPos.y,
      z: this.inShip ? this.shipPos.z : this.playerPos.z,
      yaw: this.inShip ? this.shipRotY : this.yaw,
      pitch: this.pitch,
      hp: this.hero.hp,
      maxHp: this.hero.maxHp,
      downed: this.downed,
      weaponKind: this.toolMode === 'weapon' && w ? w.kind : 'tool',
      weaponColor: w?.accentColor ?? '#38bdf8',
      saberStyle: w?.saberStyle,
      saberActive: this.toolMode === 'weapon' && w?.kind === 'lightsaber',
      blocking: this.mouseRight && w?.kind === 'lightsaber',
      jetpackActive: !this.grounded && this.keys.has('Space') && this.hero.hasJetpack,
      inShip: this.inShip,
      shipName: this.inShip ? this.getActiveShip()?.name : undefined,
    });
  }

  public dispose(): void {
    this.running = false;
    cancelAnimationFrame(this.rafId);
    for (const fn of this.cleanupFns) fn();
    this.sound.dispose();
    this.music.dispose();
    this.renderer.dispose();
  }
}
