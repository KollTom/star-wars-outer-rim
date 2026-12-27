import { PLANETS, type HeroProfile, type PlanetId } from '@starfront/shared';
import { GameWorld } from './engine/GameWorld';
import { CloudSyncClient } from './net/CloudSyncClient';
import { MultiplayerClient } from './net/MultiplayerClient';
import { VoiceChatClient } from './net/VoiceChatClient';
import { LocalStore } from './storage/LocalStore';
import { CinematicUI } from './ui/CinematicUI';
import { CraftingUI, type FabricatorTab } from './ui/CraftingUI';
import { HoloAiUI } from './ui/HoloAiUI';
import { HoloPhoneUI } from './ui/HoloPhoneUI';
import { HudUI } from './ui/HudUI';
import { LaunchAndHeroUI } from './ui/LaunchAndHeroUI';
import { MapUI } from './ui/MapUI';
import { NpcAndForceUI } from './ui/NpcAndForceUI';
import { PauseMenuUI } from './ui/PauseMenuUI';
import { ShipAndGalaxyUI } from './ui/ShipAndGalaxyUI';

const store = new LocalStore();
const sync = new CloudSyncClient(store);

const canvasContainer = document.getElementById('canvas-container')!;
const hudLayer = document.getElementById('hud-layer')!;
const launchLayer = document.getElementById('launch-layer')!;
const cinematicLayer = document.getElementById('cinematic-layer')!;

const cinematicUI = new CinematicUI(cinematicLayer);
const craftingUI = new CraftingUI(document.getElementById('modal-craft') as HTMLDialogElement);
const shipGalaxyUI = new ShipAndGalaxyUI(
  document.getElementById('modal-ship') as HTMLDialogElement,
  document.getElementById('modal-galaxy') as HTMLDialogElement
);
const npcForceUI = new NpcAndForceUI(
  document.getElementById('modal-npc') as HTMLDialogElement,
  document.getElementById('modal-force') as HTMLDialogElement,
  document.getElementById('modal-missions') as HTMLDialogElement,
  document.getElementById('modal-help') as HTMLDialogElement
);
const mapUI = new MapUI(document.getElementById('modal-map') as HTMLDialogElement);
const holoAiUI = new HoloAiUI(document.getElementById('modal-ai') as HTMLDialogElement);

let world: GameWorld | null = null;
let netLabel = 'Offline';
let lastMinimapData: import('./engine/GameWorld').MinimapData | null = null;
const seenIntroHeroIds = new Set<string>();

const mp = new MultiplayerClient(
  (msg) => {
    world?.handleWsMessage(msg);
  },
  (_connected, label) => {
    netLabel = label;
    hud.setNetworkStatus(netLabel, sync.status === 'synced' ? 'Synced' : sync.status === 'syncing' ? 'Syncing' : 'Local');
  }
);

const voice = new VoiceChatClient(mp, () => {
  phoneUI.refresh();
  if (voice.incomingCall) {
    world?.sound.playPhoneRing();
    hud.setIncomingCall(voice.incomingCall.fromName);
  } else {
    hud.setIncomingCall(null);
  }
});

const phoneUI = new HoloPhoneUI(document.getElementById('modal-phone') as HTMLDialogElement, voice, {
  onShareCoords: (note) => {
    if (!world) return;
    const pos = world.getPlayerPosition();
    mp.send({ type: 'share_coords', planetId: world.hero.planetId, position: pos, note });
    world.showToast('SOS Rescue Coordinates broadcast to all online friends!');
  },
});

const pauseUI = new PauseMenuUI(document.getElementById('modal-pause') as HTMLDialogElement, {
  onReturnHome: () => world?.returnHomeAntiStrand(),
  onSyncNow: () => void manualSync(),
  onReplayCrawl: () => {
    if (world) playIntroCrawl(world.hero, () => {});
  },
  onBackToHangar: () => backToHangar(),
  onQualityChange: (q) => world?.setQuality(q),
  onMusicVolume: (v) => world?.music.setVolume(v),
  onSfxVolume: (v) => world?.sound.setVolume(v),
});

async function manualSync(): Promise<void> {
  if (!world) return;
  store.upsertHero(world.hero, true);
  const res = await sync.syncHero(world.hero);
  if (res) {
    world.applyHeroUpdate(res.hero, true);
    world.setPlanetBuilds(res.planetBuilds);
    world.showToast(res.syncNote || 'Synced to cloud VPS!');
  } else {
    world.showToast(sync.lastNote || 'Saved locally (offline mode).');
  }
  hud.setNetworkStatus(netLabel, sync.status === 'synced' ? 'Synced' : 'Local');
}

