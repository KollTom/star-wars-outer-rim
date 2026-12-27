export type MusicMood = 'crawl' | 'explore' | 'force' | 'combat';

/**
 * Procedural orchestral Web Audio synthesizer delivering Star Wars-inspired
 * brass fanfares, sweeping space strings, mystic celesta Force arpeggios,
 * and tense combat ostinatos with zero external MP3 downloads required.
 */
export class MusicEngine {
  private ctx: AudioContext | null = null;
  private masterGain: GainNode | null = null;
  private volume = 0.28;
  private muted = false;
  private mood: MusicMood = 'explore';
  private timer: number | null = null;
  private step = 0;

  public unlock(): void {
    if (this.ctx) {
      if (this.ctx.state === 'suspended') void this.ctx.resume();
      if (this.timer === null) this.startLoop();
      return;
    }
    const AudioCtx = window.AudioContext || (window as unknown as { webkitAudioContext: typeof AudioContext }).webkitAudioContext;
    if (!AudioCtx) return;
    this.ctx = new AudioCtx();
    this.masterGain = this.ctx.createGain();
    this.masterGain.gain.value = this.muted ? 0 : this.volume;
    this.masterGain.connect(this.ctx.destination);
    this.startLoop();
  }

  public setMood(mood: MusicMood): void {
    if (this.mood === mood) return;
    this.mood = mood;
    this.step = 0;
  }

  public setVolume(v: number): void {
    this.volume = Math.max(0, Math.min(1, v));
    if (this.masterGain && this.ctx && !this.muted) {
      this.masterGain.gain.setTargetAtTime(this.volume, this.ctx.currentTime, 0.08);
    }
  }

  public getVolume(): number {
    return this.volume;
  }

  public setMuted(muted: boolean): void {
    this.muted = muted;
    if (this.masterGain && this.ctx) {
      this.masterGain.gain.setTargetAtTime(muted ? 0 : this.volume, this.ctx.currentTime, 0.06);
    }
  }

  public isMuted(): boolean {
    return this.muted;
  }

  private playBrass(freq: number, start: number, dur: number, gainAmt = 0.16): void {
    if (!this.ctx || !this.masterGain) return;
    for (const detune of [-5, 5]) {
      const osc = this.ctx.createOscillator();
      osc.type = 'sawtooth';
      osc.frequency.setValueAtTime(freq, start);
      osc.detune.value = detune;
      const lp = this.ctx.createBiquadFilter();
      lp.type = 'lowpass';
      lp.frequency.setValueAtTime(freq * 2.2, start);
      lp.frequency.exponentialRampToValueAtTime(freq * 4.2, start + dur * 0.25);
      lp.frequency.exponentialRampToValueAtTime(freq * 1.4, start + dur);
      const g = this.ctx.createGain();
      g.gain.setValueAtTime(0.001, start);
      g.gain.linearRampToValueAtTime(gainAmt * 0.5, start + Math.min(0.18, dur * 0.2));
      g.gain.exponentialRampToValueAtTime(0.001, start + dur);
      osc.connect(lp).connect(g).connect(this.masterGain);
      osc.start(start);
      osc.stop(start + dur + 0.04);
    }
  }

  private playPad(freq: number, start: number, dur: number, gainAmt = 0.11): void {
    if (!this.ctx || !this.masterGain) return;
    const osc = this.ctx.createOscillator();
    osc.type = 'triangle';
    osc.frequency.setValueAtTime(freq, start);
    const lp = this.ctx.createBiquadFilter();
    lp.type = 'lowpass';
    lp.frequency.value = 920;
    const g = this.ctx.createGain();
    g.gain.setValueAtTime(0.001, start);
    g.gain.linearRampToValueAtTime(gainAmt, start + dur * 0.35);
    g.gain.exponentialRampToValueAtTime(0.001, start + dur);
    osc.connect(lp).connect(g).connect(this.masterGain);
    osc.start(start);
    osc.stop(start + dur + 0.05);
  }

