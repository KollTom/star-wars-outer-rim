import type { PlanetId, ServerWsMessage } from '@starfront/shared';
import type { MultiplayerClient } from './MultiplayerClient';

export interface IncomingCall {
  fromHeroId: string;
  fromName: string;
  planetId: PlanetId;
}

export class VoiceChatClient {
  private mp: MultiplayerClient;
  private localStream: MediaStream | null = null;
  private peers = new Map<string, RTCPeerConnection>();
  private audioEls = new Map<string, HTMLAudioElement>();
  public inVoice = false;
  public muted = false;
  public activeCallName: string | null = null;
  public incomingCall: IncomingCall | null = null;
  public statusText = 'Disconnected';
  private onChange: () => void;

  constructor(mp: MultiplayerClient, onChange: () => void) {
    this.mp = mp;
    this.onChange = onChange;
  }

  private async ensureMic(): Promise<MediaStream | null> {
    if (this.localStream) return this.localStream;
    try {
      if (!navigator.mediaDevices?.getUserMedia) {
        this.statusText = 'Listen-only (no mic API)';
        return null;
      }
      this.localStream = await navigator.mediaDevices.getUserMedia({ audio: true, video: false });
      this.applyMute();
      return this.localStream;
    } catch {
      this.statusText = 'Listen-only (mic denied/unavailable)';
      return null;
    }
  }

  private applyMute(): void {
    if (!this.localStream) return;
    for (const track of this.localStream.getAudioTracks()) {
      track.enabled = !this.muted;
    }
  }

  public toggleMute(): boolean {
    this.muted = !this.muted;
    this.applyMute();
    this.onChange();
    return this.muted;
  }

  public async joinChannel(scope: 'planet' | 'galaxy' = 'planet'): Promise<void> {
    await this.ensureMic();
    this.inVoice = true;
    this.statusText = scope === 'galaxy' ? 'In Galaxy Comms' : 'In Planet Comms';
    this.mp.send({ type: 'voice_join', scope });
    this.onChange();
  }

  public leaveChannel(): void {
    this.inVoice = false;
    this.activeCallName = null;
    this.statusText = 'Disconnected';
    this.mp.send({ type: 'voice_leave' });
    for (const pc of this.peers.values()) pc.close();
    this.peers.clear();
    for (const el of this.audioEls.values()) {
      el.pause();
      el.remove();
    }
    this.audioEls.clear();
    this.onChange();
  }

  public async callFriend(targetHeroId: string, friendName: string): Promise<void> {
    await this.ensureMic();
    this.activeCallName = `Calling ${friendName}...`;
    this.mp.send({ type: 'voice_call_invite', targetHeroId });
    this.onChange();
  }

  public async acceptCall(): Promise<void> {
    if (!this.incomingCall) return;
    const call = this.incomingCall;
    this.incomingCall = null;
    await this.ensureMic();
    this.inVoice = true;
    this.activeCallName = `Connected to ${call.fromName}`;
    this.statusText = `Holo-Call: ${call.fromName}`;
    this.mp.send({ type: 'voice_call_accept', targetHeroId: call.fromHeroId });
    this.onChange();
  }

  public declineCall(): void {
    if (!this.incomingCall) return;
    this.mp.send({ type: 'voice_call_decline', targetHeroId: this.incomingCall.fromHeroId });
    this.incomingCall = null;
    this.onChange();
  }

  private getOrCreatePc(peerId: string): RTCPeerConnection {
    const existing = this.peers.get(peerId);
    if (existing) return existing;

    const pc = new RTCPeerConnection({
      iceServers: [{ urls: 'stun:stun.l.google.com:19302' }],
    });

    if (this.localStream) {
      for (const track of this.localStream.getTracks()) {
        pc.addTrack(track, this.localStream);
      }
    }

    pc.onicecandidate = (ev) => {
      if (ev.candidate) {
        this.mp.send({ type: 'voice_ice', targetHeroId: peerId, candidate: ev.candidate.toJSON() as Record<string, unknown> });
      }
    };

    pc.ontrack = (ev) => {
      let audio = this.audioEls.get(peerId);
      if (!audio) {
        audio = document.createElement('audio');
        audio.autoplay = true;
        audio.style.display = 'none';
        document.body.appendChild(audio);
        this.audioEls.set(peerId, audio);
      }
      audio.srcObject = ev.streams[0];
    };

    this.peers.set(peerId, pc);
    return pc;
  }

  private async startOffer(peerId: string): Promise<void> {
    const pc = this.getOrCreatePc(peerId);
    const offer = await pc.createOffer({ offerToReceiveAudio: true });
    await pc.setLocalDescription(offer);
    this.mp.send({ type: 'voice_offer', targetHeroId: peerId, sdp: offer.sdp || '' });
  }

  public async handleSignal(msg: ServerWsMessage): Promise<void> {
    if (msg.type === 'voice_peers') {
      for (const p of msg.peers) {
        await this.startOffer(p.heroId);
      }
    } else if (msg.type === 'voice_peer_left') {
      this.peers.get(msg.heroId)?.close();
      this.peers.delete(msg.heroId);
      const a = this.audioEls.get(msg.heroId);
      if (a) { a.pause(); a.remove(); this.audioEls.delete(msg.heroId); }
    } else if (msg.type === 'voice_call_invite') {
      this.incomingCall = { fromHeroId: msg.fromHeroId, fromName: msg.fromName, planetId: msg.planetId };
      this.onChange();
    } else if (msg.type === 'voice_call_accept') {
      this.inVoice = true;
      this.activeCallName = `Connected to ${msg.fromName}`;
      this.statusText = `Holo-Call: ${msg.fromName}`;
      await this.startOffer(msg.fromHeroId);
      this.onChange();
    } else if (msg.type === 'voice_call_decline') {
      this.activeCallName = null;
      this.statusText = `${msg.fromName} declined call`;
      this.onChange();
    } else if (msg.type === 'voice_offer') {
      await this.ensureMic();
      const pc = this.getOrCreatePc(msg.fromHeroId);
      await pc.setRemoteDescription({ type: 'offer', sdp: msg.sdp });
      const answer = await pc.createAnswer();
      await pc.setLocalDescription(answer);
      this.mp.send({ type: 'voice_answer', targetHeroId: msg.fromHeroId, sdp: answer.sdp || '' });
    } else if (msg.type === 'voice_answer') {
      const pc = this.peers.get(msg.fromHeroId);
      if (pc) await pc.setRemoteDescription({ type: 'answer', sdp: msg.sdp });
    } else if (msg.type === 'voice_ice') {
      const pc = this.peers.get(msg.fromHeroId);
      if (pc) {
        await pc.addIceCandidate(new RTCIceCandidate(msg.candidate as RTCIceCandidateInit)).catch(() => {});
      }
    }
  }
}
