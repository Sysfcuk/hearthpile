//! World + HUD rendering. Owns all purely cosmetic state (particles,
//! footprints, snowfall, toasts, camera).

use crate::art::{self, Look, Pose, Tool};
use crate::sim::*;
use macroquad::prelude::*;
use std::collections::VecDeque;

pub fn fmt_num(n: u64) -> String {
    if n < 10_000 {
        format!("{n}")
    } else if n < 1_000_000 {
        format!("{:.1}K", n as f64 / 1000.0)
    } else {
        format!("{:.2}M", n as f64 / 1_000_000.0)
    }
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

pub struct Renderer {
    pub font: Font,
    decals: Vec<(Vec2, u8, f32)>,
    particles: Vec<Particle>,
    texts: Vec<FloatText>,
    toasts: VecDeque<Toast>,
    flakes: Vec<Flake>,
    rings: Vec<Ring>,
    footprints: VecDeque<(Vec2, f32, f32)>,
    last_step: Vec2,
    step_side: f32,
    glow: Texture2D,
    vignette: Texture2D,
    pub cam: Vec2,
    pub zoom: f32,
    shake: f32,
    shake_off: Vec2,
    sw: f32,
    sh: f32,
    pub u: f32,
    pub t: f32,
    spark_acc: f32,
    smoke_acc: f32,
    thaw_t: f32,
    rng: Rng,
}

fn radial_texture(size: u16, f: impl Fn(f32) -> Color) -> Texture2D {
    let mut img = Image::gen_image_color(size, size, Color::new(0.0, 0.0, 0.0, 0.0));
    let c = size as f32 / 2.0;
    for y in 0..size {
        for x in 0..size {
            let d = vec2(x as f32 + 0.5 - c, y as f32 + 0.5 - c).length() / c;
            img.set_pixel(x as u32, y as u32, f(d.min(1.0)));
        }
    }
    let t = Texture2D::from_image(&img);
    t.set_filter(FilterMode::Linear);
    t
}

impl Renderer {
    pub fn new(font: Font) -> Renderer {
        let mut rng = Rng(777);
        let mut decals = Vec::new();
        let (x0, y0, x1, y1) = WORLD;
        for _ in 0..900 {
            let p = vec2(rng.range(x0, x1), rng.range(y0, y1));
            if p.length() < 120.0 {
                continue;
            }
            let roll = rng.f();
            let kind = if roll < 0.40 {
                0
            } else if roll < 0.55 {
                1
            } else if roll < 0.72 {
                2
            } else if roll < 0.82 {
                3
            } else {
                4
            };
            decals.push((p, kind, rng.f()));
        }
        decals.sort_by(|a, b| a.0.y.total_cmp(&b.0.y));
        let glow = radial_texture(64, |d| Color::new(1.0, 1.0, 1.0, (1.0 - d).powf(2.0)));
        let vignette = radial_texture(128, |d| {
            let a = ((d - 0.55) / 0.45).clamp(0.0, 1.0);
            Color::new(1.0, 1.0, 1.0, a * a)
        });
        let mut flakes = Vec::new();
        for _ in 0..260 {
            flakes.push(Flake { p: vec2(rng.f(), rng.f()), v: rng.range(0.5, 1.0), r: rng.range(1.0, 3.2), ph: rng.range(0.0, 6.3) });
        }
        Renderer {
            font,
            decals,
            particles: Vec::new(),
            texts: Vec::new(),
            toasts: VecDeque::new(),
            flakes,
            rings: Vec::new(),
            footprints: VecDeque::new(),
            last_step: Vec2::ZERO,
            step_side: 1.0,
            glow,
            vignette,
            cam: vec2(0.0, 60.0),
            zoom: 1.0,
            shake: 0.0,
            shake_off: Vec2::ZERO,
            sw: 1.0,
            sh: 1.0,
            u: 1.0,
            t: 0.0,
            spark_acc: 0.0,
            smoke_acc: 0.0,
            thaw_t: 0.0,
            rng,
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
            let o = (size * 0.07).max(1.0);
            let ink = Color::new(0.08, 0.10, 0.18, color.a * 0.9);
            for (dx, dy) in [(-o, 0.0), (o, 0.0), (0.0, -o), (0.0, o), (-o, -o), (o, -o), (-o, o), (o, o), (0.0, o * 2.0)] {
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
                        self.particles.push(Particle {
                            pos: p,
                            z: self.rng.range(5.0, 25.0),
                            vel: d * self.rng.range(20.0, 90.0),
                            vz: self.rng.range(30.0, 120.0),
                            life: 0.0,
                            max: self.rng.range(0.35, 0.7),
                            color: c,
                            size: self.rng.range(2.5, 6.0),
                            grav: 200.0,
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
                    self.toasts.push_back(Toast { title: a, sub: b, t: 0.0 });
                }
                Fx::Shake(a) => self.shake = self.shake.max(a),
                Fx::Ring(p, c) => self.rings.push(Ring { pos: p, t: 0.0, color: c }),
                Fx::Vibrate(ms) => crate::platform::vibrate(ms),
            }
        }
    }

    pub fn update(&mut self, g: &Game, dt: f32) {
        self.t += dt;
        self.sw = screen_width();
        self.sh = screen_height();
        self.u = (self.sw.min(self.sh) / 400.0).clamp(0.8, 2.2);
        // camera
        let n = g.player.stack.len();
        let rows = stack_rows(n) as f32;
        let base = self.sw.min(self.sh * 0.75) / 440.0;
        let target_zoom = base / (1.0 + (1.0 + rows / 25.0).log2() * 0.22);
        self.zoom += (target_zoom - self.zoom) * (1.0 - (-2.0 * dt).exp());
        let lift = (stack_top_h(n) * 0.35).min(160.0);
        let target = g.player.pos + vec2(0.0, -lift) + g.player.vel * 0.25;
        self.cam += (target - self.cam) * (1.0 - (-5.0 * dt).exp());
        // shake
        self.shake = (self.shake - dt * 1.8).max(0.0);
        self.shake_off = if self.shake > 0.0 { self.rng.dir() * self.shake * 10.0 * self.u } else { Vec2::ZERO };

        // footprints
        if g.player.vel.length() > 30.0 && g.player.pos.distance(self.last_step) > 16.0 {
            self.last_step = g.player.pos;
            self.step_side = -self.step_side;
            let perp = vec2(-g.player.vel.y, g.player.vel.x).normalize_or_zero();
            self.footprints.push_back((g.player.pos + perp * 4.0 * self.step_side, self.t, g.player.vel.y.atan2(g.player.vel.x)));
            if self.footprints.len() > 90 {
                self.footprints.pop_front();
            }
        }
        // hearth sparks & smoke
        if g.hearth.fuel > 0.0 {
            self.spark_acc += dt * (10.0 + g.hearth.level as f32 * 2.0);
            while self.spark_acc >= 1.0 {
                self.spark_acc -= 1.0;
                let c = if self.rng.f() < 0.5 { art::FIRE_MID } else { art::FIRE_IN };
                self.particles.push(Particle {
                    pos: HEARTH + vec2(self.rng.range(-20.0, 20.0), self.rng.range(-6.0, 6.0)),
                    z: 30.0,
                    vel: vec2(self.rng.range(-15.0, 15.0), 0.0),
                    vz: self.rng.range(60.0, 140.0),
                    life: 0.0,
                    max: self.rng.range(0.6, 1.3),
                    color: c,
                    size: self.rng.range(1.2, 2.6),
                    grav: -10.0,
                });
            }
        }
        self.smoke_acc += dt * 3.0;
        while self.smoke_acc >= 1.0 {
            self.smoke_acc -= 1.0;
            let mut sources: Vec<Vec2> = Vec::new();
            if g.hearth.fuel <= 0.0 {
                sources.push(HEARTH);
            }
            for gr in &g.grills {
                if gr.raw > 0 {
                    sources.push(gr.pos + vec2(26.0, -10.0));
                }
            }
            for (k, pos) in [(WKind::Lumber, LUMBER_HUT), (WKind::Hunter, HUNTER_LODGE), (WKind::Runner, RUNNER_SHACK), (WKind::Miner, MINER_HUT)] {
                if g.workers.iter().any(|w| w.kind == k) {
                    sources.push(pos + vec2(23.0, -6.0));
                }
            }
            for sp in sources {
                let z = if sp == HEARTH { 20.0 } else { 70.0 };
                self.particles.push(Particle {
                    pos: sp,
                    z,
                    vel: vec2(self.rng.range(4.0, 14.0), 0.0),
                    vz: self.rng.range(18.0, 30.0),
                    life: 0.0,
                    max: 2.4,
                    color: Color::new(0.75, 0.78, 0.84, 0.55),
                    size: self.rng.range(4.0, 7.0),
                    grav: -4.0,
                });
            }
        }
        for p in &mut self.particles {
            p.life += dt;
            p.pos += p.vel * dt;
            p.vz -= p.grav * dt;
            p.z = (p.z + p.vz * dt).max(0.0);
            p.vel *= (1.0 - 1.5 * dt).max(0.0);
        }
        self.particles.retain(|p| p.life < p.max);
        if self.particles.len() > 900 {
            let extra = self.particles.len() - 900;
            self.particles.drain(0..extra);
        }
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
            let dur = if many { 1.6 } else { 2.6 };
            if t.t > dur {
                self.toasts.pop_front();
            }
        }
        // snowfall
        let bl = g.blizzard.active > 0.0;
        let wind = if bl { 0.55 } else { 0.06 };
        for f in &mut self.flakes {
            f.p.y += f.v * dt * if bl { 0.6 } else { 0.08 };
            f.p.x += (wind + (self.t * 1.3 + f.ph).sin() * 0.02) * dt * f.v;
            if f.p.y > 1.0 {
                f.p.y -= 1.0;
            }
            if f.p.x > 1.0 {
                f.p.x -= 1.0;
            }
            if f.p.x < 0.0 {
                f.p.x += 1.0;
            }
        }
        if g.thaw {
            self.thaw_t = (self.thaw_t + dt / 6.0).min(1.0);
        }
    }

    // ───────────── world ─────────────
    pub fn draw_world(&mut self, g: &Game) {
        let s = self.zoom;
        let t = self.t;
        let ground = art::mix(art::SNOW, Color::new(0.80, 0.92, 0.78, 1.0), self.thaw_t * 0.6);
        clear_background(Color::new(0.55, 0.66, 0.82, 1.0));
        // world floor
        let (x0, y0, x1, y1) = WORLD;
        let a = self.w2s(vec2(x0, y0));
        let b = self.w2s(vec2(x1, y1));
        draw_rectangle(a.x, a.y, b.x - a.x, b.y - a.y, ground);
        // zone tints
        let tints = [None, Some(Color::new(0.75, 0.85, 0.95, 0.25)), Some(Color::new(0.60, 0.62, 0.70, 0.18)), Some(Color::new(0.70, 0.82, 0.86, 0.22)), Some(Color::new(0.95, 0.90, 0.80, 0.2)), Some(Color::new(0.65, 0.80, 1.0, 0.3))];
        for (i, tint) in tints.iter().enumerate() {
            if let Some(c) = tint {
                let r = zone_rect(i);
                let a = self.w2s(vec2(r.x, r.y));
                draw_rectangle(a.x, a.y, r.w * s, r.h * s, *c);
            }
        }
        // icy cliff edge around the world
        let edge = Color::new(0.45, 0.58, 0.78, 1.0);
        draw_rectangle(a.x, b.y, b.x - a.x, 26.0 * s, edge);
        draw_rectangle(a.x, a.y - 30.0 * s, b.x - a.x, 30.0 * s, darken_c(edge, 0.85));
        // decals
        for (p, k, seed) in &self.decals {
            let sp = self.w2s(*p);
            if self.on_screen(sp, 60.0 * s) {
                art::decal(sp, s, *k, *seed);
            }
        }
        // hearth warmth glow on the ground
        let hs = self.w2s(HEARTH);
        let wr = warm_radius(g.hearth.level) * s;
        let lit = g.hearth.fuel > 0.0;
        if lit {
            let fl = 0.85 + 0.15 * (t * 7.0).sin() * (t * 3.1).cos();
            draw_texture_ex(
                &self.glow,
                hs.x - wr * 1.3,
                hs.y - wr * 0.9,
                Color::new(1.0, 0.6, 0.2, 0.42 * fl),
                DrawTextureParams { dest_size: Some(vec2(wr * 2.6, wr * 1.8)), ..Default::default() },
            );
        }
        // queue path / camp ground marks
        for i in 0..8 {
            let p = self.w2s(QUEUE0 + vec2(i as f32 * 34.0, 8.0));
            draw_ellipse(p.x, p.y, 12.0 * s, 4.0 * s, 0.0, Color::new(0.7, 0.78, 0.9, 0.35));
        }
        // footprints
        for (p, born, ang) in &self.footprints {
            let age = t - born;
            let a = (1.0 - age / 7.0).clamp(0.0, 1.0) * 0.35;
            if a <= 0.0 {
                continue;
            }
            let sp = self.w2s(*p);
            draw_ellipse(sp.x, sp.y, 4.0 * s, 2.4 * s, ang.to_degrees(), Color::new(0.55, 0.65, 0.82, a));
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
            art::pad(sp, s, half, g.pad_paid[i] as f32 / d.cost as f32, g.pad_ready(i), t);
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
        }
        let mut list: Vec<(f32, D)> = Vec::with_capacity(400);
        let vis = |r: &Renderer, p: Vec2, m: f32| r.on_screen(r.w2s(p), m * s);
        for (i, n) in g.nodes.iter().enumerate() {
            if vis(self, n.pos, 120.0) {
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
            (WKind::Lumber, LUMBER_HUT, Icon::Lumber, Color::new(0.65, 0.22, 0.18, 1.0)),
            (WKind::Hunter, HUNTER_LODGE, Icon::Hunter, Color::new(0.30, 0.45, 0.30, 1.0)),
            (WKind::Runner, RUNNER_SHACK, Icon::Runner, Color::new(0.25, 0.40, 0.70, 1.0)),
            (WKind::Miner, MINER_HUT, Icon::Miner, Color::new(0.45, 0.42, 0.40, 1.0)),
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
        list.sort_by(|a, b| a.0.total_cmp(&b.0));

        let player_inbound = g.inbound_player();
        let mut stack_label: Option<(Vec2, String, Color)> = None;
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
                    }
                }
                D::Animal(i) => {
                    let a = &g.animals[i];
                    let sp = self.w2s(a.pos);
                    art::beast(a.kind, sp, s, a.face, a.walk_t, a.vel.length() > 6.0, a.flash, a.swipe_anim, t);
                    if a.hp < a.kind.hp() {
                        let k = if a.kind == Beast::Boss { 2.2 } else { 1.0 };
                        let w = 40.0 * k * s;
                        let y = sp.y - (a.kind.radius() * 1.6 + 30.0) * s * if a.kind == Beast::Boss { 1.3 } else { 1.0 };
                        draw_rectangle(sp.x - w / 2.0 - 2.0, y - 2.0, w + 4.0, 7.0 * s + 4.0, art::INK);
                        draw_rectangle(sp.x - w / 2.0, y, w * (a.hp / a.kind.hp()).max(0.0), 7.0 * s, Color::new(0.95, 0.3, 0.3, 1.0));
                    }
                    if a.kind == Beast::Boss {
                        self.text("FROSTJAW", sp.x, sp.y - 150.0 * s, 16.0 * s.max(0.8), Color::new(0.85, 0.95, 1.0, 1.0), 0.5, true);
                    }
                }
                D::Surv(i) => {
                    let sv = &g.survivors[i];
                    let sp = self.w2s(sv.pos);
                    let look = art::survivor_look(sv.coat);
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
                    };
                    art::person(sp, s, &look, &pose);
                    // wants bubble
                    if sv.state == SState::Queue && frozen == 0.0 && sv.pos.distance(QUEUE0) < 120.0 {
                        let left = sv.want - sv.got;
                        let bp = sp + vec2(0.0, -62.0 * s);
                        draw_circle(bp.x, bp.y, 13.0 * s, Color::new(1.0, 1.0, 1.0, 0.92));
                        draw_triangle(bp + vec2(-4.0, 10.0) * s, bp + vec2(4.0, 10.0) * s, bp + vec2(0.0, 18.0) * s, Color::new(1.0, 1.0, 1.0, 0.92));
                        art::item(Item::Cooked, bp + vec2(-3.0, 0.0) * s, s * 0.7, -0.3);
                        if left > 1 {
                            self.text(&format!("{left}"), bp.x + 11.0 * s, bp.y + 7.0 * s, 12.0 * s.max(0.8), WHITE, 0.5, true);
                        }
                    } else if frozen > 0.0 {
                        art::snowflake(sp + vec2(0.0, -62.0 * s), 9.0 * s, Color::new(0.6, 0.85, 1.0, 1.0));
                    }
                }
                D::Worker(i) => {
                    let w = &g.workers[i];
                    let sp = self.w2s(w.pos);
                    let vis_n = w.stack.len().saturating_sub(g.inbound_worker(i));
                    if !w.stack.is_empty() {
                        art::stack(sp, s, &w.stack, vis_n, 0.0, w.face, t + i as f32, self.sh);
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
                    };
                    art::person(sp, s, &look, &pose);
                }
                D::Player => {
                    let p = &g.player;
                    let sp = self.w2s(p.pos);
                    let vis_n = p.stack.len().saturating_sub(player_inbound);
                    let mut top = sp + vec2(0.0, -50.0 * s);
                    if !p.stack.is_empty() {
                        top = art::stack(sp, s, &p.stack, vis_n, p.lean, p.face, t, self.sh);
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
                    };
                    art::person(sp, s, &art::PLAYER_LOOK, &pose);
                    let n = p.stack.len();
                    let cap = g.cap();
                    if n > 0 {
                        let (txt, col) = if n >= cap { ("MAX".to_string(), Color::new(1.0, 0.35, 0.3, 1.0)) } else { (format!("{}/{}", fmt_num(n as u64), fmt_num(cap as u64)), WHITE) };
                        let y = top.y.max(30.0 * self.u + 70.0 * self.u) - 22.0 * s;
                        stack_label = Some((vec2(top.x, y), txt, col));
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
                        art::item_pile(Some(Item::Raw), sp + vec2(-50.0, 6.0) * s, s, gr.raw - 4, 2, 30);
                    }
                    art::grill(sp, s, gr.raw, gr.raw > 0, t);
                    if gr.cooked > 0 {
                        art::item_pile(Some(Item::Cooked), sp + vec2(52.0, 8.0) * s, s, gr.cooked, 2, 40);
                        if gr.cooked > 40 {
                            self.text(&fmt_num(gr.cooked as u64), sp.x + 52.0 * s, sp.y + 20.0 * s, 13.0 * s.max(0.8), WHITE, 0.5, true);
                        }
                    }
                }
                D::Counter => {
                    let sp = self.w2s(COUNTER);
                    art::counter(sp, s);
                    if g.counter_meat > 0 {
                        art::item_pile(Some(Item::Cooked), sp + vec2(10.0, -34.0) * s, s, g.counter_meat, 3, 45);
                        if g.counter_meat > 45 {
                            self.text(&fmt_num(g.counter_meat as u64), sp.x + 10.0 * s, sp.y + 12.0 * s, 13.0 * s.max(0.8), WHITE, 0.5, true);
                        }
                    }
                }
                D::Coins => {
                    let sp = self.w2s(COIN_PILE);
                    draw_ellipse(sp.x, sp.y, 30.0 * s, 10.0 * s, 0.0, Color::new(0.9, 0.75, 0.3, 0.25));
                    if g.coin_pile > 0 {
                        let vis_c = (g.coin_pile as f32).sqrt().ceil() as u32 * 3;
                        art::item_pile(None, sp, s, vis_c.min(g.coin_pile as u32), 3, 60);
                        self.text(&fmt_num(g.coin_pile), sp.x, sp.y + 18.0 * s, 13.0 * s.max(0.8), art::GOLD_LIGHT, 0.5, true);
                    }
                }
                D::Hut(ic, pos, col) => {
                    let sp = self.w2s(pos);
                    art::cabin(sp, s, col, ic, t);
                }
                D::Tent(i) => {
                    let sp = self.w2s(tent_pos(i));
                    let cols = [Color::new(0.85, 0.45, 0.30, 1.0), Color::new(0.35, 0.55, 0.75, 1.0), Color::new(0.80, 0.70, 0.35, 1.0), Color::new(0.55, 0.65, 0.40, 1.0)];
                    art::tent(sp, s, cols[i % 4], (i as u32) * 3 < g.residents);
                }
                D::Pickup(i) => {
                    let p = &g.pickups[i];
                    let sp = self.w2s(p.pos);
                    draw_ellipse(sp.x, sp.y, 7.0 * s, 2.5 * s, 0.0, art::SHADOW);
                    let blink = p.age > 105.0 && (t * 10.0).sin() > 0.0;
                    if !blink {
                        art::item(p.item, sp - vec2(0.0, (p.z + 4.0) * s), s, p.age * 0.0 + (i % 7) as f32 * 0.3);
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
            draw_rectangle(a.x, a.y, w, h, Color::new(0.86, 0.91, 0.99, 0.9));
            // drifts along the edges
            let step = 60.0;
            let mut d = 0.0;
            while d <= r.w {
                for yy in [r.y, r.y + r.h] {
                    let p = self.w2s(vec2(r.x + d, yy));
                    if self.on_screen(p, 60.0 * s) {
                        let wob = ((d * 0.13 + yy * 0.07).sin() * 0.5 + 1.0) * 26.0;
                        draw_circle(p.x, p.y, wob * s, Color::new(0.94, 0.97, 1.0, 0.95));
                    }
                }
                d += step;
            }
            let mut d = 0.0;
            while d <= r.h {
                for xx in [r.x, r.x + r.w] {
                    let p = self.w2s(vec2(xx, r.y + d));
                    if self.on_screen(p, 60.0 * s) {
                        let wob = ((d * 0.11 + xx * 0.05).sin() * 0.5 + 1.0) * 26.0;
                        draw_circle(p.x, p.y, wob * s, Color::new(0.94, 0.97, 1.0, 0.95));
                    }
                }
                d += step;
            }
            // label centred on the visible part of the zone
            let za = self.w2s(vec2(r.x, r.y));
            let zb = self.w2s(vec2(r.x + r.w, r.y + r.h));
            let vx0 = za.x.max(0.0);
            let vx1 = zb.x.min(self.sw);
            let vy0 = za.y.max(110.0 * self.u);
            let vy1 = zb.y.min(self.sh);
            let big_enough = vx1 - vx0 > 200.0 * self.u && vy1 - vy0 > 90.0 * self.u;
            let sp = vec2((vx0 + vx1) / 2.0, (vy0 + vy1) / 2.0);
            if big_enough && self.on_screen(sp, 0.0) {
                let u = self.u;
                art::lock(sp + vec2(0.0, -26.0 * u), 16.0 * u);
                self.text(ZONES[z].name, sp.x, sp.y + 4.0 * u, 22.0 * u, Color::new(0.35, 0.45, 0.65, 1.0), 0.5, false);
                let ok = g.hearth.level >= ZONES[z].level;
                let sub = if ok { "Unlock it on the pad".to_string() } else { format!("Needs Hearth Lv {}", ZONES[z].level) };
                self.text(&sub, sp.x, sp.y + 26.0 * u, 14.0 * u, Color::new(0.45, 0.55, 0.72, 1.0), 0.5, false);
            }
        }

        // ── pad icons & labels (always on top) ──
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
            let ip = sp + vec2(0.0, -44.0 * s + bob);
            let ts = s.max(0.75);
            draw_circle(ip.x, ip.y + 2.0 * s, 17.0 * s, Color::new(0.1, 0.15, 0.3, 0.3));
            draw_circle(ip.x, ip.y, 17.0 * s, if ready { WHITE } else { Color::new(0.8, 0.82, 0.88, 1.0) });
            art::icon(d.icon, ip, 13.0 * s, t);
            self.text(d.label, sp.x, ip.y - 28.0 * s, 13.0 * ts, if ready { WHITE } else { Color::new(0.85, 0.87, 0.92, 1.0) }, 0.5, true);
            if ready {
                let rem = d.cost - g.pad_paid[i];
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
            let sp = self.w2s(pos) - vec2(0.0, h * s);
            if !self.on_screen(sp, 20.0) {
                continue;
            }
            match f.item {
                Some(it) => art::item(it, sp, s, f.t * 6.0),
                None => art::coin(sp, s),
            }
        }

        // ── particles ──
        for p in &self.particles {
            let sp = self.w2s(p.pos) - vec2(0.0, p.z * s);
            let a = 1.0 - p.life / p.max;
            let size = if p.grav < 0.0 && p.color.r < 0.9 { p.size * (1.0 + p.life) } else { p.size };
            draw_circle(sp.x, sp.y, size * s, art::alpha(p.color, a));
        }
        // ── rings ──
        for r in &self.rings {
            let sp = self.w2s(r.pos);
            let k = r.t / 0.9;
            let rad = (40.0 + 200.0 * k) * s;
            draw_ellipse_lines(sp.x, sp.y, rad, rad * 0.55, 0.0, 6.0 * s * (1.0 - k), art::alpha(r.color, 1.0 - k));
        }
        // ── floating texts ──
        for ft in &self.texts {
            let sp = self.w2s(ft.pos) - vec2(0.0, ft.life * 50.0 * s);
            let a = (1.0 - ft.life / 1.3).clamp(0.0, 1.0);
            let pop = 1.0 + (1.0 - (ft.life * 6.0).min(1.0)) * 0.5;
            self.text(&ft.text, sp.x, sp.y, 18.0 * s.max(0.8) * pop, art::alpha(ft.color, a), 0.5, true);
        }
        // ── stack counter ──
        if let Some((p, txt, col)) = stack_label {
            let bounce = if txt == "MAX" { (t * 8.0).sin().abs() * 4.0 } else { 0.0 };
            self.text(&txt, p.x, p.y - bounce, 17.0 * s.max(0.85), col, 0.5, true);
        }
    }

    // ───────────── screen-space overlays ─────────────
    pub fn draw_weather(&self, g: &Game) {
        let bl = g.blizzard.active > 0.0;
        let n = if bl { self.flakes.len() } else { 90 };
        for f in self.flakes.iter().take(n) {
            let x = f.p.x * self.sw;
            let y = f.p.y * self.sh;
            let r = f.r * self.u * if bl { 1.2 } else { 1.0 };
            if bl {
                draw_line(x, y, x - 8.0 * r, y - 2.0 * r, r * 0.8, Color::new(1.0, 1.0, 1.0, 0.75));
            } else {
                draw_circle(x, y, r, Color::new(1.0, 1.0, 1.0, 0.8));
            }
        }
        if bl {
            draw_rectangle(0.0, 0.0, self.sw, self.sh, Color::new(0.92, 0.96, 1.0, 0.22));
        }
        // vignette
        let cold = g.cold;
        let vc = if cold { Color::new(0.55, 0.80, 1.0, 0.75 + 0.15 * (self.t * 3.0).sin()) } else { Color::new(0.10, 0.15, 0.30, 0.35) };
        draw_texture_ex(&self.vignette, -self.sw * 0.1, -self.sh * 0.1, vc, DrawTextureParams { dest_size: Some(vec2(self.sw * 1.2, self.sh * 1.2)), ..Default::default() });
    }

    pub fn draw_hud(&mut self, g: &Game, show_objective: bool) {
        let u = self.u;
        let t = self.t;
        let pad = 10.0 * u;
        let top = pad + safe_top();
        // coins pill
        let coins = fmt_num(g.coins);
        let cw = self.text_width(&coins, 22.0 * u);
        pill(pad, top, cw + 52.0 * u, 36.0 * u);
        art::coin_icon(vec2(pad + 19.0 * u, top + 18.0 * u), 11.0 * u);
        self.text(&coins, pad + 36.0 * u, top + 18.0 * u, 22.0 * u, WHITE, 0.0, true);

        // hearth panel (top centre / right)
        let pw = 170.0 * u;
        let px = (self.sw - pw - pad - 46.0 * u).max(pad + cw + 64.0 * u);
        pill(px, top, pw, 36.0 * u);
        art::flame_icon(vec2(px + 18.0 * u, top + 18.0 * u), 13.0 * u, t, g.hearth.fuel > 0.0);
        self.text(&format!("Lv {}", g.hearth.level), px + 34.0 * u, top + 12.0 * u, 13.0 * u, WHITE, 0.0, true);
        // xp bar
        let bx = px + 76.0 * u;
        let bw = pw - 86.0 * u;
        let frac = match g.xp_need() {
            Some(n) => g.hearth.xp as f32 / n as f32,
            None => 1.0,
        };
        bar(bx, top + 7.0 * u, bw, 9.0 * u, frac, Color::new(1.0, 0.75, 0.25, 1.0));
        // fuel bar
        let ff = g.hearth.fuel / fuel_cap(g.hearth.level);
        let fcol = if ff < 0.2 { Color::new(0.95, 0.3, 0.25, 1.0) } else { Color::new(1.0, 0.5, 0.15, 1.0) };
        self.text("fuel", px + 34.0 * u, top + 26.0 * u, 11.0 * u, Color::new(0.85, 0.9, 1.0, 1.0), 0.0, false);
        bar(bx, top + 21.0 * u, bw, 9.0 * u, ff, fcol);
        if g.blizzard.active > 0.0 {
            self.text("BLIZZARD x3", px + pw / 2.0, top + 46.0 * u, 13.0 * u, Color::new(0.75, 0.9, 1.0, 1.0), 0.5, true);
        }

        // objective
        if show_objective {
            if let Some((txt, target)) = g.objective() {
                let y = top + 64.0 * u;
                let tw = self.text_width(&txt, 16.0 * u);
                let w = tw + 30.0 * u;
                let x = self.sw / 2.0 - w / 2.0;
                draw_rectangle(x, y - 15.0 * u, w, 30.0 * u, Color::new(0.08, 0.12, 0.25, 0.72));
                let warn = g.cold;
                let col = if warn { Color::new(1.0, 0.75, 0.6, 1.0) } else { WHITE };
                self.text(&txt, self.sw / 2.0, y, 16.0 * u, col, 0.5, false);
                self.arrow_to(target, warn);
            }
        }

        // toasts
        if let Some(to) = self.toasts.front() {
            let k = (to.t * 5.0).min(1.0);
            let pop = 1.0 + (1.0 - k) * 0.6 + ((to.t * 5.0).min(std::f32::consts::PI)).sin() * 0.06;
            let y = self.sh * 0.30;
            let a = if to.t > 2.2 { (1.0 - (to.t - 2.2) / 0.4).max(0.0) } else { 1.0 };
            let mut size = 30.0 * u;
            let natural = self.text_width(&to.title, size);
            let maxw = self.sw - 50.0 * u;
            if natural * 1.06 > maxw {
                size *= maxw / (natural * 1.06);
            }
            let tw = self.text_width(&to.title, size) * pop;
            let w = (tw + 60.0 * u).max(self.text_width(&to.sub, 15.0 * u) + 40.0 * u).min(self.sw - 16.0 * u);
            draw_rectangle(self.sw / 2.0 - w / 2.0, y - 30.0 * u, w, 78.0 * u, Color::new(0.08, 0.12, 0.25, 0.75 * a));
            draw_rectangle(self.sw / 2.0 - w / 2.0, y - 30.0 * u, w, 4.0 * u, Color::new(1.0, 0.75, 0.25, a));
            self.text(&to.title, self.sw / 2.0, y, size * pop, Color::new(1.0, 0.88, 0.35, a), 0.5, true);
            self.text(&to.sub, self.sw / 2.0, y + 30.0 * u, 15.0 * u, Color::new(1.0, 1.0, 1.0, a), 0.5, false);
        }
    }

    fn arrow_to(&self, target: Vec2, warn: bool) {
        let sp = self.w2s(target);
        let u = self.u;
        let col = if warn { Color::new(1.0, 0.45, 0.3, 1.0) } else { Color::new(1.0, 0.85, 0.2, 1.0) };
        let m = 40.0 * u;
        if sp.x > m && sp.x < self.sw - m && sp.y > m * 3.0 && sp.y < self.sh - m {
            let bob = (self.t * 6.0).sin().abs() * 10.0 * u;
            let tip = sp + vec2(0.0, -70.0 * self.zoom - bob);
            let w = 14.0 * u;
            draw_triangle(tip + vec2(-w - 2.0, -w * 1.4 - 2.0), tip + vec2(w + 2.0, -w * 1.4 - 2.0), tip + vec2(0.0, 3.0), art::INK);
            draw_triangle(tip + vec2(-w, -w * 1.4), tip + vec2(w, -w * 1.4), tip, col);
            draw_rectangle(tip.x - w * 0.4, tip.y - w * 2.6, w * 0.8, w * 1.3, col);
        } else {
            // edge arrow
            let c = vec2(self.sw / 2.0, self.sh * 0.56);
            let d = (sp - c).normalize_or_zero();
            let hx = self.sw / 2.0 - m;
            let hy = self.sh * 0.42 - m;
            let k = (hx / d.x.abs().max(0.001)).min(hy / d.y.abs().max(0.001));
            let p = c + d * k;
            let perp = vec2(-d.y, d.x);
            let s = 16.0 * u;
            let pulse = 1.0 + (self.t * 6.0).sin() * 0.12;
            draw_circle(p.x, p.y, s * 1.5 * pulse, art::alpha(art::INK, 0.5));
            draw_triangle(p + d * s * 1.2, p - d * s * 0.6 + perp * s * 0.9, p - d * s * 0.6 - perp * s * 0.9, col);
        }
    }

    pub fn draw_joystick(&self, origin: Vec2, cur: Vec2) {
        let r = 58.0 * self.u;
        draw_circle(origin.x, origin.y, r, Color::new(1.0, 1.0, 1.0, 0.16));
        draw_circle_lines(origin.x, origin.y, r, 3.0 * self.u, Color::new(1.0, 1.0, 1.0, 0.45));
        let d = cur - origin;
        let k = if d.length() > r { d.normalize() * r } else { d };
        draw_circle(origin.x + k.x, origin.y + k.y, r * 0.45, Color::new(1.0, 1.0, 1.0, 0.6));
    }
}

fn darken_c(c: Color, k: f32) -> Color {
    Color::new(c.r * k, c.g * k, c.b * k, c.a)
}

pub fn safe_top() -> f32 {
    0.0
}

pub fn pill(x: f32, y: f32, w: f32, h: f32) {
    let r = h / 2.0;
    let c = Color::new(0.11, 0.15, 0.30, 1.0);
    draw_rectangle(x + r, y, w - 2.0 * r, h, c);
    draw_circle(x + r, y + r, r, c);
    draw_circle(x + w - r, y + r, r, c);
}

pub fn bar(x: f32, y: f32, w: f32, h: f32, frac: f32, col: Color) {
    draw_rectangle(x, y, w, h, Color::new(0.0, 0.0, 0.0, 0.45));
    draw_rectangle(x + 1.0, y + 1.0, (w - 2.0) * frac.clamp(0.0, 1.0), h - 2.0, col);
    draw_rectangle(x + 1.0, y + 1.0, (w - 2.0) * frac.clamp(0.0, 1.0), (h - 2.0) * 0.4, Color::new(1.0, 1.0, 1.0, 0.25));
}

pub fn worker_look(k: WKind) -> (Look, Tool) {
    match k {
        WKind::Lumber => (Look { coat: Color::new(0.20, 0.50, 0.30, 1.0), trim: Color::new(0.95, 0.92, 0.85, 1.0), hat: Color::new(0.85, 0.20, 0.20, 1.0), skin: Color::new(0.95, 0.76, 0.60, 1.0) }, Tool::Axe),
        WKind::Hunter => (Look { coat: Color::new(0.52, 0.36, 0.20, 1.0), trim: Color::new(0.90, 0.85, 0.75, 1.0), hat: Color::new(0.35, 0.25, 0.15, 1.0), skin: Color::new(0.78, 0.56, 0.40, 1.0) }, Tool::Bow),
        WKind::Runner => (Look { coat: Color::new(0.20, 0.45, 0.85, 1.0), trim: Color::new(0.95, 0.95, 1.0, 1.0), hat: Color::new(1.0, 1.0, 1.0, 1.0), skin: Color::new(1.0, 0.84, 0.70, 1.0) }, Tool::None),
        WKind::Miner => (Look { coat: Color::new(0.85, 0.62, 0.15, 1.0), trim: Color::new(0.55, 0.55, 0.60, 1.0), hat: Color::new(0.60, 0.60, 0.65, 1.0), skin: Color::new(0.60, 0.42, 0.30, 1.0) }, Tool::Pick),
    }
}
