import { PLANETS, type PlanetId } from '@starfront/shared';
import type { MinimapData } from '../engine/GameWorld';
import { escapeHtml } from './LaunchAndHeroUI';

export class MapUI {
  private dialog: HTMLDialogElement;

  constructor(dialog: HTMLDialogElement) {
    this.dialog = dialog;
    this.dialog.addEventListener('close', () => {
      this.dialog.returnValue = '';
    });
  }

  public drawMinimap(canvas: HTMLCanvasElement, data: MinimapData): void {
    const ctx = canvas.getContext('2d');
    if (!ctx) return;
    const w = canvas.width;
    const h = canvas.height;
    const cx = w / 2;
    const cy = h / 2;
    const range = 160; // meters visible from center to edge
    const scale = (w * 0.45) / range;

    ctx.clearRect(0, 0, w, h);
    ctx.save();
    ctx.beginPath();
    ctx.arc(cx, cy, cx - 2, 0, Math.PI * 2);
    ctx.clip();

    // Base radar tint
    ctx.fillStyle = 'rgba(5, 12, 24, 0.88)';
    ctx.fillRect(0, 0, w, h);

    // Radar rings
    ctx.strokeStyle = 'rgba(56, 189, 248, 0.22)';
    ctx.lineWidth = 1;
    for (const r of [0.33, 0.66, 1]) {
      ctx.beginPath();
      ctx.arc(cx, cy, cx * r, 0, Math.PI * 2);
      ctx.stroke();
    }

    const toScreen = (wx: number, wz: number) => ({
      x: cx + (wx - data.playerX) * scale,
      y: cy + (wz - data.playerZ) * scale,
    });

    // Settlements (cyan squares)
    for (const s of data.settlements) {
      const p = toScreen(s.x, s.z);
      ctx.fillStyle = '#38bdf8';
      ctx.fillRect(p.x - 4, p.y - 4, 8, 8);
    }

    // Ship (amber diamond)
    if (data.shipPos) {
      const p = toScreen(data.shipPos.x, data.shipPos.z);
      ctx.fillStyle = '#ffbe3d';
      ctx.beginPath();
      ctx.arc(p.x, p.y, 4, 0, Math.PI * 2);
      ctx.fill();
    }

    // Enemies (red / orange dots)
    for (const e of data.enemies) {
      const p = toScreen(e.x, e.z);
      ctx.fillStyle = e.marked ? '#ffae42' : '#ff4d6d';
      ctx.beginPath();
      ctx.arc(p.x, p.y, e.marked ? 4 : 2.8, 0, Math.PI * 2);
      ctx.fill();
    }

    // Peers (green)
    for (const pr of data.peers) {
      const p = toScreen(pr.x, pr.z);
      ctx.fillStyle = pr.downed ? '#ff2b3f' : '#39ff9f';
      ctx.beginPath();
      ctx.arc(p.x, p.y, 3.8, 0, Math.PI * 2);
      ctx.fill();
    }

    // Rescue beacons (pulsing magenta)
    for (const rb of data.rescueBeacons) {
      const p = toScreen(rb.x, rb.z);
      ctx.strokeStyle = '#ff4cf0';
      ctx.lineWidth = 2;
      ctx.beginPath();
      ctx.arc(p.x, p.y, 6, 0, Math.PI * 2);
      ctx.stroke();
    }

    // Waypoint
    if (data.waypoint) {
      const p = toScreen(data.waypoint.x, data.waypoint.z);
      ctx.strokeStyle = '#39ff9f';
      ctx.lineWidth = 2;
      ctx.beginPath();
      ctx.arc(p.x, p.y, 5, 0, Math.PI * 2);
      ctx.stroke();
    }

    // Player direction arrow
    ctx.translate(cx, cy);
    ctx.rotate(-data.playerYaw);
    ctx.fillStyle = '#ffffff';
    ctx.beginPath();
    ctx.moveTo(0, -6);
    ctx.lineTo(-4.5, 5);
    ctx.lineTo(4.5, 5);
    ctx.closePath();
    ctx.fill();

    ctx.restore();
  }

