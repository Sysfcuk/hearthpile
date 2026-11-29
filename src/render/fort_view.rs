//! Frost Fort rendering. A child module of `render`, so it shares the
//! renderer's camera, particles, lighting pipeline, text and toasts.

use super::*;
use crate::fort::{self, BearKind, Fort, FortState, SpotKind};

impl Renderer {
    /// Per-frame cosmetic update for the fort.
    pub fn update_fort(&mut self, f: &Fort, dt: f32) {
        self.t += dt;
        self.sw = screen_width();
        self.sh = screen_height();
        self.u = (self.sw.min(self.sh) / 400.0).clamp(0.8, 2.2);
        self.fade = (self.fade - dt * 2.5).max(0.0);
        let n = f.player.stack.len();
        let rows = stack_rows(n) as f32;
        let base = self.sw.min(self.sh * 0.75) / 470.0;
        let target_zoom = base / (1.0 + (1.0 + rows / 25.0).log2() * 0.22);
        self.punch = (self.punch - dt * 0.25).max(0.0);
        self.zoom += (target_zoom * (1.0 + self.punch) - self.zoom) * (1.0 - (-2.5 * dt).exp());
        let lift = (stack_top_h(n) * 0.35).min(140.0);
        let target = f.player.pos + vec2(0.0, -lift) + f.player.vel * 0.18;
        self.cam += (target - self.cam) * (1.0 - (-7.5 * dt).exp());
        self.shake = (self.shake - dt * 1.8).max(0.0);
        self.shake_off = if self.shake > 0.0 { self.rng.dir() * self.shake * 10.0 * self.u } else { Vec2::ZERO };
        self.flash = (self.flash - dt * 1.5).max(0.0);
        self.player_screen = self.w2s(f.player.pos) - vec2(0.0, 40.0 * self.zoom);
        // a fixed dusk: torches and the keep fire glow
        self.night = 0.55;
        art::set_sun(0.45, 0.5, 0.8);
        if n > self.last_stack {
            self.stack_pop = 1.0;
        }
        self.last_stack = n;
        self.stack_pop = (self.stack_pop - dt * 8.0).max(0.0);
        // sparks from the keep's brazier
        self.spark_acc += dt * 14.0;
        while self.spark_acc >= 1.0 {
            self.spark_acc -= 1.0;
            let c = if self.rng.f() < 0.5 { art::FIRE_MID } else { art::FIRE_IN };
            let p = Particle {
                pos: vec2(self.rng.range(-6.0, 6.0), 0.0),
                z: 110.0,
                vel: vec2(self.rng.range(-15.0, 15.0), 0.0),
                vz: self.rng.range(50.0, 120.0),
                life: 0.0,
                max: self.rng.range(0.6, 1.2),
                color: c,
                size: self.rng.range(1.0, 2.0),
                grav: -10.0,
                kind: PKind::Spark,
            };
            self.spawn(p);
        }
        self.tick_fx(dt, false);
    }

    pub fn render_fort(&mut self, f: &Fort) {
        let dusk = art::mix(Color::new(1.02, 1.03, 1.05, 1.0), Color::new(0.34, 0.41, 0.72, 1.0), 0.55);
        let amb = art::mix(dusk, Color::new(1.0, 0.70, 0.60, 1.0), 0.2);
        let danger = if f.keep_hp < f.keep_max() * 0.3 { 0.85 } else { 1.08 };
        self.frame(amb, danger, 0.8, [1.0, 1.0, 1.0, 0.0], |r| r.draw_fort_world(f), |r| r.fort_lights(f));
    }

    fn fort_lights(&self, f: &Fort) {
        let s = self.zoom;
        let fl = 0.9 + 0.1 * (self.t * 9.0).sin();
        gfx::light(self.w2s(vec2(0.0, -40.0)), 300.0 * s * fl, Color::new(1.0, 0.55, 0.22, 0.30));
        gfx::light(self.w2s(f.player.pos + vec2(0.0, -20.0)), 170.0 * s, Color::new(1.0, 0.86, 0.65, 0.35));
        for sp in &f.spots {
            if sp.kind == SpotKind::Tower && sp.level > 0 {
                gfx::light(self.w2s(sp.pos + vec2(20.0, -60.0)), 130.0 * s, Color::new(1.0, 0.6, 0.25, 0.32));
            }
        }
        for so in &f.soldiers {
            gfx::light(self.w2s(so.pos), 80.0 * s, Color::new(1.0, 0.8, 0.5, 0.2));
        }
        for l in 0..4 {
            gfx::light(self.w2s(fort::LANES[l] * (fort::ARENA - 10.0)), 120.0 * s, Color::new(1.0, 0.3, 0.2, 0.25));
        }
        for p in &self.particles {
            if p.kind == PKind::Spark {
                gfx::light(self.w2s(p.pos) - vec2(0.0, p.z * s), 14.0 * s, Color::new(1.0, 0.7, 0.3, 0.3));
            }
        }
    }

