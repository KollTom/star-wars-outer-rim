import http, { type IncomingMessage, type ServerResponse } from 'node:http';
import crypto from 'node:crypto';
import {
  PLANETS,
  createNewHero,
  type HeroArchetype,
  type HeroSpecies,
  type PlanetId,
  type ServerHealthResponse,
  type SyncRequest,
} from '@starfront/shared';
import { GameDatabase } from './db.js';
import { generateToken, hashPassword, requireAuth, verifyPassword } from './auth.js';
import { processCloudSync } from './sync.js';
import { MultiplayerHub } from './multiplayer.js';

export interface GameServerOptions {
  port?: number;
  host?: string;
  dbPath?: string;
  serverName?: string;
}

export interface RunningGameServer {
  server: http.Server;
  db: GameDatabase;
  hub: MultiplayerHub;
  url: string;
  port: number;
  close: () => Promise<void>;
}

function setCors(res: ServerResponse): void {
  res.setHeader('Access-Control-Allow-Origin', '*');
  res.setHeader('Access-Control-Allow-Methods', 'GET, POST, PUT, DELETE, OPTIONS');
  res.setHeader('Access-Control-Allow-Headers', 'Content-Type, Authorization');
}

function sendJson(res: ServerResponse, status: number, data: unknown): void {
  setCors(res);
  res.writeHead(status, { 'Content-Type': 'application/json; charset=utf-8' });
  res.end(JSON.stringify(data));
}

function readJsonBody<T>(req: IncomingMessage): Promise<T> {
  return new Promise((resolve, reject) => {
    const chunks: Buffer[] = [];
    let total = 0;
    req.on('data', (chunk: Buffer) => {
      total += chunk.length;
      if (total > 5 * 1024 * 1024) {
        reject(new Error('Request body too large'));
        req.destroy();
        return;
      }
      chunks.push(chunk);
    });
    req.on('end', () => {
      try {
        const raw = Buffer.concat(chunks).toString('utf-8');
        resolve((raw ? JSON.parse(raw) : {}) as T);
      } catch (err) {
        reject(err);
      }
    });
    req.on('error', reject);
  });
}