  private playCelesta(freq: number, start: number, dur: number, gainAmt = 0.09): void {
    if (!this.ctx || !this.masterGain) return;
    const osc = this.ctx.createOscillator();
    osc.type = 'sine';
    osc.frequency.setValueAtTime(freq, start);
    const g = this.ctx.createGain();
    g.gain.setValueAtTime(0.001, start);
    g.gain.linearRampToValueAtTime(gainAmt, start + 0.02);
    g.gain.exponentialRampToValueAtTime(0.001, start + dur);
    osc.connect(g).connect(this.masterGain);
    osc.start(start);
    osc.stop(start + dur + 0.05);
  }

  private playTimpani(freq: number, start: number, gainAmt = 0.22): void {
    if (!this.ctx || !this.masterGain) return;
    const osc = this.ctx.createOscillator();
    osc.type = 'sine';
    osc.frequency.setValueAtTime(freq * 1.4, start);
    osc.frequency.exponentialRampToValueAtTime(freq * 0.65, start + 0.26);
    const g = this.ctx.createGain();
    g.gain.setValueAtTime(gainAmt, start);
    g.gain.exponentialRampToValueAtTime(0.001, start + 0.35);
    osc.connect(g).connect(this.masterGain);
    osc.start(start);
    osc.stop(start + 0.38);
  }

  private startLoop(): void {
    if (this.timer !== null) clearInterval(this.timer);
    this.tick();
    this.timer = window.setInterval(() => this.tick(), 620);
  }

  private tick(): void {
    if (!this.ctx || !this.masterGain || this.muted || this.ctx.state !== 'running') return;
    const t = this.ctx.currentTime + 0.04;
    const s = this.step++;

    if (this.mood === 'crawl') {
      // Heroic cinematic Bb-major fanfare motif
      const melody: (number | null)[] = [
        233.08, null, 349.23, null, 311.13, 293.66, 261.63, 466.16,
        349.23, null, 311.13, 293.66, 261.63, 466.16, 349.23, null,
      ];
      const note = melody[s % melody.length];
      if (note) this.playBrass(note, t, 0.95, 0.16);
      if (s % 4 === 0) {
        const bass = [116.54, 174.61, 155.56, 130.81][Math.floor(s / 4) % 4];
        this.playPad(bass, t, 2.5, 0.14);
        this.playTimpani(bass * 0.5, t, 0.2);
      }
      if (s % 8 === 0) this.playBrass(116.54, t, 1.8, 0.12);
    } else if (this.mood === 'explore') {
      // Noble sweeping twin-sun / space horizon pads + sparse horn
      const chords = [
        [130.81, 196.0, 261.63, 311.13],
        [103.83, 155.56, 207.65, 261.63],
        [116.54, 174.61, 233.08, 293.66],
        [98.0, 146.83, 196.0, 246.94],
      ];
      if (s % 6 === 0) {
        const ch = chords[Math.floor(s / 6) % chords.length];
        for (const f of ch) this.playPad(f, t, 3.8, 0.065);
      }
      if (s % 12 === 3) this.playBrass(392.0, t, 1.9, 0.075);
      if (s % 12 === 9) this.playBrass(311.13, t, 1.7, 0.065);
    } else if (this.mood === 'force') {
      // Mystical shimmering Force temple motif
      const arp = [261.63, 311.13, 392.0, 466.16, 523.25, 466.16, 392.0, 349.23];
      this.playCelesta(arp[s % arp.length], t, 1.4, 0.08);
      if (s % 8 === 0) {
        this.playPad(130.81, t, 4.8, 0.09);
        this.playPad(196.0, t, 4.8, 0.07);
      }
    } else {
      // Driving combat low-brass ostinato
      const ostinato = [98.0, 98.0, 116.54, 98.0, 130.81, 98.0, 103.83, 98.0];
      const f = ostinato[s % ostinato.length];
      this.playTimpani(f * 0.72, t, 0.16);
      this.playBrass(f * 2, t, 0.42, 0.095);
      if (s % 4 === 0) this.playBrass(f, t, 0.9, 0.11);
    }
  }

  public dispose(): void {
    if (this.timer !== null) clearInterval(this.timer);
    this.timer = null;
    void this.ctx?.close();
  }
}
