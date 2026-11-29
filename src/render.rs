//! World + HUD rendering.
//!
//! Frame pipeline:
//!  1. scene pass  -> off-screen render target (super-sampled), all sprites
//!  2. light pass  -> low-res light map: ambient (day/night) + additive lights
//!  3. composite   -> screen, through the grading shader (gfx::FRAG_COMPOSITE)
//!  4. overlays    -> unlit labels, bubbles, HUD, foreground snow

use crate::art::{self, Look, Pose, Tool};
use crate::gfx;
use crate::sim::*;
use macroquad::prelude::*;
use std::collections::VecDeque;

mod fort_view;

pub fn fmt_num(n: u64) -> String {
    if n < 10_000 {
        format!("{n}")
    } else if n < 1_000_000 {
        format!("{:.1}K", n as f64 / 1000.0)
    } else {
        format!("{:.2}M", n as f64 / 1_000_000.0)
    }
}

fn smooth(e0: f32, e1: f32, x: f32) -> f32 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[derive(Clone, Copy, PartialEq)]
enum PKind {
    Dot,
    Smoke,
    Spark,
}

struct Particle {
    pos: Vec2,
    z: f32,
    vel: Vec2,
    vz: f32,
    life: f32,
    max: f32,
    color: Color,
    size: f32,
    grav: f32,
    kind: PKind,
}

struct FloatText {
    pos: Vec2,
    text: String,
    color: Color,
    life: f32,
}

struct Toast {
    title: String,
    sub: String,
    t: f32,
}

struct Flake {
    p: Vec2,
    v: f32,
    r: f32,
    ph: f32,
}

struct Ring {
    pos: Vec2,
    t: f32,
    color: Color,
}

struct UiCoin {
    from: Vec2,
    t: f32,
    delay: f32,
    arc: f32,
}

pub struct Renderer {
    pub font: Font,
    decals: Vec<(Vec2, u8, f32)>,
    particles: Vec<Particle>,
    texts: Vec<FloatText>,
    toasts: VecDeque<Toast>,
    flakes: Vec<Flake>,
    near: Vec<Flake>,
    rings: Vec<Ring>,
    footprints: VecDeque<(Vec2, f32, f32)>,
    last_step: Vec2,
    step_side: f32,
    snow_tex: Texture2D,
    scene_rt: Option<RenderTarget>,
    light_rt: Option<RenderTarget>,
    rt_key: (u32, u32, u32, u32),
    pub cam: Vec2,
    pub zoom: f32,
    punch: f32,
    shake: f32,
    shake_off: Vec2,
    sw: f32,
    sh: f32,
    pub u: f32,
    pub t: f32,
    spark_acc: f32,
    smoke_acc: f32,
    breath_t: f32,
    thaw_t: f32,
    rng: Rng,
    coin_disp: f64,
    coin_bump: f32,
    ui_coins: Vec<UiCoin>,
    last_coins: u64,
    last_stack: usize,
    stack_pop: f32,
    stack_label: Option<(Vec2, String, Color)>,
    flash: f32,
    pub hitstop: f32,
    night: f32,
    player_screen: Vec2,
    pub fade: f32,
    /// Opening camera shot on the freezing queue (seconds left).
    intro: f32,
    decor: Vec<(Vec2, Decor, u8)>,
    trail_t: f32,
}

#[derive(Clone, Copy, PartialEq)]
enum Decor {
    Lantern,
    Barrel,
    Snowman,
    Banner(Color),
}


fn camp_decor() -> Vec<(Vec2, Decor, u8)> {
    vec![
        (vec2(-140.0, -110.0), Decor::Lantern, 1),
        (vec2(140.0, -110.0), Decor::Lantern, 1),
        (vec2(-160.0, 110.0), Decor::Lantern, 2),
        (vec2(165.0, 105.0), Decor::Lantern, 2),
        (vec2(175.0, -28.0), Decor::Barrel, 1),
        (vec2(196.0, -40.0), Decor::Barrel, 2),
        (vec2(-318.0, -30.0), Decor::Barrel, 3),
        (vec2(380.0, -170.0), Decor::Snowman, 2),
        (vec2(-120.0, -300.0), Decor::Snowman, 4),
        (vec2(-210.0, -170.0), Decor::Banner(Color::new(0.85, 0.22, 0.20, 1.0)), 5),
        (vec2(210.0, -170.0), Decor::Banner(Color::new(0.22, 0.45, 0.85, 1.0)), 5),
        (vec2(0.0, -330.0), Decor::Lantern, 6),
        (vec2(-330.0, 200.0), Decor::Lantern, 6),
        (vec2(430.0, 120.0), Decor::Lantern, 7),
        (vec2(-60.0, 300.0), Decor::Banner(Color::new(0.95, 0.75, 0.2, 1.0)), 8),
    ]
}

fn snow_texture() -> Texture2D {
    const N: usize = 256;
    let hash = |x: i32, y: i32, p: i32| -> f32 {
        let x = x.rem_euclid(p);
        let y = y.rem_euclid(p);
        let mut h = (x as u32).wrapping_mul(374_761_393) ^ (y as u32).wrapping_mul(668_265_263);
        h = (h ^ (h >> 13)).wrapping_mul(1_274_126_177);
        ((h ^ (h >> 16)) & 0xffff) as f32 / 65535.0
    };
    let noise = |x: f32, y: f32, p: i32| -> f32 {
        let xi = x.floor() as i32;
        let yi = y.floor() as i32;
        let fx = x - xi as f32;
        let fy = y - yi as f32;
        let sx = fx * fx * (3.0 - 2.0 * fx);
        let sy = fy * fy * (3.0 - 2.0 * fy);
        let a = hash(xi, yi, p);
        let b = hash(xi + 1, yi, p);
        let c = hash(xi, yi + 1, p);
        let d = hash(xi + 1, yi + 1, p);
        a + (b - a) * sx + (c - a) * sy + (a - b - c + d) * sx * sy
    };
    let mut px = vec![0u8; N * N * 4];
    for y in 0..N {
        for x in 0..N {
            let u = x as f32 / N as f32;
            let v = y as f32 / N as f32;
            let mut n = 0.0;
            let mut amp = 0.5;
            let mut freq = 4;
            for _ in 0..5 {
                n += noise(u * freq as f32, v * freq as f32, freq) * amp;
                amp *= 0.5;
                freq *= 2;
            }
            // wind ripples (sastrugi)
            let rip = ((u * 6.0 + v * 2.0) * std::f32::consts::TAU + n * 6.0).sin() * 0.5 + 0.5;
            let k = smooth(0.30, 0.72, n) * 0.85 + rip * 0.15;
            let grain = hash(x as i32 * 7, y as i32 * 13, 9999) * 0.025;
            let shade = (0.82, 0.88, 0.97);
            let lit = (0.97, 0.985, 1.0);
            let r = shade.0 + (lit.0 - shade.0) * k + grain;
            let g = shade.1 + (lit.1 - shade.1) * k + grain;
            let b = shade.2 + (lit.2 - shade.2) * k + grain * 0.5;
            let i = (y * N + x) * 4;
            px[i] = (r.min(1.0) * 255.0) as u8;
            px[i + 1] = (g.min(1.0) * 255.0) as u8;
            px[i + 2] = (b.min(1.0) * 255.0) as u8;
            px[i + 3] = 255;
        }
    }
    let t = Texture2D::from_rgba8(N as u16, N as u16, &px);
    t.set_filter(FilterMode::Linear);
    t
}

impl Renderer {
    pub fn new(font: Font) -> Renderer {
        let mut rng = Rng(777);
        let mut decals = Vec::new();
        let (x0, y0, x1, y1) = WORLD;
        for _ in 0..1100 {
            let p = vec2(rng.range(x0, x1), rng.range(y0, y1));
            if p.length() < 120.0 {
                continue;
            }
            let roll = rng.f();
            let kind = if roll < 0.32 {
                0
            } else if roll < 0.45 {
                1
            } else if roll < 0.60 {
                2
            } else if roll < 0.70 {
                3
            } else {
                4
            };
            decals.push((p, kind, rng.f()));
        }
        decals.sort_by(|a, b| a.0.y.total_cmp(&b.0.y));
        let mut flakes = Vec::new();
        for _ in 0..260 {
            flakes.push(Flake { p: vec2(rng.f(), rng.f()), v: rng.range(0.5, 1.0), r: rng.range(1.0, 3.0), ph: rng.range(0.0, 6.3) });
        }
        let mut near = Vec::new();
        for _ in 0..14 {
            near.push(Flake { p: vec2(rng.f(), rng.f()), v: rng.range(0.6, 1.0), r: rng.range(6.0, 12.0), ph: rng.range(0.0, 6.3) });
        }
        Renderer {
            font,
            decals,
            particles: Vec::new(),
            texts: Vec::new(),
            toasts: VecDeque::new(),
            flakes,
            near,
            rings: Vec::new(),
            footprints: VecDeque::new(),
            last_step: Vec2::ZERO,
            step_side: 1.0,
            snow_tex: snow_texture(),
            scene_rt: None,
            light_rt: None,
            rt_key: (0, 0, 0, 0),
            cam: vec2(0.0, 60.0),
            zoom: 1.0,
            punch: 0.0,
            shake: 0.0,
            shake_off: Vec2::ZERO,
            sw: 1.0,
            sh: 1.0,
            u: 1.0,
            t: 0.0,
            spark_acc: 0.0,
            smoke_acc: 0.0,
            breath_t: 0.0,
            thaw_t: 0.0,
            rng,
            coin_disp: 0.0,
            coin_bump: 0.0,
            ui_coins: Vec::new(),
            last_coins: 0,
            last_stack: 0,
            stack_pop: 0.0,
            stack_label: None,
            flash: 0.0,
            hitstop: 0.0,
            night: 0.0,
            player_screen: Vec2::ZERO,
            fade: 1.0,
            intro: 0.0,
            decor: camp_decor(),
            trail_t: 0.0,
        }
    }

    pub fn night(&self) -> f32 {
        self.night
    }
    /// Burst of coins flying from `from` (screen) into the HUD counter.
    pub fn coin_burst(&mut self, from: Vec2, n: usize) {
        for i in 0..n.min(40) {
            let jitter = vec2(self.rng.range(-60.0, 60.0), self.rng.range(-40.0, 40.0)) * self.u;
            self.ui_coins.push(UiCoin { from: from + jitter, t: 0.0, delay: i as f32 * 0.03, arc: self.rng.range(-120.0, 120.0) });
        }
    }

    /// Snap the rolling counters etc. when switching games.
    pub fn reset_for(&mut self, g: &Game) {
        self.coin_disp = g.coins as f64;
        self.last_coins = g.coins;
        self.last_stack = g.player.stack.len();
        self.cam = g.player.pos;
        self.ui_coins.clear();
        self.texts.clear();
        self.toasts.clear();
        self.fade = 1.0;
        if g.time < 1.0 && !g.survivors.is_empty() {
            self.intro = 2.6;
            self.cam = QUEUE0 + vec2(40.0, -30.0);
        }
    }

    // ───────────── text ─────────────
    pub fn text(&self, s: &str, x: f32, y: f32, size: f32, color: Color, align: f32, outline: bool) -> f32 {
        let dpi = screen_dpi_scale();
        let base = ((size * dpi / 4.0).ceil() * 4.0).clamp(8.0, 256.0);
        let fs = base as u16;
        let scale = size / (base / dpi) / dpi;
        let dims = measure_text(s, Some(&self.font), fs, scale);
        let x0 = x - dims.width * align;
        let y0 = y + size * 0.36;
        if outline {
            let o = (size * 0.075).max(1.0);
            let ink = Color::new(0.06, 0.08, 0.16, color.a * 0.92);
            for (dx, dy) in [(-o, 0.0), (o, 0.0), (0.0, -o), (0.0, o), (-o, -o), (o, -o), (-o, o), (o, o), (0.0, o * 2.2), (o, o * 2.2), (-o, o * 2.2)] {
                draw_text_ex(s, x0 + dx, y0 + dy, TextParams { font: Some(&self.font), font_size: fs, font_scale: scale, color: ink, ..Default::default() });
            }
        }
        draw_text_ex(s, x0, y0, TextParams { font: Some(&self.font), font_size: fs, font_scale: scale, color, ..Default::default() });
        dims.width
    }

    pub fn text_width(&self, s: &str, size: f32) -> f32 {
        let dpi = screen_dpi_scale();
        let base = ((size * dpi / 4.0).ceil() * 4.0).clamp(8.0, 256.0);
        let scale = size / (base / dpi) / dpi;
        measure_text(s, Some(&self.font), base as u16, scale).width
    }

    #[inline]
    pub fn w2s(&self, p: Vec2) -> Vec2 {
        (p - self.cam) * self.zoom + vec2(self.sw * 0.5, self.sh * 0.56) + self.shake_off
    }
    #[inline]
    fn on_screen(&self, p: Vec2, m: f32) -> bool {
        p.x > -m && p.x < self.sw + m && p.y > -m && p.y < self.sh + m * 2.5
    }

