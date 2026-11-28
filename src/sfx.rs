//! Every sound effect is synthesised at start-up into a WAV buffer:
//! no audio files ship with the game.

use crate::sim::Snd;
use macroquad::audio::{PlaySoundParams, Sound, load_sound_from_bytes, play_sound};
use std::f32::consts::TAU;

const SR: f32 = 22050.0;

fn wav(samples: &[f32]) -> Vec<u8> {
    let n = samples.len() as u32;
    let mut v = Vec::with_capacity(44 + n as usize * 2);
    v.extend_from_slice(b"RIFF");
    v.extend_from_slice(&(36 + n * 2).to_le_bytes());
    v.extend_from_slice(b"WAVEfmt ");
    v.extend_from_slice(&16u32.to_le_bytes());
    v.extend_from_slice(&1u16.to_le_bytes()); // PCM
    v.extend_from_slice(&1u16.to_le_bytes()); // mono
    v.extend_from_slice(&(SR as u32).to_le_bytes());
    v.extend_from_slice(&(SR as u32 * 2).to_le_bytes());
    v.extend_from_slice(&2u16.to_le_bytes());
    v.extend_from_slice(&16u16.to_le_bytes());
    v.extend_from_slice(b"data");
    v.extend_from_slice(&(n * 2).to_le_bytes());
    for s in samples {
        let x = (s.clamp(-1.0, 1.0) * 32000.0) as i16;
        v.extend_from_slice(&x.to_le_bytes());
    }
    v
}

struct Noise(u32);
impl Noise {
    fn next(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 as f32 / u32::MAX as f32) * 2.0 - 1.0
    }
}

fn buf(dur: f32) -> Vec<f32> {
    vec![0.0; (dur * SR) as usize]
}

/// Add a pitched tone with exponential pitch glide and decay envelope.
fn tone(out: &mut [f32], start: f32, dur: f32, f0: f32, f1: f32, vol: f32, wave: u8, decay: f32) {
    let s0 = (start * SR) as usize;
    let n = (dur * SR) as usize;
    let mut ph = 0.0f32;
    for i in 0..n {
        let idx = s0 + i;
        if idx >= out.len() {
            break;
        }
        let t = i as f32 / n as f32;
        let f = f0 * (f1 / f0).powf(t);
        ph += f / SR;
        let x = match wave {
            0 => (ph * TAU).sin(),
            1 => 1.0 - 4.0 * ((ph + 0.25).fract() - 0.5).abs(),
            _ => {
                if ph.fract() < 0.5 {
                    0.6
                } else {
                    -0.6
                }
            }
        };
        let attack = (i as f32 / (0.004 * SR)).min(1.0);
        let env = attack * (-t * decay).exp();
        out[idx] += x * env * vol;
    }
}

fn noise(out: &mut [f32], start: f32, dur: f32, vol: f32, lp: f32, decay: f32, seed: u32) {
    let s0 = (start * SR) as usize;
    let n = (dur * SR) as usize;
    let mut r = Noise(seed.max(1));
    let mut y = 0.0;
    for i in 0..n {
        let idx = s0 + i;
        if idx >= out.len() {
            break;
        }
        let t = i as f32 / n as f32;
        y += (r.next() - y) * lp;
        let attack = (i as f32 / (0.003 * SR)).min(1.0);
        out[idx] += y * vol * attack * (-t * decay).exp();
    }
}

fn swell_noise(out: &mut [f32], vol: f32, seed: u32) {
    let n = out.len();
    let mut r = Noise(seed);
    let mut y = 0.0;
    for i in 0..n {
        let t = i as f32 / n as f32;
        let lp = 0.02 + 0.08 * (t * 9.0).sin().abs();
        y += (r.next() - y) * lp;
        let env = (t * std::f32::consts::PI).sin().powf(1.5);
        out[i] += y * vol * env * 3.0;
    }
}

pub struct Sfx {
    pops: Vec<Sound>,
    drop: Sound,
    chop: Sound,
    hit: Sound,
    coin: Sound,
    pay: Sound,
    unlock: Sound,
    level: Sound,
    blizzard: Sound,
    spill: Sound,
    freeze: Sound,
    kill: Sound,
    thaw: Sound,
    roar: Sound,
    last: [f64; 16],
    pub muted: bool,
}

async fn snd(samples: Vec<f32>) -> Sound {
    load_sound_from_bytes(&wav(&samples)).await.expect("synth sound")
}

