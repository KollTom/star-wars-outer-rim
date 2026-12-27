import {
  ARCHETYPE_LIST,
  ARCHETYPES,
  PLANETS,
  SPECIES_LIST,
  createNewHero,
  type HeroArchetype,
  type HeroProfile,
  type HeroSpecies,
} from '@starfront/shared';
import type { CloudSyncClient } from '../net/CloudSyncClient';
import type { LocalStore } from '../storage/LocalStore';

export interface LaunchCallbacks {
  onEnterGame: (hero: HeroProfile, mode: 'online' | 'offline') => void;
}

export class LaunchAndHeroUI {
  private root: HTMLElement;
  private store: LocalStore;
  private sync: CloudSyncClient;
  private cb: LaunchCallbacks;

  private serverStatusText = 'Not checked yet';
  private serverStatusKind: 'online' | 'offline' | 'error' = 'offline';
  private authMode: 'login' | 'register' = 'register';
  private authMessage = '';
  private selectedArchetype: HeroArchetype = 'jedi_survivor';
  private selectedSpecies: HeroSpecies = 'human';
  private draftName = '';
  private draftPrimaryColor: string | null = null;
  private draftSecondaryColor = '#ff9f43';
  private draftCrystalColor = '#2bd2ff';
  private showCreator = false;

  constructor(root: HTMLElement, store: LocalStore, sync: CloudSyncClient, cb: LaunchCallbacks) {
    this.root = root;
    this.store = store;
    this.sync = sync;
    this.cb = cb;
    this.render();
  }

  public show(): void {
    this.root.classList.remove('hidden');
    this.render();
  }

  public hide(): void {
    this.root.classList.add('hidden');
  }

  private render(): void {
    const loggedIn = Boolean(this.store.state.token);
    const heroes = this.store.state.heroes;

    this.root.innerHTML = `
      <div class="brand-header">
        <div class="brand-eyebrow">A Fan-Made 3D Open-World Sandbox · Windows &amp; Linux · VPS Cloud Sync</div>
        <h1 class="brand-title">STAR WARS: OUTER RIM</h1>
        <p class="brand-sub">8 iconic worlds, living civilizations &amp; tiered armorsmiths, custom weapons/armor/mini-droids/starships, Force training, Holo-Phone voice chat, and offline-to-cloud sync.</p>
      </div>

      <div class="launch-grid">
        <!-- Left Column: VPS Server IP + Account Sync -->
        <section class="panel-card">
          <div class="panel-title">
            <span>Dedicated Server IP</span>
            <span class="status-pill ${this.serverStatusKind}" id="srv-pill">${this.serverStatusKind === 'online' ? '● ONLINE' : this.serverStatusKind === 'error' ? '● ERROR' : '○ OFFLINE'}</span>
          </div>

          <label class="field">
            VPS Server Address (IP:Port or URL)
            <input id="input-server-url" type="text" value="${escapeHtml(this.store.state.serverUrl)}" placeholder="e.g. 203.0.113.10:3001 or http://localhost:3001" />
          </label>
          <div class="row">
            <button id="btn-ping-server" class="btn-primary" style="flex:1">Ping Server</button>
            <button id="btn-sync-now" ${loggedIn ? '' : 'disabled'}>Sync Cloud</button>
          </div>
          <div style="font-size:0.8rem; color:var(--muted)" id="srv-status-text">${escapeHtml(this.serverStatusText)}</div>

          <hr style="border:none; border-top:1px solid var(--border); margin:4px 0" />

          <div class="panel-title"><span>Cloud Account</span></div>
          ${loggedIn ? `
            <div style="background:rgba(57,255,159,0.08); border:1px solid rgba(57,255,159,0.35); border-radius:10px; padding:10px;">
              <div style="font-weight:800; color:var(--accent-green)">Signed in as ${escapeHtml(this.store.state.username || 'Pilot')}</div>
              <div style="font-size:0.78rem; color:var(--muted); margin-top:2px">Server: ${escapeHtml(this.store.state.serverName || this.store.state.serverUrl)}</div>
              <div style="font-size:0.75rem; color:var(--muted); margin-top:2px">Dirty offline saves: ${this.store.state.offlineDirtyHeroIds.length} hero · ${this.store.state.dirtyBuilds.length} builds</div>
            </div>
            <button id="btn-logout" class="btn-danger">Sign Out (Keep Local Saves)</button>
          ` : `
            <div class="tabs">
              <button id="tab-register" class="tab-btn ${this.authMode === 'register' ? 'active' : ''}">Create Account</button>
              <button id="tab-login" class="tab-btn ${this.authMode === 'login' ? 'active' : ''}">Log In</button>
            </div>
            <label class="field">Username <input id="input-username" type="text" placeholder="3–24 characters" /></label>
            <label class="field">Passcode <input id="input-password" type="password" placeholder="Min 4 characters" /></label>
            <button id="btn-auth-submit" class="btn-primary">${this.authMode === 'register' ? 'Register & Connect Cloud' : 'Log In & Sync Heroes'}</button>
            ${this.authMessage ? `<div style="font-size:0.8rem; color:var(--accent-amber)">${escapeHtml(this.authMessage)}</div>` : ''}
            <div style="font-size:0.76rem; color:var(--muted)">Tip: No server handy? Create Heroes and play Offline immediately — progress syncs automatically when connected!</div>
          `}
        </section>

        <!-- Right Column: Multi-Hero Hangar & Creator -->
        <section class="panel-card">
          <div class="panel-title">
            <span>Multi-Hero Hangar (${heroes.length}/8 Slots)</span>
            <button id="btn-toggle-creator" class="btn-amber">${this.showCreator ? '← Back to Hangar' : '+ New Hero'}</button>
          </div>

          ${this.showCreator ? this.renderCreator() : this.renderHangar(heroes, loggedIn)}
        </section>
      </div>
    `;

    this.bindEvents();
  }