    // ───────────── effects intake ─────────────
    pub fn consume(&mut self, fx: Vec<Fx>) {
        for f in fx {
            match f {
                Fx::Puff(p, c, n) => {
                    for _ in 0..n {
                        let d = self.rng.dir();
                        let soft = c.r > 0.85 && c.g > 0.85;
                        self.particles.push(Particle {
                            pos: p,
                            z: self.rng.range(5.0, 25.0),
                            vel: d * self.rng.range(20.0, 100.0),
                            vz: self.rng.range(30.0, 140.0),
                            life: 0.0,
                            max: self.rng.range(0.35, 0.75),
                            color: c,
                            size: self.rng.range(2.5, 6.0) * if soft { 1.6 } else { 1.0 },
                            grav: 220.0,
                            kind: if soft { PKind::Smoke } else { PKind::Dot },
                        });
                    }
                }
                Fx::Text(p, s, c) => {
                    if self.texts.len() < 60 {
                        self.texts.push(FloatText { pos: p, text: s, color: c, life: 0.0 });
                    }
                }
                Fx::Toast(a, b) => {
                    if self.toasts.len() > 3 {
                        self.toasts.pop_front();
                    }
                    if a.starts_with("UNLOCKED") || a.starts_with("HEARTH") || a.starts_with("THE THAW") || a.starts_with("FROSTJAW") {
                        self.punch = self.punch.max(0.07);
                    }
                    self.toasts.push_back(Toast { title: a, sub: b, t: 0.0 });
                }
                Fx::Shake(a) => {
                    self.shake = self.shake.max(a);
                    if a >= 0.5 {
                        self.hitstop = self.hitstop.max(0.09);
                    }
                }
                Fx::Ring(p, c) => {
                    self.rings.push(Ring { pos: p, t: 0.0, color: c });
                    self.flash = self.flash.max(0.35);
                    for _ in 0..24 {
                        let d = self.rng.dir();
                        self.particles.push(Particle {
                            pos: p,
                            z: self.rng.range(10.0, 40.0),
                            vel: d * self.rng.range(80.0, 220.0),
                            vz: self.rng.range(100.0, 260.0),
                            life: 0.0,
                            max: self.rng.range(0.6, 1.2),
                            color: if self.rng.f() < 0.5 { art::GOLD_LIGHT } else { c },
                            size: self.rng.range(1.5, 3.5),
                            grav: 300.0,
                            kind: PKind::Spark,
                        });
                    }
                }
                Fx::Vibrate(ms) => crate::platform::vibrate(ms),
                Fx::CoinBurst(p, n) => {
                    let sp = self.w2s(p) - vec2(0.0, 30.0 * self.zoom);
                    self.coin_burst(sp, n as usize);
                }
            }
        }
    }

    fn spawn(&mut self, p: Particle) {
        if self.particles.len() < 1100 {
            self.particles.push(p);
        }
    }

    pub fn update(&mut self, g: &Game, dt: f32) {
        self.t += dt;
        self.sw = screen_width();
        self.sh = screen_height();
        self.u = (self.sw.min(self.sh) / 400.0).clamp(0.8, 2.2);
        self.fade = (self.fade - dt * 2.5).max(0.0);
        // camera
        let n = g.player.stack.len();
        let rows = stack_rows(n) as f32;
        let base = self.sw.min(self.sh * 0.75) / 440.0;
        let target_zoom = base / (1.0 + (1.0 + rows / 25.0).log2() * 0.22);
        self.punch = (self.punch - dt * 0.25).max(0.0);
        self.zoom += (target_zoom * (1.0 + self.punch) - self.zoom) * (1.0 - (-2.5 * dt).exp());
        let lift = (stack_top_h(n) * 0.35).min(160.0);
        self.intro = (self.intro - dt).max(0.0);
        let (target, follow) = if self.intro > 0.6 {
            (QUEUE0 + vec2(40.0, -30.0), 3.0)
        } else if self.intro > 0.0 {
            (g.player.pos + vec2(0.0, -lift), 3.0)
        } else {
            (g.player.pos + vec2(0.0, -lift) + g.player.vel * 0.18, 7.5)
        };
        self.cam += (target - self.cam) * (1.0 - (-follow * dt).exp());
        self.shake = (self.shake - dt * 1.8).max(0.0);
        self.shake_off = if self.shake > 0.0 { self.rng.dir() * self.shake * 10.0 * self.u } else { Vec2::ZERO };
        self.flash = (self.flash - dt * 1.5).max(0.0);
        self.player_screen = self.w2s(g.player.pos) - vec2(0.0, 40.0 * self.zoom);

        // day / night from game time (5 minute cycle)
        let phase = (g.time / 300.0 + 0.1).fract();
        self.night = smooth(0.52, 0.66, phase) * (1.0 - smooth(0.88, 0.99, phase));
        // the sun crosses from east to west during the day; shadows swing and lengthen
        let sun = ((phase + 0.05).fract() / 0.62).clamp(0.0, 1.0);
        let sun_x = 1.0 - 2.0 * sun;
        art::set_sun(-sun_x * 0.55, sun_x.abs() * 0.55, 1.0 - self.night * 0.55);
        // rocket boots leave sparks
        if g.boots_lv >= 3 && g.player.vel.length() > 60.0 {
            self.trail_t += dt;
            while self.trail_t > 0.03 {
                self.trail_t -= 0.03;
                let back = -g.player.vel.normalize_or_zero();
                let p = Particle {
                    pos: g.player.pos + back * 6.0 + vec2(self.rng.range(-5.0, 5.0), 0.0),
                    z: 2.0,
                    vel: back * self.rng.range(20.0, 60.0),
                    vz: self.rng.range(10.0, 40.0),
                    life: 0.0,
                    max: 0.4,
                    color: if self.rng.f() < 0.5 { Color::new(0.5, 0.8, 1.0, 1.0) } else { art::GOLD_LIGHT },
                    size: self.rng.range(1.0, 2.0),
                    grav: 60.0,
                    kind: PKind::Spark,
                };
                self.spawn(p);
            }
        }

        // stack pop & coin counter
        if n > self.last_stack {
            self.stack_pop = 1.0;
        }
        self.last_stack = n;
        self.stack_pop = (self.stack_pop - dt * 8.0).max(0.0);
        if g.coins > self.last_coins && g.player.pos.distance(COIN_PILE) < 80.0 {
            let k = ((g.coins - self.last_coins) as usize).clamp(1, 4);
            for i in 0..k {
                if self.ui_coins.len() < 40 {
                    let jitter = vec2(self.rng.range(-20.0, 20.0), self.rng.range(-20.0, 10.0));
                    self.ui_coins.push(UiCoin { from: self.player_screen + jitter, t: 0.0, delay: i as f32 * 0.04, arc: self.rng.range(-80.0, 80.0) });
                }
            }
        }
        self.last_coins = g.coins;
        let target_coins = g.coins as f64;
        self.coin_disp += (target_coins - self.coin_disp) * (1.0 - (-9.0 * dt as f64).exp());
        if (target_coins - self.coin_disp).abs() < 0.5 {
            self.coin_disp = target_coins;
        }
        self.coin_bump = (self.coin_bump - dt * 5.0).max(0.0);
        for c in &mut self.ui_coins {
            if c.delay > 0.0 {
                c.delay -= dt;
            } else {
                c.t += dt / 0.55;
            }
        }
        let before = self.ui_coins.len();
        self.ui_coins.retain(|c| c.t < 1.0);
        if self.ui_coins.len() < before {
            self.coin_bump = 1.0;
        }

        // footprints
        if g.player.vel.length() > 30.0 && g.player.pos.distance(self.last_step) > 16.0 {
            self.last_step = g.player.pos;
            self.step_side = -self.step_side;
            let perp = vec2(-g.player.vel.y, g.player.vel.x).normalize_or_zero();
            self.footprints.push_back((g.player.pos + perp * 4.0 * self.step_side, self.t, g.player.vel.y.atan2(g.player.vel.x)));
            if self.footprints.len() > 90 {
                self.footprints.pop_front();
            }
            // kicked-up snow
            let back = -g.player.vel.normalize_or_zero();
            let p = Particle {
                pos: g.player.pos,
                z: 2.0,
                vel: back * self.rng.range(20.0, 50.0) + self.rng.dir() * 10.0,
                vz: self.rng.range(20.0, 50.0),
                life: 0.0,
                max: 0.45,
                color: Color::new(1.0, 1.0, 1.0, 0.8),
                size: self.rng.range(2.0, 3.5),
                grav: 150.0,
                kind: PKind::Smoke,
            };
            self.spawn(p);
        }
        // hearth sparks
        if g.hearth.fuel > 0.0 {
            self.spark_acc += dt * (12.0 + g.hearth.level as f32 * 2.0);
            while self.spark_acc >= 1.0 {
                self.spark_acc -= 1.0;
                let c = if self.rng.f() < 0.5 { art::FIRE_MID } else { art::FIRE_IN };
                let p = Particle {
                    pos: HEARTH + vec2(self.rng.range(-20.0, 20.0), self.rng.range(-6.0, 6.0)),
                    z: 30.0,
                    vel: vec2(self.rng.range(-18.0, 18.0), 0.0),
                    vz: self.rng.range(60.0, 150.0),
                    life: 0.0,
                    max: self.rng.range(0.6, 1.4),
                    color: c,
                    size: self.rng.range(1.0, 2.2),
                    grav: -10.0,
                    kind: PKind::Spark,
                };
                self.spawn(p);
            }
        }
        // smoke
        self.smoke_acc += dt * 3.0;
        while self.smoke_acc >= 1.0 {
            self.smoke_acc -= 1.0;
            let mut sources: Vec<(Vec2, f32)> = Vec::new();
            if g.hearth.fuel <= 0.0 {
                sources.push((HEARTH, 20.0));
            } else {
                sources.push((HEARTH + vec2(0.0, -4.0), 80.0));
            }
            for gr in &g.grills {
                if gr.raw > 0 {
                    sources.push((gr.pos + vec2(26.0, -10.0), 58.0));
                }
            }
            for (k, pos) in [(WKind::Lumber, LUMBER_HUT), (WKind::Hunter, HUNTER_LODGE), (WKind::Runner, RUNNER_SHACK), (WKind::Miner, MINER_HUT), (WKind::Fisher, FISHER_HUT)] {
                if g.workers.iter().any(|w| w.kind == k) {
                    sources.push((pos + vec2(23.0, -6.0), 82.0));
                }
            }
            for (sp, z) in sources {
                let p = Particle {
                    pos: sp,
                    z,
                    vel: vec2(self.rng.range(4.0, 16.0), 0.0),
                    vz: self.rng.range(18.0, 32.0),
                    life: 0.0,
                    max: 2.6,
                    color: Color::new(0.80, 0.83, 0.90, 0.40),
                    size: self.rng.range(5.0, 8.0),
                    grav: -4.0,
                    kind: PKind::Smoke,
                };
                self.spawn(p);
            }
        }
        // breath vapour
        self.breath_t += dt;
        if self.breath_t > 1.4 {
            self.breath_t = 0.0;
            let mut heads: Vec<(Vec2, f32)> = vec![(g.player.pos, g.player.face)];
            for sv in g.survivors.iter().take(6) {
                if sv.warmth > 0.0 {
                    heads.push((sv.pos, sv.face));
                }
            }
            for (pos, face) in heads {
                let p = Particle {
                    pos: pos + vec2(face * 8.0, 1.0),
                    z: 30.0,
                    vel: vec2(face * 22.0, 0.0),
                    vz: 6.0,
                    life: 0.0,
                    max: 1.1,
                    color: Color::new(1.0, 1.0, 1.0, 0.55),
                    size: 2.5,
                    grav: -2.0,
                    kind: PKind::Smoke,
                };
                self.spawn(p);
            }
        }
        // snow falls off trees when they are hit
        let mut falls: Vec<Vec2> = Vec::new();
        for n in &g.nodes {
            if n.shake > 0.93 && !n.kind.is_rock() {
                falls.push(n.pos);
            }
        }
        for pos in falls {
            for _ in 0..5 {
                let p = Particle {
                    pos: pos + vec2(self.rng.range(-18.0, 18.0), 0.0),
                    z: self.rng.range(40.0, 80.0),
                    vel: vec2(self.rng.range(-15.0, 15.0), 0.0),
                    vz: self.rng.range(-10.0, 20.0),
                    life: 0.0,
                    max: 0.9,
                    color: Color::new(1.0, 1.0, 1.0, 0.9),
                    size: self.rng.range(2.0, 4.0),
                    grav: 120.0,
                    kind: PKind::Smoke,
                };
                self.spawn(p);
            }
        }
        self.tick_fx(dt, g.blizzard.active > 0.0);
        if g.thaw {
            self.thaw_t = (self.thaw_t + dt / 6.0).min(1.0);
        }
    }

    /// Particles, floating texts, rings, toasts and snowfall (shared by both game modes).
    fn tick_fx(&mut self, dt: f32, blizzard: bool) {
        for p in &mut self.particles {
            p.life += dt;
            p.pos += p.vel * dt;
            p.vz -= p.grav * dt;
            p.z = (p.z + p.vz * dt).max(0.0);
            p.vel *= (1.0 - 1.5 * dt).max(0.0);
        }
        self.particles.retain(|p| p.life < p.max);
        for t in &mut self.texts {
            t.life += dt;
        }
        self.texts.retain(|t| t.life < 1.3);
        for r in &mut self.rings {
            r.t += dt;
        }
        self.rings.retain(|r| r.t < 0.9);
        let many = self.toasts.len() > 1;
        if let Some(t) = self.toasts.front_mut() {
            t.t += dt;
            let dur = if many { 1.7 } else { 2.7 };
            if t.t > dur {
                self.toasts.pop_front();
            }
        }
        // snowfall
        let bl = blizzard;
        let wind = if bl { 0.55 } else { 0.06 };
        for f in self.flakes.iter_mut().chain(self.near.iter_mut()) {
            f.p.y += f.v * dt * if bl { 0.6 } else { 0.08 } * (1.0 + f.r * 0.05);
            f.p.x += (wind + (self.t * 1.3 + f.ph).sin() * 0.02) * dt * f.v;
            f.p.y = f.p.y.rem_euclid(1.0);
            f.p.x = f.p.x.rem_euclid(1.0);
        }
    }

    // ───────────── render-target management ─────────────
    fn ensure_targets(&mut self) {
        let dpi = screen_dpi_scale();
        let mut scale = dpi.max(1.6);
        let px = self.sw * self.sh * scale * scale;
        let budget = 5_000_000.0;
        if px > budget {
            scale *= (budget / px).sqrt();
        }
        let w = (self.sw * scale).round().max(1.0) as u32;
        let h = (self.sh * scale).round().max(1.0) as u32;
        let lw = (self.sw / 3.0).round().max(1.0) as u32;
        let lh = (self.sh / 3.0).round().max(1.0) as u32;
        if self.rt_key != (w, h, lw, lh) {
            let s = render_target(w, h);
            s.texture.set_filter(FilterMode::Linear);
            let l = render_target(lw, lh);
            l.texture.set_filter(FilterMode::Linear);
            self.scene_rt = Some(s);
            self.light_rt = Some(l);
            self.rt_key = (w, h, lw, lh);
        }
    }