function backToHangar(): void {
  if (world) {
    store.upsertHero(world.hero, true);
    void sync.syncHero(world.hero);
    world.dispose();
    world = null;
  }
  voice.leaveChannel();
  mp.disconnect();
  hud.hide();
  launchUI.show();
}

const hud = new HudUI(hudLayer, mapUI, {
  onOpenModal: (modal) => openModal(modal),
  onSyncNow: () => void manualSync(),
  onBackToHangar: () => backToHangar(),
  onSendChat: (text) => {
    if (mp.connected) mp.send({ type: 'chat', text });
    else if (world) hud.pushChat(world.hero.identity.name, text, world.hero.identity.archetype);
  },
  onToggleMute: () => {
    if (!world) return false;
    const next = !world.sound.isMuted();
    world.sound.setMuted(next);
    world.music.setMuted(next);
    return next;
  },
  onSelectSlot: (slot) => world?.selectHotbarSlot(slot),
  onRespawnHome: () => world?.returnHomeAntiStrand(),
  onAcceptCall: () => void voice.acceptCall(),
  onDeclineCall: () => voice.declineCall(),
});

function openModal(
  modal: 'craft' | 'armor' | 'droid' | 'ship' | 'galaxy' | 'npc' | 'force' | 'missions' | 'map' | 'ai' | 'phone' | 'pause' | 'help',
  context?: import('./engine/PlanetGenerator').NpcEntity
): void {
  if (!world) return;
  document.exitPointerLock?.();

  if (modal === 'craft' || modal === 'armor' || modal === 'droid') {
    const initialTab: FabricatorTab = modal === 'armor' ? 'armor' : modal === 'droid' ? 'droid' : 'blaster';
    craftingUI.open(
      structuredClone(world.hero),
      (updated, msg, goalType) => {
        world?.applyHeroUpdate(updated, false);
        if (goalType) world?.progressMissions(goalType, 1);
        world?.showToast(msg);
        world?.sound.playCraftSuccess();
      },
      { initialTab, stationTier: world.getActiveStationTier() }
    );
  } else if (modal === 'ship') {
    shipGalaxyUI.openShipDesigner(structuredClone(world.hero), (updated, msg) => {
      world?.applyHeroUpdate(updated, true);
      world?.showToast(msg);
      const ship = world?.getActiveShip();
      if (ship) mp.send({ type: 'ship_update', ship });
    });
  } else if (modal === 'galaxy') {
    shipGalaxyUI.openGalaxyMap(world.hero, (targetPlanet: PlanetId) => {
      world?.engageHyperspace(targetPlanet);
    });
  } else if (modal === 'force') {
    npcForceUI.openForceSanctuary(
      world.hero,
      world.isTrainingDroneActive(),
      (alignDelta, xp) => world?.completeMeditationSession(alignDelta, xp),
      () => world?.toggleTrainingDrone()
    );
  } else if (modal === 'npc' && context) {
    npcForceUI.openNpc(
      context,
      structuredClone(world.hero),
      (updated, msg) => {
        world?.applyHeroUpdate(updated, false);
        world?.showToast(msg);
      },
      (tab) => openModal(tab)
    );
  } else if (modal === 'missions') {
    npcForceUI.openMissions(structuredClone(world.hero), (updated, msg) => {
      world?.applyHeroUpdate(updated, false);
      world?.showToast(msg);
    });
  } else if (modal === 'map' && lastMinimapData) {
    mapUI.openFullMap(world.hero.planetId, lastMinimapData, (x, z, label) => {
      world?.setWaypoint(x, z, label);
    });
  } else if (modal === 'ai') {
    holoAiUI.open(world.hero);
  } else if (modal === 'phone') {
    phoneUI.open(world.hero.id);
  } else if (modal === 'pause') {
    pauseUI.open({
      quality: world.quality,
      musicVol: world.music.getVolume(),
      sfxVol: world.sound.getVolume(),
      homeType: world.hero.homeSpawn.type,
    });
  } else if (modal === 'help') {
    npcForceUI.openHelp();
  }
}

function playIntroCrawl(hero: HeroProfile, onDone: () => void): void {
  const planet = PLANETS[hero.planetId] ?? PLANETS.tatooine;
  world?.music.unlock();
  world?.music.setMood('crawl');
  cinematicUI.showCrawl({
    episode: 'OUTER RIM SANDBOX',
    title: 'STAR WARS: OUTER RIM',
    paragraphs: [
      `Turmoil engulfs the galaxy. Across eight iconic worlds from TATOOINE to MANDALORE, independent pilots, Jedi survivors, slicers, and armored hunters carve their own destiny far beyond Imperial law.`,
      hero.identity.originStory || `Now ${hero.identity.name} steps onto ${planet.name}, ship fueled and fate unwritten.`,
      `Forge custom lightsabers, blasters, Beskar armor, and mini-droids. Build bases on any world — or right onto your starship deck — and chart your own path across the stars....`,
    ],
    onDone: () => {
      world?.music.setMood('explore');
      cinematicUI.showPlanetArrival(planet.name, planet.sector, planet.tagline);
      onDone();
    },
  });
}

