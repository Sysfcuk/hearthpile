//! Every sound effect is synthesised at start-up into a WAV buffer:
//! no audio files ship with the game.

use crate::sim::Snd;
use macroquad::audio::{PlaySoundParams, Sound, load_sound_from_bytes, play_sound, set_sound_volume};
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

// ───────────── generative music & ambience ─────────────

fn midi(m: f32) -> f32 {
    440.0 * 2f32.powf((m - 69.0) / 12.0)
}

#[derive(Clone, Copy)]
enum Voice {
    Bell,
    MusicBox,
    Pad,
    Bass,
    Kick,
    Shaker,
}

/// Add one note into a looping buffer (tails wrap around to the start).
fn note(out: &mut [f32], start: f32, dur: f32, f: f32, vol: f32, v: Voice, seed: u32) {
    let len = out.len();
    let s0 = (start * SR) as usize;
    let n = (dur * SR) as usize;
    let mut ph = [0.0f32; 3];
    let mut r = Noise(seed.max(1));
    let mut hp_prev = 0.0;
    for i in 0..n {
        let t = i as f32 / SR;
        let x = match v {
            Voice::Bell => {
                ph[0] += f / SR;
                ph[1] += f * 2.0 / SR;
                ph[2] += f * 3.01 / SR;
                let env = (t / 0.004).min(1.0) * (-t * 3.2).exp();
                ((ph[0] * TAU).sin() + 0.32 * (ph[1] * TAU).sin() * (-t * 6.0).exp() + 0.12 * (ph[2] * TAU).sin() * (-t * 9.0).exp()) * env
            }
            Voice::MusicBox => {
                ph[0] += f / SR;
                ph[1] += f * 4.0 / SR;
                let env = (t / 0.002).min(1.0) * (-t * 4.5).exp();
                ((ph[0] * TAU).sin() + 0.45 * (ph[1] * TAU).sin() * (-t * 10.0).exp()) * env
            }
            Voice::Pad => {
                ph[0] += f * 0.997 / SR;
                ph[1] += f * 1.003 / SR;
                ph[2] += f * 0.5 / SR;
                let tri = |p: f32| 1.0 - 4.0 * ((p + 0.25).fract() - 0.5).abs();
                let att = (t / 0.9).min(1.0);
                let rel = ((dur - t) / 0.9).clamp(0.0, 1.0);
                (tri(ph[0]) + tri(ph[1]) + 0.5 * (ph[2] * TAU).sin()) * att * rel * 0.5
            }
            Voice::Bass => {
                ph[0] += f / SR;
                let env = (t / 0.01).min(1.0) * (-t * 2.8).exp();
                ((ph[0] * TAU).sin() + 0.25 * (ph[0] * 2.0 * TAU).sin()) * env
            }
            Voice::Kick => {
                let fk = 45.0 + 70.0 * (-t * 25.0).exp();
                ph[0] += fk / SR;
                (ph[0] * TAU).sin() * (-t * 9.0).exp()
            }
            Voice::Shaker => {
                let w = r.next();
                let hp = w - hp_prev;
                hp_prev = w;
                hp * (t / 0.004).min(1.0) * (-t * 60.0).exp()
            }
        };
        out[(s0 + i) % len] += x * vol;
    }
}

struct Theme {
    bpm: f32,
    scale: &'static [f32],
    chords: &'static [[f32; 3]],
    lead: Voice,
    perc: bool,
    density: f32,
    seed: u64,
}