impl Sfx {
    pub async fn load() -> Sfx {
        let mut pops = Vec::new();
        for k in 0..8 {
            let f = 520.0 * 2f32.powf(k as f32 / 8.0 * 1.2);
            let mut b = buf(0.09);
            tone(&mut b, 0.0, 0.09, f, f * 1.6, 0.45, 0, 7.0);
            tone(&mut b, 0.0, 0.05, f * 2.0, f * 3.0, 0.12, 1, 9.0);
            pops.push(snd(b).await);
        }
        let mut drop = buf(0.08);
        tone(&mut drop, 0.0, 0.08, 380.0, 220.0, 0.45, 0, 6.0);
        noise(&mut drop, 0.0, 0.02, 0.15, 0.5, 8.0, 3);

        let mut chop = buf(0.14);
        noise(&mut chop, 0.0, 0.06, 0.55, 0.35, 6.0, 11);
        tone(&mut chop, 0.0, 0.12, 170.0, 70.0, 0.6, 0, 5.0);
        tone(&mut chop, 0.0, 0.03, 900.0, 600.0, 0.15, 1, 10.0);

        let mut hit = buf(0.12);
        tone(&mut hit, 0.0, 0.11, 220.0, 90.0, 0.6, 1, 5.0);
        noise(&mut hit, 0.0, 0.05, 0.35, 0.25, 6.0, 17);

        let mut coin = buf(0.22);
        tone(&mut coin, 0.0, 0.08, 1568.0, 1568.0, 0.25, 0, 4.0);
        tone(&mut coin, 0.05, 0.17, 2093.0, 2093.0, 0.25, 0, 5.0);

        let mut pay = buf(0.05);
        tone(&mut pay, 0.0, 0.05, 1320.0, 1500.0, 0.18, 1, 6.0);

        let mut unlock = buf(0.75);
        for (i, f) in [523.25, 659.25, 783.99, 1046.5].iter().enumerate() {
            tone(&mut unlock, i as f32 * 0.07, 0.45, *f, *f, 0.25, 1, 4.0);
        }
        tone(&mut unlock, 0.28, 0.45, 1568.0, 1568.0, 0.12, 0, 3.0);

        let mut level = buf(1.3);
        for (i, f) in [392.0, 523.25, 659.25, 783.99, 1046.5, 1318.5].iter().enumerate() {
            tone(&mut level, i as f32 * 0.08, 0.8, *f, *f, 0.18, 1, 3.0);
        }
        for f in [523.25, 659.25, 783.99] {
            tone(&mut level, 0.5, 0.8, f, f, 0.13, 0, 2.5);
        }

        let mut blizzard = buf(1.8);
        swell_noise(&mut blizzard, 0.5, 23);

        let mut spill = buf(0.2);
        tone(&mut spill, 0.0, 0.2, 640.0, 180.0, 0.3, 2, 4.0);

        let mut freeze = buf(0.5);
        for (i, f) in [2093.0, 2637.0, 3136.0].iter().enumerate() {
            tone(&mut freeze, i as f32 * 0.05, 0.35, *f, *f * 0.98, 0.12, 0, 5.0);
        }
        tone(&mut freeze, 0.0, 0.4, 300.0, 200.0, 0.2, 1, 3.0);

        let mut kill = buf(0.18);
        tone(&mut kill, 0.0, 0.16, 300.0, 120.0, 0.5, 1, 4.0);
        tone(&mut kill, 0.03, 0.12, 800.0, 1200.0, 0.15, 0, 6.0);

        let mut thaw = buf(2.0);
        for (i, f) in [261.63, 329.63, 392.0, 523.25, 659.25, 783.99].iter().enumerate() {
            tone(&mut thaw, i as f32 * 0.12, 1.6, *f, *f, 0.12, 0, 1.6);
            tone(&mut thaw, i as f32 * 0.12, 1.6, *f * 2.0, *f * 2.0, 0.04, 1, 2.0);
        }

        let mut roar = buf(0.9);
        noise(&mut roar, 0.0, 0.9, 0.5, 0.06, 2.5, 41);
        tone(&mut roar, 0.0, 0.85, 95.0, 60.0, 0.45, 2, 2.0);

        Sfx {
            pops,
            drop: snd(drop).await,
            chop: snd(chop).await,
            hit: snd(hit).await,
            coin: snd(coin).await,
            pay: snd(pay).await,
            unlock: snd(unlock).await,
            level: snd(level).await,
            blizzard: snd(blizzard).await,
            spill: snd(spill).await,
            freeze: snd(freeze).await,
            kill: snd(kill).await,
            thaw: snd(thaw).await,
            roar: snd(roar).await,
            last: [0.0; 16],
            muted: false,
        }
    }

    pub fn play(&mut self, s: Snd, now: f64) {
        if self.muted {
            return;
        }
        let (slot, gap, vol) = match s {
            Snd::Pop(_) => (0, 0.035, 0.55),
            Snd::Drop => (1, 0.04, 0.5),
            Snd::Chop => (2, 0.05, 0.7),
            Snd::Hit => (3, 0.05, 0.6),
            Snd::Coin => (4, 0.07, 0.45),
            Snd::Pay => (5, 0.045, 0.4),
            Snd::Unlock => (6, 0.2, 0.7),
            Snd::Level => (7, 0.3, 0.7),
            Snd::Blizzard => (8, 1.0, 0.6),
            Snd::Spill => (9, 0.15, 0.6),
            Snd::Freeze => (10, 0.4, 0.45),
            Snd::Kill => (11, 0.06, 0.6),
            Snd::Thaw => (12, 1.0, 0.8),
            Snd::Roar => (13, 0.6, 0.7),
        };
        if now - self.last[slot] < gap {
            return;
        }
        self.last[slot] = now;
        let sound = match s {
            Snd::Pop(fill) => &self.pops[((fill.clamp(0.0, 1.0) * 7.0).round() as usize).min(7)],
            Snd::Drop => &self.drop,
            Snd::Chop => &self.chop,
            Snd::Hit => &self.hit,
            Snd::Coin => &self.coin,
            Snd::Pay => &self.pay,
            Snd::Unlock => &self.unlock,
            Snd::Level => &self.level,
            Snd::Blizzard => &self.blizzard,
            Snd::Spill => &self.spill,
            Snd::Freeze => &self.freeze,
            Snd::Kill => &self.kill,
            Snd::Thaw => &self.thaw,
            Snd::Roar => &self.roar,
        };
        play_sound(sound, PlaySoundParams { looped: false, volume: vol });
    }
}
