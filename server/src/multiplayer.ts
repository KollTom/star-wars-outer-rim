import type { Server } from 'node:http';
import { WebSocket, WebSocketServer } from 'ws';
import type {
  ClientWsMessage,
  OnlinePeerSummary,
  PeerStateSnapshot,
  PlanetId,
  ServerWsMessage,
} from '@starfront/shared';
import type { GameDatabase } from './db.js';

interface ConnectedClient {
  ws: WebSocket;
  accountId: string;
  heroId: string;
  heroName: string;
  planetId: PlanetId;
  inVoice: boolean;
  voiceScope: 'planet' | 'galaxy';
  state: PeerStateSnapshot;
}

export class MultiplayerHub {
  private wss: WebSocketServer;
  private clients = new Map<WebSocket, ConnectedClient>();
  private db: GameDatabase;

  constructor(server: Server, db: GameDatabase) {
    this.db = db;
    this.wss = new WebSocketServer({ server, path: '/ws' });
    this.wss.on('connection', (ws) => this.handleConnection(ws));
  }

  public getOnlineCount(): number {
    return this.clients.size;
  }

  public getGalaxyRoster(): OnlinePeerSummary[] {
    return Array.from(this.clients.values()).map((c) => ({
      heroId: c.heroId,
      name: c.heroName,
      archetype: c.state.archetype,
      planetId: c.planetId,
      inVoice: c.inVoice,
    }));
  }

  public broadcastToPlanet(planetId: PlanetId, msg: ServerWsMessage, exclude?: WebSocket): void {
    const encoded = JSON.stringify(msg);
    for (const [ws, client] of this.clients) {
      if (client.planetId === planetId && ws !== exclude && ws.readyState === WebSocket.OPEN) {
        ws.send(encoded);
      }
    }
  }

  public broadcastGalaxy(msg: ServerWsMessage, exclude?: WebSocket): void {
    const encoded = JSON.stringify(msg);
    for (const [ws] of this.clients) {
      if (ws !== exclude && ws.readyState === WebSocket.OPEN) {
        ws.send(encoded);
      }
    }
  }

  private findClientByHeroId(heroId: string): ConnectedClient | null {
    for (const client of this.clients.values()) {
      if (client.heroId === heroId) return client;
    }
    return null;
  }

  private send(ws: WebSocket, msg: ServerWsMessage): void {
    if (ws.readyState === WebSocket.OPEN) {
      ws.send(JSON.stringify(msg));
    }
  }

  private handleConnection(ws: WebSocket): void {
    ws.on('message', (raw) => {
      let msg: ClientWsMessage;
      try {
        msg = JSON.parse(raw.toString()) as ClientWsMessage;
      } catch {
        this.send(ws, { type: 'error', message: 'Invalid JSON frame.' });
        return;
      }
      this.handleMessage(ws, msg);
    });

    ws.on('close', () => {
      const client = this.clients.get(ws);
      if (!client) return;
      this.clients.delete(ws);
      if (client.inVoice) {
        this.notifyVoiceLeave(client);
      }
      const roster = this.getGalaxyRoster();
      this.broadcastToPlanet(client.planetId, {
        type: 'peer_left',
        heroId: client.heroId,
        onlineCount: this.clients.size,
        galaxyRoster: roster,
      });
      this.broadcastGalaxy({ type: 'galaxy_roster', roster, onlineCount: this.clients.size });
    });

    ws.on('error', () => {
      // handled by close
    });
  }

  private notifyVoiceLeave(client: ConnectedClient): void {
    for (const [otherWs, other] of this.clients) {
      if (otherWs === client.ws || !other.inVoice) continue;
      if (other.voiceScope === 'galaxy' || client.voiceScope === 'galaxy' || other.planetId === client.planetId) {
        this.send(otherWs, { type: 'voice_peer_left', heroId: client.heroId });
      }
    }
  }