    fn rt_camera(&self, rt: &RenderTarget) -> Camera2D {
        Camera2D { zoom: vec2(2.0 / self.sw, 2.0 / self.sh), target: vec2(self.sw * 0.5, self.sh * 0.5), render_target: Some(rt.clone()), ..Default::default() }
    }

    fn ambient(&self, g: &Game) -> Color {
        let day = Color::new(1.02, 1.03, 1.05, 1.0);
        let night = Color::new(0.34, 0.41, 0.72, 1.0);
        let mut a = art::mix(day, night, self.night);
        // golden hour at the edges of night
        let phase = (g.time / 300.0 + 0.1).fract();
        let dusk = (1.0 - ((phase - 0.56).abs() / 0.06).min(1.0)) + (1.0 - ((phase - 0.93).abs() / 0.05).min(1.0));
        a = art::mix(a, Color::new(1.0, 0.76, 0.62, 1.0), dusk.clamp(0.0, 1.0) * 0.45);
        if g.cold {
            a = art::mix(a, Color::new(0.62, 0.74, 0.95, 1.0), 0.35);
        }
        if g.thaw {
            a = art::mix(a, Color::new(1.0, 0.95, 0.85, 1.0), self.thaw_t * 0.3);
        }
        a
    }

    /// Run the full lit frame: scene -> light map -> composite to screen.
    pub fn render(&mut self, g: &Game) {
        let bl = g.blizzard.active > 0.0;
        let sat = if g.cold { 0.8 } else { 1.06 + self.thaw_t * 0.08 };
        let vig = 0.55 + self.night * 0.35;
        let tint = if bl { [0.92, 0.95, 1.0, 0.18] } else { [1.0, 1.0, 1.0, 0.0] };
        let amb = self.ambient(g);
        self.frame(amb, sat, vig, tint, |r| r.draw_world(g), |r| r.queue_lights(g));
    }

    /// Generic lit frame used by both game modes.
    fn frame(&mut self, amb: Color, sat: f32, vig: f32, tint: [f32; 4], scene_fn: impl FnOnce(&mut Renderer), lights_fn: impl FnOnce(&Renderer)) {
        self.ensure_targets();
        let scene = self.scene_rt.clone().unwrap();
        let light = self.light_rt.clone().unwrap();
        set_camera(&self.rt_camera(&scene));
        clear_background(Color::new(0.55, 0.66, 0.82, 1.0));
        scene_fn(self);
        gfx::flush_glows();
        set_camera(&self.rt_camera(&light));
        clear_background(Color::new(amb.r * 0.5, amb.g * 0.5, amb.b * 0.5, 1.0));
        lights_fn(self);
        gfx::flush_lights(1.0);
        set_default_camera();
        let contrast = 1.05;
        gfx::with_mats(|m| {
            gl_use_material(&m.composite);
            m.composite.set_texture("light", light.texture.clone());
            m.composite.set_uniform("grade", [sat, contrast, vig, (self.t * 7.0).fract() * 10.0]);
            m.composite.set_uniform("tint", tint);
        });
        draw_texture_ex(&scene.texture, 0.0, 0.0, WHITE, DrawTextureParams { dest_size: Some(vec2(self.sw, self.sh)), flip_y: false, ..Default::default() });
        gl_use_default_material();
    }

    fn queue_lights(&self, g: &Game) {
        let s = self.zoom;
        let k = 0.12 + 0.88 * self.night;
        let t = self.t;
        if g.hearth.fuel > 0.0 {
            let fl = 0.88 + 0.08 * (t * 9.0).sin() + 0.04 * (t * 23.0).sin();
            let r = (warm_radius(g.hearth.level) * 1.25 + 80.0).min(380.0) * s;
            gfx::light(self.w2s(HEARTH + vec2(0.0, -20.0)), r * fl, Color::new(1.0, 0.55, 0.22, (0.05 + 0.22 * k) * fl));
            gfx::light(self.w2s(HEARTH + vec2(0.0, -20.0)), r * 0.4, Color::new(1.0, 0.75, 0.45, 0.03 + 0.20 * k));
        }
        gfx::light(self.w2s(g.player.pos + vec2(0.0, -20.0)), 170.0 * s, Color::new(1.0, 0.86, 0.65, 0.32 * k));
        for w in &g.workers {
            gfx::light(self.w2s(w.pos + vec2(0.0, -20.0)), 90.0 * s, Color::new(1.0, 0.82, 0.55, 0.22 * k));
        }
        for gr in &g.grills {
            if gr.raw > 0 {
                gfx::light(self.w2s(gr.pos + vec2(0.0, -26.0)), 110.0 * s, Color::new(1.0, 0.5, 0.15, 0.45 * k));
            }
        }
        for (kind, pos) in [(WKind::Lumber, LUMBER_HUT), (WKind::Hunter, HUNTER_LODGE), (WKind::Runner, RUNNER_SHACK), (WKind::Miner, MINER_HUT), (WKind::Fisher, FISHER_HUT)] {
            if g.workers.iter().any(|w| w.kind == kind) {
                gfx::light(self.w2s(pos + vec2(25.0, -20.0)), 120.0 * s, Color::new(1.0, 0.7, 0.35, 0.45 * k));
            }
        }
        let tents = (g.tent_cap as usize).div_ceil(3);
        for i in 0..tents {
            if (i as u32) * 3 < g.residents {
                gfx::light(self.w2s(tent_pos(i) + vec2(0.0, -10.0)), 80.0 * s, Color::new(1.0, 0.7, 0.35, 0.4 * k));
            }
        }
        if g.coin_pile > 0 {
            gfx::light(self.w2s(COIN_PILE), 70.0 * s, Color::new(1.0, 0.85, 0.3, 0.3 * k));
        }
        gfx::light(self.w2s(COUNTER + vec2(-50.0, -60.0)), 90.0 * s, Color::new(1.0, 0.8, 0.5, 0.25 * k));
        for (p, kind, lv) in &self.decor {
            if *kind == Decor::Lantern && g.hearth.level >= *lv {
                gfx::light(self.w2s(*p + vec2(10.0, -44.0)), 105.0 * s, Color::new(1.0, 0.70, 0.36, 0.20 * k));
            }
        }
        for st in &g.strangers {
            let c = if st.state == StrState::Frozen { Color::new(0.5, 0.85, 1.0, 0.35 * k) } else { Color::new(1.0, 0.85, 0.6, 0.18 * k) };
            gfx::light(self.w2s(st.pos + vec2(0.0, -20.0)), 110.0 * s, c);
        }
        for c in &g.crates {
            if c.landed && !c.opened {
                gfx::light(self.w2s(c.pos), 150.0 * s, Color::new(1.0, 0.55, 0.2, 0.45 * k));
            }
        }
        for i in 0..PADS.len() {
            if g.pad_ready(i) {
                gfx::light(self.w2s(PADS[i].pos), 80.0 * s, Color::new(1.0, 0.85, 0.4, 0.25 * k));
            }
        }
        for a in &g.animals {
            if a.alive && a.kind.is_boss() {
                gfx::light(self.w2s(a.pos + vec2(0.0, -60.0)), 260.0 * s, Color::new(0.4, 0.75, 1.0, 0.35 * k));
            }
        }
        for o in &g.orbs {
            gfx::light(self.w2s(o.pos) - vec2(0.0, 30.0 * s), 110.0 * s, art::alpha(art::boost_color(o.kind), 0.4 * k));
        }
        for n in &g.nodes {
            if n.kind == NodeKind::Crystal && n.alive() {
                let sp = self.w2s(n.pos);
                if self.on_screen(sp, 120.0 * s) {
                    gfx::light(sp - vec2(0.0, 20.0 * s), 110.0 * s, Color::new(0.35, 0.85, 1.0, 0.35 * k));
                }
            }
        }
        for p in &self.particles {
            if p.kind == PKind::Spark {
                gfx::light(self.w2s(p.pos) - vec2(0.0, p.z * s), 14.0 * s, Color::new(1.0, 0.7, 0.3, 0.25 * k));
            }
        }
    }

