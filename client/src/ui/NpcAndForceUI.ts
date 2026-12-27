import {
  LORE_ENTRIES,
  OPTIONAL_MISSIONS,
  RESOURCE_META,
  getForceUnlocks,
  type HeroProfile,
  type ResourceKey,
} from '@starfront/shared';
import type { NpcEntity } from '../engine/PlanetGenerator';
import { escapeHtml } from './LaunchAndHeroUI';

export class NpcAndForceUI {
  private npcDialog: HTMLDialogElement;
  private forceDialog: HTMLDialogElement;
  private missionsDialog: HTMLDialogElement;
  private helpDialog: HTMLDialogElement;
  private focusAnimId = 0;
  private logTab: 'missions' | 'lore' = 'missions';

  constructor(
    npcDialog: HTMLDialogElement,
    forceDialog: HTMLDialogElement,
    missionsDialog: HTMLDialogElement,
    helpDialog: HTMLDialogElement
  ) {
    this.npcDialog = npcDialog;
    this.forceDialog = forceDialog;
    this.missionsDialog = missionsDialog;
    this.helpDialog = helpDialog;
    for (const d of [npcDialog, forceDialog, missionsDialog, helpDialog]) {
      d.addEventListener('close', () => {
        d.returnValue = '';
        if (d === forceDialog) cancelAnimationFrame(this.focusAnimId);
      });
    }
  }

  public openForceSanctuary(
    hero: HeroProfile,
    droneActive: boolean,
    onMeditate: (alignmentDelta: number, xp: number) => void,
    onToggleDrone: () => void
  ): void {
    let cursorPos = 10;
    let dir = 1;
    let resonance: 'light' | 'gray' | 'dark' = 'light';

    const draw = () => {
      const unlocks = getForceUnlocks(hero.forceLevel, hero.alignment);
      this.forceDialog.innerHTML = `
        <div class="dlg-header">
          <h1 id="force-title">Force Training Sanctuary</h1>
          <form method="dialog"><button class="dlg-close" value="close" autofocus>Close</button></form>
        </div>
        <div class="dlg-body">
          <div class="hud-chip row" style="justify-content:space-between; flex-wrap:wrap">
            <div><strong>Force Level ${hero.forceLevel}</strong> (${hero.forceXp} XP) · Alignment: <strong>${hero.alignment}</strong></div>
            <div>${hero.forceLevel >= 3 ? '<span class="status-pill online">Force Leap (Double Jump) UNLOCKED!</span>' : '<span class="status-pill">Reach Force Lv 3 to unlock Double Jump!</span>'}</div>
          </div>
          <div class="panel-card">
            <div class="panel-title"><span>1. Meditation Focus Trial</span></div>
            <p style="font-size:0.82rem; color:var(--muted)">Choose your resonance, then click <strong>Align Focus</strong> when the pulsing node enters the emerald center zone!</p>
            <div class="tabs">
              <button class="tab-btn ${resonance === 'light' ? 'active' : ''} js-res" data-res="light">Light Side (+12)</button>
              <button class="tab-btn ${resonance === 'gray' ? 'active' : ''} js-res" data-res="gray">Balance / Gray</button>
              <button class="tab-btn ${resonance === 'dark' ? 'active' : ''} js-res" data-res="dark">Dark Side (-12)</button>
            </div>
            <div class="focus-track"><div class="focus-zone"></div><div id="focus-cursor" class="focus-cursor" style="left:${cursorPos}%"></div></div>
            <button id="btn-align-focus" class="btn-green">Align Force Focus!</button>
          </div>
          <div class="panel-card">
            <div class="panel-title"><span>2. Marksman-H Training Drone (Live 3D Deflect Practice)</span></div>
            <p style="font-size:0.82rem; color:var(--muted)">Spawns an orbiting remote firing harmless stun bolts. Equip your Lightsaber (Slot 1) and hold <strong>RMB</strong> to deflect them for huge Force XP — or press <strong>U</strong> / Middle-Click to Saber Throw!</p>
            <button id="btn-toggle-drone" class="btn-primary">${droneActive ? 'Stow Training Drone' : 'Deploy Training Drone'}</button>
          </div>
          <div class="row-wrap">
            ${unlocks.map((u) => `<span class="status-pill online">[${escapeHtml(u.keyHint)}] ${escapeHtml(u.name)}</span>`).join('')}
          </div>
        </div>
      `;

      this.forceDialog.querySelectorAll<HTMLButtonElement>('.js-res').forEach((b) => {
        b.onclick = () => {
          resonance = b.dataset.res as typeof resonance;
          this.forceDialog.querySelectorAll('.js-res').forEach((x) => x.classList.remove('active'));
          b.classList.add('active');
        };
      });
      this.forceDialog.querySelector('#btn-align-focus')?.addEventListener('click', () => {
        const hit = cursorPos >= 36 && cursorPos <= 64;
        onMeditate(resonance === 'light' ? 12 : resonance === 'dark' ? -12 : 0, hit ? 85 : 35);
        draw();
      });
      this.forceDialog.querySelector('#btn-toggle-drone')?.addEventListener('click', () => {
        onToggleDrone();
        this.forceDialog.close();
      });
    };

    draw();
    if (!this.forceDialog.open) this.forceDialog.showModal();
    const step = () => {
      if (!this.forceDialog.open) return;
      cursorPos += dir * 1.45;
      if (cursorPos >= 96) dir = -1;
      if (cursorPos <= 2) dir = 1;
      const el = this.forceDialog.querySelector<HTMLElement>('#focus-cursor');
      if (el) el.style.left = `${cursorPos}%`;
      this.focusAnimId = requestAnimationFrame(step);
    };
    this.focusAnimId = requestAnimationFrame(step);
  }