  public openFullMap(
    planetId: PlanetId,
    data: MinimapData,
    onSetWaypoint: (x: number, z: number, label: string) => void
  ): void {
    const planet = PLANETS[planetId];
    const r = planet.worldRadius;
    const pct = (val: number) => Math.max(4, Math.min(96, ((val + r) / (r * 2)) * 100));

    this.dialog.innerHTML = `
      <div class="dlg-header">
        <h1 id="map-title">${escapeHtml(planet.name)} — Tactical Sector Map (600×600m)</h1>
        <form method="dialog"><button class="dlg-close" value="close" autofocus>Close</button></form>
      </div>
      <div class="dlg-body">
        <div style="font-size:0.82rem; color:var(--muted)">
          Click any settlement or map point to set a <strong>Navigation Waypoint Beacon</strong>.
          <em>No free teleport — fly your ship, ask a friend to pick you up via Holo-Phone [P], or use Esc → Return Home!</em>
        </div>
        <div class="star-map" id="planet-map-surface" style="height:340px; cursor:crosshair; background:radial-gradient(circle at 50% 50%, ${planet.groundColor}44, #070d1a 88%);">
          ${data.settlements.map((s) => `
            <button type="button" class="planet-node js-wp" data-x="${s.x}" data-z="${s.z}" data-label="${escapeHtml(s.name)}" style="left:${pct(s.x)}%; top:${pct(s.z)}%; border-color:#38bdf8">
              ${escapeHtml(s.name)} <span style="color:var(--accent-amber)">T${s.tier}</span>
            </button>
          `).join('')}
          ${data.shipPos ? `<div class="map-dot" style="left:${pct(data.shipPos.x)}%; top:${pct(data.shipPos.z)}%; background:#ffbe3d" title="Your Parked Starship">🚀</div>` : ''}
          ${data.rescueBeacons.map((rb) => `<button type="button" class="planet-node js-wp" data-x="${rb.x}" data-z="${rb.z}" data-label="SOS: ${escapeHtml(rb.name)}" style="left:${pct(rb.x)}%; top:${pct(rb.z)}%; border-color:#ff4cf0">SOS ${escapeHtml(rb.name)}</button>`).join('')}
          <div class="map-dot" style="left:${pct(data.playerX)}%; top:${pct(data.playerZ)}%; background:#39ff9f; box-shadow:0 0 12px #39ff9f" title="You Are Here"></div>
        </div>
        <div class="grid-2">
          ${planet.settlements.map((s) => `
            <div class="hero-card">
              <div class="row" style="justify-content:space-between">
                <strong>${escapeHtml(s.name)}</strong>
                <span class="status-pill online">Tier ${s.tier} · ×${s.priceMultiplier.toFixed(2)}</span>
              </div>
              <div style="font-size:0.78rem; color:var(--muted)">${escapeHtml(s.description)}</div>
              <div style="font-size:0.76rem; color:var(--accent-amber)">Specialty: ${escapeHtml(s.specialty)}</div>
              <button class="btn-primary js-wp" data-x="${s.x}" data-z="${s.z}" data-label="${escapeHtml(s.name)}">Set Nav Beacon</button>
            </div>
          `).join('')}
        </div>
      </div>
    `;

    this.dialog.querySelectorAll<HTMLButtonElement>('.js-wp').forEach((b) => {
      b.onclick = (e) => {
        e.stopPropagation();
        onSetWaypoint(Number(b.dataset.x), Number(b.dataset.z), b.dataset.label || 'Waypoint');
        this.dialog.close();
      };
    });

    this.dialog.querySelector<HTMLElement>('#planet-map-surface')?.addEventListener('click', (ev) => {
      const target = ev.target as HTMLElement;
      if (target.closest('button')) return;
      const rect = (ev.currentTarget as HTMLElement).getBoundingClientRect();
      const nx = (ev.clientX - rect.left) / rect.width;
      const nz = (ev.clientY - rect.top) / rect.height;
      onSetWaypoint((nx * 2 - 1) * r, (nz * 2 - 1) * r, 'Custom Marker');
      this.dialog.close();
    });

    if (!this.dialog.open) this.dialog.showModal();
  }
}
