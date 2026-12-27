import { getForceUnlocks } from '@starfront/shared';
import type { HudSnapshot } from '../engine/GameWorld';
import { escapeHtml } from './LaunchAndHeroUI';
import type { MapUI } from './MapUI';

export interface HudCallbacks {
  onOpenModal: (modal: 'craft' | 'armor' | 'droid' | 'ship' | 'galaxy' | 'force' | 'missions' | 'map' | 'ai' | 'phone' | 'pause' | 'help') => void;
  onSyncNow: () => void;
  onBackToHangar: () => void;
  onSendChat: (text: string) => void;
  onToggleMute: () => boolean;
  onSelectSlot: (slot: number) => void;
  onRespawnHome: () => void;
  onAcceptCall: () => void;
  onDeclineCall: () => void;
}

export class HudUI {
  private root: HTMLElement;
  private cb: HudCallbacks;
  private mapUi: MapUI;
  private chatMessages: { from: string; text: string; archetype: string }[] = [];
  private netLabel = 'Offline';
  private syncLabel = 'Local';
  private incomingCaller: string | null = null;
  private initialized = false;
  private muted = false;

  constructor(root: HTMLElement, mapUi: MapUI, cb: HudCallbacks) {
    this.root = root;
    this.mapUi = mapUi;
    this.cb = cb;
  }

  public setNetworkStatus(netLabel: string, syncLabel: string): void {
    this.netLabel = netLabel;
    this.syncLabel = syncLabel;
  }

  public setIncomingCall(callerName: string | null): void {
    this.incomingCaller = callerName;
    const el = this.root.querySelector<HTMLElement>('#hud-call-alert');
    if (!el) return;
    if (callerName) {
      el.style.display = 'flex';
      el.innerHTML = `<strong>📞 ${escapeHtml(callerName)} calling...</strong> <button id="hud-call-yes" class="btn-green">Answer</button> <button id="hud-call-no" class="btn-danger">Decline</button>`;
      el.querySelector('#hud-call-yes')?.addEventListener('click', () => this.cb.onAcceptCall());
      el.querySelector('#hud-call-no')?.addEventListener('click', () => this.cb.onDeclineCall());
    } else {
      el.style.display = 'none';
    }
  }

  public pushChat(from: string, text: string, archetype: string): void {
    this.chatMessages.push({ from, text, archetype });
    if (this.chatMessages.length > 24) this.chatMessages.shift();
    this.renderChatLog();
  }

  public show(): void {
    this.root.style.display = 'block';
    if (!this.initialized) {
      this.buildSkeleton();
      this.initialized = true;
    }
  }

  public hide(): void {
    this.root.style.display = 'none';
  }

