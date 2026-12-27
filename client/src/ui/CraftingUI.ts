import {
  ARCHETYPES,
  ARMOR_MATERIALS,
  BLASTER_PARTS,
  DROID_CHASSIS,
  DROID_ROLES,
  HELMET_BLUEPRINTS,
  RESOURCE_META,
  SABER_PARTS,
  addHeroXp,
  addTechXp,
  computeCraftingCost,
  craftArmor,
  craftMiniDroid,
  craftWeapon,
  hasResources,
  makeId,
  spendResources,
  type ArmorMaterialId,
  type DroidChassisId,
  type DroidRoleId,
  type HeroProfile,
  type ResourceKey,
} from '@starfront/shared';
import { escapeHtml } from './LaunchAndHeroUI';

function formatCost(cost: Partial<Record<ResourceKey, number>>): string {
  const entries = Object.entries(cost) as [ResourceKey, number][];
  if (entries.length === 0) return 'Free';
  return entries.map(([k, v]) => `${v} ${RESOURCE_META[k]?.short ?? k}`).join(' · ');
}

export type FabricatorTab = 'blaster' | 'saber' | 'armor' | 'helmet' | 'droid' | 'gear';

export class CraftingUI {
  private dialog: HTMLDialogElement;
  private tab: FabricatorTab = 'blaster';

  constructor(dialog: HTMLDialogElement) {
    this.dialog = dialog;
    this.dialog.addEventListener('close', () => {
      this.dialog.returnValue = '';
    });
  }

  public open(
    hero: HeroProfile,
    onUpdate: (hero: HeroProfile, msg: string, goalType?: 'craft' | 'armor' | 'droid') => void,
    opts: { initialTab?: FabricatorTab; stationTier?: 1 | 2 | 3 } = {}
  ): void {
    if (opts.initialTab) this.tab = opts.initialTab;
    this.render(hero, onUpdate, opts.stationTier ?? 2);
    if (!this.dialog.open) this.dialog.showModal();
  }

