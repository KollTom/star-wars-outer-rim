import { mergeHeroSync, validateHeroLock } from '@starfront/shared';
import type { HeroProfile, PlanetId, SyncRequest, SyncResponse } from '@starfront/shared';
import type { GameDatabase } from './db.js';

export interface SyncResult {
  ok: true;
  response: SyncResponse;
  updatedPlanetIds: PlanetId[];
}

export interface SyncError {
  ok: false;
  status: number;
  error: string;
}

export function processCloudSync(
  db: GameDatabase,
  accountId: string,
  payload: SyncRequest
): SyncResult | SyncError {
  if (!payload || !payload.hero || !payload.hero.id) {
    return { ok: false, status: 400, error: 'Invalid sync payload: missing hero data.' };
  }

  const incoming: HeroProfile = payload.hero;
  const existing = db.getHeroById(incoming.id);

  let authoritativeHero: HeroProfile;
  let merged = false;

  if (existing) {
    if (existing.accountId !== accountId) {
      return { ok: false, status: 403, error: 'This hero belongs to a different account.' };
    }
    const lockCheck = validateHeroLock(existing, incoming);
    if (!lockCheck.ok) {
      return { ok: false, status: 400, error: lockCheck.reason };
    }
    const mergeOut = mergeHeroSync(existing, incoming);
    authoritativeHero = mergeOut.hero;
    merged = mergeOut.merged;
  } else {
    // Allow first-time upload of an offline-created hero into this account
    const currentHeroes = db.listHeroesByAccount(accountId);
    if (currentHeroes.length >= 8) {
      return { ok: false, status: 400, error: 'Hero hangar is full (maximum 8 heroes per account).' };
    }
    authoritativeHero = {
      ...incoming,
      accountId,
      revision: Math.max(1, incoming.revision || 1),
      updatedAt: new Date().toISOString(),
    };
  }

  db.saveHero(authoritativeHero);

  // Merge offline-placed/removed planetary builds
  const touchedPlanets = new Set<PlanetId>([authoritativeHero.planetId]);
  if (Array.isArray(payload.dirtyBuilds)) {
    for (const build of payload.dirtyBuilds) {
      if (!build || !build.id || !build.planetId) continue;
      if (build.shipId) continue; // ship interior builds live inside ship.interiorBuilds
      db.upsertBuild({
        ...build,
        updatedAt: build.updatedAt || new Date().toISOString(),
      });
      touchedPlanets.add(build.planetId);
    }
  }

  const planetBuilds = db.getPlanetBuilds(authoritativeHero.planetId);
  const serverTime = new Date().toISOString();

  return {
    ok: true,
    updatedPlanetIds: Array.from(touchedPlanets),
    response: {
      hero: authoritativeHero,
      planetBuilds,
      merged,
      serverTime,
      syncNote: existing
        ? (merged ? 'Offline progress merged safely with cloud.' : 'Already up to date with cloud.')
        : 'Offline hero uploaded to cloud hangar.',
    },
  };
}