    // ───────────── world (scene pass) ─────────────
    fn draw_world(&mut self, g: &Game) {
        let s = self.zoom;
        let t = self.t;
        let (x0, y0, x1, y1) = WORLD;
        let a = self.w2s(vec2(x0, y0));
        let b = self.w2s(vec2(x1, y1));
        // sea of ice around the world
        gfx::rect_v(0.0, 0.0, self.sw, self.sh, Color::new(0.52, 0.64, 0.82, 1.0), Color::new(0.40, 0.52, 0.74, 1.0));
        // snow ground (tiled procedural texture)
        let tile = 320.0;
        let ts = tile * s;
        let vx0 = (self.cam.x - self.sw * 0.5 / s - tile).max(x0);
        let vy0 = (self.cam.y - self.sh * 0.6 / s - tile).max(y0);
        let vx1 = (self.cam.x + self.sw * 0.5 / s + tile).min(x1);
        let vy1 = (self.cam.y + self.sh * 0.6 / s + tile).min(y1);
        let ix0 = ((vx0 - x0) / tile).floor() as i32;
        let iy0 = ((vy0 - y0) / tile).floor() as i32;
        let ix1 = ((vx1 - x0) / tile).ceil() as i32;
        let iy1 = ((vy1 - y0) / tile).ceil() as i32;
        let ground_tint = art::mix(WHITE, Color::new(0.85, 0.97, 0.82, 1.0), self.thaw_t * 0.7);
        for iy in iy0..iy1 {
            for ix in ix0..ix1 {
                let wx = x0 + ix as f32 * tile;
                let wy = y0 + iy as f32 * tile;
                let w = (tile).min(x1 - wx);
                let h = (tile).min(y1 - wy);
                if w <= 0.0 || h <= 0.0 {
                    continue;
                }
                let p = self.w2s(vec2(wx, wy));
                draw_texture_ex(
                    &self.snow_tex,
                    p.x,
                    p.y,
                    ground_tint,
                    DrawTextureParams { dest_size: Some(vec2(w * s, h * s)), source: Some(Rect::new(0.0, 0.0, 256.0 * w / tile, 256.0 * h / tile)), ..Default::default() },
                );
            }
        }
        let _ = ts;
        // zone tints
        let tints = [
            None,
            Some(Color::new(0.70, 0.82, 0.95, 0.20)),
            Some(Color::new(0.55, 0.58, 0.68, 0.18)),
            Some(Color::new(0.65, 0.80, 0.85, 0.18)),
            Some(Color::new(0.95, 0.90, 0.78, 0.16)),
            Some(Color::new(0.60, 0.78, 1.0, 0.26)),
            Some(Color::new(0.62, 0.82, 0.70, 0.20)),
            Some(Color::new(0.55, 0.85, 1.0, 0.24)),
            Some(Color::new(0.88, 0.90, 0.98, 0.30)),
        ];
        for (i, tint) in tints.iter().enumerate() {
            if let Some(c) = tint {
                let r = zone_rect(i);
                let a = self.w2s(vec2(r.x, r.y));
                gfx::rect(a.x, a.y, r.w * s, r.h * s, *c);
            }
        }
        // icy cliff edges
        gfx::rect_v(a.x, b.y, b.x - a.x, 34.0 * s, Color::new(0.62, 0.74, 0.90, 1.0), Color::new(0.36, 0.48, 0.70, 1.0));
        gfx::rect_v(a.x, a.y - 34.0 * s, b.x - a.x, 34.0 * s, Color::new(0.36, 0.48, 0.70, 1.0), Color::new(0.55, 0.68, 0.86, 1.0));
        gfx::rect_h(a.x - 34.0 * s, a.y, 34.0 * s, b.y - a.y, Color::new(0.36, 0.48, 0.70, 1.0), Color::new(0.55, 0.68, 0.86, 1.0));
        gfx::rect_h(b.x, a.y, 34.0 * s, b.y - a.y, Color::new(0.62, 0.74, 0.90, 1.0), Color::new(0.36, 0.48, 0.70, 1.0));
        // decals & sparkles
        for (p, k, seed) in &self.decals {
            let sp = self.w2s(*p);
            if !self.on_screen(sp, 70.0 * s) {
                continue;
            }
            if *k == 4 {
                let tw = ((t * (1.2 + seed * 1.5) + seed * 40.0).sin() * 0.5 + 0.5).powf(10.0);
                if tw > 0.05 {
                    gfx::glint(sp, (5.0 + seed * 4.0) * s, Color::new(1.0, 1.0, 1.0, tw * 0.9));
                }
            } else {
                art::decal(sp, s, *k, *seed);
            }
        }
        // frozen lakes
        for (x, y, rx, ry) in LAKES {
            let sp = self.w2s(vec2(x, y));
            if self.on_screen(sp, rx * s + 40.0) {
                art::ice_lake(sp, s, rx, ry, t);
            }
        }
        for i in 0..LAKES.len() {
            let sp = self.w2s(hole_pos(i));
            if self.on_screen(sp, 60.0 * s) {
                art::fishing_hole(sp, s, t + i as f32, g.fishing[i]);
            }
        }
        if g.hearth.level >= 3 {
            let sp = self.w2s(TRAP);
            if self.on_screen(sp, 160.0 * s) {
                art::trap_ring(sp, s, g.hunt.active > 0.0, t);
            }
        }
        // frozen strangers glow on the snow, crates get a landing marker
        for st in &g.strangers {
            if st.state == StrState::Frozen {
                let sp = self.w2s(st.pos);
                if self.on_screen(sp, 120.0 * s) {
                    let pulse = (t * 2.5 + st.pos.x).sin() * 0.5 + 0.5;
                    gfx::soft(sp, 70.0 * s, 32.0 * s, Color::new(0.55, 0.85, 1.0, 0.30 + 0.2 * pulse));
                    gfx::ell_ring(sp, (40.0 + pulse * 18.0) * s, (20.0 + pulse * 9.0) * s, 2.5 * s, Color::new(0.6, 0.9, 1.0, 0.7 * (1.0 - pulse)));
                }
            }
        }
        for c in &g.crates {
            if !c.landed {
                let sp = self.w2s(c.pos);
                let k = 1.0 - c.z / 520.0;
                gfx::ell_ring(sp, 30.0 * s, 15.0 * s, 2.0 * s, Color::new(1.0, 0.6, 0.2, 0.5 + 0.4 * (t * 6.0).sin().abs()));
                gfx::soft(sp, (10.0 + 18.0 * k) * s, (4.0 + 7.0 * k) * s, Color::new(0.25, 0.34, 0.58, 0.15 + 0.3 * k));
            }
        }
        // camp: trodden snow under the camp & queue path
        let hs = self.w2s(HEARTH);
        gfx::soft(hs + vec2(0.0, 10.0 * s), 330.0 * s, 170.0 * s, Color::new(0.80, 0.84, 0.92, 0.35));
        for i in 0..10 {
            let p = self.w2s(QUEUE0 + vec2(i as f32 * 34.0, 8.0));
            gfx::soft(p, 16.0 * s, 6.0 * s, Color::new(0.62, 0.72, 0.88, 0.35));
        }
        // hearth warmth on the snow
        if g.hearth.fuel > 0.0 {
            let wr = warm_radius(g.hearth.level) * s;
            let fl = 0.85 + 0.15 * (t * 7.0).sin() * (t * 3.1).cos();
            gfx::soft(hs + vec2(0.0, 6.0 * s), wr * 1.3, wr * 0.85, Color::new(1.0, 0.62, 0.35, 0.16 * fl));
        }
        // footprints
        for (p, born, ang) in &self.footprints {
            let age = t - born;
            let a = (1.0 - age / 7.0).clamp(0.0, 1.0) * 0.45;
            if a <= 0.0 {
                continue;
            }
            let sp = self.w2s(*p);
            gfx::disc_rot(sp, 4.2 * s, 2.5 * s, *ang, Color::new(0.50, 0.60, 0.80, a));
        }
        // pads (flat on the ground)
        for i in 0..PADS.len() {
            if !g.pad_visible(i) {
                continue;
            }
            let d = &PADS[i];
            let sp = self.w2s(d.pos);
            if !self.on_screen(sp, 80.0 * s) {
                continue;
            }
            let half = if matches!(d.effect, Effect::Zone(_)) { PAD_HALF * 1.3 } else { PAD_HALF };
            art::pad(sp, s, half, g.pad_paid[i] as f32 / g.pad_cost(i) as f32, g.pad_ready(i), t);
        }

        // telegraphed beast attacks: warning zones on the ground
        for a in &g.animals {
            if !a.alive || a.windup <= 0.0 {
                continue;
            }
            let sp = self.w2s(a.pos);
            if !self.on_screen(sp, 300.0 * s) {
                continue;
            }
            let k = 1.0 - a.windup / a.windup_max.max(0.01);
            let r = if a.attack == 1 { SLAM_R } else { a.kind.radius() + PLAYER_R + a.kind.reach() };
            let blink = 0.55 + 0.45 * (t * 18.0).sin().abs();
            gfx::disc(sp, r * s, r * s * 0.55, Color::new(1.0, 0.15, 0.1, 0.16 + 0.10 * blink));
            gfx::disc(sp, r * s * k, r * s * 0.55 * k, Color::new(1.0, 0.25, 0.12, 0.28));
            gfx::ell_ring(sp, r * s, r * s * 0.55, 3.0 * s, Color::new(1.0, 0.35, 0.2, 0.75 * blink));
        }

        // ── y-sorted objects ──
        #[derive(Clone, Copy)]
        enum D {
            Node(usize),
            Animal(usize),
            Surv(usize),
            Worker(usize),
            Player,
            Hearth,
            Grill(usize),
            Counter,
            Coins,
            Hut(Icon, Vec2, Color),
            Tent(usize),
            Pickup(usize),
            Decor(usize),
            Stranger(usize),
            Crate(usize),
            Pet,
            Hero(usize),
            Orb(usize),
            Stake(usize),
        }
        let mut list: Vec<(f32, D)> = Vec::with_capacity(400);
        let vis = |r: &Renderer, p: Vec2, m: f32| r.on_screen(r.w2s(p), m * s);
        for (i, n) in g.nodes.iter().enumerate() {
            if vis(self, n.pos, 130.0) {
                list.push((n.pos.y, D::Node(i)));
            }
        }
        for (i, a) in g.animals.iter().enumerate() {
            if a.alive && vis(self, a.pos, 160.0) {
                list.push((a.pos.y, D::Animal(i)));
            }
        }
        for (i, sv) in g.survivors.iter().enumerate() {
            if vis(self, sv.pos, 80.0) {
                list.push((sv.pos.y, D::Surv(i)));
            }
        }
        for (i, w) in g.workers.iter().enumerate() {
            if vis(self, w.pos, 300.0) {
                list.push((w.pos.y, D::Worker(i)));
            }
        }
        list.push((g.player.pos.y, D::Player));
        list.push((HEARTH.y, D::Hearth));
        for (i, gr) in g.grills.iter().enumerate() {
            list.push((gr.pos.y, D::Grill(i)));
        }
        list.push((COUNTER.y, D::Counter));
        list.push((COIN_PILE.y, D::Coins));
        let huts = [
            (WKind::Lumber, LUMBER_HUT, Icon::Lumber, Color::new(0.70, 0.24, 0.20, 1.0)),
            (WKind::Hunter, HUNTER_LODGE, Icon::Hunter, Color::new(0.30, 0.50, 0.32, 1.0)),
            (WKind::Runner, RUNNER_SHACK, Icon::Runner, Color::new(0.26, 0.44, 0.76, 1.0)),
            (WKind::Miner, MINER_HUT, Icon::Miner, Color::new(0.50, 0.46, 0.44, 1.0)),
            (WKind::Fisher, FISHER_HUT, Icon::Fisher, Color::new(0.20, 0.55, 0.62, 1.0)),
        ];
        for (k, pos, ic, col) in huts {
            if g.workers.iter().any(|w| w.kind == k) {
                list.push((pos.y, D::Hut(ic, pos, col)));
            }
        }
        let tents = (g.tent_cap as usize).div_ceil(3);
        for i in 0..tents {
            list.push((tent_pos(i).y, D::Tent(i)));
        }
        for (i, p) in g.pickups.iter().enumerate() {
            if vis(self, p.pos, 30.0) {
                list.push((p.pos.y, D::Pickup(i)));
            }
        }
        for (i, (p, _, lv)) in self.decor.iter().enumerate() {
            if g.hearth.level >= *lv && vis(self, *p, 120.0) {
                list.push((p.y, D::Decor(i)));
            }
        }
        for (i, st) in g.strangers.iter().enumerate() {
            if vis(self, st.pos, 90.0) {
                list.push((st.pos.y, D::Stranger(i)));
            }
        }
        for (i, c) in g.crates.iter().enumerate() {
            if vis(self, c.pos, 400.0) {
                list.push((c.pos.y, D::Crate(i)));
            }
        }
        if let Some(pet) = &g.pet {
            list.push((pet.pos.y, D::Pet));
        }
        for i in 0..HEROES.len() {
            if g.heroes[i] > 0 && vis(self, HEROES[i].pos, 80.0) {
                list.push((HEROES[i].pos.y, D::Hero(i)));
            }
        }
        for (i, o) in g.orbs.iter().enumerate() {
            if vis(self, o.pos, 80.0) {
                list.push((o.pos.y, D::Orb(i)));
            }
        }
        if g.hearth.level >= 3 && vis(self, TRAP, 200.0) {
            for k in 0..12 {
                let a = k as f32 / 12.0 * std::f32::consts::TAU;
                let p = TRAP + vec2(a.cos() * 118.0, a.sin() * 56.0);
                list.push((p.y, D::Stake(k)));
            }
        }
        list.sort_by(|a, b| a.0.total_cmp(&b.0));

        let player_inbound = g.inbound_player();
        self.stack_label = None;
        for (_, d) in list {
            match d {
                D::Node(i) => {
                    let n = &g.nodes[i];
                    let sp = self.w2s(n.pos);
                    match n.kind {
                        NodeKind::Pine | NodeKind::BigPine => {
                            let big = n.kind == NodeKind::BigPine;
                            if n.alive() {
                                art::pine(sp, s, big, n.shake, t, n.pop, n.pos.x * 0.013 + n.pos.y * 0.007);
                            } else {
                                art::stump(sp, s, big);
                            }
                        }
                        NodeKind::CoalRock => art::coal_rock(sp, s, n.alive(), n.shake, t, n.pop),
                        NodeKind::Crystal => art::crystal_node(sp, s, n.alive(), n.shake, t, n.pop),
                    }
                }
                D::Animal(i) => {
                    let a = &g.animals[i];
                    let sp = self.w2s(a.pos);
                    art::beast(a.kind, sp, s, a.face, a.walk_t, a.vel.length() > 6.0, a.flash, a.swipe_anim, t);
                }
                D::Surv(i) => {
                    let sv = &g.survivors[i];
                    let sp = self.w2s(sv.pos);
                    let mut look = art::survivor_look(sv.coat);
                    if sv.vip {
                        look.coat = Color::new(0.90, 0.68, 0.16, 1.0);
                        look.trim = Color::new(1.0, 0.95, 0.80, 1.0);
                        look.scarf = Color::new(0.75, 0.15, 0.25, 1.0);
                    }
                    let queued = matches!(sv.state, SState::Walking | SState::Queue);
                    let frozen = if sv.warmth <= 0.0 { 1.0 } else { 0.0 };
                    let shiver = if queued { (1.0 - sv.warmth).max(if g.cold { 0.6 } else { 0.25 }) } else { 0.0 };
                    let moving = sv.pos.distance(sv.target) > 3.0 && frozen == 0.0;
                    let pose = Pose {
                        walk_t: sv.walk_t,
                        moving,
                        face: sv.face,
                        frozen,
                        shiver: if frozen > 0.0 { 0.0 } else { shiver },
                        carrying: false,
                        swing: 0.0,
                        swing_dir: Vec2::X,
                        tool: Tool::None,
                        happy: if sv.state == SState::Happy { 1.0 } else { 0.0 },
                        hurt: 0.0,
                        t: t + i as f32,
                        boots: 0,
                        axe: 0,
                    };
                    art::person(sp, s, &look, &pose);
                    if sv.vip {
                        art::crown(sp + vec2(0.0, -44.0 * s), s);
                    }
                }
                D::Worker(i) => {
                    let w = &g.workers[i];
                    let sp = self.w2s(w.pos);
                    let vis_n = w.stack.len().saturating_sub(g.inbound_worker(i));
                    if !w.stack.is_empty() {
                        art::stack(sp, s, &w.stack, vis_n, 0.0, w.face, t + i as f32, self.sh, 0.0);
                    }
                    let (look, tool) = worker_look(w.kind);
                    let pose = Pose {
                        walk_t: w.walk_t,
                        moving: w.moving,
                        face: w.face,
                        frozen: 0.0,
                        shiver: 0.0,
                        carrying: !w.stack.is_empty(),
                        swing: w.swing_anim,
                        swing_dir: vec2(w.face, 0.0),
                        tool,
                        happy: 0.0,
                        hurt: 0.0,
                        t: t + i as f32 * 3.0,
                        boots: 1,
                        axe: 0,
                    };
                    art::person(sp, s, &look, &pose);
                }
                D::Player => {
                    let p = &g.player;
                    let sp = self.w2s(p.pos);
                    let vis_n = p.stack.len().saturating_sub(player_inbound);
                    let mut top = sp + vec2(0.0, -50.0 * s);
                    if !p.stack.is_empty() {
                        top = art::stack(sp, s, &p.stack, vis_n, p.lean, p.face, t, self.sh, self.stack_pop);
                    }
                    let pose = Pose {
                        walk_t: p.walk_t,
                        moving: p.vel.length() > 10.0,
                        face: p.face,
                        frozen: 0.0,
                        shiver: if g.cold { 0.3 } else { 0.0 },
                        carrying: !p.stack.is_empty(),
                        swing: p.swing_anim,
                        swing_dir: p.swing_dir,
                        tool: Tool::Axe,
                        happy: 0.0,
                        hurt: p.hurt,
                        t,
                        boots: g.boots_lv as u8,
                        axe: g.axe_lv as u8,
                    };
                    art::person(sp, s, &art::PLAYER_LOOK, &pose);
                    let n = p.stack.len();
                    let cap = g.cap();
                    if n > 0 {
                        let (txt, col) = if n >= cap { ("MAX".to_string(), Color::new(1.0, 0.35, 0.3, 1.0)) } else { (format!("{}/{}", fmt_num(n as u64), fmt_num(cap as u64)), WHITE) };
                        let y = top.y.max(30.0 * self.u + 70.0 * self.u) - 22.0 * s;
                        self.stack_label = Some((vec2(top.x, y), txt, col));
                    }
                }
                D::Hearth => {
                    let sp = self.w2s(HEARTH);
                    art::hearth(sp, s, g.hearth.level, g.hearth.fuel / fuel_cap(g.hearth.level), t);
                }
                D::Grill(i) => {
                    let gr = &g.grills[i];
                    let sp = self.w2s(gr.pos);
                    if gr.raw > 4 {
                        let n = gr.raw - 4;
                        art::item_pile(Some(Item::Raw), sp + vec2(-50.0, 6.0) * s, s, n, (2 + n / 50).min(4), 100);
                    }
                    art::grill(sp, s, gr.raw, gr.raw > 0, t);
                    if gr.cooked > 0 {
                        art::item_pile(Some(Item::Cooked), sp + vec2(52.0, 8.0) * s, s, gr.cooked, (2 + gr.cooked / 50).min(4), 100);
                    }
                }
                D::Counter => {
                    let sp = self.w2s(COUNTER);
                    art::counter(sp, s);
                    if g.counter_meat > 0 {
                        // the meat mountain grows wider and taller with no limit on what it holds
                        let n = g.counter_meat;
                        let cols = (3 + n / 60).min(6);
                        art::item_pile(Some(Item::Cooked), sp + vec2(10.0, -34.0) * s, s, n, cols, 150);
                    }
                }
                D::Coins => {
                    let sp = self.w2s(COIN_PILE);
                    gfx::soft(sp, 34.0 * s, 12.0 * s, Color::new(0.95, 0.78, 0.3, 0.30));
                    if g.coin_pile > 0 {
                        let vis_c = (g.coin_pile as f32).sqrt().ceil() as u32 * 3;
                        art::item_pile(None, sp, s, vis_c.min(g.coin_pile as u32), 3, 60);
                        let tw = ((t * 2.3).sin() * 0.5 + 0.5).powf(6.0);
                        gfx::glint(sp + vec2(-8.0, -14.0) * s, 9.0 * s, Color::new(1.0, 0.95, 0.7, tw));
                    }
                }
                D::Hut(ic, pos, col) => {
                    let sp = self.w2s(pos);
                    art::cabin(sp, s, col, ic, t);
                }
                D::Tent(i) => {
                    let sp = self.w2s(tent_pos(i));
                    let cols = [Color::new(0.85, 0.45, 0.30, 1.0), Color::new(0.35, 0.55, 0.75, 1.0), Color::new(0.80, 0.70, 0.35, 1.0), Color::new(0.55, 0.65, 0.40, 1.0)];
                    art::tent(sp, s, cols[i % 4], (i as u32) * 3 < g.residents, t);
                }
                D::Hero(i) => {
                    let p = HEROES[i].pos;
                    let sp = self.w2s(p);
                    let (look, tool) = hero_look(i);
                    let busy = (t * 0.7 + i as f32).sin() > 0.3;
                    let pose = Pose {
                        walk_t: t * 3.0,
                        moving: false,
                        face: if p.x > 0.0 { -1.0 } else { 1.0 },
                        frozen: 0.0,
                        shiver: 0.0,
                        carrying: false,
                        swing: if busy && tool != Tool::None { ((t * 1.6).fract() * 1.2).min(1.0) } else { 0.0 },
                        swing_dir: vec2(if p.x > 0.0 { -1.0 } else { 1.0 }, 0.3),
                        tool,
                        happy: 0.0,
                        hurt: 0.0,
                        t: t + i as f32,
                        boots: 2,
                        axe: 1,
                    };
                    gfx::soft(sp, 26.0 * s, 9.0 * s, Color::new(1.0, 0.85, 0.35, 0.25));
                    art::person(sp, s * 1.1, &look, &pose);
                }
                D::Orb(i) => {
                    let o = &g.orbs[i];
                    let sp = self.w2s(o.pos);
                    let blink = o.t > 38.0 && (t * 10.0).sin() > 0.0;
                    if !blink {
                        art::orb(sp, s, o.kind, t + i as f32);
                    }
                }
                D::Stake(k) => {
                    let a = k as f32 / 12.0 * std::f32::consts::TAU;
                    let p = TRAP + vec2(a.cos() * 118.0, a.sin() * 56.0);
                    art::stake(self.w2s(p), s);
                }
                D::Pet => {
                    if let Some(pet) = &g.pet {
                        let sp = self.w2s(pet.pos);
                        art::husky(sp, s, pet.face, pet.walk_t, pet.moving, pet.wag, pet.carry);
                    }
                }
                D::Decor(i) => {
                    let (p, kind, _) = self.decor[i];
                    let sp = self.w2s(p);
                    match kind {
                        Decor::Lantern => art::lantern_post(sp, s, t),
                        Decor::Barrel => art::barrel(sp, s),
                        Decor::Snowman => art::snowman(sp, s, t + p.x),
                        Decor::Banner(c) => art::banner(sp, s, c, t + p.x * 0.01),
                    }
                }
                D::Stranger(i) => {
                    let st = &g.strangers[i];
                    let sp = self.w2s(st.pos);
                    let look = art::survivor_look(st.coat);
                    let frozen = st.state == StrState::Frozen;
                    let pose = Pose {
                        walk_t: st.walk_t,
                        moving: !frozen,
                        face: st.face,
                        frozen: if frozen { 1.0 - st.thaw * 0.7 } else { 0.0 },
                        shiver: if frozen { st.thaw } else { 0.25 },
                        carrying: false,
                        swing: 0.0,
                        swing_dir: Vec2::X,
                        tool: Tool::None,
                        happy: if st.state == StrState::Home && st.t < 0.8 { 1.0 } else { 0.0 },
                        hurt: 0.0,
                        t: t + i as f32 * 1.7,
                        boots: 0,
                        axe: 0,
                    };
                    art::person(sp, s, &look, &pose);
                }
                D::Crate(i) => {
                    let c = &g.crates[i];
                    let sp = self.w2s(c.pos);
                    let lifted = sp - vec2(0.0, c.z * s);
                    if c.landed && !c.opened {
                        art::beacon(sp, s, t, Color::new(1.0, 0.55, 0.2, 1.0));
                    }
                    if !c.landed {
                        art::parachute(lifted - vec2(0.0, 30.0 * s), s, t);
                    } else {
                        art::shadow(sp, s, 20.0, 6.0);
                    }
                    let blink = c.landed && !c.opened && c.t > CRATE_LIFETIME - 20.0 && (t * 8.0).sin() > 0.0;
                    if !blink {
                        art::supply_crate(lifted, s, if c.opened { c.open_t } else { 0.0 });
                    }
                }
                D::Pickup(i) => {
                    let p = &g.pickups[i];
                    let sp = self.w2s(p.pos);
                    gfx::soft(sp, 9.0 * s, 3.5 * s, art::SHADOW);
                    let blink = p.age > 105.0 && (t * 10.0).sin() > 0.0;
                    if !blink {
                        art::item(p.item, sp - vec2(0.0, (p.z + 4.0) * s), s, (i % 7) as f32 * 0.3);
                    }
                }
            }
        }

        // ── fog over locked zones ──
        for z in 1..ZONES.len() {
            if g.zones[z] {
                continue;
            }
            let r = zone_rect(z);
            let a = self.w2s(vec2(r.x, r.y));
            let w = r.w * s;
            let h = r.h * s;
            if a.x > self.sw || a.y > self.sh || a.x + w < 0.0 || a.y + h < 0.0 {
                continue;
            }
            gfx::rect(a.x, a.y, w, h, Color::new(0.86, 0.91, 0.99, 0.88));
            // billowing cloud bank along the edges + drifting puffs inside
            let step = 55.0;
            let edge_puff = |r2: &Renderer, wp: Vec2, seed: f32| {
                let p = r2.w2s(wp);
                if r2.on_screen(p, 90.0 * s) {
                    let wob = ((seed * 0.13 + t * 0.4).sin() * 0.5 + 1.0) * 44.0;
                    gfx::soft(p, wob * s * 1.4, wob * s, Color::new(0.95, 0.97, 1.0, 0.95));
                }
            };
            let mut d = 0.0;
            while d <= r.w {
                edge_puff(self, vec2(r.x + d, r.y), d + r.y);
                edge_puff(self, vec2(r.x + d, r.y + r.h), d * 1.3 + r.y);
                d += step;
            }
            let mut d = 0.0;
            while d <= r.h {
                edge_puff(self, vec2(r.x, r.y + d), d * 0.7 + r.x);
                edge_puff(self, vec2(r.x + r.w, r.y + d), d * 0.9 + r.x);
                d += step;
            }
            for k in 0..14 {
                let fk = k as f32;
                let wx = r.x + ((fk * 0.37 + t * 0.008).fract()) * r.w;
                let wy = r.y + ((fk * 0.61).fract()) * r.h;
                let p = self.w2s(vec2(wx, wy));
                if self.on_screen(p, 200.0 * s) {
                    gfx::soft(p, 160.0 * s, 70.0 * s, Color::new(1.0, 1.0, 1.0, 0.35));
                }
            }
        }

        // ── flyers ──
        for f in &g.flyers {
            if f.t < 0.0 {
                continue;
            }
            let (to, to_h) = match f.to {
                FlyTo::Player => (g.player.pos, stack_top_h(g.player.stack.len())),
                FlyTo::Worker(i) => match g.workers.get(i) {
                    Some(w) => (w.pos, stack_top_h(w.stack.len())),
                    None => continue,
                },
                FlyTo::At(p, h) => (p, h),
            };
            let k = f.t * f.t * (3.0 - 2.0 * f.t);
            let pos = f.from.lerp(to, k);
            let h = f.from_h + (to_h - f.from_h) * k + 70.0 * 4.0 * f.t * (1.0 - f.t);
            let ground = self.w2s(pos);
            let sp = ground - vec2(0.0, h * s);
            if !self.on_screen(sp, 20.0) {
                continue;
            }
            gfx::soft(ground, 6.0 * s, 2.2 * s, Color::new(0.25, 0.34, 0.58, 0.18));
            match f.item {
                Some(it) => art::item(it, sp, s * (1.0 + 0.25 * (f.t * 3.14).sin()), f.t * 6.0),
                None => {
                    art::coin(sp, s);
                    gfx::glow(sp, 8.0 * s, Color::new(1.0, 0.85, 0.3, 0.35));
                }
            }
        }

        // ── particles ──
        for p in &self.particles {
            let sp = self.w2s(p.pos) - vec2(0.0, p.z * s);
            let a = 1.0 - p.life / p.max;
            match p.kind {
                PKind::Dot => gfx::ball(sp, p.size * s, p.size * s, art::alpha(p.color, a.min(1.0))),
                PKind::Smoke => {
                    let grow = 1.0 + p.life * 1.5;
                    gfx::soft(sp, p.size * s * grow * 1.6, p.size * s * grow * 1.4, art::alpha(p.color, a));
                }
                PKind::Spark => {
                    gfx::disc(sp, p.size * s, p.size * s, art::alpha(p.color, a));
                    gfx::glow(sp, p.size * 4.0 * s, art::alpha(p.color, a * 0.6));
                }
            }
        }
        // ── rings ──
        for r in &self.rings {
            let sp = self.w2s(r.pos);
            let k = r.t / 0.9;
            let rad = (40.0 + 220.0 * (1.0 - (1.0 - k).powi(3))) * s;
            gfx::ell_ring(sp, rad, rad * 0.55, 7.0 * s * (1.0 - k), art::alpha(r.color, 1.0 - k));
            gfx::glow_ell(sp, rad, rad * 0.55, art::alpha(r.color, (1.0 - k) * 0.25));
        }
    }