  public openNpc(
    npc: NpcEntity,
    hero: HeroProfile,
    onUpdate: (hero: HeroProfile, msg: string) => void,
    onOpenTab: (tab: 'force' | 'craft' | 'armor' | 'droid') => void
  ): void {
    const items = Object.keys(RESOURCE_META) as ResourceKey[];
    const pm = npc.priceMultiplier || 1.0;

    this.npcDialog.innerHTML = `
      <div class="dlg-header">
        <h1 id="npc-title">${escapeHtml(npc.name)} — ${escapeHtml(npc.title)} (Tier ${npc.tier})</h1>
        <form method="dialog"><button class="dlg-close" value="close" autofocus>Close</button></form>
      </div>
      <div class="dlg-body">
        <div class="hud-chip">
          <div style="color:var(--accent-amber); font-size:0.78rem; margin-bottom:4px"><strong>${escapeHtml(npc.settlementName)}</strong> · Specialty: ${escapeHtml(npc.specialty)} · Price Rate: ×${pm.toFixed(2)}</div>
          ${npc.role === 'force_master'
            ? '"The Force whispers across every star. Meditate with me or face the Marksman-H drone."'
            : npc.role === 'armorsmith'
            ? `"Welcome to the forge. ${npc.tier === 3 ? 'As a Master Armorsmith, anything forged here gains +10% quality!' : 'Basic plating here — Mandalore holds the finest Beskar forge.'}"`
            : npc.role === 'weaponsmith'
            ? '"Custom blasters, Kyber hilts, thermal optics — bring the alloy and Tech skill."'
            : npc.role === 'droid_engineer'
            ? '"Need a BD buddy, Astromech medic, or IG striker? Use my Fabricator right here!"'
            : npc.role === 'slicer'
            ? '"Holo-Glasses with built-in minimaps, microchips, and black-market upgrades — all right here."'
            : npc.role === 'merchant'
            ? '"Fair credits for salvage, Beskar, or Kyber crystals. Prices vary across planets!"'
            : '"Optional lore contracts on the holo-board — or wander the galaxy completely free."'}
        </div>
        <div class="row-wrap">
          ${npc.role === 'force_master' ? `<button id="npc-go-force" class="btn-primary">Open Force Sanctuary</button>` : ''}
          ${npc.role === 'armorsmith' ? `<button id="npc-go-armor" class="btn-amber">Open Armorsmith Forge (T${npc.tier})</button>` : ''}
          ${npc.role === 'weaponsmith' || npc.role === 'slicer' ? `<button id="npc-go-craft" class="btn-primary">Open Weapon Forge</button>` : ''}
          ${npc.role === 'droid_engineer' ? `<button id="npc-go-droid" class="btn-green">Open Mini-Droid Fabricator</button>` : ''}
          <span class="status-pill">Credits: <strong>${hero.credits} CR</strong></span>
        </div>
        ${npc.role === 'merchant' ? `
          <div class="grid-2">
            ${items.map((k) => {
              const m = RESOURCE_META[k];
              const buy = Math.max(1, Math.round(m.buyPrice * pm));
              const sell = Math.max(1, Math.round(m.sellPrice / Math.max(0.75, pm * 0.92)));
              const qty = hero.inventory[k] ?? 0;
              return `
                <div class="hero-card">
                  <div class="row" style="justify-content:space-between">
                    <strong>${escapeHtml(m.name)}</strong>
                    <span>Owned: ${qty}</span>
                  </div>
                  <div class="row">
                    <button class="btn-green js-buy" data-res="${k}" data-p="${buy}" ${hero.credits >= buy ? '' : 'disabled'}>Buy (${buy} CR)</button>
                    <button class="js-sell" data-res="${k}" data-p="${sell}" ${qty > 0 ? '' : 'disabled'}>Sell (+${sell} CR)</button>
                  </div>
                </div>
              `;
            }).join('')}
          </div>
        ` : ''}
      </div>
    `;

    this.npcDialog.querySelector('#npc-go-force')?.addEventListener('click', () => { this.npcDialog.close(); onOpenTab('force'); });
    this.npcDialog.querySelector('#npc-go-armor')?.addEventListener('click', () => { this.npcDialog.close(); onOpenTab('armor'); });
    this.npcDialog.querySelector('#npc-go-craft')?.addEventListener('click', () => { this.npcDialog.close(); onOpenTab('craft'); });
    this.npcDialog.querySelector('#npc-go-droid')?.addEventListener('click', () => { this.npcDialog.close(); onOpenTab('droid'); });
    this.npcDialog.querySelectorAll<HTMLButtonElement>('.js-buy').forEach((b) => {
      b.onclick = () => {
        const k = b.dataset.res as ResourceKey;
        const p = Number(b.dataset.p);
        if (hero.credits < p) return;
        hero.credits -= p;
        hero.inventory[k] = (hero.inventory[k] ?? 0) + 1;
        onUpdate(hero, `Bought 1× ${RESOURCE_META[k].name} for ${p} CR!`);
        this.openNpc(npc, hero, onUpdate, onOpenTab);
      };
    });
    this.npcDialog.querySelectorAll<HTMLButtonElement>('.js-sell').forEach((b) => {
      b.onclick = () => {
        const k = b.dataset.res as ResourceKey;
        const p = Number(b.dataset.p);
        if ((hero.inventory[k] ?? 0) <= 0) return;
        hero.inventory[k] -= 1;
        hero.credits += p;
        onUpdate(hero, `Sold 1× ${RESOURCE_META[k].name} for ${p} CR!`);
        this.openNpc(npc, hero, onUpdate, onOpenTab);
      };
    });
    if (!this.npcDialog.open) this.npcDialog.showModal();
  }

