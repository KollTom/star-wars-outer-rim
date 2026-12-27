use bevy::prelude::*;
use rodio::{buffer::SamplesBuffer, OutputStream, OutputStreamHandle, Sink};
use std::f32::consts::TAU;

use crate::state::{AppMode, GameSession};

#[derive(Clone, Copy, Debug)]
pub enum SfxKind {
    UiClick,
    SaberIgnite,
    SaberSwing,
    SaberDeflect,
    BlasterShot,
    ForcePush,
    ForceJump,
    HitMarker,
    BuildPlace,
    CraftDone,
    HyperspaceJump,
    HealChime,
}

#[derive(Resource)]
pub struct AudioEngine {
    _stream: Option<OutputStream>,
    handle: Option<OutputStreamHandle>,
    music_sink: Option<Sink>,
    last_mode: Option<AppMode>,
}

// Safety: OutputStream is kept strictly alive inside Bevy Resource on main thread; Send+Sync required by Bevy Resource
unsafe impl Send for AudioEngine {}
unsafe impl Sync for AudioEngine {}

impl Default for AudioEngine {
    fn default() -> Self {
        match OutputStream::try_default() {
            Ok((stream, handle)) => {
                let music_sink = Sink::try_new(&handle).ok();
                Self {
                    _stream: Some(stream),
                    handle: Some(handle),
                    music_sink,
                    last_mode: None,
                }
            }
            Err(_) => Self {
                _stream: None,
                handle: None,
                music_sink: None,
                last_mode: None,
            },
        }
    }
}

impl AudioEngine {
    pub fn play_sfx(&self, kind: SfxKind, volume: f32) {
        let Some(handle) = &self.handle else { return };
        if volume <= 0.01 {
            return;
        }
        let samples = synth_sfx(kind, 44_100);
        if let Ok(sink) = Sink::try_new(handle) {
            sink.set_volume(volume.clamp(0.0, 1.0) * 0.45);
            sink.append(SamplesBuffer::new(1, 44_100, samples));
            sink.detach();
        }
    }

    pub fn update_music(&mut self, mode: AppMode, vol: f32) {
        if self.last_mode == Some(mode) {
            if let Some(s) = &self.music_sink {
                s.set_volume(vol.clamp(0.0, 1.0) * 0.25);
            }
            return;
        }
        self.last_mode = Some(mode);
        let Some(s) = &self.music_sink else { return };
        s.stop();
        if vol <= 0.01 {
            return;
        }
        let sr = 22_050u32;
        let samples = match mode {
            AppMode::Launch => synth_motif(sr, &[220.0, 293.66, 329.63, 293.66, 261.63, 220.0], 1.15),
            AppMode::OpeningCrawl => synth_motif(sr, &[196.0, 293.66, 261.63, 246.94, 220.0, 392.0, 293.66], 0.95),
            AppMode::Playing => synth_motif(sr, &[146.83, 174.61, 220.0, 196.0, 164.81, 146.83], 1.8),
            AppMode::Hyperspace => synth_hyperspace_bed(sr),
        };
        s.set_volume(vol.clamp(0.0, 1.0) * 0.25);
        s.append(SamplesBuffer::new(1, sr, samples));
        s.play();
    }
}

