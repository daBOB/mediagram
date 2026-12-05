// Procedural WebAudio dark-horror soundscape & event stings for Nachtwache:
// - Spuknacht (12+ · Gothic Crypt): eerie D-minor cathedral organ drone, howling crypt wind,
//   distant midnight bell tolls & ghostly minor-key music-box chimes.
// - Blutnacht (18+ · H.R. Giger Survival Horror): oppressive sub-bass tritone abyssal hum,
//   metallic cavern resonance, accelerating visceral heartbeat across Phases 1–4, distant thunder.
// Respects Spieltisch's TV music/effects volume & mute settings cleanly.

import type { NachtwacheEdition } from "../../protocol/NachtwacheEdition";
import { effectsGain, getSettings, musicVolume, subscribeSettings, type TvSettings } from "../settings/tv-settings";

export class NachtwacheAmbience {
  private readonly ctx = new AudioContext();
  private readonly bedGain = this.ctx.createGain();
  private readonly sfxGain = this.ctx.createGain();
  private readonly oscSub: OscillatorNode;
  private readonly oscFifth: OscillatorNode;
  private readonly oscEerie: OscillatorNode;
  private readonly eerieGain: GainNode;
  private readonly windFilter: BiquadFilterNode;
  private readonly windGain: GainNode;
  private readonly noiseBuf: AudioBuffer;
  private readonly unsubscribe: () => void;

  private edition: NachtwacheEdition = "teen";
  private hostPhase = 1;
  private urgent = false;
  private timer = 0;
  private beatTimer = 0;
  private disposed = false;

  private readonly unlock = () => {
    if (this.ctx.state === "suspended") void this.ctx.resume();
  };

  constructor() {
    this.bedGain.gain.value = 0;
    this.sfxGain.gain.value = effectsGain(getSettings());
    this.bedGain.connect(this.ctx.destination);
    this.sfxGain.connect(this.ctx.destination);

    // 1. Dark harmonic drone bed (detuned low oscillators through a warm low-pass filter)
    const droneFilter = this.ctx.createBiquadFilter();
    droneFilter.type = "lowpass";
    droneFilter.frequency.value = 260;
    droneFilter.Q.value = 2.4;
    droneFilter.connect(this.bedGain);

    // Slow breathing LFO on the drone filter cutoff
    const lfo = this.ctx.createOscillator();
    const lfoGain = this.ctx.createGain();
    lfo.frequency.value = 0.08;
    lfoGain.gain.value = 95;
    lfo.connect(lfoGain).connect(droneFilter.frequency);
    lfo.start();

    this.oscSub = this.ctx.createOscillator();
    this.oscSub.type = "sawtooth";
    this.oscSub.frequency.value = 55.0; // A1 gothic pedal tone
    const gSub = this.ctx.createGain();
    gSub.gain.value = 0.24;
    this.oscSub.connect(gSub).connect(droneFilter);

    this.oscFifth = this.ctx.createOscillator();
    this.oscFifth.type = "triangle";
    this.oscFifth.frequency.value = 82.41; // E2 (swaps to tritone 77.78 in Blutnacht!)
    const gFifth = this.ctx.createGain();
    gFifth.gain.value = 0.16;
    this.oscFifth.connect(gFifth).connect(droneFilter);

    this.oscEerie = this.ctx.createOscillator();
    this.oscEerie.type = "sine";
    this.oscEerie.frequency.value = 174.61; // haunting F3 minor sixth / upper shimmer
    this.eerieGain = this.ctx.createGain();
    this.eerieGain.gain.value = 0.055;
    this.oscEerie.connect(this.eerieGain).connect(droneFilter);

    this.oscSub.start();
    this.oscFifth.start();
    this.oscEerie.start();

    // 2. Looping eerie crypt wind (filtered noise buffer)
    const sr = this.ctx.sampleRate;
    const len = sr * 4;
    this.noiseBuf = this.ctx.createBuffer(1, len, sr);
    const data = this.noiseBuf.getChannelData(0);
    let b0 = 0, b1 = 0, b2 = 0;
    for (let i = 0; i < len; i++) {
      const white = Math.random() * 2 - 1;
      b0 = 0.997 * b0 + white * 0.029;
      b1 = 0.985 * b1 + white * 0.032;
      b2 = 0.950 * b2 + white * 0.048;
      data[i] = (b0 + b1 + b2) * 1.4;
    }

    const wind = this.ctx.createBufferSource();
    wind.buffer = this.noiseBuf;
    wind.loop = true;
    this.windFilter = this.ctx.createBiquadFilter();
    this.windFilter.type = "bandpass";
    this.windFilter.frequency.value = 340;
    this.windFilter.Q.value = 3.2;

    const windLfo = this.ctx.createOscillator();
    const windLfoGain = this.ctx.createGain();
    windLfo.frequency.value = 0.11;
    windLfoGain.gain.value = 180;
    windLfo.connect(windLfoGain).connect(this.windFilter.frequency);
    windLfo.start();

    this.windGain = this.ctx.createGain();
    this.windGain.gain.value = 0.22;
    wind.connect(this.windFilter).connect(this.windGain).connect(this.bedGain);
    wind.start();

    this.unsubscribe = subscribeSettings((s) => this.applySettings(s));
    this.applySettings(getSettings());
    addEventListener("keydown", this.unlock);
    addEventListener("pointerdown", this.unlock);

    // Periodic spooky accents (distant crypt bells, creaks, ghostly whispers, thunder)
    this.timer = window.setInterval(() => this.ambientAccent(), 7500);
    // Heartbeat loop (plays softly in Blutnacht & in Phase 3/4 of both editions)
    this.scheduleHeartbeat();
  }

