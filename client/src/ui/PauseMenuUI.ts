import type { GraphicsQuality } from '../engine/GameWorld';

export interface PauseMenuCallbacks {
  onReturnHome: () => void;
  onSyncNow: () => void;
  onReplayCrawl: () => void;
  onBackToHangar: () => void;
  onQualityChange: (q: GraphicsQuality) => void;
  onMusicVolume: (v: number) => void;
  onSfxVolume: (v: number) => void;
}

export class PauseMenuUI {
  private dialog: HTMLDialogElement;
  private cb: PauseMenuCallbacks;

  constructor(dialog: HTMLDialogElement, cb: PauseMenuCallbacks) {
    this.dialog = dialog;
    this.cb = cb;
    this.dialog.addEventListener('close', () => {
      this.dialog.returnValue = '';
    });
  }

  public open(state: { quality: GraphicsQuality; musicVol: number; sfxVol: number; homeType: string }): void {
    this.dialog.innerHTML = `
      <div class="dlg-header">
        <h1 id="pause-title">Main Menu · Pause</h1>
        <form method="dialog"><button class="dlg-close" value="close" autofocus>Resume</button></form>
      </div>
      <div class="dlg-body">
        <div class="panel-card">
          <div class="panel-title"><span>Anti-Strand Home Return</span></div>
          <p style="font-size:0.82rem; color:var(--muted)">
            Stuck somewhere without your spacecraft? Return safely to your Home Spawn (<strong>${state.homeType.toUpperCase()}</strong>).
            All planet enemy health &amp; active sub-mission steps will reset — <strong>zero permanent progress, gear, ships, or builds are lost.</strong>
          </p>
          <button id="btn-pause-home" class="btn-amber">Return Home (Reset Enemies &amp; Sub-Mission)</button>
        </div>

        <div class="panel-card">
          <div class="panel-title"><span>Desktop Performance &amp; Audio</span></div>
          <div class="row-wrap">
            <span style="font-size:0.82rem; color:var(--muted)">Graphics Quality:</span>
            ${(['low', 'medium', 'high'] as GraphicsQuality[]).map((q) => `
              <button class="tab-btn ${state.quality === q ? 'active' : ''} js-qual" data-q="${q}">${q.toUpperCase()}</button>
            `).join('')}
          </div>
          <label class="field">Orchestral Music Volume
            <input id="pause-music" type="range" min="0" max="1" step="0.05" value="${state.musicVol}" />
          </label>
          <label class="field">SFX Volume (Sabers, Blasters, Force)
            <input id="pause-sfx" type="range" min="0" max="1" step="0.05" value="${state.sfxVol}" />
          </label>
        </div>

        <div class="row-wrap">
          <button id="btn-pause-sync" class="btn-primary">↻ Cloud Sync Now</button>
          <button id="btn-pause-crawl">Replay Opening Crawl</button>
          <button id="btn-pause-hangar" class="btn-danger" style="margin-left:auto">Switch Hero / Hangar</button>
        </div>
      </div>
    `;

    this.dialog.querySelector('#btn-pause-home')?.addEventListener('click', () => {
      this.dialog.close();
      this.cb.onReturnHome();
    });
    this.dialog.querySelector('#btn-pause-sync')?.addEventListener('click', () => {
      this.cb.onSyncNow();
    });
    this.dialog.querySelector('#btn-pause-crawl')?.addEventListener('click', () => {
      this.dialog.close();
      this.cb.onReplayCrawl();
    });
    this.dialog.querySelector('#btn-pause-hangar')?.addEventListener('click', () => {
      this.dialog.close();
      this.cb.onBackToHangar();
    });
    this.dialog.querySelectorAll<HTMLButtonElement>('.js-qual').forEach((b) => {
      b.onclick = () => {
        const q = b.dataset.q as GraphicsQuality;
        this.cb.onQualityChange(q);
        this.dialog.querySelectorAll('.js-qual').forEach((x) => x.classList.remove('active'));
        b.classList.add('active');
      };
    });
    this.dialog.querySelector<HTMLInputElement>('#pause-music')?.addEventListener('input', (e) => {
      this.cb.onMusicVolume(Number((e.target as HTMLInputElement).value));
    });
    this.dialog.querySelector<HTMLInputElement>('#pause-sfx')?.addEventListener('input', (e) => {
      this.cb.onSfxVolume(Number((e.target as HTMLInputElement).value));
    });

    if (!this.dialog.open) this.dialog.showModal();
  }
}