  public openMissions(hero: HeroProfile, onUpdate: (hero: HeroProfile, msg: string) => void): void {
    const render = () => {
      this.missionsDialog.innerHTML = `
        <div class="dlg-header">
          <h1 id="missions-title">Galactic Lore Codex &amp; Optional Missions</h1>
          <form method="dialog"><button class="dlg-close" value="close" autofocus>Close</button></form>
        </div>
        <div class="dlg-body">
          <div class="hud-chip row-wrap" style="justify-content:space-between">
            <div><strong>${escapeHtml(hero.identity.name)}</strong> · ${escapeHtml(hero.identity.archetype)} · ${escapeHtml(hero.identity.species)} <span class="lock-badge">🔒 LOCKED</span></div>
            <div>Kills: ${hero.stats.kills} · Crits: ${hero.stats.weakspotCrits} · Throws: ${hero.stats.saberThrows ?? 0} · Armors: ${hero.stats.armorsCrafted ?? 0} · Droids: ${hero.stats.droidsCrafted ?? 0}</div>
          </div>
          <div class="tabs">
            <button class="tab-btn ${this.logTab === 'missions' ? 'active' : ''}" id="tab-log-missions">Optional Lore Missions</button>
            <button class="tab-btn ${this.logTab === 'lore' ? 'active' : ''}" id="tab-log-lore">Star Wars Lore Codex (${(hero.unlockedLoreIds ?? []).length}/${LORE_ENTRIES.length})</button>
          </div>
          ${this.logTab === 'missions' ? `
            <div class="grid-2">
              ${OPTIONAL_MISSIONS.map((m) => {
                const done = hero.completedMissionIds.includes(m.id);
                const active = hero.activeMissions.find((a) => a.missionId === m.id);
                return `
                  <div class="hero-card">
                    <div class="row" style="justify-content:space-between">
                      <strong>${escapeHtml(m.title)}</strong>
                      <span class="status-pill">${escapeHtml(m.optionalTag)}</span>
                    </div>
                    <div style="font-size:0.74rem; color:var(--accent)">${escapeHtml(m.loreArc)}</div>
                    <div style="font-size:0.8rem; color:var(--muted)">${escapeHtml(m.description)}</div>
                    <div style="font-size:0.74rem; color:#d8e6ff; font-style:italic">Hint: ${escapeHtml(m.clueHint)}</div>
                    <div style="font-size:0.78rem; color:var(--accent-amber)">Reward: ${m.rewardCredits} CR · ${m.rewardXp} XP</div>
                    ${done
                      ? '<span class="status-pill online">Completed ✓</span>'
                      : active
                      ? `<span class="status-pill">Active: ${active.progress}/${active.target}</span>`
                      : `<button class="btn-primary js-accept-mission" data-mid="${m.id}">Accept Optional Mission</button>`
                    }
                  </div>
                `;
              }).join('')}
            </div>
          ` : `
            <div class="panel-card" style="border-color:var(--accent-amber)">
              <div class="panel-title"><span>Your Character Origin Story</span></div>
              <p style="font-size:0.86rem; line-height:1.55; font-style:italic">"${escapeHtml(hero.identity.originStory || 'A wandering soul of the Outer Rim.')}"</p>
            </div>
            <div class="grid-2">
              ${LORE_ENTRIES.map((le) => {
                const unlocked = (hero.unlockedLoreIds ?? []).includes(le.id);
                return `
                  <div class="hero-card" style="opacity:${unlocked ? 1 : 0.72}">
                    <div class="row" style="justify-content:space-between">
                      <strong>${escapeHtml(le.title)}</strong>
                      <span class="status-pill">${escapeHtml(le.era)}</span>
                    </div>
                    <div style="font-size:0.78rem; color:var(--accent-amber)">${escapeHtml(le.summary)}</div>
                    <p style="font-size:0.8rem; color:var(--muted); line-height:1.45">${unlocked ? escapeHtml(le.body) : 'Complete related lore missions or explore this planet to unlock the full archive entry.'}</p>
                  </div>
                `;
              }).join('')}
            </div>
          `}
        </div>
      `;

      this.missionsDialog.querySelector('#tab-log-missions')?.addEventListener('click', () => { this.logTab = 'missions'; render(); });
      this.missionsDialog.querySelector('#tab-log-lore')?.addEventListener('click', () => { this.logTab = 'lore'; render(); });
      this.missionsDialog.querySelectorAll<HTMLButtonElement>('.js-accept-mission').forEach((b) => {
        b.onclick = () => {
          const m = OPTIONAL_MISSIONS.find((x) => x.id === b.dataset.mid);
          if (!m) return;
          hero.activeMissions.push({ missionId: m.id, progress: 0, target: m.target, subStep: 0, acceptedAt: new Date().toISOString() });
          onUpdate(hero, `Accepted optional mission: ${m.title}`);
          render();
        };
      });
    };
    render();
    if (!this.missionsDialog.open) this.missionsDialog.showModal();
  }

