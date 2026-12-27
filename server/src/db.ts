import { DatabaseSync } from 'node:sqlite';
import fs from 'node:fs';
import path from 'node:path';
import type { HeroProfile, PlacedBuild, PlanetId } from '@starfront/shared';

export interface AccountRow {
  id: string;
  username: string;
  password_hash: string;
  created_at: string;
}

export class GameDatabase {
  public readonly db: DatabaseSync;

  constructor(dbPath: string) {
    if (dbPath !== ':memory:') {
      fs.mkdirSync(path.dirname(dbPath), { recursive: true });
    }
    this.db = new DatabaseSync(dbPath);
    this.init();
  }

  private init(): void {
    this.db.exec(`
      PRAGMA journal_mode = WAL;
      PRAGMA foreign_keys = ON;

      CREATE TABLE IF NOT EXISTS accounts (
        id TEXT PRIMARY KEY,
        username TEXT UNIQUE NOT NULL COLLATE NOCASE,
        password_hash TEXT NOT NULL,
        created_at TEXT NOT NULL
      );

      CREATE TABLE IF NOT EXISTS sessions (
        token TEXT PRIMARY KEY,
        account_id TEXT NOT NULL,
        created_at TEXT NOT NULL,
        expires_at TEXT NOT NULL,
        FOREIGN KEY (account_id) REFERENCES accounts(id) ON DELETE CASCADE
      );

      CREATE TABLE IF NOT EXISTS heroes (
        id TEXT PRIMARY KEY,
        account_id TEXT NOT NULL,
        planet_id TEXT NOT NULL,
        revision INTEGER NOT NULL DEFAULT 1,
        updated_at TEXT NOT NULL,
        data_json TEXT NOT NULL,
        FOREIGN KEY (account_id) REFERENCES accounts(id) ON DELETE CASCADE
      );
      CREATE INDEX IF NOT EXISTS idx_heroes_account ON heroes(account_id);

      CREATE TABLE IF NOT EXISTS planet_builds (
        id TEXT PRIMARY KEY,
        planet_id TEXT NOT NULL,
        owner_hero_id TEXT NOT NULL,
        deleted INTEGER NOT NULL DEFAULT 0,
        updated_at TEXT NOT NULL,
        data_json TEXT NOT NULL
      );
      CREATE INDEX IF NOT EXISTS idx_builds_planet ON planet_builds(planet_id, deleted);

      CREATE TABLE IF NOT EXISTS galaxy_meta (
        key TEXT PRIMARY KEY,
        value TEXT NOT NULL
      );
    `);
  }

  // ---------- Accounts & Sessions ----------

  createAccount(id: string, username: string, passwordHash: string): AccountRow {
    const createdAt = new Date().toISOString();
    this.db
      .prepare('INSERT INTO accounts (id, username, password_hash, created_at) VALUES (?, ?, ?, ?)')
      .run(id, username, passwordHash, createdAt);
    return { id, username, password_hash: passwordHash, created_at: createdAt };
  }

  getAccountByUsername(username: string): AccountRow | null {
    const row = this.db
      .prepare('SELECT id, username, password_hash, created_at FROM accounts WHERE username = ?')
      .get(username) as AccountRow | undefined;
    return row ?? null;
  }

  getAccountById(id: string): AccountRow | null {
    const row = this.db
      .prepare('SELECT id, username, password_hash, created_at FROM accounts WHERE id = ?')
      .get(id) as AccountRow | undefined;
    return row ?? null;
  }

  createSession(token: string, accountId: string, ttlDays = 90): void {
    const now = Date.now();
    const createdAt = new Date(now).toISOString();
    const expiresAt = new Date(now + ttlDays * 24 * 60 * 60 * 1000).toISOString();
    this.db
      .prepare('INSERT INTO sessions (token, account_id, created_at, expires_at) VALUES (?, ?, ?, ?)')
      .run(token, accountId, createdAt, expiresAt);
  }