    fn draw_fort_world(&mut self, f: &Fort) {
        let s = self.zoom;
        let t = self.t;
        let a = fort::ARENA;
        gfx::rect_v(0.0, 0.0, self.sw, self.sh, Color::new(0.45, 0.56, 0.76, 1.0), Color::new(0.36, 0.46, 0.68, 1.0));
        // snow floor (tiled)
        let tile: f32 = 310.0;
        let mut y = -a;
        while y < a {
            let mut x = -a;
            while x < a {
                let w = tile.min(a - x);
                let h = tile.min(a - y);
                let p = self.w2s(vec2(x, y));
                if self.on_screen(p, tile * s) {
                    draw_texture_ex(&self.snow_tex, p.x, p.y, WHITE, DrawTextureParams { dest_size: Some(vec2(w * s, h * s)), source: Some(Rect::new(0.0, 0.0, 256.0 * w / tile, 256.0 * h / tile)), ..Default::default() });
                }
                x += tile;
            }
            y += tile;
        }
        let tl = self.w2s(vec2(-a, -a));
        let br = self.w2s(vec2(a, a));
        gfx::rect_v(tl.x, br.y, br.x - tl.x, 30.0 * s, Color::new(0.62, 0.74, 0.90, 1.0), Color::new(0.36, 0.48, 0.70, 1.0));
        gfx::rect_v(tl.x, tl.y - 30.0 * s, br.x - tl.x, 30.0 * s, Color::new(0.36, 0.48, 0.70, 1.0), Color::new(0.55, 0.68, 0.86, 1.0));
        gfx::rect_h(tl.x - 30.0 * s, tl.y, 30.0 * s, br.y - tl.y, Color::new(0.36, 0.48, 0.70, 1.0), Color::new(0.55, 0.68, 0.86, 1.0));
        gfx::rect_h(br.x, tl.y, 30.0 * s, br.y - tl.y, Color::new(0.62, 0.74, 0.90, 1.0), Color::new(0.36, 0.48, 0.70, 1.0));
        // scattered rocks, bushes and grass (deterministic)
        let mut rr = crate::sim::Rng(9_241);
        for _ in 0..90 {
            let p = vec2(rr.range(-a + 30.0, a - 30.0), rr.range(-a + 30.0, a - 30.0));
            let kind = (rr.int(4) + 1) as u8;
            let seed = rr.f();
            if p.length() < 140.0 || f.spots.iter().any(|sp| sp.pos.distance(p) < 70.0) || fort::LANES.iter().any(|d| (p - *d * p.dot(*d)).length() < 50.0 && p.dot(*d) > 0.0) {
                continue;
            }
            let sp = self.w2s(p);
            if self.on_screen(sp, 40.0 * s) {
                art::decal(sp, s, kind.min(3), seed);
            }
        }
        // trodden lanes from the dens to the keep
        let active_lanes = if f.wave == 0 { 1 } else { fort::Fort::lanes_for(f.wave.max(1)) };
        for (l, d) in fort::LANES.iter().enumerate() {
            let k = if l < active_lanes { 0.55 } else { 0.22 };
            let mut r = 70.0;
            while r < a {
                let p = self.w2s(*d * r);
                if self.on_screen(p, 60.0 * s) {
                    gfx::soft(p, 44.0 * s, 24.0 * s, Color::new(0.48, 0.50, 0.62, k));
                    // paw prints
                    let side = vec2(d.y, d.x) * 10.0;
                    gfx::disc(self.w2s(*d * r + side), 3.0 * s, 2.0 * s, Color::new(0.35, 0.40, 0.55, k * 0.8));
                    gfx::disc(self.w2s(*d * (r + 20.0) - side), 3.0 * s, 2.0 * s, Color::new(0.35, 0.40, 0.55, k * 0.8));
                }
                r += 40.0;
            }
        }
        // keep courtyard
        let kc = self.w2s(Vec2::ZERO);
        gfx::soft(kc, 200.0 * s, 110.0 * s, Color::new(0.75, 0.70, 0.66, 0.35));
        // footprints-free pads for build spots
        for sp in &f.spots {
            let p = self.w2s(sp.pos);
            if !self.on_screen(p, 90.0 * s) {
                continue;
            }
            match sp.cost() {
                Some(cost) if sp.level == 0 => art::pad(p, s, 32.0, sp.paid as f32 / cost as f32, true, t),
                Some(cost) => {
                    let frac = sp.paid as f32 / cost as f32;
                    gfx::ell_ring(p, fort::SPOT_R * s, fort::SPOT_R * 0.55 * s, 3.0 * s, Color::new(1.0, 0.95, 0.75, 0.35 + 0.2 * (t * 3.0).sin().abs()));
                    if frac > 0.0 {
                        gfx::ell_ring(p, fort::SPOT_R * s * (0.4 + 0.6 * frac), fort::SPOT_R * 0.55 * s * (0.4 + 0.6 * frac), 4.0 * s, art::GOLD);
                    }
                }
                None => {}
            }
        }
        // y-sorted objects
        #[derive(Clone, Copy)]
        enum D {
            Tree(usize),
            Bear(usize),
            Soldier(usize),
            Player,
            Keep,
            Spot(usize),
            Pickup(usize),
            Den(usize),
        }
        let mut list: Vec<(f32, D)> = Vec::with_capacity(200);
        for (i, tr) in f.trees.iter().enumerate() {
            list.push((tr.pos.y, D::Tree(i)));
        }
        for (i, b) in f.bears.iter().enumerate() {
            if b.alive {
                list.push((b.pos.y, D::Bear(i)));
            }
        }
        for (i, so) in f.soldiers.iter().enumerate() {
            list.push((so.pos.y, D::Soldier(i)));
        }
        list.push((f.player.pos.y, D::Player));
        list.push((0.0, D::Keep));
        for (i, sp) in f.spots.iter().enumerate() {
            if sp.level > 0 {
                list.push((sp.pos.y, D::Spot(i)));
            }
        }
        for (i, pk) in f.pickups.iter().enumerate() {
            list.push((pk.pos.y, D::Pickup(i)));
        }
        for l in 0..4 {
            list.push(((fort::LANES[l] * (a - 10.0)).y - 30.0, D::Den(l)));
        }
        list.sort_by(|a, b| a.0.total_cmp(&b.0));
        self.stack_label = None;
        for (_, d) in list {
            match d {
                D::Tree(i) => {
                    let tr = &f.trees[i];
                    let p = self.w2s(tr.pos);
                    if !self.on_screen(p, 100.0 * s) {
                        continue;
                    }
                    if tr.hp > 0 {
                        art::pine(p, s, false, tr.shake, t, 0.0, tr.pos.x * 0.01);
                    } else {
                        art::stump(p, s, false);
                    }
                }
                D::Bear(i) => {
                    let b = &f.bears[i];
                    let p = self.w2s(b.pos);
                    if !self.on_screen(p, 160.0 * s) {
                        continue;
                    }
                    let k = match b.kind {
                        BearKind::Normal => 0.75,
                        BearKind::Big => 1.15,
                        BearKind::Giant => 2.3,
                    };
                    art::polar_bear(p, s, k, b.face, b.walk_t, b.moving, b.flash, b.swipe, t + i as f32);
                }
                D::Soldier(i) => {
                    let so = &f.soldiers[i];
                    let p = self.w2s(so.pos);
                    let look = Look { coat: Color::new(0.22, 0.35, 0.70, 1.0), trim: Color::new(0.85, 0.85, 0.9, 1.0), hat: Color::new(0.55, 0.58, 0.65, 1.0), skin: Color::new(0.95, 0.78, 0.62, 1.0), scarf: Color::new(0.85, 0.2, 0.2, 1.0) };
                    let pose = Pose { walk_t: so.walk_t, moving: so.moving, face: so.face, frozen: 0.0, shiver: 0.0, carrying: false, swing: so.swing, swing_dir: vec2(so.face, 0.0), tool: Tool::Axe, happy: 0.0, hurt: 0.0, t: t + i as f32, boots: 1, axe: 1 };
                    art::person(p, s, &look, &pose);
                }
                D::Player => {
                    let pl = &f.player;
                    let p = self.w2s(pl.pos);
                    let vis_n = pl.stack.len().saturating_sub(f.inbound());
                    let mut top = p + vec2(0.0, -50.0 * s);
                    if !pl.stack.is_empty() {
                        top = art::stack(p, s, &pl.stack, vis_n, pl.lean, pl.face, t, self.sh, self.stack_pop);
                    }
                    let pose = Pose { walk_t: pl.walk_t, moving: pl.vel.length() > 10.0, face: pl.face, frozen: 0.0, shiver: 0.0, carrying: !pl.stack.is_empty(), swing: pl.swing_anim, swing_dir: pl.swing_dir, tool: Tool::Axe, happy: 0.0, hurt: pl.hurt, t, boots: 1, axe: (f.keep_level - 1).min(3) };
                    art::person(p, s, &art::PLAYER_LOOK, &pose);
                    let nn = pl.stack.len();
                    if nn > 0 {
                        let (txt, col) = if nn >= f.cap { ("MAX".to_string(), Color::new(1.0, 0.35, 0.3, 1.0)) } else { (format!("{}/{}", nn, f.cap), WHITE) };
                        self.stack_label = Some((vec2(top.x, top.y.max(100.0 * self.u) - 22.0 * s), txt, col));
                    }
                }
                D::Keep => art::keep(kc, s, f.keep_level, f.keep_flash, t),
                D::Spot(i) => {
                    let sp = &f.spots[i];
                    let p = self.w2s(sp.pos);
                    match sp.kind {
                        SpotKind::Tower => art::watchtower(p, s, sp.level, sp.aim, sp.recoil, t + i as f32),
                        SpotKind::Wall(l) => art::barricade(p, s, sp.level, l == 0 || l == 3, sp.hp / sp.max_hp().max(1.0)),
                    }
                }
                D::Pickup(i) => {
                    let pk = &f.pickups[i];
                    let p = self.w2s(pk.pos);
                    gfx::soft(p, 9.0 * s, 3.5 * s, art::SHADOW);
                    art::item(pk.item, p - vec2(0.0, (pk.z + 4.0) * s), s, (i % 7) as f32 * 0.3);
                }
                D::Den(l) => art::bear_den(self.w2s(fort::LANES[l] * (a - 10.0)), s, t + l as f32),
            }
        }
        // arrows in flight
        for ar in &f.arrows {
            let k = ar.t.clamp(0.0, 1.0);
            let to = ar.last + vec2(0.0, -20.0);
            let pos = ar.from.lerp(to, k) - vec2(0.0, 60.0 * 4.0 * k * (1.0 - k));
            let next = ar.from.lerp(to, (k + 0.05).min(1.0)) - vec2(0.0, 60.0 * 4.0 * (k + 0.05) * (1.0 - k - 0.05));
            let dir = (next - pos).normalize_or_zero();
            let p0 = self.w2s(pos);
            let p1 = self.w2s(pos - dir * 18.0);
            gfx::line(p1, p0, 1.6 * s, art::BARK_LIGHT);
            gfx::tri(p0 + dir * 5.0 * s, p0 + vec2(-dir.y, dir.x) * 2.5 * s, p0 - vec2(-dir.y, dir.x) * 2.5 * s, Color::new(0.75, 0.78, 0.85, 1.0));
            gfx::line(p1, p1 + (vec2(-dir.y, dir.x) - dir) * 4.0 * s, 1.2 * s, WHITE);
        }
        // flyers
        for fl in &f.flyers {
            if fl.t < 0.0 {
                continue;
            }
            let (to, to_h) = match fl.to {
                FlyTo::Player => (f.player.pos, stack_top_h(f.player.stack.len())),
                FlyTo::At(p, h) => (p, h),
                FlyTo::Worker(_) => continue,
            };
            let k = fl.t * fl.t * (3.0 - 2.0 * fl.t);
            let pos = fl.from.lerp(to, k);
            let h = fl.from_h + (to_h - fl.from_h) * k + 70.0 * 4.0 * fl.t * (1.0 - fl.t);
            let sp = self.w2s(pos) - vec2(0.0, h * s);
            if let Some(it) = fl.item {
                art::item(it, sp, s, fl.t * 6.0);
            }
        }
        // particles + rings
        for p in &self.particles {
            let sp = self.w2s(p.pos) - vec2(0.0, p.z * s);
            let al = 1.0 - p.life / p.max;
            match p.kind {
                PKind::Dot => gfx::ball(sp, p.size * s, p.size * s, art::alpha(p.color, al.min(1.0))),
                PKind::Smoke => {
                    let grow = 1.0 + p.life * 1.5;
                    gfx::soft(sp, p.size * s * grow * 1.6, p.size * s * grow * 1.4, art::alpha(p.color, al));
                }
                PKind::Spark => {
                    gfx::disc(sp, p.size * s, p.size * s, art::alpha(p.color, al));
                    gfx::glow(sp, p.size * 4.0 * s, art::alpha(p.color, al * 0.6));
                }
            }
        }
        for r in &self.rings {
            let sp = self.w2s(r.pos);
            let k = r.t / 0.9;
            let rad = (40.0 + 220.0 * (1.0 - (1.0 - k).powi(3))) * s;
            gfx::ell_ring(sp, rad, rad * 0.55, 7.0 * s * (1.0 - k), art::alpha(r.color, 1.0 - k));
        }
    }

