import { PLANETS, type OnlinePeerSummary, type PlanetId } from '@starfront/shared';
import type { VoiceChatClient } from '../net/VoiceChatClient';
import { escapeHtml } from './LaunchAndHeroUI';

export interface HoloPhoneCallbacks {
  onShareCoords: (note: string) => void;
}

export class HoloPhoneUI {
  private dialog: HTMLDialogElement;
  private voice: VoiceChatClient;
  private cb: HoloPhoneCallbacks;
  private roster: OnlinePeerSummary[] = [];
  private selfHeroId = '';

  constructor(dialog: HTMLDialogElement, voice: VoiceChatClient, cb: HoloPhoneCallbacks) {
    this.dialog = dialog;
    this.voice = voice;
    this.cb = cb;
    this.dialog.addEventListener('close', () => {
      this.dialog.returnValue = '';
    });
  }

  public setRoster(roster: OnlinePeerSummary[], selfHeroId: string): void {
    this.roster = roster;
    this.selfHeroId = selfHeroId;
    if (this.dialog.open) this.render();
  }

  public open(selfHeroId: string): void {
    this.selfHeroId = selfHeroId;
    this.render();
    if (!this.dialog.open) this.dialog.showModal();
  }

  public refresh(): void {
    if (this.dialog.open) this.render();
  }

  private render(): void {
    const others = this.roster.filter((p) => p.heroId !== this.selfHeroId);

    this.dialog.innerHTML = `
      <div class="dlg-header">
        <h1 id="phone-title">Holo-Communicator Phone &amp; Voice Comms</h1>
        <form method="dialog"><button class="dlg-close" value="close" autofocus>Close</button></form>
      </div>
      <div class="dlg-body">
        ${this.voice.incomingCall ? `
          <div class="hero-card" style="border-color:var(--accent-green); background:rgba(57,255,159,0.12)">
            <strong>📞 Incoming Holo-Call from ${escapeHtml(this.voice.incomingCall.fromName)}</strong>
            <div class="row">
              <button id="btn-call-accept" class="btn-green">Accept Call</button>
              <button id="btn-call-decline" class="btn-danger">Decline</button>
            </div>
          </div>
        ` : ''}

        <div class="panel-card">
          <div class="panel-title">
            <span>Voice Channel (WebRTC)</span>
            <span class="status-pill ${this.voice.inVoice ? 'online' : 'offline'}">${escapeHtml(this.voice.statusText)}</span>
          </div>
          <div class="row-wrap">
            ${this.voice.inVoice ? `
              <button id="btn-vc-mute" class="${this.voice.muted ? 'btn-danger' : 'btn-primary'}">${this.voice.muted ? '🔇 Unmute Mic' : '🎤 Mic Live'}</button>
              <button id="btn-vc-leave" class="btn-danger">Leave Comms</button>
            ` : `
              <button id="btn-vc-planet" class="btn-green">Join Planet Voice</button>
              <button id="btn-vc-galaxy" class="btn-primary">Join Galaxy Comms</button>
            `}
          </div>
          ${this.voice.activeCallName ? `<div style="font-size:0.82rem; color:var(--accent-green)">${escapeHtml(this.voice.activeCallName)}</div>` : ''}
        </div>

        <div class="panel-card">
          <div class="panel-title"><span>Rescue Pickup Beacon (Anti-Strand Co-op)</span></div>
          <p style="font-size:0.8rem; color:var(--muted)">Stranded without a ship? Broadcast your exact planet &amp; coordinates to all online friends so they can fly over and pick you up!</p>
          <div class="row">
            <input id="rescue-note" type="text" value="Stranded — need pickup!" maxlength="100" style="flex:1" />
            <button id="btn-send-sos" class="btn-amber">Broadcast SOS Coords</button>
          </div>
        </div>

        <div class="panel-card">
          <div class="panel-title"><span>Online Galaxy Roster (${others.length} Friends)</span></div>
          ${others.length === 0 ? `
            <div style="font-size:0.82rem; color:var(--muted)">No other players online on this server right now. Invite your friends to connect to the same VPS Server IP!</div>
          ` : `
            <div class="grid-2">
              ${others.map((p) => `
                <div class="hero-card">
                  <div class="row" style="justify-content:space-between">
                    <strong>${escapeHtml(p.name)}</strong>
                    ${p.inVoice ? '<span class="status-pill online">🔊 VC</span>' : ''}
                  </div>
                  <div style="font-size:0.78rem; color:var(--muted)">Planet: ${escapeHtml(PLANETS[p.planetId as PlanetId]?.name ?? p.planetId)}</div>
                  <button class="btn-primary js-call-peer" data-id="${p.heroId}" data-name="${escapeHtml(p.name)}">📞 Holo-Call</button>
                </div>
              `).join('')}
            </div>
          `}
        </div>
      </div>
    `;

    this.dialog.querySelector('#btn-vc-planet')?.addEventListener('click', () => void this.voice.joinChannel('planet'));
    this.dialog.querySelector('#btn-vc-galaxy')?.addEventListener('click', () => void this.voice.joinChannel('galaxy'));
    this.dialog.querySelector('#btn-vc-leave')?.addEventListener('click', () => this.voice.leaveChannel());
    this.dialog.querySelector('#btn-vc-mute')?.addEventListener('click', () => this.voice.toggleMute());
    this.dialog.querySelector('#btn-call-accept')?.addEventListener('click', () => void this.voice.acceptCall());
    this.dialog.querySelector('#btn-call-decline')?.addEventListener('click', () => this.voice.declineCall());
    this.dialog.querySelector('#btn-send-sos')?.addEventListener('click', () => {
      const note = this.dialog.querySelector<HTMLInputElement>('#rescue-note')?.value.trim() || 'Need pickup!';
      this.cb.onShareCoords(note);
      this.dialog.close();
    });
    this.dialog.querySelectorAll<HTMLButtonElement>('.js-call-peer').forEach((b) => {
      b.onclick = () => void this.voice.callFriend(b.dataset.id!, b.dataset.name || 'Friend');
    });
  }
}