    // ───────────── overlays (unlit, screen space) ─────────────
    pub fn draw_overlay(&mut self, g: &Game) {
        let s = self.zoom;
        let t = self.t;
        let ts = s.max(0.78);
        // animal hp bars & boss name
        for a in &g.animals {
            if !a.alive {
                continue;
            }
            let sp = self.w2s(a.pos);
            if !self.on_screen(sp, 100.0) {
                continue;
            }
            let boss = a.kind.is_boss();
            if a.hp < a.kind.hp() {
                let k = if boss { 2.2 } else { 1.0 };
                let w = 40.0 * k * s;
                let y = sp.y - (a.kind.radius() * 1.6 + 30.0) * s * if boss { 1.3 } else { 1.0 };
                bar(sp.x - w / 2.0, y, w, 7.0 * s.max(0.8), a.hp / a.kind.hp(), Color::new(0.95, 0.3, 0.3, 1.0));
            }
            if boss {
                let name = if a.kind == Beast::Yeti { "THE YETI" } else { "FROSTJAW" };
                self.text(name, sp.x, sp.y - 160.0 * s, 17.0 * ts, Color::new(0.85, 0.95, 1.0, 1.0), 0.5, true);
            }
        }
        // survivor wants
        for sv in &g.survivors {
            let sp = self.w2s(sv.pos);
            if !self.on_screen(sp, 40.0) {
                continue;
            }
            let frozen = sv.warmth <= 0.0;
            if sv.state == SState::Queue && !frozen && sv.pos.distance(QUEUE0) < 120.0 {
                let left = sv.want - sv.got;
                let bob = (t * 3.0 + sv.pos.x * 0.1).sin() * 2.0 * s;
                let bp = sp + vec2(0.0, -64.0 * s + bob);
                gfx::soft(bp + vec2(0.0, 3.0 * s), 16.0 * s, 13.0 * s, Color::new(0.1, 0.15, 0.3, 0.25));
                gfx::ball(bp, 14.0 * s, 13.0 * s, WHITE);
                gfx::tri(bp + vec2(-4.0, 10.0) * s, bp + vec2(4.0, 10.0) * s, bp + vec2(0.0, 18.0) * s, WHITE);
                art::item(Item::Cooked, bp + vec2(-3.0, 0.0) * s, s * 0.72, -0.3);
                if left > 1 {
                    gfx::ball(bp + vec2(11.0, 7.0) * s, 7.0 * s, 7.0 * s, Color::new(0.95, 0.3, 0.25, 1.0));
                    self.text(&format!("{left}"), bp.x + 11.0 * s, bp.y + 7.0 * s, 11.0 * ts, WHITE, 0.5, false);
                }
            } else if frozen {
                let bp = sp + vec2(0.0, -64.0 * s);
                gfx::glow(bp, 16.0 * s, Color::new(0.6, 0.85, 1.0, 0.5));
                art::snowflake(bp, 9.0 * s, Color::new(0.7, 0.9, 1.0, 1.0));
            }
        }
        // thaw progress rings & help bubbles on frozen strangers
        for st in &g.strangers {
            let sp = self.w2s(st.pos);
            if !self.on_screen(sp, 40.0) {
                continue;
            }
            match st.state {
                StrState::Frozen => {
                    let bp = sp + vec2(0.0, -76.0 * s);
                    if st.thaw > 0.0 {
                        gfx::arc(bp, 15.0 * s, 4.0 * s, -90.0, 360.0, Color::new(0.1, 0.15, 0.3, 0.6));
                        gfx::arc(bp, 15.0 * s, 4.0 * s, -90.0, 360.0 * st.thaw, Color::new(1.0, 0.75, 0.3, 1.0));
                        art::flame_icon(bp + vec2(0.0, 2.0 * s), 7.0 * s, t, true);
                    } else {
                        let bob = (t * 3.0 + st.pos.x).sin() * 3.0 * s;
                        let w = self.text_width("HELP!", 13.0 * ts) + 16.0 * ts;
                        gfx::rrect(bp.x - w / 2.0, bp.y - 12.0 * ts + bob, w, 24.0 * ts, 12.0 * ts, WHITE, Color::new(0.85, 0.92, 1.0, 1.0));
                        gfx::tri(bp + vec2(-5.0 * ts, 11.0 * ts + bob), bp + vec2(5.0 * ts, 11.0 * ts + bob), bp + vec2(0.0, 18.0 * ts + bob), WHITE);
                        self.text("HELP!", bp.x, bp.y + bob, 13.0 * ts, Color::new(0.25, 0.45, 0.85, 1.0), 0.5, false);
                    }
                }
                StrState::Following => {
                    let bp = sp + vec2(0.0, -66.0 * s);
                    gfx::glow(bp, 10.0 * s, Color::new(1.0, 0.5, 0.5, 0.4));
                    gfx::ball(bp + vec2(-2.5, 0.0) * s, 3.4 * s, 3.4 * s, Color::new(1.0, 0.35, 0.4, 1.0));
                    gfx::ball(bp + vec2(2.5, 0.0) * s, 3.4 * s, 3.4 * s, Color::new(1.0, 0.35, 0.4, 1.0));
                    gfx::tri(bp + vec2(-5.6, 0.8) * s, bp + vec2(5.6, 0.8) * s, bp + vec2(0.0, 7.0) * s, Color::new(1.0, 0.35, 0.4, 1.0));
                }
                StrState::Home => {}
            }
        }
        gfx::flush_glows();

        // hero nameplates
        for i in 0..HEROES.len() {
            if g.heroes[i] == 0 {
                continue;
            }
            let sp = self.w2s(HEROES[i].pos);
            if !self.on_screen(sp, 60.0) {
                continue;
            }
            let y = sp.y - 64.0 * s;
            let name = HEROES[i].name;
            let w = self.text_width(name, 11.0 * ts) + 18.0 * ts + 9.0 * ts * g.heroes[i] as f32;
            gfx::rrect(sp.x - w / 2.0, y - 10.0 * ts, w, 20.0 * ts, 10.0 * ts, Color::new(0.16, 0.22, 0.45, 0.85), Color::new(0.07, 0.10, 0.25, 0.85));
            self.text(name, sp.x - w / 2.0 + 8.0 * ts, y, 11.0 * ts, art::GOLD_LIGHT, 0.0, false);
            for k in 0..g.heroes[i] {
                art::star_icon(vec2(sp.x + w / 2.0 - 8.0 * ts - k as f32 * 9.0 * ts, y), 4.2 * ts, art::GOLD);
            }
        }
        if g.hearth.level >= 3 {
            let sp = self.w2s(TRAP + vec2(0.0, 75.0));
            if self.on_screen(sp, 40.0) {
                let label = if g.hunt.active > 0.0 { "BEAR HUNT!" } else { "Bear Trap" };
                self.text(label, sp.x, sp.y, 12.0 * ts, if g.hunt.active > 0.0 { Color::new(1.0, 0.5, 0.4, 1.0) } else { Color::new(0.9, 0.85, 0.8, 1.0) }, 0.5, true);
            }
        }
        // ice fishing holes: label and catch progress
        for i in 0..LAKES.len() {
            let hp = hole_pos(i);
            if !g.in_unlocked(hp) {
                continue;
            }
            let sp = self.w2s(hp);
            if !self.on_screen(sp, 40.0) {
                continue;
            }
            let bp = sp + vec2(0.0, -48.0 * s);
            if g.fishing[i] > 0.0 {
                gfx::arc(bp, 13.0 * s, 4.0 * s, -90.0, 360.0, Color::new(0.1, 0.15, 0.3, 0.6));
                gfx::arc(bp, 13.0 * s, 4.0 * s, -90.0, 360.0 * g.fishing[i], Color::new(0.55, 0.85, 1.0, 1.0));
                art::item(Item::Fish, bp, s * 0.55, 0.0);
            } else {
                self.text("Ice fishing", sp.x, bp.y, 12.0 * ts, Color::new(0.85, 0.95, 1.0, 1.0), 0.5, true);
            }
        }

        // markers at the screen edge for things worth walking to
        let mut marks: Vec<(Vec2, bool)> = Vec::new();
        for st in &g.strangers {
            if st.state == StrState::Frozen {
                marks.push((st.pos, true));
            }
        }
        for c in &g.crates {
            if !c.opened {
                marks.push((c.pos, false));
            }
        }
        for (wp, is_person) in marks {
            let sp = self.w2s(wp) - vec2(0.0, 30.0 * s);
            let m = 30.0 * self.u;
            if sp.x > m && sp.x < self.sw - m && sp.y > 110.0 * self.u && sp.y < self.sh - m {
                continue;
            }
            let c = vec2(self.sw / 2.0, self.sh * 0.56);
            let d = (sp - c).normalize_or_zero();
            let hx = self.sw / 2.0 - m;
            let hy = self.sh * 0.40 - m;
            let k = (hx / d.x.abs().max(0.001)).min(hy / d.y.abs().max(0.001));
            let p = c + d * k;
            let r = 15.0 * self.u;
            let col = if is_person { Color::new(0.45, 0.80, 1.0, 1.0) } else { Color::new(1.0, 0.62, 0.22, 1.0) };
            let pulse = 1.0 + (t * 5.0).sin() * 0.08;
            gfx::soft(p + vec2(0.0, 3.0 * self.u), r * 1.4, r * 1.3, Color::new(0.0, 0.05, 0.15, 0.35));
            gfx::ball(p, r * pulse, r * pulse, Color::new(0.12, 0.18, 0.36, 0.95));
            gfx::ring(p, r * pulse, r * pulse, col);
            let perp = vec2(-d.y, d.x);
            gfx::tri(p + d * r * 1.55, p + d * r * 0.95 + perp * r * 0.45, p + d * r * 0.95 - perp * r * 0.45, col);
            if is_person {
                art::snowflake(p, r * 0.55, col);
            } else {
                art::supply_crate(p + vec2(0.0, r * 0.45), r / 32.0 * 1.25, 0.0);
            }
            let dist = (wp.distance(g.player.pos) / 10.0).round() as u32;
            self.text(&format!("{dist}m"), p.x, p.y + r + 9.0 * self.u, 11.0 * self.u, WHITE, 0.5, true);
        }

        // zone labels on fog
        for z in 1..ZONES.len() {
            if g.zones[z] {
                continue;
            }
            let r = zone_rect(z);
            let za = self.w2s(vec2(r.x, r.y));
            let zb = self.w2s(vec2(r.x + r.w, r.y + r.h));
            let vx0 = za.x.max(0.0);
            let vx1 = zb.x.min(self.sw);
            let vy0 = za.y.max(110.0 * self.u);
            let vy1 = zb.y.min(self.sh);
            if vx1 - vx0 > 200.0 * self.u && vy1 - vy0 > 90.0 * self.u {
                let sp = vec2((vx0 + vx1) / 2.0, (vy0 + vy1) / 2.0);
                let u = self.u;
                art::lock(sp + vec2(0.0, -28.0 * u), 17.0 * u);
                self.text(ZONES[z].name, sp.x, sp.y + 4.0 * u, 23.0 * u, Color::new(0.30, 0.40, 0.62, 1.0), 0.5, false);
                let ok = g.hearth.level >= ZONES[z].level;
                let sub = if ok { "Unlock it on the pad".to_string() } else { format!("Needs Hearth Lv {}", ZONES[z].level) };
                self.text(&sub, sp.x, sp.y + 27.0 * u, 14.0 * u, Color::new(0.42, 0.52, 0.70, 1.0), 0.5, false);
            }
        }

        // pad icons & labels
        for i in 0..PADS.len() {
            if !g.pad_visible(i) {
                continue;
            }
            let d = &PADS[i];
            let sp = self.w2s(d.pos);
            if !self.on_screen(sp, 100.0 * s) {
                continue;
            }
            let ready = g.pad_ready(i);
            let bob = (t * 3.0 + i as f32).sin() * 3.0 * s;
            let ip = sp + vec2(0.0, -46.0 * s + bob);
            gfx::soft(ip + vec2(0.0, 4.0 * s), 20.0 * s, 18.0 * s, Color::new(0.08, 0.12, 0.28, 0.35));
            gfx::ball(ip, 18.0 * s, 18.0 * s, if ready { WHITE } else { Color::new(0.78, 0.80, 0.86, 1.0) });
            gfx::ring(ip, 18.0 * s, 18.0 * s, if ready { art::GOLD } else { Color::new(0.6, 0.62, 0.7, 1.0) });
            art::icon(d.icon, ip, 13.0 * s, t);
            self.text(d.label, sp.x, ip.y - 30.0 * s, 13.0 * ts, if ready { WHITE } else { Color::new(0.85, 0.87, 0.92, 1.0) }, 0.5, true);
            if ready {
                let rem = g.pad_cost(i) - g.pad_paid[i];
                let txt = fmt_num(rem);
                let tw = self.text_width(&txt, 15.0 * ts);
                let cx = sp.x + 7.0 * ts;
                art::coin_icon(vec2(cx - tw / 2.0 - 10.0 * ts, sp.y), 7.0 * ts);
                let afford = g.coins >= rem;
                self.text(&txt, cx, sp.y, 15.0 * ts, if afford { art::GOLD_LIGHT } else { WHITE }, 0.5, true);
            } else {
                art::lock(sp + vec2(-34.0 * ts, 0.0), 8.0 * ts);
                self.text(&format!("Hearth Lv {}", d.level), sp.x + 6.0 * ts, sp.y, 12.0 * ts, WHITE, 0.5, true);
            }
        }
        // pile counts
        for gr in &g.grills {
            if gr.cooked > 100 {
                let sp = self.w2s(gr.pos);
                self.text(&fmt_num(gr.cooked as u64), sp.x + 52.0 * s, sp.y + 20.0 * s, 13.0 * ts, WHITE, 0.5, true);
            }
        }
        if g.counter_meat > 150 {
            let sp = self.w2s(COUNTER);
            self.text(&fmt_num(g.counter_meat as u64), sp.x + 10.0 * s, sp.y + 12.0 * s, 13.0 * ts, WHITE, 0.5, true);
        }
        if g.coin_pile > 0 {
            let sp = self.w2s(COIN_PILE);
            self.text(&fmt_num(g.coin_pile), sp.x, sp.y + 20.0 * s, 14.0 * ts, art::GOLD_LIGHT, 0.5, true);
        }
        // floating texts
        for ft in &self.texts {
            let sp = self.w2s(ft.pos) - vec2(0.0, ft.life * 50.0 * s);
            let a = (1.0 - ft.life / 1.3).clamp(0.0, 1.0);
            let pop = 1.0 + (1.0 - (ft.life * 6.0).min(1.0)) * 0.5;
            self.text(&ft.text, sp.x, sp.y, 18.0 * ts * pop, art::alpha(ft.color, a), 0.5, true);
        }
        // stack counter
        if let Some((p, txt, col)) = self.stack_label.clone() {
            let max = txt == "MAX";
            let bounce = if max { (t * 8.0).sin().abs() * 4.0 } else { 0.0 };
            let pop = 1.0 + self.stack_pop * 0.25;
            if max {
                let w = self.text_width(&txt, 17.0 * ts) + 18.0 * ts;
                gfx::rrect(p.x - w / 2.0, p.y - bounce - 13.0 * ts, w, 26.0 * ts, 13.0 * ts, Color::new(1.0, 0.35, 0.3, 1.0), Color::new(0.75, 0.12, 0.12, 1.0));
                self.text(&txt, p.x, p.y - bounce, 17.0 * ts, WHITE, 0.5, false);
            } else {
                self.text(&txt, p.x, p.y - bounce, 17.0 * ts * pop, col, 0.5, true);
            }
        }
    }

