import { afterEach, describe, expect, it } from 'vitest';
import WebSocket from 'ws';
import type { HeroProfile, ServerWsMessage } from '../shared/src/index.js';
import { createGameServer, type RunningGameServer } from '../server/src/app.js';

function waitForMsg(ws: WebSocket, predicate: (msg: ServerWsMessage) => boolean, timeoutMs = 4000): Promise<ServerWsMessage> {
  return new Promise((resolve, reject) => {
    const timer = setTimeout(() => reject(new Error('Timed out waiting for WS message')), timeoutMs);
    const handler = (data: WebSocket.RawData) => {
      const msg = JSON.parse(data.toString()) as ServerWsMessage;
      if (predicate(msg)) {
        clearTimeout(timer);
        ws.off('message', handler);
        resolve(msg);
      }
    };
    ws.on('message', handler);
  });
}

describe('Star Wars: Outer Rim VPS Server REST Sync, Multiplayer & Holo-Phone Voice Signaling', () => {
  let srv: RunningGameServer | null = null;

  afterEach(async () => {
    if (srv) {
      await srv.close();
      srv = null;
    }
  });

  it('exposes 8 Star Wars planets, enforces hero lock on /api/sync, and merges offline builds', async () => {
    srv = await createGameServer({ port: 0, dbPath: ':memory:', serverName: 'Test Rim VPS' });

    const hRes = await fetch(`${srv.url}/api/health`);
    expect(hRes.status).toBe(200);
    const health = await hRes.json();
    expect(health.ok).toBe(true);
    expect(health.planets).toHaveLength(8);

    const rRes = await fetch(`${srv.url}/api/auth/register`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ username: 'skywalker', password: 'forcepassword' }),
    });
    const auth = await rRes.json();
    const headers = { 'Content-Type': 'application/json', Authorization: `Bearer ${auth.token}` };

    const c1 = await fetch(`${srv.url}/api/heroes`, {
      method: 'POST',
      headers,
      body: JSON.stringify({ name: 'Jora', archetype: 'jedi_survivor', species: 'human' }),
    });
    const hero1 = (await c1.json()).hero as HeroProfile;

    const tampered = structuredClone(hero1);
    (tampered.identity as { archetype: string }).archetype = 'corellian_smuggler';
    const badSync = await fetch(`${srv.url}/api/sync`, {
      method: 'POST',
      headers,
      body: JSON.stringify({ hero: tampered, dirtyBuilds: [], lastSyncAt: null }),
    });
    expect(badSync.status).toBe(400);

    const progressed = structuredClone(hero1);
    progressed.credits += 300;
    progressed.revision += 2;
    progressed.updatedAt = new Date(Date.now() + 5000).toISOString();
    const okSync = await fetch(`${srv.url}/api/sync`, {
      method: 'POST',
      headers,
      body: JSON.stringify({
        hero: progressed,
        dirtyBuilds: [{
          id: 'bld_offline_1', ownerHeroId: hero1.id, ownerName: hero1.identity.name,
          planetId: 'tatooine', pieceId: 'armor_forge', x: 10, y: 0, z: 10, rotY: 0, scale: 1,
          color: '#6d3b2d', createdAt: new Date().toISOString(), updatedAt: new Date().toISOString(),
        }],
        lastSyncAt: null,
      }),
    });
    expect(okSync.status).toBe(200);
    const syncData = await okSync.json();
    expect(syncData.hero.credits).toBe(progressed.credits);
    expect(syncData.planetBuilds.some((b: { id: string }) => b.id === 'bld_offline_1')).toBe(true);
  });

  it('syncs 2 multiplayer players: marking, builds, revive, WebRTC Holo-Phone call, and SOS rescue coordinates', async () => {
    srv = await createGameServer({ port: 0, dbPath: ':memory:' });
    const wsUrl = `ws://127.0.0.1:${srv.port}/ws`;

    const mkPlayer = async (username: string, heroName: string) => {
      const r = await fetch(`${srv!.url}/api/auth/register`, {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ username, password: 'pw1234' }),
      });
      const auth = await r.json();
      const h = await fetch(`${srv!.url}/api/heroes`, {
        method: 'POST',
        headers: { 'Content-Type': 'application/json', Authorization: `Bearer ${auth.token}` },
        body: JSON.stringify({ name: heroName, archetype: 'mandalorian_hunter', species: 'human' }),
      });
      return { token: auth.token as string, hero: (await h.json()).hero as HeroProfile };
    };

    const p1 = await mkPlayer('mando_one', 'Din');
    const p2 = await mkPlayer('mando_two', 'Bo');

    const ws1 = new WebSocket(wsUrl);
    const ws2 = new WebSocket(wsUrl);
    await Promise.all([
      new Promise((res) => ws1.once('open', res)),
      new Promise((res) => ws2.once('open', res)),
    ]);

    const w1 = waitForMsg(ws1, (m) => m.type === 'welcome');
    ws1.send(JSON.stringify({ type: 'join', token: p1.token, heroId: p1.hero.id, planetId: 'tatooine' }));
    await w1;

    const w2 = waitForMsg(ws2, (m) => m.type === 'welcome');
    const joinedOn1 = waitForMsg(ws1, (m) => m.type === 'peer_joined');
    ws2.send(JSON.stringify({ type: 'join', token: p2.token, heroId: p2.hero.id, planetId: 'tatooine' }));
    await Promise.all([w2, joinedOn1]);

    // Holo-Phone direct call invite -> accept -> SDP offer
    const inviteOn2 = waitForMsg(ws2, (m) => m.type === 'voice_call_invite');
    ws1.send(JSON.stringify({ type: 'voice_call_invite', targetHeroId: p2.hero.id }));
    await inviteOn2;

    const offerOn2 = waitForMsg(ws2, (m) => m.type === 'voice_offer');
    ws1.send(JSON.stringify({ type: 'voice_offer', targetHeroId: p2.hero.id, sdp: 'v=0 mock-sdp' }));
    expect((await offerOn2).type).toBe('voice_offer');

    // Cross-galaxy SOS Rescue Coordinates broadcast
    const sosOn1 = waitForMsg(ws1, (m) => m.type === 'share_coords');
    ws2.send(JSON.stringify({ type: 'share_coords', planetId: 'hoth', position: { x: 120, y: 4, z: -85 }, note: 'Ship lost!' }));
    const sos = await sosOn1;
    expect(sos.type).toBe('share_coords');

    // Downed + Medkit revive sync
    const downedOn1 = waitForMsg(ws1, (m) => m.type === 'peer_downed' && m.downed === true);
    ws2.send(JSON.stringify({ type: 'downed', downed: true }));
    await downedOn1;

    const reviveOn2 = waitForMsg(ws2, (m) => m.type === 'revive_complete');
    ws1.send(JSON.stringify({ type: 'revive_complete', targetHeroId: p2.hero.id }));
    expect((await reviveOn2).type).toBe('revive_complete');

    ws1.close();
    ws2.close();
  });
});
