//! Frost Fort: a wave-defence mini-game inside Hearthpile.
//!
//! Inspired by the "build a fortress" variant of the survival ads: chop wood
//! to raise watchtowers that shoot polar bears automatically and barricades
//! across the lanes, hunt bears for meat and feed it to the Keep to level it
//! up (more health, a stronger axe and a soldier per level). Survive ten
//! waves. Rewards (stars and coins) are paid into the main camp.

use crate::sim::{FlyTo, Flyer, Fx, Item, Rng, Snd, stack_top_h};
use macroquad::color::Color;
use macroquad::math::{Vec2, vec2};

/// Half-size of the square arena.
pub const ARENA: f32 = 620.0;
pub const KEEP_R: f32 = 58.0;
pub const WAVES: u32 = 10;
pub const PLAYER_R: f32 = 14.0;
/// Lane directions from the keep: north, east, west, south.
pub const LANES: [Vec2; 4] = [vec2(0.0, -1.0), vec2(1.0, 0.0), vec2(-1.0, 0.0), vec2(0.0, 1.0)];
pub const LANE_NAMES: [&str; 4] = ["north", "east", "west", "south"];
pub const WALL_DIST: f32 = 255.0;
/// Stand within this distance of a build spot to pay wood into it.
pub const SPOT_R: f32 = 58.0;

pub const TOWER_COST: [u32; 3] = [15, 30, 55];
pub const TOWER_RANGE: [f32; 3] = [235.0, 265.0, 305.0];
pub const TOWER_DMG: [f32; 3] = [5.0, 9.0, 15.0];
pub const TOWER_CD: [f32; 3] = [0.85, 0.7, 0.55];
pub const WALL_COST: [u32; 3] = [10, 25, 45];
pub const WALL_HP: [f32; 3] = [220.0, 550.0, 1200.0];
pub const KEEP_COST: [u32; 3] = [12, 25, 45];
pub const KEEP_HP: [f32; 4] = [600.0, 900.0, 1300.0, 1800.0];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SpotKind {
    Tower,
    Wall(usize),
}