    pub fn draw_weather(&self, g: &Game) {
        self.draw_snow(g.blizzard.active > 0.0, g.cold);
    }

    fn draw_snow(&self, blizzard: bool, cold: bool) {
        // aurora: slow ribbons of green and violet light across the night
        if self.night > 0.1 && !blizzard {
            let a = self.night * 0.32;
            let t = self.t;
            let (sw, sh) = (self.sw, self.sh);
            gfx::additive(|| {
                for k in 0..3 {
                    let fk = k as f32;
                    let base = sh * (0.10 + fk * 0.08);
                    let mut pts = Vec::with_capacity(26);
                    for i in 0..=24 {
                        let x = -40.0 + (sw + 80.0) * i as f32 / 24.0;
                        let y = base + ((x / sw) * 5.0 + t * (0.15 + fk * 0.05) + fk * 2.0).sin() * sh * 0.04 + ((x / sw) * 13.0 - t * 0.3).sin() * sh * 0.012;
                        let h = sh * (0.025 + 0.018 * ((x / sw) * 7.0 + t * 0.4 + fk).sin().abs());
                        pts.push((vec2(x, y), h));
                    }
                    let (c1, c2) = if k == 1 {
                        (Color::new(0.55, 0.35, 1.0, a * 0.55), Color::new(0.25, 1.0, 0.6, a * 0.7))
                    } else {
                        (Color::new(0.25, 1.0, 0.55, a * 0.8), Color::new(0.2, 0.7, 1.0, a * 0.6))
                    };
                    gfx::band(&pts, c1, c2);
                }
            });
        }
        let bl = blizzard;
        let n = if bl { self.flakes.len() } else { 90 };
        for f in self.flakes.iter().take(n) {
            let x = f.p.x * self.sw;
            let y = f.p.y * self.sh;
            let r = f.r * self.u * if bl { 1.2 } else { 1.0 };
            if bl {
                gfx::line(vec2(x, y), vec2(x - 8.0 * r, y - 2.0 * r), r * 0.8, Color::new(1.0, 1.0, 1.0, 0.7));
            } else {
                gfx::disc(vec2(x, y), r, r, Color::new(1.0, 1.0, 1.0, 0.85 - self.night * 0.35));
            }
        }
        // out-of-focus foreground flakes
        for f in &self.near {
            let x = f.p.x * self.sw;
            let y = f.p.y * self.sh;
            gfx::soft(vec2(x, y), f.r * self.u * 1.6, f.r * self.u * 1.6, Color::new(0.9, 0.95, 1.0, 0.22 - self.night * 0.14));
        }
        if self.flash > 0.0 {
            gfx::rect(0.0, 0.0, self.sw, self.sh, Color::new(1.0, 0.95, 0.85, self.flash * 0.5));
        }
        if cold {
            let a = 0.35 + 0.15 * (self.t * 3.0).sin();
            let e = self.sw.max(self.sh) * 0.9;
            gfx::sprite_ring_frame(self.sw, self.sh, e, Color::new(0.75, 0.92, 1.0, a));
        }
        if self.fade > 0.0 {
            gfx::rect(0.0, 0.0, self.sw, self.sh, Color::new(1.0, 1.0, 1.0, self.fade));
        }
    }