  private buildSkeleton(): void {
    this.root.innerHTML = `
      <div id="hud-visor" class="visor-frame"></div>
      <div id="hud-markers"></div>
      <div id="hud-popups"></div>
      <div class="crosshair"></div>
      <div id="hud-toast" class="hud-toast" style="display:none"></div>
      <div id="hud-call-alert" class="hud-call-alert interactive" style="display:none"></div>
      <div id="hud-build-banner" class="build-banner" style="display:none"></div>
      <div id="hud-prompt" class="hud-prompt" style="display:none"></div>
      <div id="hud-downed" class="downed-overlay" style="display:none"></div>

      <div class="hud-top-left">
        <div class="hud-chip" id="hud-location"></div>
        <div class="hud-chip interactive row-wrap" style="gap:5px; max-width:680px">
          <button id="hud-btn-craft">⚒ Craft [K]</button>
          <button id="hud-btn-armor">🛡 Armor</button>
          <button id="hud-btn-droid">🤖 Droid</button>
          <button id="hud-btn-ship">🚀 Ship [J]</button>
          <button id="hud-btn-galaxy">✦ Galaxy [H]</button>
          <button id="hud-btn-map">🗺 Map [N]</button>
          <button id="hud-btn-ai">◎ AI [I]</button>
          <button id="hud-btn-phone">📞 Phone [P]</button>
          <button id="hud-btn-force">◈ Force</button>
          <button id="hud-btn-missions">▤ Lore [M]</button>
        </div>
      </div>

      <div class="hud-top-right">
        <div class="hud-chip row interactive" style="gap:7px">
          <span id="hud-fps" style="font-family:var(--font-mono); font-size:0.74rem; color:var(--accent-green)">60 FPS</span>
          <span id="hud-net-pill" class="status-pill offline"></span>
          <button id="hud-btn-sync" title="Cloud sync progress">↻ Sync</button>
          <button id="hud-btn-mute" title="Mute audio">🔊</button>
          <button id="hud-btn-pause" title="Pause Menu (Esc)">Menu</button>
        </div>
        <div class="hud-chip" id="hud-credits"></div>
        <div class="minimap-wrap interactive" title="Helmet / Holo-Glasses Minimap (Press N for Full Sector Map)">
          <canvas id="hud-minimap" width="132" height="132"></canvas>
          <span class="minimap-tag">MAP [N]</span>
        </div>
      </div>

      <div class="chat-box interactive">
        <div id="hud-chat-log" class="chat-log"></div>
        <input id="hud-chat-input" type="text" placeholder="Press Enter to chat with squad..." maxlength="220" style="padding:5px 9px; font-size:0.78rem" />
      </div>

      <div class="hud-bottom-left" id="hud-vitals"></div>
      <div class="hud-hotbar interactive" id="hud-hotbar"></div>
      <div class="hud-bottom-right"><div class="hud-chip" id="hud-abilities"></div></div>
    `;

    this.root.querySelector('#hud-btn-craft')?.addEventListener('click', () => this.cb.onOpenModal('craft'));
    this.root.querySelector('#hud-btn-armor')?.addEventListener('click', () => this.cb.onOpenModal('armor'));
    this.root.querySelector('#hud-btn-droid')?.addEventListener('click', () => this.cb.onOpenModal('droid'));
    this.root.querySelector('#hud-btn-ship')?.addEventListener('click', () => this.cb.onOpenModal('ship'));
    this.root.querySelector('#hud-btn-galaxy')?.addEventListener('click', () => this.cb.onOpenModal('galaxy'));
    this.root.querySelector('#hud-btn-map')?.addEventListener('click', () => this.cb.onOpenModal('map'));
    this.root.querySelector('#hud-btn-ai')?.addEventListener('click', () => this.cb.onOpenModal('ai'));
    this.root.querySelector('#hud-btn-phone')?.addEventListener('click', () => this.cb.onOpenModal('phone'));
    this.root.querySelector('#hud-btn-force')?.addEventListener('click', () => this.cb.onOpenModal('force'));
    this.root.querySelector('#hud-btn-missions')?.addEventListener('click', () => this.cb.onOpenModal('missions'));
    this.root.querySelector('#hud-btn-pause')?.addEventListener('click', () => this.cb.onOpenModal('pause'));
    this.root.querySelector('#hud-btn-sync')?.addEventListener('click', () => this.cb.onSyncNow());
    this.root.querySelector('.minimap-wrap')?.addEventListener('click', () => this.cb.onOpenModal('map'));
    this.root.querySelector('#hud-btn-mute')?.addEventListener('click', (e) => {
      this.muted = this.cb.onToggleMute();
      (e.currentTarget as HTMLButtonElement).textContent = this.muted ? '🔇' : '🔊';
    });

    const chatInput = this.root.querySelector<HTMLInputElement>('#hud-chat-input');
    chatInput?.addEventListener('keydown', (e) => {
      if (e.key === 'Enter') {
        const val = chatInput.value.trim();
        if (val) {
          this.cb.onSendChat(val);
          chatInput.value = '';
        }
        chatInput.blur();
      }
      e.stopPropagation();
    });
    window.addEventListener('keydown', (e) => {
      if (e.key === 'Enter' && !document.querySelector('dialog[open]') && document.activeElement !== chatInput) {
        if (this.root.style.display !== 'none') chatInput?.focus();
      }
    });
    if (this.incomingCaller) this.setIncomingCall(this.incomingCaller);
  }

  private renderChatLog(): void {
    const log = this.root.querySelector('#hud-chat-log');
    if (!log) return;
    log.innerHTML = this.chatMessages.slice(-8).map((m) => `<div><strong style="color:var(--accent)">${escapeHtml(m.from)}:</strong> ${escapeHtml(m.text)}</div>`).join('');
    log.scrollTop = log.scrollHeight;
  }

