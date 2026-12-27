import type {
  AuthResponse,
  HeroArchetype,
  HeroProfile,
  HeroSpecies,
  PlacedBuild,
  PlanetId,
  ServerHealthResponse,
  SyncResponse,
} from '@starfront/shared';
import type { LocalStore } from '../storage/LocalStore';

export type SyncStatus = 'synced' | 'offline' | 'syncing' | 'error';

export function normalizeServerUrl(raw: string): string {
  let clean = raw.trim().replace(/\/+$/, '');
  if (!clean) return 'http://localhost:3001';
  if (!/^https?:\/\//i.test(clean)) {
    clean = `http://${clean}`;
  }
  return clean;
}

export class CloudSyncClient {
  public status: SyncStatus = 'offline';
  public lastNote = 'Offline (saved locally)';
  private store: LocalStore;

  constructor(store: LocalStore) {
    this.store = store;
  }

  public get baseUrl(): string {
    return normalizeServerUrl(this.store.state.serverUrl);
  }

  public get wsUrl(): string {
    return this.baseUrl.replace(/^http/i, 'ws') + '/ws';
  }

  public setServerUrl(url: string): void {
    this.store.state.serverUrl = normalizeServerUrl(url);
    this.store.save();
  }

  private headers(): HeadersInit {
    const h: Record<string, string> = { 'Content-Type': 'application/json' };
    if (this.store.state.token) {
      h['Authorization'] = `Bearer ${this.store.state.token}`;
    }
    return h;
  }

  public async ping(): Promise<ServerHealthResponse> {
    const ctrl = new AbortController();
    const timeout = setTimeout(() => ctrl.abort(), 4500);
    try {
      const res = await fetch(`${this.baseUrl}/api/health`, { signal: ctrl.signal });
      if (!res.ok) throw new Error(`HTTP ${res.status}`);
      const data = (await res.json()) as ServerHealthResponse;
      this.store.state.serverName = data.serverName;
      this.store.save();
      return data;
    } finally {
      clearTimeout(timeout);
    }
  }

  public async register(username: string, password: string): Promise<AuthResponse> {
    const res = await fetch(`${this.baseUrl}/api/auth/register`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ username, password }),
    });
    const data = await res.json();
    if (!res.ok) throw new Error(data.error || `Register failed (${res.status})`);
    this.store.state.token = data.token;
    this.store.state.accountId = data.accountId;
    this.store.state.username = data.username;
    this.store.state.serverName = data.serverName;
    this.store.save();
    return data as AuthResponse;
  }

  public async login(username: string, password: string): Promise<AuthResponse> {
    const res = await fetch(`${this.baseUrl}/api/auth/login`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ username, password }),
    });
    const data = await res.json();
    if (!res.ok) throw new Error(data.error || `Login failed (${res.status})`);
    this.store.state.token = data.token;
    this.store.state.accountId = data.accountId;
    this.store.state.username = data.username;
    this.store.state.serverName = data.serverName;
    this.store.save();
    return data as AuthResponse;
  }

  public logout(): void {
    this.store.state.token = null;
    this.store.state.accountId = null;
    this.store.state.username = null;
    this.store.save();
    this.status = 'offline';
    this.lastNote = 'Signed out — offline local mode';
  }

  public async fetchHeroes(): Promise<HeroProfile[]> {
    const res = await fetch(`${this.baseUrl}/api/heroes`, { headers: this.headers() });
    const data = await res.json();
    if (!res.ok) throw new Error(data.error || `HTTP ${res.status}`);
    const remote = data.heroes as HeroProfile[];
    // Merge remote heroes into local store without deleting offline-only heroes
    const mergedMap = new Map<string, HeroProfile>();
    for (const local of this.store.state.heroes) mergedMap.set(local.id, local);
    for (const rh of remote) {
      const local = mergedMap.get(rh.id);
      if (!local || !this.store.state.offlineDirtyHeroIds.includes(rh.id)) {
        mergedMap.set(rh.id, rh);
      }
    }
    this.store.state.heroes = Array.from(mergedMap.values());
    this.store.save();
    return this.store.state.heroes;
  }

  public async createHero(payload: {
    name: string;
    archetype: HeroArchetype;
    species: HeroSpecies;
    primaryColor: string;
    secondaryColor: string;
    skinColor: string;
    saberCrystalColor?: string;
  }): Promise<HeroProfile> {
    const res = await fetch(`${this.baseUrl}/api/heroes`, {
      method: 'POST',
      headers: this.headers(),
      body: JSON.stringify(payload),
    });
    const data = await res.json();
    if (!res.ok) throw new Error(data.error || `HTTP ${res.status}`);
    const hero = data.hero as HeroProfile;
    this.store.upsertHero(hero, false);
    return hero;
  }

  public async deleteHero(heroId: string): Promise<void> {
    if (this.store.state.token) {
      const res = await fetch(`${this.baseUrl}/api/heroes/${heroId}`, {
        method: 'DELETE',
        headers: this.headers(),
      });
      if (!res.ok && res.status !== 404) {
        const d = await res.json().catch(() => ({}));
        throw new Error(d.error || 'Could not delete hero from server.');
      }
    }
    this.store.removeHero(heroId);
  }

  public async fetchPlanetBuilds(planetId: PlanetId): Promise<PlacedBuild[]> {
    const res = await fetch(`${this.baseUrl}/api/planets/${planetId}/builds`);
    if (!res.ok) throw new Error('Could not fetch planet builds');
    const data = await res.json();
    const builds = (data.builds ?? []) as PlacedBuild[];
    this.store.setPlanetBuilds(planetId, builds);
    return builds;
  }

  public async syncHero(hero: HeroProfile): Promise<SyncResponse | null> {
    if (!this.store.state.token) {
      this.status = 'offline';
      this.lastNote = 'Offline (saved locally)';
      return null;
    }

    this.status = 'syncing';
    try {
      const res = await fetch(`${this.baseUrl}/api/sync`, {
        method: 'POST',
        headers: this.headers(),
        body: JSON.stringify({
          hero,
          dirtyBuilds: this.store.state.dirtyBuilds,
          lastSyncAt: this.store.state.lastSyncAt,
        }),
      });
      const data = await res.json();
      if (!res.ok) {
        this.status = 'error';
        this.lastNote = data.error || `Sync failed (${res.status})`;
        return null;
      }
      const syncResp = data as SyncResponse;
      this.store.upsertHero(syncResp.hero, false);
      this.store.setPlanetBuilds(syncResp.hero.planetId, syncResp.planetBuilds);
      this.store.state.lastSyncAt = syncResp.serverTime;
      this.store.clearDirtyForHero(syncResp.hero.id);
      this.status = 'synced';
      this.lastNote = syncResp.syncNote || 'Synced to cloud';
      return syncResp;
    } catch {
      this.status = 'offline';
      this.lastNote = 'Server unreachable — saved locally';
      return null;
    }
  }
}