  getSessionAccount(token: string): AccountRow | null {
    const row = this.db
      .prepare(`
        SELECT a.id, a.username, a.password_hash, a.created_at, s.expires_at
        FROM sessions s
        JOIN accounts a ON a.id = s.account_id
        WHERE s.token = ?
      `)
      .get(token) as (AccountRow & { expires_at: string }) | undefined;
    if (!row) return null;
    if (Date.parse(row.expires_at) < Date.now()) {
      this.db.prepare('DELETE FROM sessions WHERE token = ?').run(token);
      return null;
    }
    return { id: row.id, username: row.username, password_hash: row.password_hash, created_at: row.created_at };
  }

  // ---------- Heroes ----------

  listHeroesByAccount(accountId: string): HeroProfile[] {
    const rows = this.db
      .prepare('SELECT data_json FROM heroes WHERE account_id = ? ORDER BY updated_at DESC')
      .all(accountId) as { data_json: string }[];
    return rows.map((r) => JSON.parse(r.data_json) as HeroProfile);
  }

  getHeroById(heroId: string): HeroProfile | null {
    const row = this.db
      .prepare('SELECT data_json FROM heroes WHERE id = ?')
      .get(heroId) as { data_json: string } | undefined;
    return row ? (JSON.parse(row.data_json) as HeroProfile) : null;
  }

  saveHero(hero: HeroProfile): void {
    this.db
      .prepare(`
        INSERT INTO heroes (id, account_id, planet_id, revision, updated_at, data_json)
        VALUES (?, ?, ?, ?, ?, ?)
        ON CONFLICT(id) DO UPDATE SET
          planet_id = excluded.planet_id,
          revision = excluded.revision,
          updated_at = excluded.updated_at,
          data_json = excluded.data_json
      `)
      .run(hero.id, hero.accountId, hero.planetId, hero.revision, hero.updatedAt, JSON.stringify(hero));
  }

  deleteHero(heroId: string, accountId: string): boolean {
    const res = this.db
      .prepare('DELETE FROM heroes WHERE id = ? AND account_id = ?')
      .run(heroId, accountId);
    return Number(res.changes) > 0;
  }

  // ---------- Planet Builds ----------

  getPlanetBuilds(planetId: PlanetId): PlacedBuild[] {
    const rows = this.db
      .prepare('SELECT data_json FROM planet_builds WHERE planet_id = ? AND deleted = 0 ORDER BY updated_at ASC')
      .all(planetId) as { data_json: string }[];
    return rows.map((r) => JSON.parse(r.data_json) as PlacedBuild);
  }

  upsertBuild(build: PlacedBuild): void {
    const existing = this.db
      .prepare('SELECT updated_at FROM planet_builds WHERE id = ?')
      .get(build.id) as { updated_at: string } | undefined;
    if (existing) {
      const oldTs = Date.parse(existing.updated_at) || 0;
      const newTs = Date.parse(build.updatedAt || build.createdAt) || 0;
      if (newTs < oldTs) return;
    }
    this.db
      .prepare(`
        INSERT INTO planet_builds (id, planet_id, owner_hero_id, deleted, updated_at, data_json)
        VALUES (?, ?, ?, ?, ?, ?)
        ON CONFLICT(id) DO UPDATE SET
          planet_id = excluded.planet_id,
          deleted = excluded.deleted,
          updated_at = excluded.updated_at,
          data_json = excluded.data_json
      `)
      .run(
        build.id,
        build.planetId,
        build.ownerHeroId,
        build.deleted ? 1 : 0,
        build.updatedAt || build.createdAt || new Date().toISOString(),
        JSON.stringify(build)
      );
  }

  markBuildDeleted(buildId: string): PlacedBuild | null {
    const existing = this.db
      .prepare('SELECT data_json FROM planet_builds WHERE id = ?')
      .get(buildId) as { data_json: string } | undefined;
    if (!existing) return null;
    const parsed = JSON.parse(existing.data_json) as PlacedBuild;
    parsed.deleted = true;
    parsed.updatedAt = new Date().toISOString();
    this.db
      .prepare('UPDATE planet_builds SET deleted = 1, updated_at = ?, data_json = ? WHERE id = ?')
      .run(parsed.updatedAt, JSON.stringify(parsed), buildId);
    return parsed;
  }

  close(): void {
    this.db.close();
  }
}