  private renderHangar(heroes: HeroProfile[], loggedIn: boolean): string {
    if (heroes.length === 0) {
      return `
        <div style="padding:36px 18px; text-align:center; border:1px dashed var(--border); border-radius:12px;">
          <div style="font-size:1.15rem; font-weight:800; margin-bottom:6px">No Heroes Yet</div>
          <p style="color:var(--muted); margin-bottom:16px">Create your first Star Wars hero! Every hero has a unique <strong>origin story, starting gear</strong>, ships, weapons, armor, mini-droids &amp; Force/Tech progress — and its identity is <strong>permanently locked</strong> after creation.</p>
          <button id="btn-empty-create" class="btn-amber">+ Create Your First Hero</button>
        </div>
      `;
    }

    return `
      <div class="hero-list">
        ${heroes.map((h) => {
          const arch = ARCHETYPES[h.identity.archetype] ?? ARCHETYPES.jedi_survivor;
          const planet = PLANETS[h.planetId] ?? PLANETS.tatooine;
          const dirty = this.store.state.offlineDirtyHeroIds.includes(h.id);
          return `
            <article class="hero-card" data-hero-id="${h.id}">
              <div class="row" style="justify-content:space-between">
                <strong style="font-size:1.05rem">${escapeHtml(h.identity.name)}</strong>
                <span class="lock-badge">🔒 LOCKED</span>
              </div>
              <div style="font-size:0.8rem; color:${arch.accentColor}; font-weight:700">${escapeHtml(arch.name)} · ${escapeHtml(h.identity.species.toUpperCase())}</div>
              <div style="font-size:0.78rem; color:var(--muted); line-height:1.45">
                Lv ${h.level} · Force Lv ${h.forceLevel} · Tech Lv ${h.techLevel}<br/>
                Planet: <strong style="color:var(--text)">${escapeHtml(planet.name)}</strong><br/>
                Credits: ${h.credits} · Ships: ${h.ownedShips.length} · Weapons: ${h.weapons.length}
                ${dirty ? '<br/><span style="color:var(--accent-amber)">● Unsynced offline progress</span>' : ''}
              </div>
              <div class="row" style="margin-top:4px">
                <button class="btn-primary js-play-online" data-id="${h.id}" style="flex:1">${loggedIn ? 'Play Online' : 'Play (Offline)'}</button>
                ${loggedIn ? `<button class="js-play-offline" data-id="${h.id}" title="Play solo offline & sync later">Solo</button>` : ''}
                <button class="btn-danger js-delete-hero" data-id="${h.id}" title="Delete hero slot">✕</button>
              </div>
            </article>
          `;
        }).join('')}
      </div>
    `;
  }