  setMood(edition: NachtwacheEdition, hostPhase: number, remainingSecs: number) {
    const t = this.ctx.currentTime;
    this.hostPhase = hostPhase;
    this.urgent = remainingSecs <= 180 || hostPhase >= 4;
    if (edition === this.edition) return;
    this.edition = edition;

    if (edition === "adult") {
      // Blutnacht: deeper sub-bass + sinister tritone dissonance + darker cavern wind
      this.oscSub.frequency.setTargetAtTime(41.2, t, 0.8); // E1 abyssal drone
      this.oscFifth.frequency.setTargetAtTime(58.27, t, 0.8); // Bb1 devil's tritone!
      this.oscEerie.frequency.setTargetAtTime(123.47, t, 0.8);
      this.eerieGain.gain.setTargetAtTime(0.075, t, 0.8);
      this.windFilter.frequency.setTargetAtTime(220, t, 0.8);
      this.windGain.gain.setTargetAtTime(0.28, t, 0.8);
    } else {
      // Spuknacht: classic haunting gothic minor cathedral drone + whistling crypt wind
      this.oscSub.frequency.setTargetAtTime(55.0, t, 0.8); // A1
      this.oscFifth.frequency.setTargetAtTime(82.41, t, 0.8); // E2
      this.oscEerie.frequency.setTargetAtTime(174.61, t, 0.8); // F3
      this.eerieGain.gain.setTargetAtTime(0.055, t, 0.8);
      this.windFilter.frequency.setTargetAtTime(360, t, 0.8);
      this.windGain.gain.setTargetAtTime(0.22, t, 0.8);
    }
  }

  /** Spine-chilling sub-boom + dissonant horror sting when Der Nachtwächter appears! */
  playHostSting() {
    if (this.disposed || this.ctx.state !== "running") return;
    const t = this.ctx.currentTime;

    // Sub-bass impact drop
    const boom = this.ctx.createOscillator();
    const bg = this.ctx.createGain();
    boom.type = "sine";
    boom.frequency.setValueAtTime(120, t);
    boom.frequency.exponentialRampToValueAtTime(30, t + 1.4);
    bg.gain.setValueAtTime(0.55, t);
    bg.gain.exponentialRampToValueAtTime(0.001, t + 1.8);
    boom.connect(bg).connect(this.sfxGain);
    boom.start(t);
    boom.stop(t + 1.9);

    // Dissonant horror chord (minor second / tritone metallic swell)
    const freqs = this.edition === "adult" ? [155.56, 220.0, 233.08, 466.16] : [146.83, 220.0, 233.08, 440.0];
    for (const f of freqs) {
      const o = this.ctx.createOscillator();
      const g = this.ctx.createGain();
      o.type = "sawtooth";
      o.frequency.setValueAtTime(f, t);
      o.frequency.linearRampToValueAtTime(f * 0.96, t + 2.2);
      const flt = this.ctx.createBiquadFilter();
      flt.type = "bandpass";
      flt.frequency.value = f * 2.2;
      flt.Q.value = 3.0;
      g.gain.setValueAtTime(0.001, t);
      g.gain.linearRampToValueAtTime(0.11, t + 0.08);
      g.gain.exponentialRampToValueAtTime(0.001, t + 2.3);
      o.connect(flt).connect(g).connect(this.sfxGain);
      o.start(t);
      o.stop(t + 2.4);
    }
  }

  /** Eerie crystalline minor chime when a player gains a key or draws a card. */
  playSpookyChime() {
    if (this.disposed || this.ctx.state !== "running") return;
    const t = this.ctx.currentTime;
    const notes = this.edition === "adult" ? [329.63, 466.16, 622.25] : [440.0, 523.25, 659.25];
    notes.forEach((f, idx) => {
      const o = this.ctx.createOscillator();
      const g = this.ctx.createGain();
      o.type = "triangle";
      o.frequency.value = f;
      const start = t + idx * 0.09;
      g.gain.setValueAtTime(0.001, start);
      g.gain.linearRampToValueAtTime(0.14, start + 0.02);
      g.gain.exponentialRampToValueAtTime(0.001, start + 1.1);
      o.connect(g).connect(this.sfxGain);
      o.start(start);
      o.stop(start + 1.2);
    });
  }