export async function createGameServer(opts: GameServerOptions = {}): Promise<RunningGameServer> {
  const port = opts.port ?? Number(process.env.PORT || 3001);
  const host = opts.host ?? process.env.HOST ?? '0.0.0.0';
  const dbPath = opts.dbPath ?? process.env.DB_PATH ?? './data/starfront.sqlite';
  const serverName = opts.serverName ?? process.env.SERVER_NAME ?? 'Star Wars: Outer Rim Dedicated Server';

  const db = new GameDatabase(dbPath);
  let hub!: MultiplayerHub;

  const server = http.createServer(async (req, res) => {
    setCors(res);
    if (req.method === 'OPTIONS') {
      res.writeHead(204);
      res.end();
      return;
    }

    const urlObj = new URL(req.url || '/', `http://${req.headers.host || 'localhost'}`);
    const pathname = urlObj.pathname;

    try {
      // Health / Server IP ping
      if (req.method === 'GET' && pathname === '/api/health') {
        const health: ServerHealthResponse = {
          ok: true,
          serverName,
          version: '2.0.0',
          onlinePlayers: hub ? hub.getOnlineCount() : 0,
          planets: Object.keys(PLANETS) as PlanetId[],
          serverTime: new Date().toISOString(),
        };
        sendJson(res, 200, health);
        return;
      }

      // Register
      if (req.method === 'POST' && pathname === '/api/auth/register') {
        const body = await readJsonBody<{ username?: string; password?: string }>(req);
        const username = String(body.username || '').trim();
        const password = String(body.password || '');
        if (username.length < 3 || username.length > 24) {
          sendJson(res, 400, { error: 'Username must be 3–24 characters.' });
          return;
        }
        if (password.length < 4) {
          sendJson(res, 400, { error: 'Passcode must be at least 4 characters.' });
          return;
        }
        if (db.getAccountByUsername(username)) {
          sendJson(res, 409, { error: 'Username is already registered on this server.' });
          return;
        }
        const accountId = `acc_${crypto.randomUUID()}`;
        db.createAccount(accountId, username, hashPassword(password));
        const token = generateToken();
        db.createSession(token, accountId);
        sendJson(res, 201, { token, accountId, username, serverName });
        return;
      }

      // Login
      if (req.method === 'POST' && pathname === '/api/auth/login') {
        const body = await readJsonBody<{ username?: string; password?: string }>(req);
        const username = String(body.username || '').trim();
        const password = String(body.password || '');
        const account = db.getAccountByUsername(username);
        if (!account || !verifyPassword(password, account.password_hash)) {
          sendJson(res, 401, { error: 'Invalid username or passcode.' });
          return;
        }
        const token = generateToken();
        db.createSession(token, account.id);
        sendJson(res, 200, { token, accountId: account.id, username: account.username, serverName });
        return;
      }

      // Planet builds (public read so landing preview & offline cache stay crisp)
      const buildsMatch = pathname.match(/^\/api\/planets\/([a-z_]+)\/builds$/);
      if (req.method === 'GET' && buildsMatch) {
        const planetId = buildsMatch[1] as PlanetId;
        if (!PLANETS[planetId]) {
          sendJson(res, 404, { error: 'Unknown planet.' });
          return;
        }
        sendJson(res, 200, { planetId, builds: db.getPlanetBuilds(planetId) });
        return;
      }

      // Authenticated routes
      const account = requireAuth(db, req.headers.authorization);
      if (!account) {
        sendJson(res, 401, { error: 'Authorization required.' });
        return;
      }

      if (req.method === 'GET' && pathname === '/api/heroes') {
        sendJson(res, 200, { heroes: db.listHeroesByAccount(account.id) });
        return;
      }

      if (req.method === 'POST' && pathname === '/api/heroes') {
        const existing = db.listHeroesByAccount(account.id);
        if (existing.length >= 8) {
          sendJson(res, 400, { error: 'Maximum of 8 saved heroes per account reached.' });
          return;
        }
        const body = await readJsonBody<{
          name?: string;
          archetype?: HeroArchetype;
          species?: HeroSpecies;
          primaryColor?: string;
          secondaryColor?: string;
          skinColor?: string;
          saberCrystalColor?: string;
        }>(req);

        const hero = createNewHero({
          accountId: account.id,
          name: body.name || 'Outer Rim Wanderer',
          archetype: body.archetype || 'mandalorian_hunter',
          species: body.species || 'human',
          primaryColor: body.primaryColor,
          secondaryColor: body.secondaryColor,
          skinColor: body.skinColor,
          saberCrystalColor: body.saberCrystalColor,
        });
        db.saveHero(hero);
        sendJson(res, 201, { hero });
        return;
      }

      const heroDeleteMatch = pathname.match(/^\/api\/heroes\/([^/]+)$/);
      if (req.method === 'DELETE' && heroDeleteMatch) {
        const deleted = db.deleteHero(heroDeleteMatch[1], account.id);
        if (!deleted) {
          sendJson(res, 404, { error: 'Hero not found.' });
          return;
        }
        sendJson(res, 200, { ok: true });
        return;
      }

      if (req.method === 'POST' && pathname === '/api/sync') {
        const body = await readJsonBody<SyncRequest>(req);
        const result = processCloudSync(db, account.id, body);
        if (!result.ok) {
          sendJson(res, result.status, { error: result.error });
          return;
        }
        // Broadcast any newly synced offline planetary builds to online peers!
        for (const planetId of result.updatedPlanetIds) {
          if (Array.isArray(body.dirtyBuilds)) {
            for (const b of body.dirtyBuilds) {
              if (b.planetId === planetId && !b.shipId) {
                if (b.deleted) {
                  hub.broadcastToPlanet(planetId, { type: 'build_remove', buildId: b.id, planetId, byHeroId: body.hero.id });
                } else {
                  hub.broadcastToPlanet(planetId, { type: 'build_place', build: b });
                }
              }
            }
          }
        }
        sendJson(res, 200, result.response);
        return;
      }

      sendJson(res, 404, { error: 'Endpoint not found.' });
    } catch (err) {
      sendJson(res, 500, { error: err instanceof Error ? err.message : 'Internal server error' });
    }
  });

  hub = new MultiplayerHub(server, db);

  await new Promise<void>((resolve) => {
    server.listen(port, host, () => resolve());
  });

  const addr = server.address();
  const actualPort = typeof addr === 'object' && addr ? addr.port : port;
  const url = `http://127.0.0.1:${actualPort}`;

  return {
    server,
    db,
    hub,
    url,
    port: actualPort,
    close: async () => {
      hub.close();
      await new Promise<void>((resolve) => server.close(() => resolve()));
      db.close();
    },
  };
}
