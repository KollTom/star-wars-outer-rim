import type { HeroProfile, PlacedBuild, PlanetId } from '@starfront/shared';

export interface SavedSessionState {
  serverUrl: string;
  token: string | null;
  accountId: string | null;
  username: string | null;
  serverName: string | null;
  lastSyncAt: string | null;
  heroes: HeroProfile[];
  offlineDirtyHeroIds: string[];
  planetBuilds: Record<string, PlacedBuild[]>;
  dirtyBuilds: PlacedBuild[];
}

const STORAGE_KEY = 'starfront_outer_rim_save_v1';

declare global {
  interface Window {
    starfrontDesktop?: {
      platform: string;
      readSave: () => SavedSessionState | null;
      writeSave: (data: SavedSessionState) => void;
    };
  }
}

export function createDefaultSaveState(): SavedSessionState {
  return {
    serverUrl: 'http://localhost:3001',
    token: null,
    accountId: null,
    username: null,
    serverName: null,
    lastSyncAt: null,
    heroes: [],
    offlineDirtyHeroIds: [],
    planetBuilds: {},
    dirtyBuilds: [],
  };
}

export class LocalStore {
  public state: SavedSessionState;

  constructor() {
    this.state = this.load();
  }

  private load(): SavedSessionState {
    try {
      if (window.starfrontDesktop) {
        const loaded = window.starfrontDesktop.readSave();
        if (loaded) return { ...createDefaultSaveState(), ...loaded };
      }
      const raw = localStorage.getItem(STORAGE_KEY);
      if (raw) {
        return { ...createDefaultSaveState(), ...(JSON.parse(raw) as Partial<SavedSessionState>) };
      }
    } catch {
      // Fallback to fresh save
    }
    return createDefaultSaveState();
  }

  public save(): void {
    try {
      if (window.starfrontDesktop) {
        window.starfrontDesktop.writeSave(this.state);
      }
      localStorage.setItem(STORAGE_KEY, JSON.stringify(this.state));
    } catch {
      // Storage quota ignore
    }
  }

  public upsertHero(hero: HeroProfile, markDirty = true): void {
    const idx = this.state.heroes.findIndex((h) => h.id === hero.id);
    if (idx >= 0) this.state.heroes[idx] = structuredClone(hero);
    else this.state.heroes.push(structuredClone(hero));

    if (markDirty && !this.state.offlineDirtyHeroIds.includes(hero.id)) {
      this.state.offlineDirtyHeroIds.push(hero.id);
    }
    this.save();
  }

  public removeHero(heroId: string): void {
    this.state.heroes = this.state.heroes.filter((h) => h.id !== heroId);
    this.state.offlineDirtyHeroIds = this.state.offlineDirtyHeroIds.filter((id) => id !== heroId);
    this.save();
  }

  public getPlanetBuilds(planetId: PlanetId): PlacedBuild[] {
    return (this.state.planetBuilds[planetId] ?? []).filter((b) => !b.deleted);
  }

  public setPlanetBuilds(planetId: PlanetId, builds: PlacedBuild[]): void {
    this.state.planetBuilds[planetId] = builds.filter((b) => !b.deleted);
    this.save();
  }

  public recordBuildPlace(build: PlacedBuild, markDirty = true): void {
    const list = this.state.planetBuilds[build.planetId] ?? [];
    const idx = list.findIndex((b) => b.id === build.id);
    if (idx >= 0) list[idx] = build;
    else list.push(build);
    this.state.planetBuilds[build.planetId] = list;

    if (markDirty) {
      this.state.dirtyBuilds = this.state.dirtyBuilds.filter((b) => b.id !== build.id);
      this.state.dirtyBuilds.push(build);
    }
    this.save();
  }

  public recordBuildRemove(buildId: string, planetId: PlanetId, markDirty = true): void {
    const list = this.state.planetBuilds[planetId] ?? [];
    const existing = list.find((b) => b.id === buildId);
    this.state.planetBuilds[planetId] = list.filter((b) => b.id !== buildId);

    if (markDirty && existing) {
      const tombstone: PlacedBuild = {
        ...existing,
        deleted: true,
        updatedAt: new Date().toISOString(),
      };
      this.state.dirtyBuilds = this.state.dirtyBuilds.filter((b) => b.id !== buildId);
      this.state.dirtyBuilds.push(tombstone);
    }
    this.save();
  }

  public clearDirtyForHero(heroId: string): void {
    this.state.offlineDirtyHeroIds = this.state.offlineDirtyHeroIds.filter((id) => id !== heroId);
    this.state.dirtyBuilds = [];
    this.save();
  }
}