  private handleMessage(ws: WebSocket, msg: ClientWsMessage): void {
    if (msg.type === 'ping') {
      this.send(ws, { type: 'pong', serverTime: new Date().toISOString() });
      return;
    }

    if (msg.type === 'join') {
      const account = this.db.getSessionAccount(msg.token);
      if (!account) {
        this.send(ws, { type: 'error', message: 'Authentication expired. Please log in again.' });
        ws.close();
        return;
      }
      const hero = this.db.getHeroById(msg.heroId);
      if (!hero || hero.accountId !== account.id) {
        this.send(ws, { type: 'error', message: 'Hero not found on this server account.' });
        ws.close();
        return;
      }

      const equippedHelmet = hero.helmets.find((h) => h.id === hero.equippedHelmetId) ?? null;
      const equippedArmor = hero.armors?.find((a) => a.id === hero.equippedArmorId) ?? null;
      const equippedWeapon = hero.weapons[hero.equippedWeaponIndex] ?? hero.weapons[0];
      const initialState: PeerStateSnapshot = {
        heroId: hero.id,
        name: hero.identity.name,
        archetype: hero.identity.archetype,
        species: hero.identity.species,
        primaryColor: equippedArmor?.primaryColor ?? hero.identity.primaryColor,
        secondaryColor: equippedArmor?.accentColor ?? hero.identity.secondaryColor,
        skinColor: hero.identity.skinColor,
        helmetStyle: equippedHelmet?.style ?? null,
        helmetColor: equippedHelmet?.color ?? hero.identity.primaryColor,
        visorColor: equippedHelmet?.visorColor ?? '#38bdf8',
        hasCape: equippedArmor?.hasCape,
        capeColor: equippedArmor?.capeColor,
        hasPauldrons: equippedArmor?.hasPauldrons,
        planetId: msg.planetId,
        x: hero.position.x,
        y: hero.position.y,
        z: hero.position.z,
        yaw: hero.rotationY,
        pitch: 0,
        hp: hero.hp,
        maxHp: hero.maxHp,
        downed: false,
        weaponKind: equippedWeapon?.kind ?? 'blaster',
        weaponColor: equippedWeapon?.accentColor ?? '#38bdf8',
        saberStyle: equippedWeapon?.saberStyle,
        saberActive: equippedWeapon?.kind === 'lightsaber',
        blocking: false,
        jetpackActive: false,
        inShip: false,
        inVoice: false,
      };

      const client: ConnectedClient = {
        ws,
        accountId: account.id,
        heroId: hero.id,
        heroName: hero.identity.name,
        planetId: msg.planetId,
        inVoice: false,
        voiceScope: 'planet',
        state: initialState,
      };

      this.clients.set(ws, client);
      const roster = this.getGalaxyRoster();

      const peers: PeerStateSnapshot[] = [];
      for (const [otherWs, other] of this.clients) {
        if (otherWs !== ws && other.planetId === msg.planetId) {
          peers.push(other.state);
        }
      }

      this.send(ws, {
        type: 'welcome',
        heroId: hero.id,
        planetId: msg.planetId,
        peers,
        onlineCount: this.clients.size,
        galaxyRoster: roster,
        builds: this.db.getPlanetBuilds(msg.planetId),
      });

      this.broadcastToPlanet(
        msg.planetId,
        { type: 'peer_joined', peer: initialState, onlineCount: this.clients.size, galaxyRoster: roster },
        ws
      );
      this.broadcastGalaxy({ type: 'galaxy_roster', roster, onlineCount: this.clients.size }, ws);
      return;
    }

    const client = this.clients.get(ws);
    if (!client) {
      this.send(ws, { type: 'error', message: 'Not joined yet.' });
      return;
    }

    switch (msg.type) {
      case 'state': {
        client.state = {
          ...msg.state,
          heroId: client.heroId,
          name: client.heroName,
          planetId: client.planetId,
          inVoice: client.inVoice,
        };
        this.broadcastToPlanet(client.planetId, { type: 'peer_state', state: client.state }, ws);
        break;
      }
      case 'change_planet': {
        const oldPlanet = client.planetId;
        if (oldPlanet === msg.planetId) break;
        const rosterBefore = this.getGalaxyRoster();
        this.broadcastToPlanet(oldPlanet, {
          type: 'peer_left',
          heroId: client.heroId,
          onlineCount: this.clients.size,
          galaxyRoster: rosterBefore,
        }, ws);
        client.planetId = msg.planetId;
        client.state.planetId = msg.planetId;
        const roster = this.getGalaxyRoster();

        const peers: PeerStateSnapshot[] = [];
        for (const [otherWs, other] of this.clients) {
          if (otherWs !== ws && other.planetId === msg.planetId) peers.push(other.state);
        }
        this.send(ws, {
          type: 'welcome',
          heroId: client.heroId,
          planetId: msg.planetId,
          peers,
          onlineCount: this.clients.size,
          galaxyRoster: roster,
          builds: this.db.getPlanetBuilds(msg.planetId),
        });
        this.broadcastToPlanet(
          msg.planetId,
          { type: 'peer_joined', peer: client.state, onlineCount: this.clients.size, galaxyRoster: roster },
          ws
        );
        this.broadcastGalaxy({ type: 'galaxy_roster', roster, onlineCount: this.clients.size });
        break;
      }
      case 'action': {
        this.broadcastToPlanet(
          client.planetId,
          {
            type: 'peer_action',
            heroId: client.heroId,
            name: client.heroName,
            action: msg.action,
            origin: msg.origin,
            dir: msg.dir,
            color: msg.color,
          },
          ws
        );
        break;
      }
      case 'chat': {
        const trimmed = String(msg.text || '').trim().slice(0, 260);
        if (!trimmed) break;
        this.broadcastToPlanet(client.planetId, {
          type: 'chat',
          fromHeroId: client.heroId,
          fromName: client.heroName,
          archetype: client.state.archetype,
          text: trimmed,
          timestamp: new Date().toISOString(),
        });
        break;
      }
      case 'mark_enemy': {
        this.broadcastToPlanet(client.planetId, {
          type: 'mark_enemy',
          fromHeroId: client.heroId,
          fromName: client.heroName,
          enemyKey: msg.enemyKey,
          label: msg.label,
          position: msg.position,
          weakspotHint: msg.weakspotHint,
          expiresAt: Date.now() + 20000,
        });
        break;
      }
      case 'share_coords': {
        // Broadcast rescue coordinates across the entire galaxy so friends can fly to pick you up!
        this.broadcastGalaxy({
          type: 'share_coords',
          fromHeroId: client.heroId,
          fromName: client.heroName,
          planetId: msg.planetId,
          position: msg.position,
          note: String(msg.note || 'Need pickup!').slice(0, 140),
          expiresAt: Date.now() + 180000,
        });
        break;
      }
      case 'build_place': {
        const build = {
          ...msg.build,
          ownerHeroId: client.heroId,
          ownerName: client.heroName,
          updatedAt: new Date().toISOString(),
        };
        if (!build.shipId) {
          this.db.upsertBuild(build);
          this.broadcastToPlanet(build.planetId, { type: 'build_place', build }, ws);
        }
        break;
      }
      case 'build_remove': {
        const removed = this.db.markBuildDeleted(msg.buildId);
        this.broadcastToPlanet(
          removed?.planetId ?? msg.planetId,
          {
            type: 'build_remove',
            buildId: msg.buildId,
            planetId: removed?.planetId ?? msg.planetId,
            byHeroId: client.heroId,
          },
          ws
        );
        break;
      }
      case 'ship_update': {
        this.broadcastToPlanet(client.planetId, {
          type: 'ship_update',
          fromHeroId: client.heroId,
          ship: msg.ship,
        }, ws);
        break;
      }
      case 'revive_start': {
        this.broadcastToPlanet(client.planetId, {
          type: 'revive_start',
          fromHeroId: client.heroId,
          fromName: client.heroName,
          targetHeroId: msg.targetHeroId,
        });
        break;
      }
      case 'revive_complete': {
        this.broadcastToPlanet(client.planetId, {
          type: 'revive_complete',
          fromHeroId: client.heroId,
          fromName: client.heroName,
          targetHeroId: msg.targetHeroId,
        });
        const target = this.findClientByHeroId(msg.targetHeroId);
        if (target) {
          target.state.downed = false;
          target.state.hp = Math.round(target.state.maxHp * 0.65);
        }
        break;
      }
      case 'downed': {
        client.state.downed = Boolean(msg.downed);
        this.broadcastToPlanet(client.planetId, {
          type: 'peer_downed',
          heroId: client.heroId,
          name: client.heroName,
          downed: client.state.downed,
        });
        if (client.state.downed) {
          const planetSquad = Array.from(this.clients.values()).filter((c) => c.planetId === client.planetId);
          if (planetSquad.length >= 2 && planetSquad.every((c) => c.state.downed)) {
            this.broadcastToPlanet(client.planetId, {
              type: 'squad_wipe',
              message: 'Squad downed! Returning everyone to their Home Spawn. All progress kept; enemy HP reset.',
            });
          }
        }
        break;
      }
      case 'respawn_home': {
        client.state.downed = false;
        client.state.x = msg.position.x;
        client.state.y = msg.position.y;
        client.state.z = msg.position.z;
        this.broadcastToPlanet(client.planetId, {
          type: 'peer_downed',
          heroId: client.heroId,
          name: client.heroName,
          downed: false,
        });
        break;
      }
      // ---------- WebRTC Voice Chat & Holo-Phone Signaling ----------
      case 'voice_join': {
        client.inVoice = true;
        client.voiceScope = msg.scope || 'planet';
        client.state.inVoice = true;
        const peersInVoice: { heroId: string; name: string }[] = [];
        for (const [otherWs, other] of this.clients) {
          if (otherWs === ws || !other.inVoice) continue;
          const match =
            client.voiceScope === 'galaxy' ||
            other.voiceScope === 'galaxy' ||
            other.planetId === client.planetId;
          if (match) {
            peersInVoice.push({ heroId: other.heroId, name: other.heroName });
            this.send(otherWs, { type: 'voice_peer_joined', heroId: client.heroId, name: client.heroName });
          }
        }
        this.send(ws, { type: 'voice_peers', peers: peersInVoice });
        this.broadcastGalaxy({ type: 'galaxy_roster', roster: this.getGalaxyRoster(), onlineCount: this.clients.size });
        break;
      }
      case 'voice_leave': {
        if (client.inVoice) {
          client.inVoice = false;
          client.state.inVoice = false;
          this.notifyVoiceLeave(client);
          this.broadcastGalaxy({ type: 'galaxy_roster', roster: this.getGalaxyRoster(), onlineCount: this.clients.size });
        }
        break;
      }
      case 'voice_call_invite': {
        const target = this.findClientByHeroId(msg.targetHeroId);
        if (target) {
          this.send(target.ws, {
            type: 'voice_call_invite',
            fromHeroId: client.heroId,
            fromName: client.heroName,
            planetId: client.planetId,
          });
        }
        break;
      }
      case 'voice_call_accept': {
        const target = this.findClientByHeroId(msg.targetHeroId);
        if (target) {
          this.send(target.ws, {
            type: 'voice_call_accept',
            fromHeroId: client.heroId,
            fromName: client.heroName,
          });
        }
        break;
      }
      case 'voice_call_decline': {
        const target = this.findClientByHeroId(msg.targetHeroId);
        if (target) {
          this.send(target.ws, {
            type: 'voice_call_decline',
            fromHeroId: client.heroId,
            fromName: client.heroName,
          });
        }
        break;
      }
      case 'voice_offer': {
        const target = this.findClientByHeroId(msg.targetHeroId);
        if (target) {
          this.send(target.ws, {
            type: 'voice_offer',
            fromHeroId: client.heroId,
            fromName: client.heroName,
            sdp: msg.sdp,
          });
        }
        break;
      }
      case 'voice_answer': {
        const target = this.findClientByHeroId(msg.targetHeroId);
        if (target) {
          this.send(target.ws, {
            type: 'voice_answer',
            fromHeroId: client.heroId,
            sdp: msg.sdp,
          });
        }
        break;
      }
      case 'voice_ice': {
        const target = this.findClientByHeroId(msg.targetHeroId);
        if (target) {
          this.send(target.ws, {
            type: 'voice_ice',
            fromHeroId: client.heroId,
            candidate: msg.candidate,
          });
        }
        break;
      }
    }
  }

  public close(): void {
    this.wss.close();
  }
}