async function enterGame(hero: HeroProfile, mode: 'online' | 'offline'): Promise<void> {
  if (world) {
    world.dispose();
    world = null;
  }

  let startHero = hero;
  let builds = store.getPlanetBuilds(hero.planetId);

  if (mode === 'online' && store.state.token) {
    const syncRes = await sync.syncHero(hero);
    if (syncRes) {
      startHero = syncRes.hero;
      builds = syncRes.planetBuilds;
    } else {
      builds = await sync.fetchPlanetBuilds(hero.planetId).catch(() => builds);
    }
  }

  hud.show();
  hud.setNetworkStatus(mode === 'online' ? 'Connecting...' : 'Offline', sync.status === 'synced' ? 'Synced' : 'Local');

  // Rejoining always places the player safely at their Home Spawn (anti-strand rule!)
  world = new GameWorld(
    canvasContainer,
    startHero,
    builds,
    {
      onSaveHero: (h) => store.upsertHero(h, true),
      onBuildPlace: (b) => {
        store.recordBuildPlace(b, !mp.connected);
        mp.send({ type: 'build_place', build: b });
      },
      onBuildRemove: (buildId, planetId) => {
        store.recordBuildRemove(buildId, planetId, !mp.connected);
        mp.send({ type: 'build_remove', buildId, planetId });
      },
      onShipUpdate: (ship) => mp.send({ type: 'ship_update', ship }),
      onWsAction: (action, origin, dir, color) => {
        mp.send({ type: 'action', action, origin: { x: origin.x, y: origin.y, z: origin.z }, dir: { x: dir.x, y: dir.y, z: dir.z }, color });
      },
      onWsState: (state) => {
        if (mp.connected) mp.send({ type: 'state', state });
      },
      onWsMarkEnemy: (enemyKey, label, pos, weakspotHint) => {
        mp.send({ type: 'mark_enemy', enemyKey, label, position: { x: pos.x, y: pos.y, z: pos.z }, weakspotHint });
      },
      onWsDowned: (downed) => mp.send({ type: 'downed', downed }),
      onWsReviveStart: (targetHeroId) => mp.send({ type: 'revive_start', targetHeroId }),
      onWsReviveComplete: (targetHeroId) => mp.send({ type: 'revive_complete', targetHeroId }),
      onWsChangePlanet: (planetId) => {
        mp.send({ type: 'change_planet', planetId });
        if (!mp.connected) world?.setPlanetBuilds(store.getPlanetBuilds(planetId));
      },
      onWsRespawnHome: (planetId, pos) => {
        mp.send({ type: 'respawn_home', planetId, position: { x: pos.x, y: pos.y, z: pos.z } });
      },
      onOpenModal: (modal, ctx) => openModal(modal, ctx),
      onHudUpdate: (snap) => {
        lastMinimapData = snap.minimap;
        hud.update(snap);
      },
      onChatReceived: (from, text, archetype) => hud.pushChat(from, text, archetype),
      onRosterUpdate: (roster) => phoneUI.setRoster(roster, startHero.id),
      onPlanetArrival: (pid) => {
        const p = PLANETS[pid];
        cinematicUI.showPlanetArrival(p.name, p.sector, p.tagline);
      },
      onVoiceSignal: (msg) => void voice.handleSignal(msg),
    },
    { spawnAtHome: true }
  );

  if (mode === 'online' && store.state.token) {
    mp.connect(sync.wsUrl, {
      type: 'join',
      token: store.state.token,
      heroId: startHero.id,
      planetId: startHero.planetId,
    });
  } else {
    netLabel = 'Offline';
    hud.setNetworkStatus('Offline', 'Local');
  }

  // Play cinematic Star Wars opening crawl the first time a Hero enters this session!
  if (!seenIntroHeroIds.has(startHero.id)) {
    seenIntroHeroIds.add(startHero.id);
    playIntroCrawl(startHero, () => {
      world?.showToast(`Welcome to ${PLANETS[startHero.planetId].name}, ${startHero.identity.name}! Press F1 for controls.`, 4.2);
    });
  } else {
    const p = PLANETS[startHero.planetId];
    cinematicUI.showPlanetArrival(p.name, p.sector, p.tagline);
  }
}

hud.hide();
const launchUI = new LaunchAndHeroUI(launchLayer, store, sync, {
  onEnterGame: (hero, mode) => {
    void enterGame(hero, mode);
  },
});