/// Compose a 16-bar loop: pad chords, bass, a motif-based lead and soft percussion.
fn compose(th: &Theme) -> Vec<f32> {
    let beat = 60.0 / th.bpm;
    let bars = 16usize;
    let bar = beat * 4.0;
    let mut out = vec![0.0f32; (bar * bars as f32 * SR) as usize];
    let mut rng = crate::sim::Rng(th.seed);
    for b in (0..bars).step_by(2) {
        let ch = th.chords[(b / 2) % th.chords.len()];
        let t0 = b as f32 * bar;
        for (k, m) in ch.iter().enumerate() {
            note(&mut out, t0, bar * 2.0 + 0.6, midi(*m), 0.050, Voice::Pad, 11 + k as u32);
        }
        for beat_i in 0..8u32 {
            let strong = beat_i % 4 == 0;
            if strong || (th.perc && beat_i % 2 == 0) {
                note(&mut out, t0 + beat_i as f32 * beat, beat * 1.8, midi(ch[0] - 12.0), if strong { 0.16 } else { 0.10 }, Voice::Bass, 3);
            }
            if th.perc {
                if strong || beat_i % 4 == 2 {
                    note(&mut out, t0 + beat_i as f32 * beat, 0.3, 0.0, 0.16, Voice::Kick, 5);
                }
                note(&mut out, t0 + (beat_i as f32 + 0.5) * beat, 0.08, 0.0, 0.035, Voice::Shaker, 77 + beat_i);
                note(&mut out, t0 + (beat_i as f32 + 0.75) * beat, 0.05, 0.0, 0.018, Voice::Shaker, 99 + beat_i);
            }
        }
    }
    let patterns: [[u8; 8]; 6] = [[1, 0, 1, 0, 1, 1, 0, 0], [1, 0, 0, 1, 0, 0, 1, 0], [1, 1, 0, 1, 0, 1, 0, 0], [1, 0, 1, 1, 0, 0, 0, 0], [0, 0, 1, 0, 1, 0, 1, 1], [1, 0, 0, 0, 1, 0, 0, 0]];
    let n = th.scale.len() as i32;
    let mut motifs: Vec<Vec<(usize, i32)>> = Vec::new();
    let mut pos = n / 2;
    for _ in 0..3 {
        let mut m = Vec::new();
        for bar_i in 0..2usize {
            let pat = patterns[rng.int(patterns.len() as u32) as usize];
            for (slot, on) in pat.iter().enumerate() {
                if *on == 1 && rng.f() < th.density {
                    pos = (pos + rng.int(5) as i32 - 2).clamp(0, n - 1);
                    m.push((bar_i * 8 + slot, pos));
                }
            }
        }
        if m.is_empty() {
            m.push((0, 0));
        }
        motifs.push(m);
    }
    let order = [0usize, 1, 0, 2];
    for half in 0..2usize {
        for (k, &mi) in order.iter().enumerate() {
            let t0 = (half * 8 + k * 2) as f32 * bar;
            let last = k == 3;
            let len = motifs[mi].len();
            for (i, (slot, deg)) in motifs[mi].iter().enumerate() {
                let mut d = *deg;
                if last && i + 1 == len {
                    d = 0;
                }
                if half == 1 && k == 2 && i % 3 == 1 {
                    d = (d + 2).min(n - 1);
                }
                let t = t0 + *slot as f32 * beat * 0.5;
                note(&mut out, t, 1.6, midi(th.scale[d as usize]), 0.15, th.lead, 1 + i as u32);
                if half == 1 && th.density > 0.6 {
                    note(&mut out, t + beat * 0.02, 1.2, midi(th.scale[d as usize] - 12.0), 0.05, th.lead, 2 + i as u32);
                }
            }
        }
    }
    let peak = out.iter().fold(0.0f32, |a, x| a.max(x.abs())).max(0.001);
    for x in &mut out {
        *x = (*x / peak * 1.1).tanh() * 0.78;
    }
    out
}

/// Make a buffer loop seamlessly by cross-fading its tail into its head.
fn seamless(mut v: Vec<f32>, fade: usize) -> Vec<f32> {
    let n = v.len() - fade;
    for i in 0..fade {
        let k = i as f32 / fade as f32;
        v[i] = v[i] * k + v[n + i] * (1.0 - k);
    }
    v.truncate(n);
    v
}

fn wind_loop() -> Vec<f32> {
    let n = (14.0 * SR) as usize;
    let fade = (1.5 * SR) as usize;
    let mut v = vec![0.0f32; n + fade];
    let mut r = Noise(4242);
    let (mut a, mut b) = (0.0f32, 0.0f32);
    for (i, x) in v.iter_mut().enumerate() {
        let t = i as f32 / SR;
        let gust = 0.55 + 0.25 * (t * 0.45).sin() + 0.2 * (t * 1.13 + 1.0).sin();
        let lp = 0.012 + 0.03 * gust;
        a += (r.next() - a) * lp;
        b += (a - b) * lp;
        *x = b * 9.0 * gust;
    }
    seamless(v, fade)
}