    /// Labels and health bars (drawn unlit, on top).
    pub fn draw_fort_overlay(&mut self, f: &Fort) {
        let s = self.zoom;
        let ts = s.max(0.78);
        for b in &f.bears {
            if !b.alive || b.hp >= b.max {
                continue;
            }
            let p = self.w2s(b.pos);
            let k = match b.kind {
                BearKind::Normal => 0.75,
                BearKind::Big => 1.15,
                BearKind::Giant => 2.3,
            };
            let w = 36.0 * k * s;
            bar(p.x - w / 2.0, p.y - 58.0 * k * s, w, 6.0 * s.max(0.8), b.hp / b.max, Color::new(0.95, 0.3, 0.3, 1.0));
        }
        // keep health + level
        let kp = self.w2s(vec2(0.0, -150.0));
        let w = 120.0 * ts;
        bar(kp.x - w / 2.0, kp.y, w, 10.0 * ts, f.keep_hp / f.keep_max(), Color::new(0.35, 0.85, 0.4, 1.0));
        self.text(&format!("KEEP LV {}", f.keep_level), kp.x, kp.y - 12.0 * ts, 13.0 * ts, art::GOLD_LIGHT, 0.5, true);
        if (f.keep_level as usize) <= fort::KEEP_COST.len() {
            let cost = fort::KEEP_COST[f.keep_level as usize - 1];
            let lp = self.w2s(vec2(0.0, 72.0));
            art::item(Item::Raw, vec2(lp.x - 34.0 * ts, lp.y), ts * 0.8, 0.0);
            self.text(&format!("{}/{} to level up", f.keep_paid, cost), lp.x + 8.0 * ts, lp.y, 11.0 * ts, WHITE, 0.5, true);
        }
        // build spot labels
        for sp in &f.spots {
            let p = self.w2s(sp.pos);
            if !self.on_screen(p, 60.0) {
                continue;
            }
            let name = match sp.kind {
                SpotKind::Tower => "Watchtower",
                SpotKind::Wall(_) => "Barricade",
            };
            if let SpotKind::Wall(_) = sp.kind {
                if sp.level > 0 {
                    let w = 60.0 * ts;
                    bar(p.x - w / 2.0, p.y - 52.0 * s, w, 6.0 * ts, sp.hp / sp.max_hp().max(1.0), Color::new(0.85, 0.65, 0.3, 1.0));
                }
            }
            let label_y = if sp.level > 0 { p.y + 26.0 * s } else { p.y - 40.0 * s };
            match sp.cost() {
                Some(cost) => {
                    let title = if sp.level == 0 { name.to_string() } else { format!("{name} LV {}", sp.level + 1) };
                    self.text(&title, p.x, label_y, 12.0 * ts, WHITE, 0.5, true);
                    let txt = format!("{}", cost - sp.paid.min(cost));
                    let tw = self.text_width(&txt, 14.0 * ts);
                    art::item(Item::Log, vec2(p.x - tw / 2.0 - 12.0 * ts, label_y + 18.0 * ts), ts * 0.7, 0.0);
                    self.text(&txt, p.x + 6.0 * ts, label_y + 18.0 * ts, 14.0 * ts, art::GOLD_LIGHT, 0.5, true);
                }
                None => {
                    self.text("MAX", p.x, label_y, 12.0 * ts, art::GOLD_LIGHT, 0.5, true);
                }
            }
        }
        for ft in &self.texts {
            let sp = self.w2s(ft.pos) - vec2(0.0, ft.life * 50.0 * s);
            let al = (1.0 - ft.life / 1.3).clamp(0.0, 1.0);
            let pop = 1.0 + (1.0 - (ft.life * 6.0).min(1.0)) * 0.5;
            self.text(&ft.text, sp.x, sp.y, 18.0 * ts * pop, art::alpha(ft.color, al), 0.5, true);
        }
        if let Some((p, txt, col)) = self.stack_label.clone() {
            self.text(&txt, p.x, p.y, 17.0 * ts, col, 0.5, true);
        }
        gfx::flush_glows();
    }