  private render(
    hero: HeroProfile,
    onUpdate: (hero: HeroProfile, msg: string, goalType?: 'craft' | 'armor' | 'droid') => void,
    stationTier: 1 | 2 | 3
  ): void {
    const arch = ARCHETYPES[hero.identity.archetype];
    const discountPct = Math.round(Math.min(0.45, Math.max(0, hero.techLevel - 1) * 0.04 + arch.craftingDiscountBonus) * 100);
    const powerPct = Math.round((arch.craftingPowerBonus + Math.max(0, hero.techLevel - 1) * 0.04 + (stationTier === 3 ? 0.1 : 0)) * 100);

    const invStrip = (Object.entries(hero.inventory) as [ResourceKey, number][])
      .filter(([, v]) => v > 0)
      .map(([k, v]) => `<span class="status-pill">${RESOURCE_META[k].short}: <strong>${v}</strong></span>`)
      .join('');

    let bodyHtml = '';
    if (this.tab === 'blaster' || this.tab === 'saber') {
      const isSaber = this.tab === 'saber';
      const pool = isSaber ? SABER_PARTS : BLASTER_PARTS;
      const slotNames = isSaber ? (['hilt', 'emitter', 'crystal', 'lens'] as const) : (['receiver', 'barrel', 'core', 'optic'] as const);
      const labelMap: Record<string, string> = {
        hilt: 'Lightsaber Hilt', emitter: 'Emitter', crystal: 'Kyber Crystal', lens: 'Focusing Lens',
        receiver: 'Receiver Frame', barrel: 'Barrel', core: 'Energy Core', optic: 'Optic / Sight',
      };

      bodyHtml = `
        <div class="grid-2">
          <label class="field">Weapon Name
            <input id="craft-weapon-name" type="text" maxlength="28" value="${isSaber ? 'Outer Rim Saber' : 'Custom Blaster Mk.II'}" />
          </label>
          ${slotNames.map((slot) => `
            <label class="field">${labelMap[slot]}
              <select id="craft-part-${slot}">
                ${pool.filter((p) => p.slot === slot).map((p) => `<option value="${p.id}">${escapeHtml(p.name)} (${formatCost(p.cost)})</option>`).join('')}
              </select>
            </label>
          `).join('')}
        </div>
        <div id="craft-preview" class="hud-chip" style="font-size:0.86rem"></div>
        <button id="btn-do-craft-weapon" class="btn-green">Forge ${isSaber ? 'Lightsaber' : 'Blaster'} (+Tech XP)</button>
      `;
    } else if (this.tab === 'armor') {
      bodyHtml = `
        <div class="panel-card">
          <div class="panel-title"><span>Custom Armor Designer ${stationTier === 3 ? '· ★ MASTER FORGE (+10% Quality!)' : ''}</span></div>
          <div class="grid-2">
            <label class="field">Armor Set Name <input id="armor-name" type="text" maxlength="26" value="Beskar Nomad Plate" /></label>
            <label class="field">Armor Material
              <select id="armor-mat">
                ${ARMOR_MATERIALS.map((m) => `<option value="${m.id}">${escapeHtml(m.name)} (+${Math.round(m.armorBonus * 100)}% ARM / +${m.shieldBonus} HP · ${formatCost(m.cost)})</option>`).join('')}
              </select>
            </label>
          </div>
          <div class="row-wrap">
            <label class="field">Primary Color <input id="armor-c1" type="color" value="${hero.identity.primaryColor}" style="height:34px;width:64px;padding:2px" /></label>
            <label class="field">Accent Color <input id="armor-c2" type="color" value="#ff9f43" style="height:34px;width:64px;padding:2px" /></label>
            <label class="field">Cape Color <input id="armor-cape-c" type="color" value="#2f241f" style="height:34px;width:64px;padding:2px" /></label>
            <label style="display:flex;align-items:center;gap:6px;margin-top:14px"><input id="armor-pauldrons" type="checkbox" checked /> Pauldrons</label>
            <label style="display:flex;align-items:center;gap:6px;margin-top:14px"><input id="armor-cape" type="checkbox" checked /> Cape</label>
          </div>
          <button id="btn-forge-armor" class="btn-amber">Forge &amp; Equip Custom Armor (+50 Tech XP)</button>
        </div>
        <div class="row-wrap">
          ${(hero.armors ?? []).map((a) => `
            <button class="tab-btn ${hero.equippedArmorId === a.id ? 'active' : ''} js-equip-armor" data-id="${a.id}">
              ${escapeHtml(a.name)} (+${Math.round(a.armorBonus * 100)}% ARM)
            </button>
          `).join('')}
        </div>
      `;
    } else if (this.tab === 'helmet') {
      bodyHtml = `
        <div class="grid-2">
          ${HELMET_BLUEPRINTS.map((bp) => {
            const cost = computeCraftingCost(bp.cost, hero.techLevel, hero.identity.archetype);
            const owned = hero.helmets.find((h) => h.style === bp.style);
            const can = hasResources(hero.inventory, cost);
            return `
              <div class="hero-card">
                <div class="row" style="justify-content:space-between">
                  <strong>${escapeHtml(bp.name)}</strong>
                  <span style="color:var(--accent-amber)">+${Math.round(bp.armorBonus * 100)}% ARM</span>
                </div>
                <div style="font-size:0.8rem; color:var(--muted)">${escapeHtml(bp.description)}</div>
                <div class="row-wrap">
                  ${bp.hasMinimap ? '<span class="status-pill online">Minimap</span>' : ''}
                  ${bp.canMarkEnemies ? '<span class="status-pill online">Enemy Marking</span>' : ''}
                  ${bp.canHighlightWeakspots ? '<span class="status-pill online">Weakspot Visor</span>' : ''}
                  <span class="status-pill">Radar ${bp.radarRange}m</span>
                </div>
                <div style="font-size:0.78rem; color:var(--muted)">Cost: ${formatCost(cost)}</div>
                <div class="row">
                  ${owned
                    ? `<button class="btn-primary js-equip-helm" data-helm-id="${owned.id}" style="flex:1">${hero.equippedHelmetId === owned.id ? 'Equipped ✓' : 'Equip'}</button>`
                    : `<button class="btn-green js-craft-helm" data-bp-id="${bp.id}" ${can ? '' : 'disabled'} style="flex:1">Craft</button>`
                  }
                </div>
              </div>
            `;
          }).join('')}
        </div>
      `;
    } else if (this.tab === 'droid') {
      bodyHtml = `
        <div class="panel-card">
          <div class="panel-title"><span>Mini-Droid Fabricator (Custom Companion Robots!)</span></div>
          <div class="grid-2">
            <label class="field">Droid Name <input id="droid-name" type="text" maxlength="20" value="BD-Nova" /></label>
            <label class="field">Chassis
              <select id="droid-chassis">
                ${DROID_CHASSIS.map((c) => `<option value="${c.id}">${escapeHtml(c.name)} — ${escapeHtml(c.description)} (${formatCost(c.cost)})</option>`).join('')}
              </select>
            </label>
            <label class="field">AI Role
              <select id="droid-role">
                ${DROID_ROLES.map((r) => `<option value="${r.id}">${escapeHtml(r.name)} — ${escapeHtml(r.description)}</option>`).join('')}
              </select>
            </label>
            <div class="row">
              <label class="field">Shell Color <input id="droid-c1" type="color" value="#e2e8f0" style="height:34px;width:64px;padding:2px" /></label>
              <label class="field">Sensor Glow <input id="droid-c2" type="color" value="#38bdf8" style="height:34px;width:64px;padding:2px" /></label>
            </div>
          </div>
          <button id="btn-build-droid" class="btn-green">Assemble &amp; Deploy Mini-Droid (+50 Tech XP)</button>
        </div>
        <div class="row-wrap">
          ${(hero.droids ?? []).map((d) => `
            <button class="tab-btn ${hero.activeDroidId === d.id ? 'active' : ''} js-equip-droid" data-id="${d.id}">
              🤖 ${escapeHtml(d.name)} (${escapeHtml(d.role)}) · DMG ${d.damage} / HEAL ${d.healRate}
            </button>
          `).join('')}
        </div>
      `;
    } else {
      const gears = [
        { id: 'medkit', name: 'Bacta Medkit (×2)', desc: 'Heal +70 HP or revive downed teammates!', cost: { scrap: 2, tibanna: 1 }, owned: false },
        { id: 'jetpack', name: 'Mandalorian Jetpack', desc: 'Hold Space mid-air to soar over mountains & cities.', cost: { durasteel: 10, tibanna: 8 }, owned: hero.hasJetpack },
        { id: 'speeder', name: 'Hover Speeder Bike', desc: 'Press 6 to zoom across 600×600m planets!', cost: { durasteel: 12, scrap: 8 }, owned: hero.hasSpeeder },
        { id: 'machine_armor', name: 'Portable Armorsmith Forge Kit', desc: 'Grants materials to build an Armorsmith Forge [B] on your base or ship!', cost: { durasteel: 6, scrap: 4 }, owned: false },
        { id: 'machine_droid', name: 'Portable Droid Fabricator Kit', desc: 'Grants materials to build a Mini-Droid Fabricator [B] on your ship!', cost: { durasteel: 6, microchip: 2 }, owned: false },
      ];
      bodyHtml = `
        <div class="grid-2">
          ${gears.map((g) => {
            const c = computeCraftingCost(g.cost, hero.techLevel, hero.identity.archetype);
            const can = hasResources(hero.inventory, c);
            return `
              <div class="hero-card">
                <strong>${escapeHtml(g.name)}</strong>
                <div style="font-size:0.8rem; color:var(--muted)">${escapeHtml(g.desc)}</div>
                <div style="font-size:0.78rem">Cost: ${formatCost(c)}</div>
                <button class="btn-green js-craft-gear" data-gear="${g.id}" ${g.owned || !can ? 'disabled' : ''}>${g.owned ? 'Owned ✓' : 'Fabricate'}</button>
              </div>
            `;
          }).join('')}
        </div>
      `;
    }

    this.dialog.innerHTML = `
      <div class="dlg-header">
        <h1 id="craft-title">Fabrication Machines — Weapons, Armor, Helmets &amp; Mini-Droids</h1>
        <form method="dialog"><button class="dlg-close" value="close" autofocus>Close</button></form>
      </div>
      <div class="dlg-body">
        <div class="hud-chip row" style="justify-content:space-between; flex-wrap:wrap; gap:8px">
          <div><strong>Tech Lv ${hero.techLevel}</strong> · Cost: <strong style="color:var(--accent-green)">-${discountPct}%</strong> · Quality/Power: <strong style="color:var(--accent-amber)">+${powerPct}%</strong> · Station Tier <strong>T${stationTier}</strong></div>
          <div style="font-size:0.78rem; color:var(--muted)">${escapeHtml(arch.name)}</div>
        </div>
        <div class="row-wrap">${invStrip || '<span style="color:var(--muted)">Mine crystals &amp; ore (Slot 3) to gather materials!</span>'}</div>
        <div class="tabs">
          <button class="tab-btn ${this.tab === 'blaster' ? 'active' : ''}" data-tab="blaster">Blasters</button>
          <button class="tab-btn ${this.tab === 'saber' ? 'active' : ''}" data-tab="saber">Lightsabers</button>
          <button class="tab-btn ${this.tab === 'armor' ? 'active' : ''}" data-tab="armor">🛡 Armorsmith</button>
          <button class="tab-btn ${this.tab === 'helmet' ? 'active' : ''}" data-tab="helmet">👓 Helmets / Glasses</button>
          <button class="tab-btn ${this.tab === 'droid' ? 'active' : ''}" data-tab="droid">🤖 Mini-Droids</button>
          <button class="tab-btn ${this.tab === 'gear' ? 'active' : ''}" data-tab="gear">Gear &amp; Machines</button>
        </div>
        ${bodyHtml}
      </div>
    `;

    this.dialog.querySelectorAll<HTMLButtonElement>('[data-tab]').forEach((b) => {
      b.onclick = () => {
        this.tab = b.dataset.tab as FabricatorTab;
        this.render(hero, onUpdate, stationTier);
      };
    });

    if (this.tab === 'blaster' || this.tab === 'saber') {
      const isSaber = this.tab === 'saber';
      const getParts = () =>
        isSaber
          ? {
              receiverOrHilt: this.dialog.querySelector<HTMLSelectElement>('#craft-part-hilt')!.value,
              barrelOrEmitter: this.dialog.querySelector<HTMLSelectElement>('#craft-part-emitter')!.value,
              coreOrCrystal: this.dialog.querySelector<HTMLSelectElement>('#craft-part-crystal')!.value,
              opticOrLens: this.dialog.querySelector<HTMLSelectElement>('#craft-part-lens')!.value,
            }
          : {
              receiverOrHilt: this.dialog.querySelector<HTMLSelectElement>('#craft-part-receiver')!.value,
              barrelOrEmitter: this.dialog.querySelector<HTMLSelectElement>('#craft-part-barrel')!.value,
              coreOrCrystal: this.dialog.querySelector<HTMLSelectElement>('#craft-part-core')!.value,
              opticOrLens: this.dialog.querySelector<HTMLSelectElement>('#craft-part-optic')!.value,
            };

      const updatePreview = () => {
        const name = this.dialog.querySelector<HTMLInputElement>('#craft-weapon-name')?.value || 'Custom';
        const out = craftWeapon(isSaber ? 'lightsaber' : 'blaster', name, getParts(), hero.techLevel, hero.identity.archetype, undefined, stationTier);
        const can = hasResources(hero.inventory, out.discountedCost);
        const prev = this.dialog.querySelector('#craft-preview');
        if (prev) {
          prev.innerHTML = `
            <div class="row-wrap" style="justify-content:space-between">
              <div><span style="display:inline-block;width:12px;height:12px;border-radius:50%;background:${out.weapon.accentColor};margin-right:6px"></span><strong>${escapeHtml(out.weapon.name)}</strong></div>
              <span>DMG: <strong>${out.weapon.stats.damage}</strong> · ROF: ${out.weapon.stats.fireRate}/s · Crit: ${out.weapon.stats.critMultiplier}x · Range: ${out.weapon.stats.range}m</span>
            </div>
            <div style="margin-top:6px; font-size:0.8rem; color:${can ? 'var(--accent-green)' : 'var(--accent-red)'}">Cost: ${formatCost(out.discountedCost)}</div>
          `;
        }
        const btn = this.dialog.querySelector<HTMLButtonElement>('#btn-do-craft-weapon');
        if (btn) btn.disabled = !can;
      };
      this.dialog.querySelectorAll('select, input').forEach((el) => el.addEventListener('change', updatePreview));
      updatePreview();

      this.dialog.querySelector('#btn-do-craft-weapon')?.addEventListener('click', () => {
        const name = this.dialog.querySelector<HTMLInputElement>('#craft-weapon-name')?.value || 'Custom';
        const out = craftWeapon(isSaber ? 'lightsaber' : 'blaster', name, getParts(), hero.techLevel, hero.identity.archetype, undefined, stationTier);
        if (!hasResources(hero.inventory, out.discountedCost)) return;
        hero.inventory = spendResources(hero.inventory, out.discountedCost);
        hero.weapons.push(out.weapon);
        hero.equippedWeaponIndex = hero.weapons.length - 1;
        hero.stats.weaponsCrafted += 1;
        addTechXp(hero, 45);
        addHeroXp(hero, 50);
        onUpdate(hero, `Forged & equipped ${out.weapon.name}! (+45 Tech XP)`, 'craft');
        this.render(hero, onUpdate, stationTier);
      });
    }

    this.dialog.querySelector('#btn-forge-armor')?.addEventListener('click', () => {
      const matId = this.dialog.querySelector<HTMLSelectElement>('#armor-mat')!.value as ArmorMaterialId;
      const out = craftArmor({
        name: this.dialog.querySelector<HTMLInputElement>('#armor-name')?.value || 'Custom Armor',
        material: matId,
        primaryColor: this.dialog.querySelector<HTMLInputElement>('#armor-c1')!.value,
        accentColor: this.dialog.querySelector<HTMLInputElement>('#armor-c2')!.value,
        capeColor: this.dialog.querySelector<HTMLInputElement>('#armor-cape-c')!.value,
        hasPauldrons: this.dialog.querySelector<HTMLInputElement>('#armor-pauldrons')!.checked,
        hasCape: this.dialog.querySelector<HTMLInputElement>('#armor-cape')!.checked,
        techLevel: hero.techLevel,
        archetype: hero.identity.archetype,
        forgeTier: stationTier,
      });
      if (!hasResources(hero.inventory, out.cost)) {
        alert(`Missing materials (${formatCost(out.cost)})`);
        return;
      }
      hero.inventory = spendResources(hero.inventory, out.cost);
      if (!hero.armors) hero.armors = [];
      hero.armors.push(out.armor);
      hero.equippedArmorId = out.armor.id;
      hero.maxHp = Math.max(hero.maxHp, ARCHETYPES[hero.identity.archetype].baseHp + out.armor.shieldBonus);
      hero.hp = hero.maxHp;
      hero.stats.armorsCrafted = (hero.stats.armorsCrafted ?? 0) + 1;
      addTechXp(hero, 50);
      addHeroXp(hero, 55);
      onUpdate(hero, `Forged ${out.armor.name}! (+${Math.round(out.armor.armorBonus * 100)}% ARM)`, 'armor');
      this.render(hero, onUpdate, stationTier);
    });

    this.dialog.querySelectorAll<HTMLButtonElement>('.js-equip-armor').forEach((b) => {
      b.onclick = () => {
        hero.equippedArmorId = b.dataset.id!;
        onUpdate(hero, 'Equipped custom armor set!');
        this.render(hero, onUpdate, stationTier);
      };
    });

    this.dialog.querySelector('#btn-build-droid')?.addEventListener('click', () => {
      const out = craftMiniDroid({
        name: this.dialog.querySelector<HTMLInputElement>('#droid-name')?.value || 'BD-Unit',
        chassis: this.dialog.querySelector<HTMLSelectElement>('#droid-chassis')!.value as DroidChassisId,
        role: this.dialog.querySelector<HTMLSelectElement>('#droid-role')!.value as DroidRoleId,
        primaryColor: this.dialog.querySelector<HTMLInputElement>('#droid-c1')!.value,
        sensorColor: this.dialog.querySelector<HTMLInputElement>('#droid-c2')!.value,
        techLevel: hero.techLevel,
        archetype: hero.identity.archetype,
      });
      if (!hasResources(hero.inventory, out.cost)) {
        alert(`Missing materials (${formatCost(out.cost)})`);
        return;
      }
      hero.inventory = spendResources(hero.inventory, out.cost);
      if (!hero.droids) hero.droids = [];
      hero.droids.push(out.droid);
      hero.activeDroidId = out.droid.id;
      hero.hasCompanionDroid = true;
      hero.stats.droidsCrafted = (hero.stats.droidsCrafted ?? 0) + 1;
      addTechXp(hero, 50);
      addHeroXp(hero, 55);
      onUpdate(hero, `Deployed custom Mini-Droid ${out.droid.name} (${out.droid.role})!`, 'droid');
      this.render(hero, onUpdate, stationTier);
    });

    this.dialog.querySelectorAll<HTMLButtonElement>('.js-equip-droid').forEach((b) => {
      b.onclick = () => {
        hero.activeDroidId = b.dataset.id!;
        onUpdate(hero, 'Active Mini-Droid switched!');
        this.render(hero, onUpdate, stationTier);
      };
    });

    this.dialog.querySelectorAll<HTMLButtonElement>('.js-equip-helm').forEach((b) => {
      b.onclick = () => {
        hero.equippedHelmetId = b.dataset.helmId!;
        onUpdate(hero, 'Headgear equipped! Press T to toggle Visor.');
        this.render(hero, onUpdate, stationTier);
      };
    });

    this.dialog.querySelectorAll<HTMLButtonElement>('.js-craft-helm').forEach((b) => {
      b.onclick = () => {
        const bp = HELMET_BLUEPRINTS.find((h) => h.id === b.dataset.bpId);
        if (!bp) return;
        const cost = computeCraftingCost(bp.cost, hero.techLevel, hero.identity.archetype);
        if (!hasResources(hero.inventory, cost)) return;
        hero.inventory = spendResources(hero.inventory, cost);
        const newH = {
          id: makeId('helm'), name: bp.name, style: bp.style, color: bp.defaultColor, visorColor: bp.defaultVisor,
          canMarkEnemies: bp.canMarkEnemies, canHighlightWeakspots: bp.canHighlightWeakspots,
          hasMinimap: bp.hasMinimap, radarRange: bp.radarRange, armorBonus: bp.armorBonus,
        };
        hero.helmets.push(newH);
        hero.equippedHelmetId = newH.id;
        addTechXp(hero, 30);
        onUpdate(hero, `Crafted & equipped ${bp.name}!`);
        this.render(hero, onUpdate, stationTier);
      };
    });

    this.dialog.querySelectorAll<HTMLButtonElement>('.js-craft-gear').forEach((b) => {
      b.onclick = () => {
        const id = b.dataset.gear!;
        const costMap: Record<string, Partial<Record<ResourceKey, number>>> = {
          medkit: { scrap: 2, tibanna: 1 },
          jetpack: { durasteel: 10, tibanna: 8 },
          speeder: { durasteel: 12, scrap: 8 },
          machine_armor: { durasteel: 6, scrap: 4 },
          machine_droid: { durasteel: 6, microchip: 2 },
        };
        const cost = computeCraftingCost(costMap[id], hero.techLevel, hero.identity.archetype);
        if (!hasResources(hero.inventory, cost)) return;
        hero.inventory = spendResources(hero.inventory, cost);
        let msg = '';
        if (id === 'medkit') { hero.inventory.medkit += 2; msg = 'Crafted 2× Bacta Medkits!'; }
        if (id === 'jetpack') { hero.hasJetpack = true; msg = 'Mandalorian Jetpack equipped! Hold Space mid-air to fly!'; }
        if (id === 'speeder') { hero.hasSpeeder = true; msg = 'Hover Speeder built! Press 6 to ride!'; }
        if (id === 'machine_armor') { hero.inventory.durasteel += 6; hero.inventory.scrap += 4; msg = 'Armorsmith Forge kit ready — press B to place it on your base or ship!'; }
        if (id === 'machine_droid') { hero.inventory.durasteel += 6; hero.inventory.microchip += 2; msg = 'Droid Fabricator kit ready — press B to place it on your base or ship!'; }
        addTechXp(hero, 35);
        onUpdate(hero, msg);
        this.render(hero, onUpdate, stationTier);
      };
    });
  }
}
