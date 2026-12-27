import {
  PLANET_LIST,
  SHIP_MODULES,
  computeShipStats,
  createStarterShip,
  makeId,
  type HeroProfile,
  type PlanetId,
  type ShipModuleType,
} from '@starfront/shared';
import { escapeHtml } from './LaunchAndHeroUI';

export class ShipAndGalaxyUI {
  private shipDialog: HTMLDialogElement;
  private galaxyDialog: HTMLDialogElement;

  constructor(shipDialog: HTMLDialogElement, galaxyDialog: HTMLDialogElement) {
    this.shipDialog = shipDialog;
    this.galaxyDialog = galaxyDialog;
    this.shipDialog.addEventListener('close', () => (this.shipDialog.returnValue = ''));
    this.galaxyDialog.addEventListener('close', () => (this.galaxyDialog.returnValue = ''));
  }

  public openShipDesigner(hero: HeroProfile, onUpdate: (hero: HeroProfile, msg: string) => void): void {
    this.renderShip(hero, onUpdate);
    if (!this.shipDialog.open) this.shipDialog.showModal();
  }

  private renderShip(hero: HeroProfile, onUpdate: (hero: HeroProfile, msg: string) => void): void {
    const ship = hero.ownedShips.find((s) => s.id === hero.activeShipId) ?? hero.ownedShips[0];
    if (!ship) return;

    this.shipDialog.innerHTML = `
      <div class="dlg-header">
        <h1 id="ship-title">Modular Starship Hangar &amp; Designer</h1>
        <form method="dialog"><button class="dlg-close" value="close" autofocus>Close</button></form>
      </div>
      <div class="dlg-body">
        <div class="row-wrap" style="justify-content:space-between">
          <div class="row-wrap">
            ${hero.ownedShips.map((s) => `<button class="tab-btn ${s.id === ship.id ? 'active' : ''} js-select-ship" data-id="${s.id}">${escapeHtml(s.name)}</button>`).join('')}
          </div>
          <button id="btn-buy-new-ship" class="btn-amber">+ Buy New Hull (500 CR)</button>
        </div>

        <div class="grid-2">
          <div class="panel-card">
            <label class="field">Ship Name <input id="ship-name-input" type="text" maxlength="28" value="${escapeHtml(ship.name)}" /></label>
            <div class="row">
              <label class="field">Primary Paint <input id="ship-paint-1" type="color" value="${ship.paintPrimary}" style="height:36px;width:68px;padding:2px" /></label>
              <label class="field">Accent Paint <input id="ship-paint-2" type="color" value="${ship.paintAccent}" style="height:36px;width:68px;padding:2px" /></label>
              <button id="btn-save-ship-look" class="btn-primary" style="margin-top:16px">Apply Look</button>
            </div>
            <div style="font-size:0.82rem; color:var(--muted); margin-top:6px">
              <strong>Live Stats:</strong><br/>
              Speed: <strong>${ship.stats.speed}</strong> · Hull HP: <strong>${ship.stats.hullHp}</strong> · Firepower: <strong>${ship.stats.firepower}</strong><br/>
              Cargo: <strong>${ship.stats.cargo}</strong> · Hyperdrive: <strong>${ship.stats.hyperdriveSpeed}×</strong><br/>
              Attached Deck Builds: <strong>${ship.interiorBuilds.length}</strong> (travel with your ship!)
            </div>
            <button id="btn-set-ship-home" class="btn-green">Set Ship as Home Spawn</button>
          </div>

          <div class="panel-card">
            <div class="panel-title"><span>Installed Modules (${ship.modules.length})</span></div>
            <div class="row-wrap" style="max-height:190px; overflow-y:auto">
              ${ship.modules.map((m) => `
                <span class="status-pill">${escapeHtml(m.type)} <button class="js-remove-mod" data-mod-id="${m.id}" style="padding:1px 6px; font-size:0.7rem; margin-left:4px">✕</button></span>
              `).join('')}
            </div>
          </div>
        </div>

        <div class="panel-title"><span>Add Modular Parts (Credits: ${hero.credits})</span></div>
        <div class="grid-2">
          ${SHIP_MODULES.map((opt) => `
            <div class="hero-card">
              <div class="row" style="justify-content:space-between">
                <strong>${escapeHtml(opt.name)}</strong>
                <span style="color:var(--accent-amber)">${opt.costCredits} CR</span>
              </div>
              <div style="font-size:0.78rem; color:var(--muted)">${escapeHtml(opt.description)}</div>
              <button class="btn-primary js-add-mod" data-type="${opt.type}" ${hero.credits >= opt.costCredits ? '' : 'disabled'}>Install Module</button>
            </div>
          `).join('')}
        </div>
      </div>
    `;

    this.shipDialog.querySelectorAll<HTMLButtonElement>('.js-select-ship').forEach((b) => {
      b.onclick = () => {
        hero.activeShipId = b.dataset.id!;
        onUpdate(hero, 'Active starship switched!');
        this.renderShip(hero, onUpdate);
      };
    });

    this.shipDialog.querySelector('#btn-save-ship-look')?.addEventListener('click', () => {
      ship.name = this.shipDialog.querySelector<HTMLInputElement>('#ship-name-input')?.value.trim() || ship.name;
      ship.paintPrimary = this.shipDialog.querySelector<HTMLInputElement>('#ship-paint-1')?.value || ship.paintPrimary;
      ship.paintAccent = this.shipDialog.querySelector<HTMLInputElement>('#ship-paint-2')?.value || ship.paintAccent;
      ship.updatedAt = new Date().toISOString();
      onUpdate(hero, `Updated ${ship.name}!`);
      this.renderShip(hero, onUpdate);
    });

    this.shipDialog.querySelector('#btn-set-ship-home')?.addEventListener('click', () => {
      hero.homeSpawn = {
        type: 'ship',
        planetId: ship.parkedPlanet,
        shipId: ship.id,
        x: ship.parkedPosition.x,
        y: ship.parkedPosition.y + 1.5,
        z: ship.parkedPosition.z,
      };
      onUpdate(hero, `Home Spawn set to ${ship.name}!`);
    });

    this.shipDialog.querySelector('#btn-buy-new-ship')?.addEventListener('click', () => {
      if (hero.credits < 500) {
        alert('Need 500 Credits to buy a new starship hull.');
        return;
      }
      hero.credits -= 500;
      const newShip = createStarterShip(hero.identity.archetype, hero.planetId);
      newShip.name = `Custom Vessel #${hero.ownedShips.length + 1}`;
      hero.ownedShips.push(newShip);
      hero.activeShipId = newShip.id;
      onUpdate(hero, `Purchased ${newShip.name}!`);
      this.renderShip(hero, onUpdate);
    });

    this.shipDialog.querySelectorAll<HTMLButtonElement>('.js-remove-mod').forEach((b) => {
      b.onclick = () => {
        if (ship.modules.length <= 2) return;
        ship.modules = ship.modules.filter((m) => m.id !== b.dataset.modId);
        ship.stats = computeShipStats(ship.modules);
        ship.updatedAt = new Date().toISOString();
        onUpdate(hero, 'Removed ship module.');
        this.renderShip(hero, onUpdate);
      };
    });

    this.shipDialog.querySelectorAll<HTMLButtonElement>('.js-add-mod').forEach((b) => {
      b.onclick = () => {
        const type = b.dataset.type as ShipModuleType;
        const opt = SHIP_MODULES.find((m) => m.type === type);
        if (!opt || hero.credits < opt.costCredits) return;
        hero.credits -= opt.costCredits;
        const side = ship.modules.length % 2 === 0 ? -1 : 1;
        const isWing = type.startsWith('wing_');
        const isEng = type.startsWith('engine_');
        ship.modules.push({
          id: makeId('mod'),
          type,
          x: isWing ? side * 3.1 : isEng ? side * 1.6 : (Math.random() - 0.5) * 1.2,
          y: type === 'dorsal_fin' ? 1.1 : type === 'cargo_pod' ? -0.45 : 0.1,
          z: isEng ? 3.1 : type === 'cannon_twin' ? -3.0 : (Math.random() - 0.5) * 1.8,
          rotY: isWing && side === 1 ? Math.PI : 0,
          scale: 1,
        });
        ship.stats = computeShipStats(ship.modules);
        ship.updatedAt = new Date().toISOString();
        onUpdate(hero, `Installed ${opt.name} on ${ship.name}!`);
        this.renderShip(hero, onUpdate);
      };
    });
  }