fn fire_loop() -> Vec<f32> {
    let n = (8.0 * SR) as usize;
    let fade = (0.8 * SR) as usize;
    let mut v = vec![0.0f32; n + fade];
    let mut r = Noise(777);
    let mut lp = 0.0f32;
    for x in v.iter_mut() {
        lp += (r.next() - lp) * 0.02;
        *x = lp * 2.2;
    }
    let mut cr = crate::sim::Rng(31337);
    let total = (n + fade) as f32 / SR;
    for _ in 0..140 {
        let t = cr.range(0.0, total - 0.05);
        let s0 = (t * SR) as usize;
        let len = (cr.range(0.004, 0.02) * SR) as usize;
        let amp = cr.range(0.15, 0.6);
        let mut nz = Noise(cr.int(100000) + 1);
        for i in 0..len {
            if s0 + i < v.len() {
                let env = (-(i as f32) / (len as f32 * 0.25)).exp();
                v[s0 + i] += nz.next() * amp * env;
            }
        }
    }
    seamless(v, fade)
}

pub struct Sfx {
    music_day: Sound,
    music_night: Sound,
    wind: Sound,
    fire: Sound,
    loops_on: bool,
    pub music: bool,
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
    rescue: Sound,
    crate_snd: Sound,
    quest: Sound,
    splash: Sound,
    steps: Vec<Sound>,
    step_i: usize,
    bark: Sound,
    arrow: Sound,
    last: [f64; 24],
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

        // rescue: warm rising major arpeggio with a soft bell tail
        let mut rescue = buf(1.2);
        for (i, f) in [523.25, 659.25, 783.99, 1046.5, 1318.5].iter().enumerate() {
            tone(&mut rescue, i as f32 * 0.06, 0.7, *f, *f, 0.16, 0, 3.0);
        }
        tone(&mut rescue, 0.0, 0.9, 261.6, 261.6, 0.12, 1, 2.5);
        // crate: wooden thud + coin sparkle
        let mut crate_snd = buf(0.8);
        tone(&mut crate_snd, 0.0, 0.18, 140.0, 70.0, 0.6, 1, 5.0);
        noise(&mut crate_snd, 0.0, 0.08, 0.35, 0.3, 5.0, 61);
        for (i, f) in [1568.0, 2093.0, 2637.0, 3136.0].iter().enumerate() {
            tone(&mut crate_snd, 0.12 + i as f32 * 0.05, 0.3, *f, *f, 0.12, 0, 5.0);
        }
        // quest: short brassy fanfare
        let mut quest = buf(0.9);
        for (i, f) in [392.0, 523.25, 659.25].iter().enumerate() {
            tone(&mut quest, i as f32 * 0.09, 0.22, *f, *f, 0.18, 2, 4.0);
        }
        for f in [523.25, 659.25, 783.99] {
            tone(&mut quest, 0.3, 0.55, f, f, 0.12, 1, 2.5);
        }
        // splash: noisy burst + falling droplet blips
        let mut splash = buf(0.5);
        noise(&mut splash, 0.0, 0.25, 0.45, 0.25, 6.0, 81);
        for (i, f) in [1400.0, 1900.0, 1200.0].iter().enumerate() {
            tone(&mut splash, 0.08 + i as f32 * 0.07, 0.08, *f, *f * 0.6, 0.12, 0, 8.0);
        }
        // footsteps: short crunchy filtered noise, three variants
        let mut steps = Vec::new();
        for k in 0..3u32 {
            let mut st = buf(0.09);
            noise(&mut st, 0.0, 0.07, 0.35, 0.35 + k as f32 * 0.08, 7.0, 101 + k * 7);
            noise(&mut st, 0.015, 0.05, 0.25, 0.7, 9.0, 131 + k * 11);
            steps.push(snd(st).await);
        }
        // bark: two quick formant yips
        let mut bark = buf(0.4);
        for (i, f0) in [520.0f32, 600.0].iter().enumerate() {
            tone(&mut bark, i as f32 * 0.16, 0.11, *f0, *f0 * 0.7, 0.35, 2, 6.0);
            tone(&mut bark, i as f32 * 0.16, 0.11, *f0 * 2.0, *f0 * 1.3, 0.15, 0, 7.0);
            noise(&mut bark, i as f32 * 0.16, 0.05, 0.12, 0.4, 8.0, 7 + i as u32);
        }
        // arrow: airy "thwip"
        let mut arrow = buf(0.14);
        noise(&mut arrow, 0.0, 0.12, 0.35, 0.65, 6.0, 211);
        tone(&mut arrow, 0.0, 0.08, 1800.0, 700.0, 0.12, 0, 8.0);
        let mut roar = buf(0.9);
        noise(&mut roar, 0.0, 0.9, 0.5, 0.06, 2.5, 41);
        tone(&mut roar, 0.0, 0.85, 95.0, 60.0, 0.45, 2, 2.0);