  private ambientAccent() {
    if (this.disposed || this.ctx.state !== "running") return;
    const t = this.ctx.currentTime;
    const roll = Math.random();

    if (this.edition === "teen" && roll < 0.55) {
      // Distant haunted crypt bell toll (inharmonic partials)
      const base = 110 + (Math.random() < 0.5 ? 0 : 13.47);
      for (const [mul, amp, dec] of [
        [1.0, 0.16, 3.8],
        [2.0, 0.09, 2.7],
        [2.41, 0.07, 2.2],
        [3.12, 0.04, 1.5],
      ] as const) {
        const o = this.ctx.createOscillator();
        const g = this.ctx.createGain();
        o.type = "sine";
        o.frequency.value = base * mul;
        g.gain.setValueAtTime(0.001, t);
        g.gain.linearRampToValueAtTime(amp, t + 0.025);
        g.gain.exponentialRampToValueAtTime(0.0008, t + dec);
        o.connect(g).connect(this.bedGain);
        o.start(t);
        o.stop(t + dec + 0.1);
      }
    } else if (roll < 0.78) {
      // Distant low crypt thunder rumble / scraping metal swell
      const src = this.ctx.createBufferSource();
      src.buffer = this.noiseBuf;
      const flt = this.ctx.createBiquadFilter();
      flt.type = this.edition === "adult" ? "bandpass" : "lowpass";
      flt.frequency.setValueAtTime(this.edition === "adult" ? 520 : 140, t);
      flt.frequency.exponentialRampToValueAtTime(this.edition === "adult" ? 130 : 55, t + 2.6);
      flt.Q.value = this.edition === "adult" ? 6.0 : 1.2;
      const g = this.ctx.createGain();
      g.gain.setValueAtTime(0.001, t);
      g.gain.linearRampToValueAtTime(0.32, t + 0.45);
      g.gain.exponentialRampToValueAtTime(0.001, t + 2.8);
      src.connect(flt).connect(g).connect(this.bedGain);
      src.start(t);
      src.stop(t + 2.9);
    } else {
      // Creepy detuned music-box two-note whisper
      const pair = this.edition === "adult" ? [622.25, 587.33] : [659.25, 622.25];
      pair.forEach((f, idx) => {
        const o = this.ctx.createOscillator();
        const g = this.ctx.createGain();
        o.type = "sine";
        o.frequency.value = f + (Math.random() - 0.5) * 4;
        const st = t + idx * 0.42;
        g.gain.setValueAtTime(0.001, st);
        g.gain.linearRampToValueAtTime(0.06, st + 0.02);
        g.gain.exponentialRampToValueAtTime(0.0008, st + 1.4);
        o.connect(g).connect(this.bedGain);
        o.start(st);
        o.stop(st + 1.5);
      });
    }
  }

  private scheduleHeartbeat() {
    if (this.disposed) return;
    const bpm = this.urgent ? 104 : this.hostPhase >= 3 ? 82 : this.edition === "adult" ? 64 : 52;
    const intervalMs = Math.round(60000 / bpm);
    this.beatTimer = window.setTimeout(() => {
      if (!this.disposed && this.ctx.state === "running" && (this.edition === "adult" || this.hostPhase >= 2 || this.urgent)) {
        const t = this.ctx.currentTime;
        const amp = this.urgent ? 0.34 : this.edition === "adult" ? 0.24 : 0.14;
        for (const [offset, freq, gain] of [
          [0, 58, amp],
          [0.19, 48, amp * 0.72],
        ] as const) {
          const o = this.ctx.createOscillator();
          const g = this.ctx.createGain();
          o.type = "sine";
          o.frequency.setValueAtTime(freq * 1.4, t + offset);
          o.frequency.exponentialRampToValueAtTime(freq * 0.65, t + offset + 0.16);
          g.gain.setValueAtTime(0.001, t + offset);
          g.gain.linearRampToValueAtTime(gain, t + offset + 0.02);
          g.gain.exponentialRampToValueAtTime(0.001, t + offset + 0.22);
          o.connect(g).connect(this.bedGain);
          o.start(t + offset);
          o.stop(t + offset + 0.24);
        }
      }
      this.scheduleHeartbeat();
    }, intervalMs);
  }

  private applySettings(s: TvSettings) {
    const t = this.ctx.currentTime;
    const mVol = musicVolume(s);
    // Keep dark horror ambience rich & atmospheric without overpowering voices
    this.bedGain.gain.setTargetAtTime(mVol * 0.95, t, 0.25);
    this.sfxGain.gain.setTargetAtTime(effectsGain(s), t, 0.05);
  }

  dispose() {
    this.disposed = true;
    this.unsubscribe();
    clearInterval(this.timer);
    clearTimeout(this.beatTimer);
    removeEventListener("keydown", this.unlock);
    removeEventListener("pointerdown", this.unlock);
    void this.ctx.close();
  }
}