  public update(snap: HudSnapshot): void {
    if (!this.initialized) this.buildSkeleton();

    const visor = this.root.querySelector('#hud-visor');
    if (visor) visor.className = `visor-frame ${snap.visorMode}`;

    const loc = this.root.querySelector('#hud-location');
    if (loc) loc.innerHTML = `<strong>${escapeHtml(snap.planetName)}</strong> · <span style="color:var(--muted)">${escapeHtml(snap.outpostName)}</span>${snap.inShip ? ' · <span style="color:var(--accent-green)">PILOTING</span>' : ''}`;

    const fpsEl = this.root.querySelector('#hud-fps');
    if (fpsEl) fpsEl.textContent = `${snap.fps} FPS`;

    const netPill = this.root.querySelector('#hud-net-pill');
    if (netPill) {
      const online = this.netLabel === 'Online';
      netPill.className = `status-pill ${online ? 'online' : 'offline'}`;
      netPill.textContent = `${online ? '●' : '○'} ${this.netLabel} · ${this.syncLabel}`;
    }

    const credits = this.root.querySelector('#hud-credits');
    if (credits) credits.innerHTML = `<strong>${snap.hero.credits} CR</strong> · Lv ${snap.hero.level} · Visor: <span style="color:var(--accent-amber)">${snap.visorMode.toUpperCase()}</span> [T] · Mark [F]`;

    const minimapCanvas = this.root.querySelector<HTMLCanvasElement>('#hud-minimap');
    if (minimapCanvas) this.mapUi.drawMinimap(minimapCanvas, snap.minimap);

    const vitals = this.root.querySelector('#hud-vitals');
    if (vitals) {
      const hpPct = Math.round((snap.hero.hp / Math.max(1, snap.hero.maxHp)) * 100);
      const fpPct = Math.round((snap.forceEnergy / Math.max(1, snap.maxForceEnergy)) * 100);
      const jetPct = Math.round(snap.jetpackFuel);
      const alignLabel = snap.hero.alignment >= 20 ? 'LIGHT' : snap.hero.alignment <= -20 ? 'DARK' : 'GRAY';
      const alignColor = snap.hero.alignment >= 20 ? '#38ef7d' : snap.hero.alignment <= -20 ? '#ff4d6d' : '#ffd166';
      vitals.innerHTML = `
        <div class="row" style="justify-content:space-between; font-size:0.78rem">
          <strong>${escapeHtml(snap.hero.identity.name)}</strong>
          <span style="color:${alignColor}; font-weight:800">${alignLabel} · F-Lv ${snap.hero.forceLevel} · T-Lv ${snap.hero.techLevel}</span>
        </div>
        <div class="bar-row"><span class="bar-label">HP</span><div class="bar-track"><div class="bar-fill" style="width:${hpPct}%; background:linear-gradient(90deg,#ef4444,#22c55e)"></div></div><span>${Math.round(snap.hero.hp)}/${snap.hero.maxHp}</span></div>
        <div class="bar-row"><span class="bar-label">FRC</span><div class="bar-track"><div class="bar-fill" style="width:${fpPct}%; background:#38bdf8"></div></div><span>${Math.round(snap.forceEnergy)}</span></div>
        ${snap.hero.hasJetpack ? `<div class="bar-row"><span class="bar-label">JET</span><div class="bar-track"><div class="bar-fill" style="width:${jetPct}%; background:#ffae42"></div></div><span>${jetPct}%</span></div>` : ''}
        ${snap.activeWeapon?.kind === 'blaster' ? `<div class="bar-row"><span class="bar-label">HT</span><div class="bar-track"><div class="bar-fill" style="width:${Math.round(snap.blasterHeat)}%; background:${snap.overheated ? '#ff2b3f' : '#ff7b29'}"></div></div><span>${snap.overheated ? 'VENT!' : `${Math.round(snap.blasterHeat)}%`}</span></div>` : ''}
      `;
    }

    const hotbar = this.root.querySelector<HTMLElement>('#hud-hotbar');
    if (hotbar) {
      const w = snap.activeWeapon;
      const medCount = snap.hero.inventory.medkit ?? 0;
      const key = `${snap.toolMode}:${w?.kind ?? ''}:${medCount}:${snap.onSpeeder}`;
      if (hotbar.dataset.key !== key) {
        hotbar.dataset.key = key;
        const slots = [
          { k: '1', label: 'Saber [U]', active: snap.toolMode === 'weapon' && w?.kind === 'lightsaber' },
          { k: '2', label: 'Blaster', active: snap.toolMode === 'weapon' && w?.kind === 'blaster' },
          { k: '3', label: 'Mine', active: snap.toolMode === 'mining' },
          { k: '4', label: 'Build [B]', active: snap.toolMode === 'build' },
          { k: '5', label: `Med (${medCount})`, active: false },
          { k: '6', label: snap.onSpeeder ? 'Ride ON' : 'Speeder', active: snap.onSpeeder },
        ];
        hotbar.innerHTML = slots.map((s) => `<button class="hotbar-slot ${s.active ? 'active' : ''}" data-slot="${s.k}"><div class="hotbar-key">[${s.k}]</div><div>${escapeHtml(s.label)}</div></button>`).join('');
        hotbar.querySelectorAll<HTMLButtonElement>('[data-slot]').forEach((b) => {
          b.onclick = () => this.cb.onSelectSlot(Number(b.dataset.slot));
        });
      }
    }

    const abilities = this.root.querySelector('#hud-abilities');
    if (abilities) {
      const unlocks = getForceUnlocks(snap.hero.forceLevel, snap.hero.alignment);
      abilities.innerHTML = snap.hero.forceAwakened
        ? `<div style="font-size:0.74rem; color:var(--muted); margin-bottom:2px">Force · ${snap.hasDoubleJump ? '<strong style="color:var(--accent-green)">Double Jump ON</strong>' : 'Double Jump @ F-Lv 3'} · Dash [Q]</div><div class="row" style="gap:6px">${unlocks.map((u) => `<span class="status-pill">${escapeHtml(u.keyHint)} ${escapeHtml(u.name.split(' ')[0])}</span>`).join('')}</div>`
        : `<span style="font-size:0.76rem; color:var(--muted)">Press <strong>◈ Force</strong> to awaken Force powers · Dash [Q]</span>`;
    }

    const toast = this.root.querySelector<HTMLElement>('#hud-toast');
    if (toast) {
      toast.style.display = snap.toast ? 'block' : 'none';
      if (snap.toast) toast.textContent = snap.toast;
    }

    const prompt = this.root.querySelector<HTMLElement>('#hud-prompt');
    if (prompt) {
      prompt.style.display = snap.nearPrompt ? 'block' : 'none';
      if (snap.nearPrompt) prompt.textContent = snap.nearPrompt;
    }

    const buildBanner = this.root.querySelector<HTMLElement>('#hud-build-banner');
    if (buildBanner) {
      if (snap.buildEnabled) {
        buildBanner.style.display = 'block';
        buildBanner.innerHTML = `<strong>BUILD MODE: ${escapeHtml(snap.buildPieceName)}</strong> (${escapeHtml(snap.buildCost)}) ${snap.buildOnShip ? '· <span style="color:var(--accent)">ATTACHING TO SHIP DECK</span>' : ''} <br/><span style="color:var(--muted); font-size:0.74rem">LMB Place · RMB Dismantle (100% refund) · Q/E or Wheel Cycle · R Rotate · B Exit</span>`;
      } else {
        buildBanner.style.display = 'none';
      }
    }

    const downedEl = this.root.querySelector<HTMLElement>('#hud-downed');
    if (downedEl) {
      if (snap.downed) {
        downedEl.style.display = 'flex';
        downedEl.innerHTML = `
          <h2 style="font-size:2rem; color:#ff4d6d; text-shadow:0 2px 12px #000">YOU ARE DOWNED</h2>
          <p style="font-weight:700">Wait for teammate/Droid Medkit revive, send SOS coords [P], or return home.</p>
          ${snap.reviveProgress > 0 ? `<div style="width:280px" class="bar-track"><div class="bar-fill" style="width:${Math.round(snap.reviveProgress * 100)}%; background:#38ef7d"></div></div>` : ''}
          <button id="btn-downed-respawn" class="btn-primary interactive" style="pointer-events:auto">Return Home (${escapeHtml(snap.hero.homeSpawn.type.toUpperCase())}) [E]</button>
        `;
        downedEl.querySelector('#btn-downed-respawn')?.addEventListener('click', () => this.cb.onRespawnHome());
      } else {
        downedEl.style.display = 'none';
      }
    }

    const markersEl = this.root.querySelector('#hud-markers');
    if (markersEl) {
      markersEl.innerHTML = snap.markers.map((m) => {
        const hpBar = m.hpRatio !== undefined
          ? `<div style="width:38px; height:3px; background:rgba(0,0,0,0.6); margin:2px auto 0"><div style="width:${Math.round(m.hpRatio * 100)}%; height:100%; background:${m.kind === 'peer' ? '#39ff9f' : '#ff4d6d'}"></div></div>`
          : '';
        const weak = m.weakspot ? `<div class="weakspot-bracket" style="left:${m.weakspot.x}px; top:${m.weakspot.y}px">${escapeHtml(m.weakspot.name)}</div>` : '';
        return `<div class="marker ${m.kind}" style="left:${m.x}px; top:${m.y}px"><div class="marker-diamond"></div><div>${escapeHtml(m.label)} · ${m.dist}m</div>${m.sub ? `<div style="color:#ffcf33; font-size:0.64rem">${escapeHtml(m.sub)}</div>` : ''}${hpBar}</div>${weak}`;
      }).join('');
    }

    const popupsEl = this.root.querySelector('#hud-popups');
    if (popupsEl) {
      popupsEl.innerHTML = snap.damagePopups.map((d) => `<div class="dmg-popup ${d.crit ? 'crit' : ''}" style="left:${d.x}px; top:${d.y}px; opacity:${d.alpha.toFixed(2)}">${escapeHtml(d.text)}</div>`).join('');
    }
  }
}