        let day = Theme {
            bpm: 92.0,
            scale: &[67.0, 69.0, 72.0, 74.0, 76.0, 79.0, 81.0, 84.0, 86.0],
            chords: &[[60.0, 64.0, 67.0], [57.0, 60.0, 64.0], [53.0, 57.0, 60.0], [55.0, 59.0, 62.0]],
            lead: Voice::Bell,
            perc: true,
            density: 0.85,
            seed: 0xC0FFEE,
        };
        let night = Theme {
            bpm: 70.0,
            scale: &[69.0, 72.0, 74.0, 76.0, 79.0, 81.0, 84.0, 86.0],
            chords: &[[57.0, 60.0, 64.0], [53.0, 57.0, 60.0], [48.0, 52.0, 55.0], [55.0, 59.0, 62.0]],
            lead: Voice::MusicBox,
            perc: false,
            density: 0.55,
            seed: 0xBEEF,
        };
        Sfx {
            music_day: snd(compose(&day)).await,
            music_night: snd(compose(&night)).await,
            wind: snd(wind_loop()).await,
            fire: snd(fire_loop()).await,
            loops_on: false,
            music: true,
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
            rescue: snd(rescue).await,
            crate_snd: snd(crate_snd).await,
            quest: snd(quest).await,
            splash: snd(splash).await,
            steps,
            step_i: 0,
            bark: snd(bark).await,
            arrow: snd(arrow).await,
            last: [0.0; 24],
            muted: false,
        }
    }

    /// Start the looping layers (silent) and keep their mix updated every frame.
    pub fn mix(&mut self, music_day: f32, music_night: f32, wind: f32, fire: f32) {
        if !self.loops_on {
            self.loops_on = true;
            for snd in [&self.music_day, &self.music_night, &self.wind, &self.fire] {
                play_sound(snd, PlaySoundParams { looped: true, volume: 0.0 });
            }
        }
        let m = if self.music { 1.0 } else { 0.0 };
        let a = if self.muted { 0.0 } else { 1.0 };
        set_sound_volume(&self.music_day, music_day * m);
        set_sound_volume(&self.music_night, music_night * m);
        set_sound_volume(&self.wind, wind * a);
        set_sound_volume(&self.fire, fire * a);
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
            Snd::Rescue => (14, 0.3, 0.7),
            Snd::Crate => (15, 0.3, 0.7),
            Snd::Quest => (16, 0.3, 0.65),
            Snd::Splash => (17, 0.2, 0.55),
            Snd::Step => (18, 0.09, 0.22),
            Snd::Bark => (19, 0.3, 0.5),
            Snd::Arrow => (20, 0.08, 0.3),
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
            Snd::Rescue => &self.rescue,
            Snd::Crate => &self.crate_snd,
            Snd::Quest => &self.quest,
            Snd::Splash => &self.splash,
            Snd::Step => {
                self.step_i = (self.step_i + 1) % self.steps.len();
                &self.steps[self.step_i]
            }
            Snd::Bark => &self.bark,
            Snd::Arrow => &self.arrow,
        };
        play_sound(sound, PlaySoundParams { looped: false, volume: vol });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rms(v: &[f32]) -> f32 {
        (v.iter().map(|x| x * x).sum::<f32>() / v.len() as f32).sqrt()
    }

    #[test]
    fn music_and_ambience_are_sane() {
        let day = Theme {
            bpm: 92.0,
            scale: &[67.0, 69.0, 72.0, 74.0, 76.0, 79.0, 81.0, 84.0, 86.0],
            chords: &[[60.0, 64.0, 67.0], [57.0, 60.0, 64.0], [53.0, 57.0, 60.0], [55.0, 59.0, 62.0]],
            lead: Voice::Bell,
            perc: true,
            density: 0.85,
            seed: 0xC0FFEE,
        };
        let m = compose(&day);
        assert!(m.iter().all(|x| x.is_finite() && x.abs() <= 1.0));
        let r = rms(&m);
        println!("day music: {:.1}s rms {:.3}", m.len() as f32 / SR, r);
        assert!(r > 0.05 && r < 0.5);
        for (name, v) in [("wind", wind_loop()), ("fire", fire_loop())] {
            let r = rms(&v);
            // loop seam: the jump between last and first sample must be small
            let seam = (v[0] - v[v.len() - 1]).abs();
            println!("{name}: rms {r:.3} seam {seam:.4}");
            assert!(r > 0.01 && r < 0.6 && seam < 0.2);
        }
    }
}