  public openGalaxyMap(hero: HeroProfile, onJump: (planetId: PlanetId) => void): void {
    this.galaxyDialog.innerHTML = `
      <div class="dlg-header">
        <h1 id="galaxy-title">Hyperspace Astrogation Star-Map</h1>
        <form method="dialog"><button class="dlg-close" value="close" autofocus>Close</button></form>
      </div>
      <div class="dlg-body">
        <div class="star-map">
          ${PLANET_LIST.map((p) => `
            <button class="planet-node ${p.id === hero.planetId ? 'current' : ''} js-select-planet" data-planet="${p.id}" style="left:${p.mapPos.x}%; top:${p.mapPos.y}%">
              ${escapeHtml(p.name)} ${p.id === hero.planetId ? '(HERE)' : ''}
            </button>
          `).join('')}
        </div>
        <div class="grid-2">
          ${PLANET_LIST.map((p) => `
            <div class="hero-card">
              <div class="row" style="justify-content:space-between">
                <strong>${escapeHtml(p.name)}</strong>
                <span style="color:var(--accent-amber)">Threat ${'★'.repeat(p.threatLevel)} · ${p.settlements.length} Towns</span>
              </div>
              <div style="font-size:0.78rem; color:var(--muted)">${escapeHtml(p.loreSummary)}</div>
              <div style="font-size:0.74rem">Resources: ${p.primaryResources.join(', ')}</div>
              <button class="${p.id === hero.planetId ? '' : 'btn-primary'} js-jump-planet" data-planet="${p.id}" ${p.id === hero.planetId ? 'disabled' : ''}>
                ${p.id === hero.planetId ? 'Currently Here' : 'Engage Hyperspace Jump'}
              </button>
            </div>
          `).join('')}
        </div>
      </div>
    `;

    this.galaxyDialog.querySelectorAll<HTMLButtonElement>('.js-jump-planet, .js-select-planet').forEach((btn) => {
      btn.onclick = () => {
        const pid = btn.dataset.planet as PlanetId;
        if (pid === hero.planetId) return;
        this.galaxyDialog.close();
        onJump(pid);
      };
    });

    if (!this.galaxyDialog.open) this.galaxyDialog.showModal();
  }
}