  private renderCreator(): string {
    const arch = ARCHETYPES[this.selectedArchetype];
    return `
      <div style="background:rgba(255,174,66,0.1); border:1px solid rgba(255,174,66,0.45); border-radius:10px; padding:10px 12px; font-size:0.82rem;">
        <strong>⚠ Identity Lock Notice:</strong> Once forged, a hero's <strong>Name, Archetype, Species, and Appearance</strong> cannot be changed later. Create multiple hero slots to try every playstyle!
      </div>

      <div class="grid-2">
        <label class="field">Hero Name
          <input id="create-name" type="text" maxlength="24" value="${escapeHtml(this.draftName)}" placeholder="e.g. Ahsoka Vane" />
        </label>
        <label class="field">Species
          <select id="create-species">
            ${SPECIES_LIST.map((sp) => `<option value="${sp.id}" ${sp.id === this.selectedSpecies ? 'selected' : ''}>${escapeHtml(sp.name)} — ${escapeHtml(sp.description)}</option>`).join('')}
          </select>
        </label>
      </div>

      <div class="field">Choose Archetype (Origin &amp; Playstyle)</div>
      <div class="arch-grid">
        ${ARCHETYPE_LIST.map((a) => `
          <button type="button" class="arch-option ${a.id === this.selectedArchetype ? 'active' : ''}" data-arch="${a.id}">
            <strong style="color:${a.accentColor}">${escapeHtml(a.name)}</strong>
            <span style="font-size:0.74rem; color:var(--muted)">${escapeHtml(a.subtitle)}</span>
            <span style="font-size:0.7rem; color:#d8e6ff; margin-top:2px">${escapeHtml(a.perks[0])}</span>
          </button>
        `).join('')}
      </div>

      <div style="background:rgba(5,10,20,0.72); border:1px solid var(--border); border-radius:10px; padding:12px 14px; font-size:0.82rem;">
        <div style="color:${arch.accentColor}; font-weight:800; margin-bottom:4px">${escapeHtml(arch.name)} — Origin Lore (Starts on ${escapeHtml(PLANETS[arch.startingPlanet].name)})</div>
        <p style="color:#e6eefc; font-style:italic; line-height:1.45; margin-bottom:6px">"${escapeHtml(arch.originStory)}"</p>
        <div style="font-size:0.76rem; color:var(--accent-amber); margin-bottom:6px"><strong>Starting Gear:</strong> ${escapeHtml(arch.startingGearSummary)}</div>
        <div class="row-wrap">
          ${arch.perks.map((p) => `<span class="status-pill">${escapeHtml(p)}</span>`).join('')}
        </div>
      </div>

      <div class="row-wrap">
        <label class="field">Armor / Primary <input id="create-color-1" type="color" value="${this.draftPrimaryColor || arch.accentColor}" style="height:36px; width:68px; padding:2px" /></label>
        <label class="field">Trim / Visor <input id="create-color-2" type="color" value="${this.draftSecondaryColor}" style="height:36px; width:68px; padding:2px" /></label>
        <label class="field">Saber Crystal
          <select id="create-crystal">
            <option value="#2bd2ff" ${this.draftCrystalColor === '#2bd2ff' ? 'selected' : ''}>Ilum Azure Guardian</option>
            <option value="#39ff7f" ${this.draftCrystalColor === '#39ff7f' ? 'selected' : ''}>Consular Emerald</option>
            <option value="#bf5bff" ${this.draftCrystalColor === '#bf5bff' ? 'selected' : ''}>Windu Amethyst</option>
            <option value="#ff2b3f" ${this.draftCrystalColor === '#ff2b3f' ? 'selected' : ''}>Sith Crimson</option>
            <option value="#ffcf33" ${this.draftCrystalColor === '#ffcf33' ? 'selected' : ''}>Temple Sentinel Gold</option>
            <option value="#eaf6ff" ${this.draftCrystalColor === '#eaf6ff' ? 'selected' : ''}>Purified Ahsoka Silver</option>
          </select>
        </label>
      </div>

      <div class="row">
        <button id="btn-forge-hero" class="btn-green" style="flex:1">Forge Hero, Lock Identity &amp; Watch Intro Crawl</button>
      </div>
    `;
  }