    pub fn draw_hud(&mut self, g: &Game, show_objective: bool) {
        let u = self.u;
        let t = self.t;
        let pad = 10.0 * u;
        let top = pad + safe_top();
        // coins pill
        let coins = fmt_num(self.coin_disp.round() as u64);
        let bump = 1.0 + self.coin_bump * 0.18;
        let cw = self.text_width(&coins, 22.0 * u);
        pill(pad, top, cw + 56.0 * u, 38.0 * u);
        let icon_c = vec2(pad + 20.0 * u, top + 19.0 * u);
        art::coin_icon(icon_c, 12.0 * u * bump);
        if self.coin_bump > 0.0 {
            gfx::glow(icon_c, 26.0 * u, Color::new(1.0, 0.85, 0.3, 0.5 * self.coin_bump));
            gfx::flush_glows();
        }
        self.text(&coins, pad + 38.0 * u, top + 19.0 * u, 22.0 * u * bump, WHITE, 0.0, true);
        // stars pill under the coins
        let stars = fmt_num(g.stars);
        let sw2 = self.text_width(&stars, 16.0 * u) + 42.0 * u;
        pill(pad + 4.0 * u, top + 44.0 * u, sw2, 26.0 * u);
        art::star_icon(vec2(pad + 18.0 * u, top + 57.0 * u), 9.0 * u, art::GOLD);
        self.text(&stars, pad + 31.0 * u, top + 57.0 * u, 16.0 * u, Color::new(1.0, 0.95, 0.7, 1.0), 0.0, true);
        if g.camp > 0 {
            let label = format!("CAMP {}", roman(g.camp + 1));
            let w = self.text_width(&label, 12.0 * u) + 18.0 * u;
            let bx = pad + 10.0 * u + sw2;
            gfx::rrect(bx, top + 47.0 * u, w, 20.0 * u, 10.0 * u, Color::new(0.55, 0.78, 1.0, 0.95), Color::new(0.25, 0.45, 0.85, 0.95));
            self.text(&label, bx + w / 2.0, top + 57.0 * u, 12.0 * u, WHITE, 0.5, true);
        }
        // quests
        if !g.quests.is_empty() {
            let mut y = top + if g.camp > 0 { 100.0 } else { 98.0 } * u;
            let w = 156.0 * u;
            for q in &g.quests {
                if q.target == 0 {
                    continue;
                }
                let done = q.done_t > 0.0;
                let prog = g.quest_progress(q) as f32 / q.target as f32;
                let slide = if done { (q.done_t - 1.6).max(0.0) * 3.0 } else { 0.0 };
                let x = pad - slide * w;
                let (c0, c1) = if done { (Color::new(0.25, 0.65, 0.30, 0.92), Color::new(0.12, 0.40, 0.18, 0.92)) } else { (Color::new(0.14, 0.20, 0.40, 0.82), Color::new(0.06, 0.09, 0.22, 0.82)) };
                gfx::rrect(x, y, w, 30.0 * u, 9.0 * u, c0, c1);
                let ic = vec2(x + 14.0 * u, y + 13.0 * u);
                let icon_col = match q.kind {
                    QKind::Serve => Color::new(0.95, 0.55, 0.25, 1.0),
                    QKind::Hunt => Color::new(0.85, 0.3, 0.3, 1.0),
                    QKind::Fuel => Color::new(1.0, 0.6, 0.15, 1.0),
                    QKind::Rescue => Color::new(0.45, 0.8, 1.0, 1.0),
                    QKind::Crate => Color::new(0.85, 0.6, 0.3, 1.0),
                    QKind::Earn => art::GOLD,
                };
                gfx::ball(ic, 8.0 * u, 8.0 * u, icon_col);
                match q.kind {
                    QKind::Serve => art::item(Item::Cooked, ic, u * 0.55, -0.4),
                    QKind::Hunt => art::item(Item::Raw, ic, u * 0.55, -0.4),
                    QKind::Fuel => art::flame_icon(ic + vec2(0.0, 1.0 * u), 5.5 * u, t, true),
                    QKind::Rescue => art::snowflake(ic, 5.5 * u, WHITE),
                    QKind::Crate => art::supply_crate(ic + vec2(0.0, 5.0 * u), u * 0.32, 0.0),
                    QKind::Earn => art::coin_icon(ic, 5.5 * u),
                }
                let label = if done { format!("+{} coins!", fmt_num(q.reward)) } else { q.text() };
                self.text(&label, x + 27.0 * u, y + 10.5 * u, 10.5 * u, WHITE, 0.0, false);
                if !done {
                    bar(x + 27.0 * u, y + 19.5 * u, w - 68.0 * u, 5.5 * u, prog, Color::new(0.45, 0.85, 0.45, 1.0));
                    self.text(&format!("{}/{}", g.quest_progress(q), q.target), x + w - 7.0 * u, y + 22.0 * u, 9.0 * u, Color::new(0.8, 0.88, 1.0, 1.0), 1.0, false);
                }
                y += 34.0 * u;
            }
            gfx::flush_glows();
        }
        // flying UI coins
        for c in &self.ui_coins {
            if c.delay > 0.0 {
                continue;
            }
            let k = c.t * c.t;
            let p = c.from.lerp(icon_c, k) + vec2(c.arc * (1.0 - k) * c.t, -60.0 * u * (4.0 * c.t * (1.0 - c.t)));
            art::coin_icon(p, 9.0 * u * (1.0 - 0.3 * k));
        }

        // hearth panel
        let pw = 176.0 * u;
        let px = (self.sw - pw - pad - 50.0 * u).max(pad + cw + 66.0 * u);
        pill(px, top, pw, 38.0 * u);
        art::flame_icon(vec2(px + 19.0 * u, top + 19.0 * u), 13.0 * u, t, g.hearth.fuel > 0.0);
        gfx::flush_glows();
        self.text(&format!("Lv {}", g.hearth.level), px + 36.0 * u, top + 12.5 * u, 13.0 * u, art::GOLD_LIGHT, 0.0, true);
        let bx = px + 80.0 * u;
        let bw = pw - 92.0 * u;
        let frac = match g.xp_need() {
            Some(n) => g.hearth.xp as f32 / n as f32,
            None => 1.0,
        };
        bar(bx, top + 7.0 * u, bw, 10.0 * u, frac, Color::new(1.0, 0.78, 0.25, 1.0));
        let ff = g.hearth.fuel / fuel_cap(g.hearth.level);
        let low = ff < 0.2;
        let fcol = if low { Color::new(0.95, 0.3 + 0.2 * (t * 8.0).sin().abs(), 0.25, 1.0) } else { Color::new(1.0, 0.48, 0.14, 1.0) };
        self.text("fuel", px + 36.0 * u, top + 27.0 * u, 11.0 * u, Color::new(0.85, 0.9, 1.0, 1.0), 0.0, false);
        bar(bx, top + 21.5 * u, bw, 10.0 * u, ff, fcol);
        // active boosts as chips under the hearth panel
        let mut cx = px + pw;
        for k in Boost::ALL.iter().rev() {
            let left = g.boosts[k.idx()];
            if left <= 0.0 {
                continue;
            }
            let label = format!("{}", left.ceil() as u32);
            let w = self.text_width(&label, 12.0 * u) + 34.0 * u;
            cx -= w + 4.0 * u;
            let col = art::boost_color(*k);
            gfx::rrect(cx, top + 44.0 * u, w, 24.0 * u, 12.0 * u, art::lighten(col, 0.1), art::darken(col, 0.6));
            art::boost_icon(*k, vec2(cx + 13.0 * u, top + 56.0 * u), 8.0 * u);
            self.text(&label, cx + 25.0 * u, top + 56.0 * u, 12.0 * u, WHITE, 0.0, true);
        }
        if g.blizzard.active > 0.0 {
            self.text("BLIZZARD x3", px + pw / 2.0, top + 80.0 * u, 13.0 * u, Color::new(0.75, 0.9, 1.0, 1.0), 0.5, true);
        }
        // bear hunt panel above the joystick
        if g.hunt.active > 0.0 {
            let w = (270.0 * u).min(self.sw - 20.0 * u);
            let x = self.sw / 2.0 - w / 2.0;
            let y = self.sh - 350.0 * u;
            gfx::rrect(x - 2.0 * u, y - 2.0 * u, w + 4.0 * u, 58.0 * u, 14.0 * u, Color::new(1.0, 0.45, 0.3, 0.95), Color::new(0.7, 0.15, 0.1, 0.95));
            gfx::rrect(x, y, w, 54.0 * u, 12.0 * u, Color::new(0.25, 0.10, 0.12, 0.95), Color::new(0.12, 0.05, 0.06, 0.95));
            let secs = g.hunt.active.ceil() as u32;
            self.text(&format!("BEAR HUNT  0:{secs:02}"), x + 12.0 * u, y + 15.0 * u, 15.0 * u, Color::new(1.0, 0.75, 0.6, 1.0), 0.0, true);
            let tier = g.hunt_tier();
            for k in 0..4 {
                let c = if k < tier { art::GOLD } else { Color::new(0.4, 0.35, 0.35, 1.0) };
                art::star_icon(vec2(x + w - 14.0 * u - (3 - k) as f32 * 18.0 * u, y + 15.0 * u), 7.0 * u, c);
            }
            let bx = x + 12.0 * u;
            let bw = w - 24.0 * u;
            let frac = (g.hunt.dmg / g.hunt.max.max(1.0)).min(1.0);
            bar(bx, y + 31.0 * u, bw, 12.0 * u, frac, Color::new(1.0, 0.45, 0.2, 1.0));
            for tq in HUNT_TIERS.iter().take(3) {
                let tx = bx + bw * tq;
                gfx::rect(tx - 1.0 * u, y + 29.0 * u, 2.0 * u, 16.0 * u, Color::new(1.0, 1.0, 1.0, 0.8));
            }
        }

        // objective
        if show_objective {
            if let Some((txt, target)) = g.objective() {
                let y = top + 68.0 * u;
                let tw = self.text_width(&txt, 16.0 * u);
                let w = tw + 44.0 * u;
                let x = self.sw / 2.0 - w / 2.0;
                let warn = g.cold;
                let (c0, c1) = if warn { (Color::new(0.75, 0.18, 0.15, 0.95), Color::new(0.45, 0.08, 0.08, 0.95)) } else { (Color::new(0.16, 0.24, 0.48, 0.92), Color::new(0.07, 0.11, 0.26, 0.92)) };
                gfx::soft(vec2(self.sw / 2.0, y + 6.0 * u), w * 0.6, 22.0 * u, Color::new(0.0, 0.0, 0.1, 0.25));
                gfx::rrect(x, y - 16.0 * u, w, 32.0 * u, 16.0 * u, c0, c1);
                gfx::rrect(x + 3.0 * u, y - 14.0 * u, w - 6.0 * u, 10.0 * u, 8.0 * u, Color::new(1.0, 1.0, 1.0, 0.14), Color::new(1.0, 1.0, 1.0, 0.0));
                gfx::ball(vec2(x + 18.0 * u, y), 8.0 * u, 8.0 * u, art::GOLD);
                self.text("!", x + 18.0 * u, y, 13.0 * u, art::INK, 0.5, false);
                self.text(&txt, self.sw / 2.0 + 10.0 * u, y, 16.0 * u, WHITE, 0.5, false);
                self.arrow_to(target, warn);
            }
        }

        self.draw_toasts();
    }

    fn draw_toasts(&self) {
        let u = self.u;
        let t = self.t;
        if let Some(to) = self.toasts.front() {
            let k = (to.t * 5.0).min(1.0);
            let pop = 1.0 + (1.0 - k) * 0.6 + ((to.t * 5.0).min(std::f32::consts::PI)).sin() * 0.06;
            let y = self.sh * 0.30;
            let a = if to.t > 2.3 { (1.0 - (to.t - 2.3) / 0.4).max(0.0) } else { 1.0 };
            let mut size = 30.0 * u;
            let natural = self.text_width(&to.title, size);
            let maxw = self.sw - 50.0 * u;
            if natural * 1.06 > maxw {
                size *= maxw / (natural * 1.06);
            }
            let tw = self.text_width(&to.title, size) * pop;
            let w = (tw + 60.0 * u).max(self.text_width(&to.sub, 15.0 * u) + 40.0 * u).min(self.sw - 16.0 * u);
            let cx = self.sw / 2.0;
            // light rays
            let rays = ["HEARTH", "THE THAW", "FROSTJAW", "UNLOCKED", "FORT DEFENDED", "KEEP LEVEL", "THE GIANT"].iter().any(|p| to.title.starts_with(p));
            if rays {
                let rr = 190.0 * u * k;
                for i in 0..12 {
                    let ang = i as f32 / 12.0 * std::f32::consts::TAU + t * 0.4;
                    let a1 = ang - 0.11;
                    let a2 = ang + 0.11;
                    gfx::tri3(vec2(cx, y + 6.0 * u), vec2(cx + a1.cos() * rr, y + 6.0 * u + a1.sin() * rr), vec2(cx + a2.cos() * rr, y + 6.0 * u + a2.sin() * rr), Color::new(1.0, 0.9, 0.5, 0.35 * a), Color::new(1.0, 0.9, 0.5, 0.0), Color::new(1.0, 0.9, 0.5, 0.0));
                }
            }
            gfx::soft(vec2(cx, y + 18.0 * u), w * 0.6, 50.0 * u, Color::new(0.0, 0.0, 0.1, 0.35 * a));
            gfx::rrect(cx - w / 2.0 - 3.0 * u, y - 33.0 * u, w + 6.0 * u, 84.0 * u, 16.0 * u, Color::new(1.0, 0.85, 0.4, a), Color::new(0.85, 0.5, 0.12, a));
            gfx::rrect(cx - w / 2.0, y - 30.0 * u, w, 78.0 * u, 14.0 * u, Color::new(0.18, 0.26, 0.52, 0.97 * a), Color::new(0.07, 0.10, 0.25, 0.97 * a));
            gfx::rrect(cx - w / 2.0 + 4.0 * u, y - 27.0 * u, w - 8.0 * u, 22.0 * u, 11.0 * u, Color::new(1.0, 1.0, 1.0, 0.13 * a), Color::new(1.0, 1.0, 1.0, 0.0));
            self.text(&to.title, cx, y, size * pop, Color::new(1.0, 0.88, 0.35, a), 0.5, true);
            self.text(&to.sub, cx, y + 30.0 * u, 15.0 * u, Color::new(1.0, 1.0, 1.0, a), 0.5, false);
        }
    }