  public openHelp(): void {
    this.helpDialog.innerHTML = `
      <div class="dlg-header">
        <h1 id="help-title">Controls &amp; Outer Rim Guide</h1>
        <form method="dialog"><button class="dlg-close" value="close" autofocus>Close</button></form>
      </div>
      <div class="dlg-body" style="font-size:0.86rem; line-height:1.6">
        <div class="grid-2">
          <div>
            <strong>Movement &amp; Combat Feel</strong><br/>
            <code>WASD</code> Move / Pilot Ship · <code>Shift</code> Sprint / Boost<br/>
            <code>Q</code> / <code>Alt</code> Momentum Dodge Dash!<br/>
            <code>U</code> or <code>Middle-Click</code> Boomerang Lightsaber Throw!<br/>
            <code>Space</code> Jump · <code>Space ×2</code> Force Leap (Lv 3+) · Hold for Jetpack<br/>
            <code>V</code> First-Person / Third-Person Camera
          </div>
          <div>
            <strong>Smart Systems &amp; Voice Comms</strong><br/>
            <code>T</code> Helmet / Holo-Glasses Visor · <code>F</code> Mark Enemy<br/>
            <code>N</code> Full 600×600m Sector Map · <code>I</code> A.R.I.A.-7 Holo-AI<br/>
            <code>P</code> Holo-Phone Voice Chat &amp; SOS Rescue Beacons<br/>
            <code>Z / X / C / G</code> Force Push / Pull / Sense / Ultimate
          </div>
          <div>
            <strong>Crafting, Building &amp; Ships</strong><br/>
            <code>K</code> Weapons, Armorsmith, Helmets/Glasses &amp; Mini-Droids<br/>
            <code>B</code> / <code>4</code> Build Mode (on planets OR ship deck!)<br/>
            <code>J</code> Modular Ship Designer · <code>H</code> 8-Planet Hyperspace Map<br/>
            <code>E</code> Interact / Board Ship / Revive Teammate · <code>L</code> Land Ship
          </div>
          <div>
            <strong>Anti-Strand Rules</strong><br/>
            No free teleport! If stranded: ask a friend via <code>P</code> Holo-Phone SOS Rescue Beacon — or press <code>Esc</code> → <strong>Return Home</strong> (resets enemy HP &amp; active sub-mission steps while keeping ALL progress).
          </div>
        </div>
      </div>
    `;
    if (!this.helpDialog.open) this.helpDialog.showModal();
  }
}