  private bindEvents(): void {
    const serverInput = this.root.querySelector<HTMLInputElement>('#input-server-url');
    this.root.querySelector('#btn-ping-server')?.addEventListener('click', async () => {
      if (serverInput) this.sync.setServerUrl(serverInput.value);
      this.serverStatusText = 'Pinging server...';
      this.render();
      try {
        const health = await this.sync.ping();
        this.serverStatusKind = 'online';
        this.serverStatusText = `Connected: ${health.serverName} · v${health.version} · ${health.onlinePlayers} online · ${health.planets.length} planets`;
      } catch (err) {
        this.serverStatusKind = 'error';
        this.serverStatusText = `Could not reach ${this.sync.baseUrl} (${err instanceof Error ? err.message : 'offline'}). You can still play Offline!`;
      }
      this.render();
    });

    this.root.querySelector('#btn-sync-now')?.addEventListener('click', async () => {
      let syncedCount = 0;
      for (const h of [...this.store.state.heroes]) {
        const res = await this.sync.syncHero(h);
        if (res) syncedCount++;
      }
      this.serverStatusText = `Cloud Sync complete: ${syncedCount}/${this.store.state.heroes.length} heroes synced!`;
      this.serverStatusKind = syncedCount > 0 || this.store.state.heroes.length === 0 ? 'online' : 'error';
      this.render();
    });

    this.root.querySelector('#tab-register')?.addEventListener('click', () => {
      this.authMode = 'register';
      this.authMessage = '';
      this.render();
    });
    this.root.querySelector('#tab-login')?.addEventListener('click', () => {
      this.authMode = 'login';
      this.authMessage = '';
      this.render();
    });

    this.root.querySelector('#btn-auth-submit')?.addEventListener('click', async () => {
      if (serverInput) this.sync.setServerUrl(serverInput.value);
      const user = this.root.querySelector<HTMLInputElement>('#input-username')?.value.trim() || '';
      const pass = this.root.querySelector<HTMLInputElement>('#input-password')?.value || '';
      try {
        if (this.authMode === 'register') await this.sync.register(user, pass);
        else await this.sync.login(user, pass);
        await this.sync.fetchHeroes();
        this.serverStatusKind = 'online';
        this.serverStatusText = `Authenticated on ${this.store.state.serverName}`;
        this.authMessage = '';
      } catch (err) {
        this.authMessage = err instanceof Error ? err.message : 'Auth failed.';
        this.serverStatusKind = 'error';
      }
      this.render();
    });

    this.root.querySelector('#btn-logout')?.addEventListener('click', () => {
      this.sync.logout();
      this.serverStatusKind = 'offline';
      this.serverStatusText = 'Signed out — offline local mode active.';
      this.render();
    });

    this.root.querySelector('#btn-toggle-creator')?.addEventListener('click', () => {
      this.showCreator = !this.showCreator;
      this.render();
    });
    this.root.querySelector('#btn-empty-create')?.addEventListener('click', () => {
      this.showCreator = true;
      this.render();
    });

    this.root.querySelector<HTMLInputElement>('#create-name')?.addEventListener('input', (e) => {
      this.draftName = (e.target as HTMLInputElement).value;
    });
    this.root.querySelector<HTMLInputElement>('#create-color-1')?.addEventListener('input', (e) => {
      this.draftPrimaryColor = (e.target as HTMLInputElement).value;
    });
    this.root.querySelector<HTMLInputElement>('#create-color-2')?.addEventListener('input', (e) => {
      this.draftSecondaryColor = (e.target as HTMLInputElement).value;
    });
    this.root.querySelector<HTMLSelectElement>('#create-crystal')?.addEventListener('change', (e) => {
      this.draftCrystalColor = (e.target as HTMLSelectElement).value;
    });

    this.root.querySelectorAll<HTMLButtonElement>('[data-arch]').forEach((btn) => {
      btn.addEventListener('click', () => {
        this.draftName = this.root.querySelector<HTMLInputElement>('#create-name')?.value ?? this.draftName;
        this.draftSecondaryColor = this.root.querySelector<HTMLInputElement>('#create-color-2')?.value ?? this.draftSecondaryColor;
        this.draftCrystalColor = this.root.querySelector<HTMLSelectElement>('#create-crystal')?.value ?? this.draftCrystalColor;
        this.selectedArchetype = btn.dataset.arch as HeroArchetype;
        this.draftPrimaryColor = ARCHETYPES[this.selectedArchetype].accentColor;
        this.render();
      });
    });

    this.root.querySelector<HTMLSelectElement>('#create-species')?.addEventListener('change', (e) => {
      this.selectedSpecies = (e.target as HTMLSelectElement).value as HeroSpecies;
    });

    this.root.querySelector('#btn-forge-hero')?.addEventListener('click', async () => {
      const name = this.root.querySelector<HTMLInputElement>('#create-name')?.value.trim() || 'Rim Wanderer';
      const species = (this.root.querySelector<HTMLSelectElement>('#create-species')?.value || this.selectedSpecies) as HeroSpecies;
      const primaryColor = this.root.querySelector<HTMLInputElement>('#create-color-1')?.value || '#38bdf8';
      const secondaryColor = this.root.querySelector<HTMLInputElement>('#create-color-2')?.value || '#ff9f43';
      const saberCrystalColor = this.root.querySelector<HTMLSelectElement>('#create-crystal')?.value || '#2bd2ff';

      try {
        if (this.store.state.token) {
          await this.sync.createHero({
            name,
            archetype: this.selectedArchetype,
            species,
            primaryColor,
            secondaryColor,
            skinColor: SPECIES_LIST.find((s) => s.id === species)?.defaultSkin || '#d9a985',
            saberCrystalColor,
          });
        } else {
          const offlineHero = createNewHero({
            accountId: 'offline_local',
            name,
            archetype: this.selectedArchetype,
            species,
            primaryColor,
            secondaryColor,
            saberCrystalColor,
          });
          this.store.upsertHero(offlineHero, true);
        }
        this.draftName = '';
        this.draftPrimaryColor = null;
        this.showCreator = false;
        this.render();
      } catch (err) {
        this.serverStatusText = err instanceof Error ? err.message : 'Failed to create hero.';
        this.serverStatusKind = 'error';
        this.render();
      }
    });

    this.root.querySelectorAll<HTMLButtonElement>('.js-play-online').forEach((btn) => {
      btn.addEventListener('click', () => {
        const hero = this.store.state.heroes.find((h) => h.id === btn.dataset.id);
        if (!hero) return;
        const mode = this.store.state.token ? 'online' : 'offline';
        this.hide();
        this.cb.onEnterGame(hero, mode);
      });
    });

    this.root.querySelectorAll<HTMLButtonElement>('.js-play-offline').forEach((btn) => {
      btn.addEventListener('click', () => {
        const hero = this.store.state.heroes.find((h) => h.id === btn.dataset.id);
        if (!hero) return;
        this.hide();
        this.cb.onEnterGame(hero, 'offline');
      });
    });

    this.root.querySelectorAll<HTMLButtonElement>('.js-delete-hero').forEach((btn) => {
      btn.addEventListener('click', async () => {
        const id = btn.dataset.id!;
        if (!confirm('Delete this hero slot permanently? This cannot be undone.')) return;
        await this.sync.deleteHero(id);
        this.render();
      });
    });
  }
}

export function escapeHtml(str: string): string {
  return String(str)
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;')
    .replace(/"/g, '&quot;')
    .replace(/'/g, '&#39;');
}