    pub fn draw_fort_weather(&self) {
        self.draw_snow(false, false);
    }

    pub fn draw_fort_hud(&mut self, f: &Fort) {
        let u = self.u;
        let pad = 10.0 * u;
        let top = pad;
        // wave pill
        let wave_txt = if f.wave == 0 { "GET READY".to_string() } else { format!("WAVE {}/{}", f.wave, fort::WAVES) };
        let ww = self.text_width(&wave_txt, 20.0 * u) + 30.0 * u;
        pill(pad, top, ww, 38.0 * u);
        self.text(&wave_txt, pad + 15.0 * u, top + 19.0 * u, 20.0 * u, Color::new(1.0, 0.85, 0.5, 1.0), 0.0, true);
        let status = if f.wave_active() {
            let left = f.bears.iter().filter(|b| b.alive).count() + f.to_spawn.len();
            format!("{left} bears left")
        } else if f.state == FortState::Playing {
            format!("Next wave in {}s", f.break_t.ceil() as u32)
        } else {
            String::new()
        };
        if !status.is_empty() {
            self.text(&status, pad + 8.0 * u, top + 54.0 * u, 13.0 * u, WHITE, 0.0, true);
        }
        // keep health (top right, leaving room for the pause button)
        let kw = 150.0 * u;
        let kx = self.sw - kw - pad - 56.0 * u;
        pill(kx, top, kw, 38.0 * u);
        self.text("KEEP", kx + 12.0 * u, top + 19.0 * u, 13.0 * u, Color::new(0.85, 0.9, 1.0, 1.0), 0.0, true);
        let frac = f.keep_hp / f.keep_max();
        let col = if frac < 0.3 { Color::new(0.95, 0.3 + 0.2 * (self.t * 8.0).sin().abs(), 0.25, 1.0) } else { Color::new(0.35, 0.85, 0.4, 1.0) };
        bar(kx + 52.0 * u, top + 13.0 * u, kw - 62.0 * u, 12.0 * u, frac, col);
        // carried resources
        let wood = f.count(Item::Log);
        let meat = f.count(Item::Raw);
        let ry = top + 46.0 * u;
        pill(kx + kw - 104.0 * u, ry, 104.0 * u, 28.0 * u);
        art::item(Item::Log, vec2(kx + kw - 88.0 * u, ry + 14.0 * u), u * 0.7, 0.0);
        self.text(&format!("{wood}"), kx + kw - 74.0 * u, ry + 14.0 * u, 14.0 * u, WHITE, 0.0, true);
        art::item(Item::Raw, vec2(kx + kw - 38.0 * u, ry + 14.0 * u), u * 0.7, 0.0);
        self.text(&format!("{meat}"), kx + kw - 24.0 * u, ry + 14.0 * u, 14.0 * u, WHITE, 0.0, true);
        // objective
        if let Some((txt, target)) = f.hint() {
            let y = top + 96.0 * u;
            let tw = self.text_width(&txt, 15.0 * u);
            let w = tw + 40.0 * u;
            let x = self.sw / 2.0 - w / 2.0;
            gfx::rrect(x, y - 15.0 * u, w, 30.0 * u, 15.0 * u, Color::new(0.16, 0.24, 0.48, 0.92), Color::new(0.07, 0.11, 0.26, 0.92));
            self.text(&txt, self.sw / 2.0, y, 15.0 * u, WHITE, 0.5, false);
            self.arrow_to(target, false);
        }
        self.draw_toasts();
    }
}