pub struct Spot {
    pub pos: Vec2,
    pub kind: SpotKind,
    /// 0 = not built.
    pub level: u8,
    /// Wood paid towards the next level.
    pub paid: u32,
    pub hp: f32,
    pub cd: f32,
    pub aim: Vec2,
    pub recoil: f32,
}
impl Spot {
    pub fn cost(&self) -> Option<u32> {
        let lv = self.level as usize;
        match self.kind {
            SpotKind::Tower => TOWER_COST.get(lv).copied(),
            SpotKind::Wall(_) => WALL_COST.get(lv).copied(),
        }
    }
    pub fn max_hp(&self) -> f32 {
        match self.kind {
            SpotKind::Wall(_) if self.level > 0 => WALL_HP[self.level as usize - 1],
            _ => 0.0,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BearKind {
    Normal,
    Big,
    Giant,
}
impl BearKind {
    pub fn radius(self) -> f32 {
        match self {
            BearKind::Normal => 18.0,
            BearKind::Big => 28.0,
            BearKind::Giant => 62.0,
        }
    }
    pub fn speed(self) -> f32 {
        match self {
            BearKind::Normal => 50.0,
            BearKind::Big => 38.0,
            BearKind::Giant => 30.0,
        }
    }
    pub fn dmg(self) -> f32 {
        match self {
            BearKind::Normal => 4.0,
            BearKind::Big => 10.0,
            BearKind::Giant => 30.0,
        }
    }
    pub fn meat(self) -> u32 {
        match self {
            BearKind::Normal => 2,
            BearKind::Big => 6,
            BearKind::Giant => 30,
        }
    }
    pub fn spill(self) -> usize {
        match self {
            BearKind::Normal => 2,
            BearKind::Big => 4,
            BearKind::Giant => 10,
        }
    }
}

pub struct Bear {
    pub kind: BearKind,
    pub pos: Vec2,
    pub hp: f32,
    pub max: f32,
    pub lane: usize,
    pub alive: bool,
    pub atk_cd: f32,
    pub swipe: f32,
    pub walk_t: f32,
    pub face: f32,
    pub flash: f32,
    pub moving: bool,
}

pub struct Soldier {
    pub pos: Vec2,
    pub cd: f32,
    pub swing: f32,
    pub walk_t: f32,
    pub face: f32,
    pub moving: bool,
    pub home: f32,
}

pub struct Tree {
    pub pos: Vec2,
    pub hp: i32,
    pub regrow: f32,
    pub shake: f32,
}

pub struct Pickup {
    pub pos: Vec2,
    pub z: f32,
    pub vz: f32,
    pub vel: Vec2,
    pub item: Item,
    pub delay: f32,
}

pub struct Arrow {
    pub from: Vec2,
    pub to: usize,
    pub t: f32,
    pub dur: f32,
    pub dmg: f32,
    pub last: Vec2,
}

pub struct FPlayer {
    pub pos: Vec2,
    pub vel: Vec2,
    pub face: f32,
    pub stack: Vec<Item>,
    pub swing: f32,
    pub swing_anim: f32,
    pub swing_dir: Vec2,
    pub walk_t: f32,
    pub lean: f32,
    pub lean_v: f32,
    pub xfer: f32,
    pub hurt: f32,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FortState {
    Playing,
    Won,
    Lost,
}

pub struct Fort {
    pub rng: Rng,
    pub time: f32,
    pub player: FPlayer,
    pub cap: usize,
    pub speed: f32,
    pub axe_bonus: f32,
    pub keep_hp: f32,
    pub keep_level: u8,
    pub keep_paid: u32,
    pub spots: Vec<Spot>,
    pub bears: Vec<Bear>,
    pub soldiers: Vec<Soldier>,
    pub trees: Vec<Tree>,
    pub pickups: Vec<Pickup>,
    pub arrows: Vec<Arrow>,
    pub flyers: Vec<Flyer>,
    /// Current wave (1-based once started; 0 before the first).
    pub wave: u32,
    /// Countdown to the next wave while on a break.
    pub break_t: f32,
    pub to_spawn: Vec<(BearKind, usize)>,
    pub spawn_t: f32,
    pub state: FortState,
    pub kills: u32,
    pub sounds: Vec<Snd>,
    pub fx: Vec<Fx>,
    pub keep_flash: f32,
}

impl Fort {
    /// `cap`, `speed` and `axe_lv` come from the main camp's upgrades.
    pub fn new(seed: u64, cap: usize, speed: f32, axe_lv: usize) -> Fort {
        let mut rng = Rng(seed.max(1) ^ 0xF0F7_F0F7);
        let mut spots = Vec::new();
        let r = 150.0;
        // inner ring on the diagonals, outer towers flanking each lane
        for (x, y) in [(-r, -r), (r, -r), (-r, r), (r, r), (110.0, -380.0), (380.0, 110.0), (-110.0, 380.0), (-380.0, -110.0)] {
            spots.push(Spot { pos: vec2(x, y), kind: SpotKind::Tower, level: 0, paid: 0, hp: 0.0, cd: 0.0, aim: vec2(0.0, -1.0), recoil: 0.0 });
        }
        for (l, d) in LANES.iter().enumerate() {
            spots.push(Spot { pos: *d * WALL_DIST, kind: SpotKind::Wall(l), level: 0, paid: 0, hp: 0.0, cd: 0.0, aim: *d, recoil: 0.0 });
        }
        let mut trees = Vec::new();
        for (cx, cy) in [(-470.0, -470.0), (470.0, -470.0), (-470.0, 470.0), (470.0, 470.0)] {
            let mut placed = 0;
            let mut tries = 0;
            while placed < 7 && tries < 200 {
                tries += 1;
                let p = vec2(cx + rng.range(-110.0, 110.0), cy + rng.range(-110.0, 110.0));
                if p.x.abs() > ARENA - 30.0 || p.y.abs() > ARENA - 30.0 {
                    continue;
                }
                if trees.iter().any(|t: &Tree| t.pos.distance(p) < 55.0) || spots.iter().any(|s| s.pos.distance(p) < 70.0) {
                    continue;
                }
                trees.push(Tree { pos: p, hp: 3, regrow: 0.0, shake: 0.0 });
                placed += 1;
            }
        }
        Fort {
            rng,
            time: 0.0,
            player: FPlayer {
                pos: vec2(0.0, 110.0),
                vel: Vec2::ZERO,
                face: 1.0,
                stack: Vec::new(),
                swing: 0.0,
                swing_anim: 0.0,
                swing_dir: vec2(1.0, 0.0),
                walk_t: 0.0,
                lean: 0.0,
                lean_v: 0.0,
                xfer: 0.0,
                hurt: 0.0,
            },
            cap: cap.clamp(20, 80),
            speed,
            axe_bonus: axe_lv as f32 * 2.0,
            keep_hp: KEEP_HP[0],
            keep_level: 1,
            keep_paid: 0,
            spots,
            bears: Vec::new(),
            soldiers: Vec::new(),
            trees,
            pickups: Vec::new(),
            arrows: Vec::new(),
            flyers: Vec::new(),
            wave: 0,
            break_t: 30.0,
            to_spawn: Vec::new(),
            spawn_t: 0.0,
            state: FortState::Playing,
            kills: 0,
            sounds: Vec::new(),
            fx: vec![Fx::Toast("FROST FORT".into(), "Chop wood, build towers, hold the keep for 10 waves!".into())],
            keep_flash: 0.0,
        }
    }

    pub fn keep_max(&self) -> f32 {
        KEEP_HP[self.keep_level as usize - 1]
    }
    pub fn axe_dmg(&self) -> f32 {
        3.0 + 2.0 * (self.keep_level as f32 - 1.0) + self.axe_bonus
    }
    pub fn count(&self, it: Item) -> usize {
        self.player.stack.iter().filter(|i| **i == it).count()
    }
    pub fn inbound(&self) -> usize {
        self.flyers.iter().filter(|f| f.to == FlyTo::Player && f.item.is_some()).count()
    }
    /// Waves fully survived so far.
    pub fn cleared(&self) -> u32 {
        match self.state {
            FortState::Won => WAVES,
            _ => self.wave.saturating_sub(if self.wave_active() { 1 } else { 0 }),
        }
    }
    pub fn wave_active(&self) -> bool {
        self.wave > 0 && (self.bears.iter().any(|b| b.alive) || !self.to_spawn.is_empty())
    }
    /// Stars earned for this run (first-win bonus is added by the camp).
    pub fn reward_stars(&self) -> u64 {
        self.cleared() as u64 * 2 + if self.state == FortState::Won { 10 } else { 0 }
    }
    fn snd(&mut self, s: Snd) {
        if self.sounds.len() < 64 {
            self.sounds.push(s);
        }
    }

    pub fn update(&mut self, dir: Vec2, dt: f32) {
        let dt = dt.min(0.05);
        if self.state != FortState::Playing {
            return;
        }
        self.time += dt;
        self.keep_flash = (self.keep_flash - dt * 3.0).max(0.0);
        self.update_player(dir, dt);
        self.update_pickups(dt);
        self.update_building(dt);
        self.update_waves(dt);
        self.update_bears(dt);
        self.update_towers(dt);
        self.update_soldiers(dt);
        for t in &mut self.trees {
            t.shake = (t.shake - dt * 4.0).max(0.0);
            if t.hp <= 0 {
                t.regrow -= dt;
                if t.regrow <= 0.0 {
                    t.hp = 3;
                }
            }
        }
        for f in &mut self.flyers {
            f.t += dt / f.dur;
        }
        self.flyers.retain(|f| f.t < 1.0);
        if self.keep_hp <= 0.0 {
            self.state = FortState::Lost;
            self.fx.push(Fx::Toast("THE KEEP HAS FALLEN".into(), format!("You held {} waves", self.cleared())));
            self.fx.push(Fx::Shake(1.0));
            self.snd(Snd::Roar);
        }
    }

    fn update_player(&mut self, dir: Vec2, dt: f32) {
        let dir = if dir.length() > 1.0 { dir.normalize() } else { dir };
        let prev = self.player.vel;
        let rate = if dir.length() < 0.05 { 34.0 } else { 26.0 };
        self.player.vel = prev + (dir * self.speed - prev) * (1.0 - (-rate * dt).exp());
        let ax = (self.player.vel.x - prev.x) / dt.max(1e-4);
        let p = &mut self.player;
        p.lean_v += (-p.lean * 40.0 - p.lean_v * 7.0 - ax * 0.0009) * dt;
        p.lean = (p.lean + p.lean_v * dt).clamp(-0.6, 0.6);
        if p.vel.length() > 5.0 {
            p.walk_t += dt * (6.0 + p.vel.length() / 25.0);
            if p.vel.x.abs() > 4.0 {
                p.face = p.vel.x.signum();
            }
        }
        let mut np = p.pos + p.vel * dt;
        np.x = np.x.clamp(-ARENA + 20.0, ARENA - 20.0);
        np.y = np.y.clamp(-ARENA + 20.0, ARENA - 20.0);
        // keep, trees and towers are solid
        let mut solids: Vec<(Vec2, f32)> = vec![(Vec2::ZERO, KEEP_R)];
        for t in &self.trees {
            if t.hp > 0 {
                solids.push((t.pos, 12.0));
            }
        }
        for s in &self.spots {
            if s.level > 0 && s.kind == SpotKind::Tower {
                solids.push((s.pos, 22.0));
            }
        }
        for (c, r) in solids {
            let d = np - c;
            let len = d.length();
            let min = r + PLAYER_R;
            if len < min && len > 0.001 {
                np = c + d / len * min;
            }
        }
        self.player.pos = np;
        self.player.hurt = (self.player.hurt - dt).max(0.0);
        self.player.swing -= dt;
        self.player.swing_anim = (self.player.swing_anim - dt * 4.0).max(0.0);
        if self.player.swing <= 0.0 {
            let pos = self.player.pos;
            let full = self.player.stack.len() + self.inbound() >= self.cap;
            let mut target: Option<(bool, usize, f32)> = None;
            for (i, b) in self.bears.iter().enumerate() {
                if b.alive {
                    let d = b.pos.distance(pos) - b.kind.radius();
                    if d < 36.0 && target.is_none_or(|t| d < t.2) {
                        target = Some((true, i, d));
                    }
                }
            }
            if target.is_none() && !full {
                for (i, t) in self.trees.iter().enumerate() {
                    if t.hp > 0 {
                        let d = t.pos.distance(pos) - 14.0;
                        if d < 34.0 && target.is_none_or(|x| d < x.2) {
                            target = Some((false, i, d));
                        }
                    }
                }
            }
            if let Some((bear, i, _)) = target {
                self.player.swing = 0.36;
                self.player.swing_anim = 1.0;
                let tp = if bear { self.bears[i].pos } else { self.trees[i].pos };
                self.player.swing_dir = (tp - pos).normalize_or_zero();
                if (tp.x - pos.x).abs() > 3.0 {
                    self.player.face = (tp.x - pos.x).signum();
                }
                if bear {
                    let dmg = self.axe_dmg();
                    self.hit_bear(i, dmg);
                } else {
                    let t = &mut self.trees[i];
                    t.hp -= 1;
                    t.shake = 1.0;
                    let tp = t.pos;
                    if t.hp <= 0 {
                        t.regrow = 12.0;
                    }
                    self.spawn_pickup(tp, Item::Log, 0.12);
                    self.snd(Snd::Chop);
                    self.fx.push(Fx::Puff(tp + vec2(0.0, -10.0), Color::new(0.55, 0.4, 0.25, 1.0), 4));
                }
            }
        }
    }

    fn spawn_pickup(&mut self, pos: Vec2, item: Item, delay: f32) {
        if self.pickups.len() > 400 {
            return;
        }
        let d = self.rng.dir();
        let sp = self.rng.range(30.0, 100.0);
        let vz = self.rng.range(140.0, 240.0);
        self.pickups.push(Pickup { pos, z: 10.0, vz, vel: d * sp, item, delay });
    }

    pub fn hit_bear(&mut self, i: usize, dmg: f32) {
        let b = &mut self.bears[i];
        if !b.alive {
            return;
        }
        b.hp -= dmg;
        b.flash = 1.0;
        let pos = b.pos;
        let kind = b.kind;
        if b.hp <= 0.0 {
            b.alive = false;
            self.kills += 1;
            self.snd(Snd::Kill);
            self.fx.push(Fx::Puff(pos, Color::new(0.92, 0.96, 1.0, 1.0), 14));
            if kind == BearKind::Giant {
                self.fx.push(Fx::Shake(0.8));
                self.fx.push(Fx::Toast("THE GIANT FALLS!".into(), "Finish off the last bears!".into()));
            }
            for _ in 0..kind.meat() {
                self.spawn_pickup(pos, Item::Raw, 0.3);
            }
        } else {
            self.snd(Snd::Hit);
        }
    }

    fn update_pickups(&mut self, dt: f32) {
        let ppos = self.player.pos;
        let mut inbound = self.inbound();
        let mut i = 0;
        while i < self.pickups.len() {
            let pk = &mut self.pickups[i];
            pk.delay -= dt;
            if pk.z > 0.0 || pk.vz > 0.0 {
                pk.vz -= 700.0 * dt;
                pk.z += pk.vz * dt;
                pk.pos += pk.vel * dt;
                if pk.z <= 0.0 {
                    pk.z = 0.0;
                    pk.vz = if pk.vz < -80.0 { -pk.vz * 0.3 } else { 0.0 };
                    pk.vel *= 0.5;
                }
            }
            if pk.delay <= 0.0 && pk.pos.distance(ppos) < 75.0 && self.player.stack.len() + inbound < self.cap {
                let it = pk.item;
                let from = pk.pos;
                let fh = pk.z;
                self.pickups.swap_remove(i);
                self.player.stack.push(it);
                inbound += 1;
                self.flyers.push(Flyer { item: Some(it), from, from_h: fh, to: FlyTo::Player, t: 0.0, dur: 0.28 });
                let fill = self.player.stack.len() as f32 / self.cap as f32;
                self.snd(Snd::Pop(fill));
                continue;
            }
            i += 1;
        }
    }

    fn take(stack: &mut Vec<Item>, it: Item) -> bool {
        if let Some(idx) = stack.iter().rposition(|i| *i == it) {
            stack.remove(idx);
            true
        } else {
            false
        }
    }

    fn update_building(&mut self, dt: f32) {
        let ppos = self.player.pos;
        let n = self.player.stack.len();
        let rate = 12.0 + n as f32 * 1.2;
        self.player.xfer += dt * rate;
        let mut used = false;
        // wood into build spots (only while you stand on them, so walking past is safe)
        let lingering = self.player.vel.length() < 70.0;
        for si in 0..self.spots.len() {
            if !lingering {
                break;
            }
            let sp = self.spots[si].pos;
            if ppos.distance(sp) > SPOT_R {
                continue;
            }
            used = true;
            let Some(cost) = self.spots[si].cost() else { continue };
            while self.player.xfer >= 1.0 && Self::take(&mut self.player.stack, Item::Log) {
                self.player.xfer -= 1.0;
                self.spots[si].paid += 1;
                let h = stack_top_h(self.player.stack.len());
                self.flyers.push(Flyer { item: Some(Item::Log), from: ppos, from_h: h, to: FlyTo::At(sp, 0.0), t: 0.0, dur: 0.3 });
                self.snd(Snd::Pay);
                if self.spots[si].paid >= cost {
                    let s = &mut self.spots[si];
                    s.paid = 0;
                    s.level += 1;
                    let what = match s.kind {
                        SpotKind::Tower => "WATCHTOWER",
                        SpotKind::Wall(_) => "BARRICADE",
                    };
                    if let SpotKind::Wall(_) = s.kind {
                        s.hp = s.max_hp();
                    }
                    let lv = s.level;
                    self.snd(Snd::Unlock);
                    self.fx.push(Fx::Ring(sp, Color::new(1.0, 0.85, 0.3, 1.0)));
                    self.fx.push(Fx::Puff(sp, Color::new(0.75, 0.55, 0.35, 1.0), 16));
                    self.fx.push(Fx::Text(sp + vec2(0.0, -80.0), format!("{what} LV {lv}"), Color::new(1.0, 0.85, 0.3, 1.0)));
                    self.fx.push(Fx::Vibrate(80));
                    break;
                }
            }
        }
        // meat into the keep: repairs it, and levels it up
        if ppos.length() < KEEP_R + 55.0 {
            used = true;
            while self.player.xfer >= 1.0 && Self::take(&mut self.player.stack, Item::Raw) {
                self.player.xfer -= 1.0;
                let h = stack_top_h(self.player.stack.len());
                self.flyers.push(Flyer { item: Some(Item::Raw), from: ppos, from_h: h, to: FlyTo::At(Vec2::ZERO, 40.0), t: 0.0, dur: 0.3 });
                self.keep_hp = (self.keep_hp + 6.0).min(self.keep_max());
                self.snd(Snd::Drop);
                if (self.keep_level as usize) <= KEEP_COST.len() {
                    self.keep_paid += 1;
                    let cost = KEEP_COST[self.keep_level as usize - 1];
                    if self.keep_paid >= cost {
                        self.keep_paid = 0;
                        self.keep_level += 1;
                        let lv = self.keep_level;
                        self.keep_hp = (self.keep_hp + self.keep_max() * 0.35).min(self.keep_max());
                        let a = self.rng.range(0.0, std::f32::consts::TAU);
                        self.soldiers.push(Soldier { pos: vec2(0.0, 70.0), cd: 0.0, swing: 0.0, walk_t: 0.0, face: 1.0, moving: false, home: a });
                        self.snd(Snd::Level);
                        self.fx.push(Fx::Toast(format!("KEEP LEVEL {lv}"), "Stronger walls, sharper axe, and a new soldier!".into()));
                        self.fx.push(Fx::Ring(Vec2::ZERO, Color::new(1.0, 0.7, 0.2, 1.0)));
                    }
                }
            }
        }
        if !used {
            self.player.xfer = self.player.xfer.min(1.0);
        }
    }

    /// How many lanes are open on wave `w`.
    pub fn lanes_for(w: u32) -> usize {
        match w {
            0 | 1 => 1,
            2 => 2,
            3 => 3,
            _ => 4,
        }
    }

    fn wave_plan(w: u32) -> (Vec<(BearKind, usize)>, usize) {
        let lanes = Self::lanes_for(w);
        let n = 4 + 2 * w as usize;
        let big = if w >= 4 { w as usize / 2 } else { 0 };
        let mut v = Vec::new();
        for i in 0..n {
            let kind = if i % 4 == 3 && v.iter().filter(|(k, _)| *k == BearKind::Big).count() < big { BearKind::Big } else { BearKind::Normal };
            v.push((kind, i % lanes));
        }
        if w == WAVES {
            v.insert(n / 2, (BearKind::Giant, 0));
        }
        (v, lanes)
    }

    fn update_waves(&mut self, dt: f32) {
        if self.wave_active() {
            self.spawn_t -= dt;
            if self.spawn_t <= 0.0 {
                if let Some((kind, lane)) = self.to_spawn.first().copied() {
                    self.to_spawn.remove(0);
                    self.spawn_t = if kind == BearKind::Giant { 2.5 } else { 1.1 };
                    let w = self.wave as f32;
                    let hp = match kind {
                        BearKind::Normal => 15.0 + 6.0 * w,
                        BearKind::Big => 70.0 + 18.0 * w,
                        BearKind::Giant => 900.0,
                    };
                    let jitter = vec2(LANES[lane].y, LANES[lane].x) * self.rng.range(-50.0, 50.0);
                    let pos = LANES[lane] * (ARENA - 15.0) + jitter;
                    self.bears.push(Bear { kind, pos, hp, max: hp, lane, alive: true, atk_cd: 1.0, swipe: 0.0, walk_t: self.rng.range(0.0, 6.0), face: -LANES[lane].x.signum(), flash: 0.0, moving: true });
                    if kind == BearKind::Giant {
                        self.fx.push(Fx::Toast("GIANT POLAR BEAR!".into(), "It is coming down the north lane".into()));
                        self.snd(Snd::Roar);
                    }
                }
            }
            return;
        }
        if self.wave >= WAVES {
            self.state = FortState::Won;
            self.fx.push(Fx::Toast("FORT DEFENDED!".into(), "All ten waves beaten!".into()));
            self.snd(Snd::Thaw);
            return;
        }
        // on a break
        let before = self.break_t;
        self.break_t -= dt;
        if before > 5.0 && self.break_t <= 5.0 {
            self.fx.push(Fx::Text(self.player.pos + vec2(0.0, -90.0), format!("Wave {} in 5...", self.wave + 1), Color::new(1.0, 0.6, 0.4, 1.0)));
        }
        if self.break_t <= 0.0 {
            self.start_wave();
        }
    }

    pub fn start_wave(&mut self) {
        self.wave += 1;
        let (plan, lanes) = Self::wave_plan(self.wave);
        self.to_spawn = plan;
        self.spawn_t = 0.5;
        self.break_t = 14.0;
        self.bears.retain(|b| b.alive);
        let from = LANE_NAMES[..lanes].join(", ");
        self.fx.push(Fx::Toast(format!("WAVE {}", self.wave), format!("Bears from the {from}!")));
        self.snd(Snd::Blizzard);
    }

    fn update_bears(&mut self, dt: f32) {
        let ppos = self.player.pos;
        let mut spills: Vec<(usize, Vec2)> = Vec::new();
        for i in 0..self.bears.len() {
            let b = &mut self.bears[i];
            b.flash = (b.flash - dt * 5.0).max(0.0);
            b.swipe = (b.swipe - dt * 3.0).max(0.0);
            if !b.alive {
                continue;
            }
            b.atk_cd -= dt;
            let r = b.kind.radius();
            // pick a target: you (if close), the lane barricade, or the keep
            let wall = self.spots.iter().position(|s| s.kind == SpotKind::Wall(b.lane) && s.level > 0 && s.hp > 0.0);
            let outside = b.pos.length() > WALL_DIST - 8.0;
            let (goal, reach, target) = if ppos.distance(b.pos) < 130.0 + r {
                (ppos, r + PLAYER_R + 8.0, 0u8)
            } else if let (Some(wi), true) = (wall, outside) {
                (self.spots[wi].pos, r + 26.0, 1u8)
            } else {
                (Vec2::ZERO, KEEP_R + r - 4.0, 2u8)
            };
            let d = goal - b.pos;
            let dist = d.length();
            if dist > reach {
                b.pos += d / dist.max(0.001) * b.kind.speed() * dt;
                b.walk_t += dt * 6.0;
                b.moving = true;
                if d.x.abs() > 1.0 {
                    b.face = d.x.signum();
                }
            } else {
                b.moving = false;
                if b.atk_cd <= 0.0 {
                    b.atk_cd = if b.kind == BearKind::Giant { 1.6 } else { 1.1 };
                    b.swipe = 1.0;
                    let dmg = b.kind.dmg();
                    match target {
                        0 => spills.push((b.kind.spill(), b.pos)),
                        1 => {
                            if let Some(wi) = wall {
                                self.spots[wi].hp -= dmg;
                                if self.spots[wi].hp <= 0.0 {
                                    let s = &mut self.spots[wi];
                                    s.level = 0;
                                    s.paid = 0;
                                    s.hp = 0.0;
                                    let sp = s.pos;
                                    self.fx.push(Fx::Puff(sp, Color::new(0.6, 0.45, 0.3, 1.0), 20));
                                    self.fx.push(Fx::Shake(0.4));
                                    self.fx.push(Fx::Text(sp + vec2(0.0, -60.0), "Barricade smashed!".into(), Color::new(1.0, 0.45, 0.35, 1.0)));
                                    self.sounds.push(Snd::Spill);
                                } else {
                                    self.sounds.push(Snd::Chop);
                                }
                            }
                        }
                        _ => {
                            self.keep_hp -= dmg;
                            self.keep_flash = 1.0;
                            self.sounds.push(Snd::Hit);
                            self.fx.push(Fx::Shake(0.15));
                        }
                    }
                }
            }
        }
        for (k, from) in spills {
            for _ in 0..k {
                if let Some(it) = self.player.stack.pop() {
                    let d = (self.player.pos - from).normalize_or_zero() + self.rng.dir() * 0.6;
                    let h = stack_top_h(self.player.stack.len());
                    self.pickups.push(Pickup { pos: self.player.pos, z: h, vz: 120.0, vel: d * self.rng.range(80.0, 170.0), item: it, delay: 1.2 });
                }
            }
            self.player.hurt = 0.4;
            self.snd(Snd::Spill);
            self.fx.push(Fx::Shake(0.3));
        }
    }

    fn update_towers(&mut self, dt: f32) {
        for si in 0..self.spots.len() {
            let s = &mut self.spots[si];
            s.recoil = (s.recoil - dt * 4.0).max(0.0);
            if s.kind != SpotKind::Tower || s.level == 0 {
                continue;
            }
            s.cd -= dt;
            if s.cd > 0.0 {
                continue;
            }
            let lv = s.level as usize - 1;
            let range = TOWER_RANGE[lv];
            let sp = s.pos;
            // aim at the bear closest to the keep within range
            let target = self.bears.iter().enumerate().filter(|(_, b)| b.alive && b.pos.distance(sp) < range).min_by(|a, b| a.1.pos.length().total_cmp(&b.1.pos.length())).map(|(i, _)| i);
            if let Some(t) = target {
                let tp = self.bears[t].pos;
                let s = &mut self.spots[si];
                s.cd = TOWER_CD[lv];
                s.aim = (tp - sp).normalize_or_zero();
                s.recoil = 1.0;
                let from = sp + vec2(0.0, -70.0 - 8.0 * lv as f32);
                let dur = (from.distance(tp) / 650.0).max(0.12);
                self.arrows.push(Arrow { from, to: t, t: 0.0, dur, dmg: TOWER_DMG[lv], last: tp });
                if self.arrows.len() % 2 == 0 {
                    self.snd(Snd::Arrow);
                }
            }
        }
        let mut hits: Vec<(usize, f32)> = Vec::new();
        for a in &mut self.arrows {
            a.t += dt / a.dur;
            if let Some(b) = self.bears.get(a.to) {
                if b.alive {
                    a.last = b.pos;
                }
            }
            if a.t >= 1.0 {
                hits.push((a.to, a.dmg));
            }
        }
        self.arrows.retain(|a| a.t < 1.0);
        for (t, d) in hits {
            self.hit_bear(t, d);
        }
    }

    fn update_soldiers(&mut self, dt: f32) {
        for si in 0..self.soldiers.len() {
            let s = &mut self.soldiers[si];
            s.cd -= dt;
            s.swing = (s.swing - dt * 4.0).max(0.0);
            s.home += dt * 0.25;
            let post = vec2(s.home.cos(), s.home.sin()) * 110.0;
            let sp = s.pos;
            let target = self.bears.iter().enumerate().filter(|(_, b)| b.alive && b.pos.length() < 260.0).min_by(|a, b| a.1.pos.distance(sp).total_cmp(&b.1.pos.distance(sp))).map(|(i, b)| (i, b.pos, b.kind.radius()));
            let s = &mut self.soldiers[si];
            let (goal, reach) = match target {
                Some((_, p, r)) => (p, r + 18.0),
                None => (post, 6.0),
            };
            let d = goal - s.pos;
            let len = d.length();
            s.moving = len > reach;
            if s.moving {
                s.pos += d / len * (150.0 * dt).min(len - reach);
                s.walk_t += dt * 9.0;
                if d.x.abs() > 1.0 {
                    s.face = d.x.signum();
                }
            } else if let Some((i, _, _)) = target {
                if s.cd <= 0.0 {
                    s.cd = 0.8;
                    s.swing = 1.0;
                    self.hit_bear(i, 4.0 + self.wave as f32 * 0.5);
                }
            }
        }
    }

    /// Guidance for the objective banner.
    pub fn hint(&self) -> Option<(String, Vec2)> {
        if self.state != FortState::Playing {
            return None;
        }
        let wood = self.count(Item::Log) as u32;
        let meat = self.count(Item::Raw);
        if self.keep_hp < self.keep_max() * 0.35 && meat > 0 {
            return Some(("Feed meat to the keep to repair it!".into(), Vec2::ZERO));
        }
        let towers = self.spots.iter().filter(|s| s.kind == SpotKind::Tower && s.level > 0).count();
        let nearest = |want: &dyn Fn(&Spot) -> bool| self.spots.iter().filter(|s| want(s)).min_by(|a, b| a.pos.distance(self.player.pos).total_cmp(&b.pos.distance(self.player.pos))).map(|s| s.pos);
        if towers == 0 {
            if wood >= TOWER_COST[0] {
                return nearest(&|s| s.kind == SpotKind::Tower).map(|p| ("Build a watchtower on a pad".to_string(), p));
            }
            let tree = self.trees.iter().filter(|t| t.hp > 0).min_by(|a, b| a.pos.distance(self.player.pos).total_cmp(&b.pos.distance(self.player.pos)));
            return tree.map(|t| (format!("Chop wood ({wood}/{})", TOWER_COST[0]), t.pos));
        }
        if meat >= 6 {
            return Some(("Feed meat to the keep to level it up".into(), Vec2::ZERO));
        }
        if self.wave >= 1 && wood >= WALL_COST[0] {
            let lanes = Self::wave_plan(self.wave + 1).1;
            if let Some(p) = nearest(&|s| matches!(s.kind, SpotKind::Wall(l) if l < lanes) && s.level == 0) {
                return Some(("Barricade a lane".into(), p));
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A simple autopilot: chop, build towers and walls, feed the keep.
    fn autopilot(f: &Fort) -> Vec2 {
        let p = f.player.pos;
        let wood = f.count(Item::Log) as u32;
        let meat = f.count(Item::Raw);
        let go = |t: Vec2| if t.distance(p) > 8.0 { (t - p).normalize() } else { Vec2::ZERO };
        if meat >= 4 || (meat > 0 && f.keep_hp < f.keep_max() * 0.5) {
            return go(vec2(0.0, 80.0));
        }
        // inner towers first, then barricades on open lanes, then upgrades
        let lanes = Fort::wave_plan(f.wave.max(1) + 1).1;
        let priority = |i: usize, s: &Spot| -> i32 {
            let base = match s.kind {
                SpotKind::Tower if i < 4 => 0,
                SpotKind::Wall(l) if l < lanes => 1,
                SpotKind::Tower => 2,
                SpotKind::Wall(_) => 3,
            };
            base + s.level as i32 * 4
        };
        if let Some((_, s)) = f.spots.iter().enumerate().filter(|(_, s)| s.cost().is_some_and(|c| wood + s.paid >= c)).min_by_key(|(i, s)| priority(*i, s)) {
            return go(s.pos);
        }
        if let Some(pk) = f.pickups.iter().filter(|pk| pk.item == Item::Raw).min_by(|a, b| a.pos.distance(p).total_cmp(&b.pos.distance(p))) {
            if pk.pos.length() < 400.0 {
                return go(pk.pos);
            }
        }
        if f.player.stack.len() >= f.cap {
            return go(vec2(0.0, 80.0));
        }
        let t = f.trees.iter().filter(|t| t.hp > 0).min_by(|a, b| a.pos.distance(p).total_cmp(&b.pos.distance(p))).unwrap();
        go(t.pos)
    }

    #[test]
    fn builder_survives_and_idle_player_loses() {
        // an active builder should beat all ten waves
        let mut f = Fort::new(7, 60, 235.0, 1);
        let mut t = 0.0;
        while f.state == FortState::Playing && t < 900.0 {
            let d = autopilot(&f);
            f.update(d, 1.0 / 30.0);
            f.sounds.clear();
            f.fx.clear();
            t += 1.0 / 30.0;
        }
        let towers: Vec<u8> = f.spots.iter().map(|s| s.level).collect();
        println!("builder: {:?} after {:.0}s wave {} kills {} keep {:.0}/{:.0} lv {} spots {:?}", f.state, t, f.wave, f.kills, f.keep_hp, f.keep_max(), f.keep_level, towers);
        assert_eq!(f.state, FortState::Won);
        assert!(f.reward_stars() >= 30);

        // doing nothing loses
        let mut idle = Fort::new(7, 60, 235.0, 1);
        let mut t = 0.0;
        while idle.state == FortState::Playing && t < 900.0 {
            idle.update(Vec2::ZERO, 1.0 / 30.0);
            idle.sounds.clear();
            idle.fx.clear();
            t += 1.0 / 30.0;
        }
        println!("idle: {:?} after {:.0}s wave {}", idle.state, t, idle.wave);
        assert_eq!(idle.state, FortState::Lost);
        assert!(idle.cleared() < WAVES);
    }
}