    fn arrow_to(&self, target: Vec2, warn: bool) {
        let sp = self.w2s(target);
        let u = self.u;
        let col = if warn { Color::new(1.0, 0.45, 0.3, 1.0) } else { Color::new(1.0, 0.85, 0.2, 1.0) };
        let col2 = if warn { Color::new(0.8, 0.15, 0.1, 1.0) } else { Color::new(0.95, 0.55, 0.05, 1.0) };
        let m = 40.0 * u;
        if sp.x > m && sp.x < self.sw - m && sp.y > m * 3.0 && sp.y < self.sh - m {
            let bob = (self.t * 6.0).sin().abs() * 10.0 * u;
            let tip = sp + vec2(0.0, -70.0 * self.zoom - bob);
            let w = 14.0 * u;
            gfx::glow(tip + vec2(0.0, -w), w * 2.5, art::alpha(col, 0.4));
            gfx::flush_glows();
            gfx::tri(tip + vec2(-w - 2.5, -w * 1.4 - 2.5), tip + vec2(w + 2.5, -w * 1.4 - 2.5), tip + vec2(0.0, 3.5), art::INK);
            gfx::rect(tip.x - w * 0.4 - 2.5, tip.y - w * 2.7 - 2.5, w * 0.8 + 5.0, w * 1.4 + 2.0, art::INK);
            gfx::tri3(tip + vec2(-w, -w * 1.4), tip + vec2(w, -w * 1.4), tip, col, col, col2);
            gfx::rect_v(tip.x - w * 0.4, tip.y - w * 2.7, w * 0.8, w * 1.35, col, col);
        } else {
            let c = vec2(self.sw / 2.0, self.sh * 0.56);
            let d = (sp - c).normalize_or_zero();
            let hx = self.sw / 2.0 - m;
            let hy = self.sh * 0.42 - m;
            let k = (hx / d.x.abs().max(0.001)).min(hy / d.y.abs().max(0.001));
            let p = c + d * k;
            let perp = vec2(-d.y, d.x);
            let s = 16.0 * u;
            let pulse = 1.0 + (self.t * 6.0).sin() * 0.12;
            gfx::ball(p, s * 1.6 * pulse, s * 1.6 * pulse, Color::new(0.10, 0.14, 0.30, 0.85));
            gfx::ring(p, s * 1.6 * pulse, s * 1.6 * pulse, col);
            gfx::tri3(p + d * s * 1.15, p - d * s * 0.6 + perp * s * 0.85, p - d * s * 0.6 - perp * s * 0.85, col, col2, col2);
        }
    }

    /// Semi-transparent joystick: frosted base, rim, direction glow and a glossy knob.
    /// Ad-style hint: a hand drags around the joystick until the player first moves.
    pub fn draw_move_hint(&self, origin: Vec2) {
        let u = self.u;
        let t = self.t;
        let cyc = (t * 0.6).fract();
        let press = if cyc < 0.15 { cyc / 0.15 } else if cyc > 0.85 { (1.0 - cyc) / 0.15 } else { 1.0 };
        let ang = t * 2.2;
        let r = 38.0 * u * press;
        let p = origin + vec2(ang.cos(), ang.sin() * 0.8) * r;
        gfx::ball(origin + vec2(ang.cos(), ang.sin() * 0.8) * r * 0.9, 22.0 * u, 22.0 * u, Color::new(1.0, 1.0, 1.0, 0.25 * press));
        art::hand(p + vec2(6.0 * u, 4.0 * u), 34.0 * u, press);
        let w = self.text_width("Drag to move", 16.0 * u) + 26.0 * u;
        gfx::rrect(origin.x - w / 2.0, origin.y - 92.0 * u, w, 30.0 * u, 15.0 * u, Color::new(0.16, 0.24, 0.48, 0.9), Color::new(0.07, 0.11, 0.26, 0.9));
        self.text("Drag to move", origin.x, origin.y - 77.0 * u, 16.0 * u, WHITE, 0.5, false);
    }

    pub fn draw_joystick(&self, origin: Vec2, knob: Vec2, alpha: f32, active: bool) {
        if alpha < 0.01 {
            return;
        }
        let u = self.u;
        let r = 52.0 * u;
        let a = alpha;
        // base
        gfx::soft(origin + vec2(0.0, 6.0 * u), r * 1.35, r * 1.25, Color::new(0.02, 0.05, 0.15, 0.22 * a));
        gfx::disc(origin, r, r, Color::new(0.12, 0.18, 0.36, 0.28 * a));
        gfx::ring(origin, r, r, Color::new(1.0, 1.0, 1.0, 0.55 * a));
        gfx::ring(origin, r * 0.62, r * 0.62, Color::new(1.0, 1.0, 1.0, 0.14 * a));
        // direction chevrons
        for i in 0..4 {
            let ang = i as f32 * std::f32::consts::FRAC_PI_2;
            let d = vec2(ang.cos(), ang.sin());
            let p = origin + d * r * 0.80;
            let perp = vec2(-d.y, d.x);
            let lit = active && knob.length() > 4.0 && knob.normalize().dot(d) > 0.6;
            let c = if lit { Color::new(1.0, 0.85, 0.35, 0.95 * a) } else { Color::new(1.0, 1.0, 1.0, 0.40 * a) };
            gfx::tri(p + d * 6.0 * u, p - d * 2.0 * u + perp * 6.0 * u, p - d * 2.0 * u - perp * 6.0 * u, c);
        }
        // glow toward the pushed direction
        if active && knob.length() > 4.0 {
            let k = (knob.length() / r).min(1.0);
            gfx::glow(origin + knob * 0.7, r * 0.9, Color::new(1.0, 0.8, 0.35, 0.30 * k * a));
            gfx::flush_glows();
        }
        // knob
        let kp = origin + knob;
        let kr = r * 0.46;
        gfx::soft(kp + vec2(0.0, 5.0 * u), kr * 1.25, kr * 1.1, Color::new(0.02, 0.05, 0.15, 0.30 * a));
        gfx::ball(kp, kr, kr, Color::new(0.88, 0.92, 1.0, 0.62 * a));
        gfx::ring(kp, kr, kr, Color::new(1.0, 1.0, 1.0, 0.75 * a));
        gfx::soft(kp + vec2(-kr * 0.3, -kr * 0.35), kr * 0.45, kr * 0.28, Color::new(1.0, 1.0, 1.0, 0.55 * a));
    }
}

pub fn safe_top() -> f32 {
    0.0
}

/// Glossy HUD capsule.
pub fn pill(x: f32, y: f32, w: f32, h: f32) {
    let r = h / 2.0;
    gfx::soft(vec2(x + w / 2.0, y + h * 0.75), w * 0.6, h * 0.7, Color::new(0.0, 0.02, 0.1, 0.3));
    gfx::rrect(x - 2.0, y - 2.0, w + 4.0, h + 4.0, r + 2.0, Color::new(0.55, 0.68, 0.95, 0.9), Color::new(0.25, 0.32, 0.55, 0.9));
    gfx::rrect(x, y, w, h, r, Color::new(0.17, 0.24, 0.46, 1.0), Color::new(0.07, 0.10, 0.24, 1.0));
    gfx::rrect(x + 3.0, y + 2.0, w - 6.0, h * 0.42, r * 0.8, Color::new(1.0, 1.0, 1.0, 0.16), Color::new(1.0, 1.0, 1.0, 0.02));
}

pub fn bar(x: f32, y: f32, w: f32, h: f32, frac: f32, col: Color) {
    let r = h / 2.0;
    gfx::rrect(x, y, w, h, r, Color::new(0.0, 0.0, 0.05, 0.55), Color::new(0.0, 0.0, 0.05, 0.35));
    let f = frac.clamp(0.0, 1.0);
    if f > 0.0 {
        let fw = ((w - 2.0) * f).max(h - 2.0);
        gfx::rrect(x + 1.0, y + 1.0, fw, h - 2.0, r - 1.0, art::lighten(col, 0.25), art::darken(col, 0.8));
        gfx::rrect(x + 2.0, y + 1.5, (fw - 2.0).max(0.0), (h - 2.0) * 0.38, r * 0.5, Color::new(1.0, 1.0, 1.0, 0.35), Color::new(1.0, 1.0, 1.0, 0.05));
    }
}

/// Glossy rounded button. Returns true when `pressed` lands inside.
pub fn button(r: &Renderer, rect: Rect, label: &str, col: Color, pressed: Option<Vec2>, held: Option<Vec2>) -> bool {
    let u = r.u;
    let down = held.is_some_and(|p| rect.contains(p));
    let dy = if down { 3.0 * u } else { 0.0 };
    let rad = rect.h * 0.32;
    gfx::soft(vec2(rect.x + rect.w / 2.0, rect.y + rect.h * 0.9), rect.w * 0.55, rect.h * 0.45, Color::new(0.0, 0.0, 0.1, 0.35));
    gfx::rrect(rect.x, rect.y + 5.0 * u, rect.w, rect.h, rad, art::darken(col, 0.5), art::darken(col, 0.4));
    gfx::rrect(rect.x, rect.y + dy, rect.w, rect.h, rad, art::lighten(col, 0.18), art::darken(col, 0.82));
    gfx::rrect(rect.x + 4.0 * u, rect.y + dy + 3.0 * u, rect.w - 8.0 * u, rect.h * 0.42, rad * 0.8, Color::new(1.0, 1.0, 1.0, 0.28), Color::new(1.0, 1.0, 1.0, 0.04));
    r.text(label, rect.x + rect.w / 2.0, rect.y + rect.h / 2.0 + dy, 19.0 * u, WHITE, 0.5, true);
    pressed.is_some_and(|p| rect.contains(p))
}

pub fn hero_look(i: usize) -> (Look, Tool) {
    let skin = [Color::new(1.0, 0.84, 0.72, 1.0), Color::new(0.78, 0.56, 0.40, 1.0), Color::new(0.95, 0.76, 0.60, 1.0), Color::new(0.62, 0.43, 0.30, 1.0), Color::new(1.0, 0.86, 0.74, 1.0), Color::new(0.86, 0.64, 0.48, 1.0)][i % 6];
    let (coat, scarf, hat, tool) = match i {
        H_COOK => (Color::new(0.95, 0.95, 0.97, 1.0), Color::new(0.85, 0.20, 0.20, 1.0), Color::new(1.0, 1.0, 1.0, 1.0), Tool::None),
        H_TRADER => (Color::new(0.20, 0.50, 0.35, 1.0), Color::new(1.0, 0.80, 0.25, 1.0), Color::new(0.75, 0.55, 0.20, 1.0), Tool::None),
        H_STOKER => (Color::new(0.75, 0.38, 0.15, 1.0), Color::new(0.25, 0.22, 0.22, 1.0), Color::new(0.30, 0.28, 0.28, 1.0), Tool::Pick),
        H_WOODSMAN => (Color::new(0.70, 0.16, 0.16, 1.0), Color::new(0.20, 0.20, 0.25, 1.0), Color::new(0.15, 0.35, 0.20, 1.0), Tool::Axe),
        H_TRACKER => (Color::new(0.18, 0.48, 0.55, 1.0), Color::new(0.95, 0.95, 1.0, 1.0), Color::new(0.85, 0.85, 0.90, 1.0), Tool::Bow),
        _ => (Color::new(0.18, 0.22, 0.45, 1.0), Color::new(0.85, 0.70, 0.30, 1.0), Color::new(0.85, 0.70, 0.30, 1.0), Tool::None),
    };
    (Look { coat, trim: Color::new(0.97, 0.94, 0.88, 1.0), hat, skin, scarf }, tool)
}

pub fn worker_look(k: WKind) -> (Look, Tool) {
    match k {
        WKind::Lumber => (Look { coat: Color::new(0.20, 0.50, 0.30, 1.0), trim: Color::new(0.95, 0.92, 0.85, 1.0), hat: Color::new(0.85, 0.20, 0.20, 1.0), skin: Color::new(0.95, 0.76, 0.60, 1.0), scarf: Color::new(0.85, 0.20, 0.20, 1.0) }, Tool::Axe),
        WKind::Hunter => (Look { coat: Color::new(0.52, 0.36, 0.20, 1.0), trim: Color::new(0.90, 0.85, 0.75, 1.0), hat: Color::new(0.35, 0.25, 0.15, 1.0), skin: Color::new(0.78, 0.56, 0.40, 1.0), scarf: Color::new(0.35, 0.50, 0.30, 1.0) }, Tool::Bow),
        WKind::Runner => (Look { coat: Color::new(0.20, 0.45, 0.85, 1.0), trim: Color::new(0.95, 0.95, 1.0, 1.0), hat: Color::new(1.0, 1.0, 1.0, 1.0), skin: Color::new(1.0, 0.84, 0.70, 1.0), scarf: Color::new(1.0, 0.80, 0.20, 1.0) }, Tool::None),
        WKind::Fisher => (Look { coat: Color::new(0.18, 0.55, 0.60, 1.0), trim: Color::new(0.95, 0.92, 0.85, 1.0), hat: Color::new(1.0, 0.82, 0.20, 1.0), skin: Color::new(0.92, 0.72, 0.56, 1.0), scarf: Color::new(0.95, 0.45, 0.20, 1.0) }, Tool::None),
        WKind::Miner => (Look { coat: Color::new(0.85, 0.62, 0.15, 1.0), trim: Color::new(0.55, 0.55, 0.60, 1.0), hat: Color::new(0.60, 0.60, 0.65, 1.0), skin: Color::new(0.60, 0.42, 0.30, 1.0), scarf: Color::new(0.30, 0.30, 0.35, 1.0) }, Tool::Pick),
    }
}