fn synth_sfx(kind: SfxKind, sr: u32) -> Vec<f32> {
    let dur = match kind {
        SfxKind::UiClick => 0.05,
        SfxKind::SaberIgnite => 0.42,
        SfxKind::SaberSwing => 0.22,
        SfxKind::SaberDeflect => 0.19,
        SfxKind::BlasterShot => 0.16,
        SfxKind::ForcePush => 0.36,
        SfxKind::ForceJump => 0.24,
        SfxKind::HitMarker => 0.07,
        SfxKind::BuildPlace => 0.14,
        SfxKind::CraftDone => 0.34,
        SfxKind::HyperspaceJump => 1.1,
        SfxKind::HealChime => 0.28,
    };
    let n = (dur * sr as f32) as usize;
    let mut out = Vec::with_capacity(n);
    let mut rng_state = 0x1234_5678u32;
    for i in 0..n {
        let t = i as f32 / sr as f32;
        let u = i as f32 / n as f32;
        rng_state = rng_state.wrapping_mul(1664525).wrapping_add(1013904223);
        let noise = ((rng_state >> 16) as f32 / 32768.0) - 1.0;

        let s = match kind {
            SfxKind::UiClick => (t * TAU * 860.0).sin() * (1.0 - u) * (1.0 - u) * 0.3,
            SfxKind::SaberIgnite => {
                let env = (u * 8.0).min(1.0) * (1.0 - u * 0.55);
                let hum = (t * TAU * 92.0).sin() * 0.5 + (t * TAU * 186.0).sin() * 0.25;
                (hum + noise * 0.32 * (1.0 - u)) * env * 0.7
            }
            SfxKind::SaberSwing => {
                let freq = 105.0 + 75.0 * (u * std::f32::consts::PI).sin();
                ((t * TAU * freq).sin() * 0.6 + noise * 0.12) * (u * std::f32::consts::PI).sin() * 0.6
            }
            SfxKind::SaberDeflect => {
                let freq = 1350.0 - 920.0 * u;
                ((t * TAU * freq).sin() * 0.55 + noise * 0.35 * (1.0 - u)) * (1.0 - u) * 0.65
            }
            SfxKind::BlasterShot => {
                let freq = 1480.0 * (1.0 - u).powi(2) + 120.0;
                ((t * TAU * freq).sin() * 0.7 + noise * 0.18) * (1.0 - u) * 0.6
            }
            SfxKind::ForcePush => {
                let freq = 240.0 * (1.0 - u * 0.75);
                ((t * TAU * freq).sin() * 0.65 + noise * 0.28 * (1.0 - u)) * (u * 6.0).min(1.0) * (1.0 - u) * 0.75
            }
            SfxKind::ForceJump => {
                let freq = 180.0 + 260.0 * u;
                (t * TAU * freq).sin() * (1.0 - u) * 0.45
            }
            SfxKind::HitMarker => (t * TAU * 1650.0).sin() * (1.0 - u) * 0.4,
            SfxKind::BuildPlace => ((t * TAU * 220.0).sin() + noise * 0.25) * (1.0 - u) * 0.5,
            SfxKind::CraftDone => {
                let f = if u < 0.5 { 440.0 } else { 659.25 };
                (t * TAU * f).sin() * (1.0 - u * 0.7) * 0.45
            }
            SfxKind::HyperspaceJump => {
                let freq = 90.0 + 980.0 * u * u;
                ((t * TAU * freq).sin() * 0.4 + noise * 0.32 * u) * (u * 3.0).min(1.0) * (1.0 - u * 0.25) * 0.7
            }
            SfxKind::HealChime => {
                ((t * TAU * 523.25).sin() + (t * TAU * 659.25).sin() * 0.5) * (1.0 - u) * 0.35
            }
        };
        out.push(s.clamp(-0.95, 0.95));
    }
    out
}

fn synth_motif(sr: u32, freqs: &[f32], note_sec: f32) -> Vec<f32> {
    let total = (freqs.len() as f32 * note_sec * sr as f32) as usize;
    let mut out = Vec::with_capacity(total);
    for (idx, &f) in freqs.iter().enumerate() {
        let ns = (note_sec * sr as f32) as usize;
        for i in 0..ns {
            let t = i as f32 / sr as f32;
            let u = i as f32 / ns as f32;
            let env = (u * 5.0).min(1.0) * (1.0 - (u * 0.85).powi(2));
            let brass = (t * TAU * f).sin() * 0.5
                + (t * TAU * f * 0.5).sin() * 0.35
                + (t * TAU * f * 1.5).sin() * 0.14;
            let pad = (t * TAU * f * 2.0 + idx as f32).sin() * 0.06;
            out.push(((brass + pad) * env * 0.45).clamp(-0.9, 0.9));
        }
    }
    out
}

fn synth_hyperspace_bed(sr: u32) -> Vec<f32> {
    let n = sr as usize * 3;
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        let t = i as f32 / sr as f32;
        let u = i as f32 / n as f32;
        let f = 75.0 + 380.0 * u;
        out.push(((t * TAU * f).sin() * 0.35 + (t * TAU * f * 1.498).sin() * 0.2) * (1.0 - u * 0.3));
    }
    out
}

pub struct GameAudioPlugin;

impl Plugin for GameAudioPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<AudioEngine>()
            .add_systems(Update, sync_music_system);
    }
}

fn sync_music_system(
    mut audio: ResMut<AudioEngine>,
    mode: Res<State<AppMode>>,
    session: Res<GameSession>,
) {
    audio.update_music(*mode.get(), session.save.settings.music_volume);
}
