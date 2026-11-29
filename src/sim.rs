//! Pure game logic for Hearthpile. No drawing, no audio, no platform calls,
//! so it can be driven headlessly by tests and by the attract-mode bot.

use macroquad::color::Color;
use macroquad::math::{Rect, Vec2, vec2};
use std::f32::consts::TAU;

// ───────────────────────────── items ─────────────────────────────

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Item {
    Log,
    Raw,
    Cooked,
    Coal,
    Fish,
    Crystal,
}

impl Item {
    pub const ALL: [Item; 6] = [Item::Log, Item::Raw, Item::Cooked, Item::Coal, Item::Fish, Item::Crystal];
    /// Goes on the grill (fish counts double).
    pub fn grillable(self) -> bool {
        matches!(self, Item::Raw | Item::Fish)
    }
    pub fn fuel(self) -> f32 {
        match self {
            Item::Log => 1.0,
            Item::Coal => 4.0,
            Item::Crystal => 12.0,
            _ => 0.0,
        }
    }
    pub fn code(self) -> char {
        match self {
            Item::Log => 'L',
            Item::Raw => 'R',
            Item::Cooked => 'C',
            Item::Coal => 'K',
            Item::Fish => 'F',
            Item::Crystal => 'Y',
        }
    }
    pub fn from_code(c: char) -> Option<Item> {
        Item::ALL.into_iter().find(|i| i.code() == c)
    }
}

/// Vertical size of one item in a carried stack (world units).
pub const ITEM_H: f32 = 7.0;
/// Height of a character's shoulders, where the stack starts.
pub const SHOULDER_H: f32 = 30.0;

pub fn stack_cols(n: usize) -> usize {
    match n {
        0..=40 => 1,
        41..=160 => 2,
        161..=600 => 3,
        601..=2600 => 4,
        _ => 6,
    }
}
pub fn stack_rows(n: usize) -> usize {
    let c = stack_cols(n);
    n.div_ceil(c)
}
pub fn stack_top_h(n: usize) -> f32 {
    SHOULDER_H + stack_rows(n) as f32 * ITEM_H
}

// ───────────────────────────── rng ─────────────────────────────

#[derive(Clone)]
pub struct Rng(pub u64);
impl Rng {
    pub fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }
    pub fn f(&mut self) -> f32 {
        (self.next() >> 40) as f32 / (1u64 << 24) as f32
    }
    pub fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.f()
    }
    pub fn int(&mut self, n: u32) -> u32 {
        if n == 0 { 0 } else { (self.next() % n as u64) as u32 }
    }
    pub fn in_rect(&mut self, r: Rect) -> Vec2 {
        vec2(self.range(r.x, r.x + r.w), self.range(r.y, r.y + r.h))
    }
    pub fn dir(&mut self) -> Vec2 {
        let a = self.range(0.0, TAU);
        vec2(a.cos(), a.sin())
    }
}

// ───────────────────────────── world layout ─────────────────────────────

pub struct ZoneDef {
    pub name: &'static str,
    pub r: (f32, f32, f32, f32),
    pub level: u8,
}

pub const ZONES: [ZoneDef; 9] = [
    ZoneDef { name: "Camp", r: (-800.0, -700.0, 800.0, 500.0), level: 1 },
    ZoneDef { name: "Wolf Woods", r: (-800.0, -1500.0, 800.0, -700.0), level: 2 },
    ZoneDef { name: "Coal Ridge", r: (800.0, -700.0, 1600.0, 500.0), level: 3 },
    ZoneDef { name: "Bear Valley", r: (-1600.0, -700.0, -800.0, 500.0), level: 4 },
    ZoneDef { name: "Elk Flats", r: (-800.0, 500.0, 800.0, 1300.0), level: 6 },
    ZoneDef { name: "Frostjaw's Den", r: (800.0, -1500.0, 1600.0, -700.0), level: 8 },
    ZoneDef { name: "Whispering Pines", r: (-1600.0, 500.0, -800.0, 1300.0), level: 9 },
    ZoneDef { name: "Crystal Caves", r: (800.0, 500.0, 1600.0, 1300.0), level: 11 },
    ZoneDef { name: "Frozen Peak", r: (-1600.0, -1500.0, -800.0, -700.0), level: 13 },
];
pub const NZ: usize = 9;
pub const WORLD: (f32, f32, f32, f32) = (-1600.0, -1500.0, 1600.0, 1300.0);

pub fn zone_rect(i: usize) -> Rect {
    let (x0, y0, x1, y1) = ZONES[i].r;
    Rect::new(x0, y0, x1 - x0, y1 - y0)
}

pub const HEARTH: Vec2 = vec2(0.0, 0.0);
pub const GRILL_POS: [Vec2; 4] = [vec2(-240.0, 20.0), vec2(-240.0, 125.0), vec2(-240.0, 230.0), vec2(-240.0, 335.0)];
pub const COUNTER: Vec2 = vec2(240.0, 30.0);
pub const COIN_PILE: Vec2 = vec2(240.0, 105.0);
pub const QUEUE0: Vec2 = vec2(320.0, 34.0);
pub const LUMBER_HUT: Vec2 = vec2(-540.0, 300.0);
pub const HUNTER_LODGE: Vec2 = vec2(-540.0, 420.0);
pub const RUNNER_SHACK: Vec2 = vec2(-130.0, 420.0);
pub const MINER_HUT: Vec2 = vec2(700.0, -170.0);
pub const FISHER_HUT: Vec2 = vec2(-540.0, 170.0);

pub fn tent_pos(i: usize) -> Vec2 {
    let col = i % 5;
    let row = i / 5;
    vec2(300.0 + col as f32 * 72.0 + (row % 2) as f32 * 30.0, 250.0 + row as f32 * 60.0)
}

/// Frozen lakes (centre x, y, radius x, y). Each has a fishing hole in the middle.
pub const LAKES: [(f32, f32, f32, f32); 4] = [(-330.0, 930.0, 230.0, 110.0), (360.0, 1080.0, 160.0, 80.0), (320.0, -1180.0, 190.0, 90.0), (-1250.0, 260.0, 150.0, 75.0)];
/// Is `p` on (or within `margin` of) a frozen lake?
pub fn on_lake(p: Vec2, margin: f32) -> bool {
    LAKES.iter().any(|&(x, y, rx, ry)| {
        let dx = (p.x - x) / (rx + margin);
        let dy = (p.y - y) / (ry + margin);
        dx * dx + dy * dy < 1.0
    })
}
pub fn hole_pos(i: usize) -> Vec2 {
    vec2(LAKES[i].0, LAKES[i].1)
}

// ───────────────────────────── heroes ─────────────────────────────

pub const H_COOK: usize = 0;
pub const H_TRADER: usize = 1;
pub const H_STOKER: usize = 2;
pub const H_WOODSMAN: usize = 3;
pub const H_TRACKER: usize = 4;
pub const H_QUARTER: usize = 5;
pub const HERO_MAX: u8 = 5;

pub struct HeroDef {
    pub name: &'static str,
    pub title: &'static str,
    /// Where they stand in camp.
    pub pos: Vec2,
    pub recruit: u64,
}

pub const HEROES: [HeroDef; 6] = [
    HeroDef { name: "Greta", title: "Camp Cook", pos: vec2(-305.0, 75.0), recruit: 12 },
    HeroDef { name: "Pip", title: "Trader", pos: vec2(290.0, -40.0), recruit: 15 },
    HeroDef { name: "Sven", title: "Stoker", pos: vec2(-80.0, -60.0), recruit: 15 },
    HeroDef { name: "Juno", title: "Woodsman", pos: vec2(-470.0, 235.0), recruit: 20 },
    HeroDef { name: "Nadia", title: "Tracker", pos: vec2(95.0, -215.0), recruit: 20 },
    HeroDef { name: "Bram", title: "Quartermaster", pos: vec2(205.0, 215.0), recruit: 25 },
];

/// Short description of a hero's bonus at a level.
pub fn hero_effect(i: usize, lv: u8) -> String {
    let l = lv.max(1) as u32;
    match i {
        H_COOK => format!("Grills cook {}% faster", 15 * l),
        H_TRADER => format!("Meat sells for +{}%", 8 * l),
        H_STOKER => format!("Hearth burns {}% less fuel", 6 * l),
        H_WOODSMAN => format!("{}% chance of bonus wood/ore", 12 * l),
        H_TRACKER => format!("Rescues & crates +{}% more often", 20 * l),
        _ => format!("Rent +{}%, offline +{}%", 12 * l, 25 * l),
    }
}

// ───────────────────────────── boosts & events ─────────────────────────────

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Boost {
    Speed,
    Magnet,
    Gold,
}
impl Boost {
    pub const ALL: [Boost; 3] = [Boost::Speed, Boost::Magnet, Boost::Gold];
    pub fn idx(self) -> usize {
        self as usize
    }
    pub fn duration(self) -> f32 {
        match self {
            Boost::Speed => 25.0,
            Boost::Magnet => 25.0,
            Boost::Gold => 30.0,
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Boost::Speed => "SPEED BOOST",
            Boost::Magnet => "MAGNET",
            Boost::Gold => "DOUBLE COINS",
        }
    }
}

/// A floating power-up you walk into.
pub struct Orb {
    pub pos: Vec2,
    pub kind: Boost,
    pub t: f32,
}

/// Where the Bear Hunt takes place.
pub const TRAP: Vec2 = vec2(430.0, -430.0);
pub const HUNT_LEN: f32 = 60.0;
/// Damage fractions for reward tiers 1-4.
pub const HUNT_TIERS: [f32; 4] = [0.25, 0.5, 0.75, 1.0];

pub struct Hunt {
    /// Countdown to the next hunt (while idle).
    pub t: f32,
    /// Time left in the current hunt (0 = idle).
    pub active: f32,
    pub warned: bool,
    pub dmg: f32,
    pub max: f32,
    pub bear: Option<usize>,
}

/// Daily login calendar rewards (7-day streak).
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum DailyReward {
    Coins(u64),
    Stars(u64),
    BoostAll(f32),
    Combo(u64, u64),
}
pub const DAILY: [DailyReward; 7] = [
    DailyReward::Coins(30),
    DailyReward::Stars(5),
    DailyReward::BoostAll(120.0),
    DailyReward::Coins(80),
    DailyReward::Stars(10),
    DailyReward::BoostAll(180.0),
    DailyReward::Combo(25, 150),
];

/// The husky pup: follows you and fetches loose items.
pub struct Pet {
    pub pos: Vec2,
    pub face: f32,
    pub walk_t: f32,
    pub moving: bool,
    pub target: Option<Vec2>,
    pub carry: Option<Item>,
    pub bark_t: f32,
    pub wag: f32,
}

pub const PLAYER_R: f32 = 14.0;
/// Radius of Frostjaw's ground slam.
pub const SLAM_R: f32 = 190.0;
pub const PAD_HALF: f32 = 34.0;

// ───────────────────────────── balance tables ─────────────────────────────

pub const PACK: [usize; 8] = [12, 25, 60, 150, 400, 1000, 2500, 6000];
pub const SPEED: [f32; 4] = [200.0, 235.0, 272.0, 318.0];
pub const AXE_DMG: [i32; 4] = [1, 2, 3, 6];
pub const SWING: [f32; 4] = [0.40, 0.34, 0.28, 0.22];
pub const XP_NEED: [u64; 14] = [30, 110, 300, 750, 1600, 2900, 4600, 6800, 9400, 11000, 12500, 14000, 15500, 17000];
pub const PRICE: [u64; 15] = [3, 4, 5, 7, 9, 12, 16, 21, 28, 36, 46, 58, 72, 90, 110];
pub const MAX_LEVEL: u8 = 15;

pub fn fuel_cap(level: u8) -> f32 {
    30.0 + 15.0 * level as f32
}
pub fn burn_rate(level: u8) -> f32 {
    0.12 + 0.05 * level as f32
}
pub fn warm_radius(level: u8) -> f32 {
    150.0 + 22.0 * level as f32
}
pub fn price(level: u8) -> u64 {
    PRICE[(level as usize).clamp(1, PRICE.len()) - 1]
}

// ───────────────────────────── beasts & nodes ─────────────────────────────

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Beast {
    Rabbit,
    Wolf,
    Bear,
    Elk,
    Boss,
    Moose,
    Yeti,
    /// The Bear Hunt event's raging bear (hp set by the event).
    Raging,
}

impl Beast {
    pub fn is_boss(self) -> bool {
        matches!(self, Beast::Boss | Beast::Yeti)
    }
    pub fn hp(self) -> f32 {
        match self {
            Beast::Rabbit => 1.0,
            Beast::Wolf => 4.0,
            Beast::Bear => 14.0,
            Beast::Elk => 7.0,
            Beast::Boss => 320.0,
            Beast::Moose => 22.0,
            Beast::Yeti => 650.0,
            Beast::Raging => 400.0,
        }
    }
    pub fn meat(self) -> u32 {
        match self {
            Beast::Rabbit => 2,
            Beast::Wolf => 5,
            Beast::Bear => 16,
            Beast::Elk => 10,
            Beast::Boss => 300,
            Beast::Moose => 22,
            Beast::Yeti => 450,
            Beast::Raging => 40,
        }
    }
    pub fn speed(self) -> f32 {
        match self {
            Beast::Rabbit => 70.0,
            Beast::Wolf => 80.0,
            Beast::Bear => 45.0,
            Beast::Elk => 60.0,
            Beast::Boss => 35.0,
            Beast::Moose => 52.0,
            Beast::Yeti => 32.0,
            Beast::Raging => 62.0,
        }
    }
    pub fn radius(self) -> f32 {
        match self {
            Beast::Rabbit => 11.0,
            Beast::Wolf => 18.0,
            Beast::Bear => 28.0,
            Beast::Elk => 22.0,
            Beast::Boss => 62.0,
            Beast::Moose => 28.0,
            Beast::Yeti => 66.0,
            Beast::Raging => 44.0,
        }
    }
    /// Reach of a swipe (beyond body radius + player radius).
    pub fn reach(self) -> f32 {
        match self {
            Beast::Boss | Beast::Yeti => 36.0,
            Beast::Bear | Beast::Moose | Beast::Raging => 24.0,
            _ => 16.0,
        }
    }
    /// How many items a swipe knocks off your stack.
    pub fn swipe(self) -> usize {
        match self {
            Beast::Wolf => 2,
            Beast::Bear => 5,
            Beast::Boss => 25,
            Beast::Moose => 4,
            Beast::Yeti => 30,
            Beast::Raging => 6,
            _ => 0,
        }
    }
}

pub struct Animal {
    pub max_hp: f32,
    pub kind: Beast,
    pub pos: Vec2,
    pub vel: Vec2,
    pub hp: f32,
    pub alive: bool,
    pub flash: f32,
    pub wander_t: f32,
    pub swipe_cd: f32,
    pub swipe_anim: f32,
    pub face: f32,
    pub area: Rect,
    pub respawn: f32,
    pub walk_t: f32,
    /// Telegraphed attack: time left in the wind-up (0 = idle).
    pub windup: f32,
    pub windup_max: f32,
    /// 0 = swipe, 1 = ground slam (boss only).
    pub attack: u8,
    pub slam_cd: f32,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum NodeKind {
    Pine,
    BigPine,
    CoalRock,
    Crystal,
}

impl NodeKind {
    pub fn hp(self) -> i32 {
        match self {
            NodeKind::Pine => 3,
            NodeKind::BigPine => 6,
            NodeKind::CoalRock => 5,
            NodeKind::Crystal => 8,
        }
    }
    pub fn per_hp(self) -> u32 {
        match self {
            NodeKind::BigPine => 2,
            _ => 1,
        }
    }
    pub fn item(self) -> Item {
        match self {
            NodeKind::CoalRock => Item::Coal,
            NodeKind::Crystal => Item::Crystal,
            _ => Item::Log,
        }
    }
    pub fn regrow(self) -> f32 {
        match self {
            NodeKind::Pine => 14.0,
            NodeKind::BigPine => 20.0,
            NodeKind::CoalRock => 24.0,
            NodeKind::Crystal => 35.0,
        }
    }
    pub fn radius(self) -> f32 {
        match self {
            NodeKind::Pine => 14.0,
            NodeKind::BigPine => 20.0,
            NodeKind::CoalRock => 24.0,
            NodeKind::Crystal => 20.0,
        }
    }
    pub fn is_rock(self) -> bool {
        matches!(self, NodeKind::CoalRock | NodeKind::Crystal)
    }
}

pub struct Node {
    pub kind: NodeKind,
    pub pos: Vec2,
    pub hp: i32,
    pub regrow: f32,
    pub shake: f32,
    pub zone: usize,
    pub pop: f32,
}
impl Node {
    pub fn alive(&self) -> bool {
        self.hp > 0
    }
}

// ───────────────────────────── pads ─────────────────────────────

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum WKind {
    Lumber,
    Hunter,
    Runner,
    Miner,
    Fisher,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Effect {
    Pack(usize),
    Boots(usize),
    Axe(usize),
    Grill,
    Worker(WKind),
    Tent(u32),
    Zone(usize),
    NewCamp,
    Pet,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Icon {
    Pack,
    Boots,
    Axe,
    Grill,
    Lumber,
    Hunter,
    Runner,
    Miner,
    Tent,
    Zone,
    Journey,
    Pet,
    Fisher,
}

pub struct PadDef {
    pub id: &'static str,
    pub label: &'static str,
    pub icon: Icon,
    pub pos: Vec2,
    pub cost: u64,
    pub req: &'static [&'static str],
    pub level: u8,
    pub effect: Effect,
}

macro_rules! pad {
    ($id:expr, $label:expr, $icon:ident, $x:expr, $y:expr, $cost:expr, $req:expr, $lvl:expr, $eff:expr) => {
        PadDef { id: $id, label: $label, icon: Icon::$icon, pos: vec2($x, $y), cost: $cost, req: $req, level: $lvl, effect: $eff }
    };
}

const PACK_PAD: (f32, f32) = (-80.0, 190.0);
const BOOTS_PAD: (f32, f32) = (20.0, 190.0);
const AXE_PAD: (f32, f32) = (120.0, 190.0);
const LUMBER_PAD: (f32, f32) = (-440.0, 320.0);
const HUNTER_PAD: (f32, f32) = (-440.0, 440.0);
const RUNNER_PAD: (f32, f32) = (-40.0, 420.0);
const MINER_PAD: (f32, f32) = (610.0, -150.0);
const TENT_PAD: (f32, f32) = (230.0, 300.0);
const FISHER_PAD: (f32, f32) = (-440.0, 190.0);

pub const PADS: &[PadDef] = &[
    pad!("pack1", "Bigger Pack", Pack, PACK_PAD.0, PACK_PAD.1, 25, &[], 1, Effect::Pack(1)),
    pad!("grill2", "Second Grill", Grill, GRILL_POS[1].x, GRILL_POS[1].y, 60, &["pack1"], 1, Effect::Grill),
    pad!("boots1", "Snow Boots", Boots, BOOTS_PAD.0, BOOTS_PAD.1, 50, &["pack1"], 1, Effect::Boots(1)),
    pad!("tent1", "Tents", Tent, TENT_PAD.0, TENT_PAD.1, 90, &["grill2"], 1, Effect::Tent(6)),
    pad!("axe1", "Sharp Axe", Axe, AXE_PAD.0, AXE_PAD.1, 80, &["boots1"], 1, Effect::Axe(1)),
    pad!("zone1", "Wolf Woods", Zone, 0.0, -640.0, 150, &[], 2, Effect::Zone(1)),
    pad!("lumber1", "Lumberjack", Lumber, LUMBER_PAD.0, LUMBER_PAD.1, 120, &["grill2"], 2, Effect::Worker(WKind::Lumber)),
    pad!("pack2", "Huge Pack", Pack, PACK_PAD.0, PACK_PAD.1, 200, &["pack1", "axe1"], 2, Effect::Pack(2)),
    pad!("hunter1", "Hunter", Hunter, HUNTER_PAD.0, HUNTER_PAD.1, 220, &["zone1"], 2, Effect::Worker(WKind::Hunter)),
    pad!("runner1", "Runner", Runner, RUNNER_PAD.0, RUNNER_PAD.1, 260, &["tent1"], 2, Effect::Worker(WKind::Runner)),
    pad!("grill3", "Third Grill", Grill, GRILL_POS[2].x, GRILL_POS[2].y, 350, &["runner1"], 3, Effect::Grill),
    pad!("zone2", "Coal Ridge", Zone, 740.0, -60.0, 450, &["zone1"], 3, Effect::Zone(2)),
    pad!("miner1", "Coal Miner", Miner, MINER_PAD.0, MINER_PAD.1, 500, &["zone2"], 3, Effect::Worker(WKind::Miner)),
    pad!("lumber2", "Lumberjack II", Lumber, LUMBER_PAD.0, LUMBER_PAD.1, 500, &["lumber1"], 3, Effect::Worker(WKind::Lumber)),
    pad!("boots2", "Fur Boots", Boots, BOOTS_PAD.0, BOOTS_PAD.1, 600, &["boots1", "pack2"], 3, Effect::Boots(2)),
    pad!("pack3", "Giant Pack", Pack, PACK_PAD.0, PACK_PAD.1, 800, &["pack2"], 3, Effect::Pack(3)),
    pad!("tent2", "More Tents", Tent, TENT_PAD.0, TENT_PAD.1, 900, &["tent1"], 3, Effect::Tent(9)),
    pad!("axe2", "Steel Axe", Axe, AXE_PAD.0, AXE_PAD.1, 900, &["axe1", "boots2"], 4, Effect::Axe(2)),
    pad!("zone3", "Bear Valley", Zone, -740.0, 150.0, 1500, &["zone2"], 4, Effect::Zone(3)),
    pad!("hunter2", "Hunter II", Hunter, HUNTER_PAD.0, HUNTER_PAD.1, 1400, &["hunter1", "zone3"], 4, Effect::Worker(WKind::Hunter)),
    pad!("runner2", "Runner II", Runner, RUNNER_PAD.0, RUNNER_PAD.1, 1600, &["runner1", "grill3"], 4, Effect::Worker(WKind::Runner)),
    pad!("grill4", "Fourth Grill", Grill, GRILL_POS[3].x, GRILL_POS[3].y, 2000, &["grill3"], 5, Effect::Grill),
    pad!("pack4", "Colossal Pack", Pack, PACK_PAD.0, PACK_PAD.1, 3000, &["pack3"], 5, Effect::Pack(4)),
    pad!("miner2", "Miner II", Miner, MINER_PAD.0, MINER_PAD.1, 3000, &["miner1"], 5, Effect::Worker(WKind::Miner)),
    pad!("tent3", "Big Camp", Tent, TENT_PAD.0, TENT_PAD.1, 4000, &["tent2"], 5, Effect::Tent(12)),
    pad!("zone4", "Elk Flats", Zone, 0.0, 440.0, 5000, &["zone3"], 6, Effect::Zone(4)),
    pad!("lumber3", "Lumberjack III", Lumber, LUMBER_PAD.0, LUMBER_PAD.1, 5000, &["lumber2"], 6, Effect::Worker(WKind::Lumber)),
    pad!("axe3", "Fire Axe", Axe, AXE_PAD.0, AXE_PAD.1, 7000, &["axe2"], 6, Effect::Axe(3)),
    pad!("hunter3", "Hunter III", Hunter, HUNTER_PAD.0, HUNTER_PAD.1, 8000, &["hunter2", "zone4"], 7, Effect::Worker(WKind::Hunter)),
    pad!("boots3", "Rocket Boots", Boots, BOOTS_PAD.0, BOOTS_PAD.1, 8000, &["boots2"], 7, Effect::Boots(3)),
    pad!("pack5", "Absurd Pack", Pack, PACK_PAD.0, PACK_PAD.1, 12000, &["pack4"], 7, Effect::Pack(5)),
    pad!("tent4", "Snow Town", Tent, TENT_PAD.0, TENT_PAD.1, 15000, &["tent3"], 7, Effect::Tent(15)),
    pad!("zone5", "Frostjaw's Den", Zone, 740.0, -1100.0, 20000, &["zone4"], 8, Effect::Zone(5)),
    pad!("pack6", "Ridiculous Pack", Pack, PACK_PAD.0, PACK_PAD.1, 40000, &["pack5"], 9, Effect::Pack(6)),
    pad!("fisher1", "Fisher", Fisher, FISHER_PAD.0, FISHER_PAD.1, 700, &["zone1", "hunter1"], 3, Effect::Worker(WKind::Fisher)),
    pad!("fisher2", "Fisher II", Fisher, FISHER_PAD.0, FISHER_PAD.1, 6000, &["fisher1"], 7, Effect::Worker(WKind::Fisher)),
    pad!("zone6", "Whispering Pines", Zone, -740.0, 900.0, 60000, &["zone5"], 9, Effect::Zone(6)),
    pad!("tent5", "Snow City", Tent, TENT_PAD.0, TENT_PAD.1, 150000, &["tent4"], 10, Effect::Tent(18)),
    pad!("zone7", "Crystal Caves", Zone, 1200.0, 440.0, 250000, &["zone6"], 11, Effect::Zone(7)),
    pad!("pack7", "Legendary Pack", Pack, PACK_PAD.0, PACK_PAD.1, 400000, &["pack6"], 12, Effect::Pack(7)),
    pad!("miner3", "Crystal Miner", Miner, MINER_PAD.0, MINER_PAD.1, 300000, &["miner2", "zone7"], 12, Effect::Worker(WKind::Miner)),
    pad!("zone8", "Frozen Peak", Zone, -740.0, -1100.0, 600000, &["zone7"], 13, Effect::Zone(8)),
    pad!("journey", "Journey North", Journey, 0.0, -230.0, 500000, &[], 15, Effect::NewCamp),
    pad!("husky", "Husky Pup", Pet, 320.0, -110.0, 250, &["pack1"], 2, Effect::Pet),
];

pub fn roman(n: u32) -> String {
    let table = [(10, "X"), (9, "IX"), (5, "V"), (4, "IV"), (1, "I")];
    let mut n = n;
    let mut out = String::new();
    for (v, sym) in table {
        while n >= v {
            out.push_str(sym);
            n -= v;
        }
    }
    out
}

pub fn pad_index(id: &str) -> Option<usize> {
    PADS.iter().position(|p| p.id == id)
}

// ───────────────────────────── stations / people ─────────────────────────────

pub struct Hearth {
    pub fuel: f32,
    pub xp: u64,
    pub level: u8,
}

pub struct Grill {
    pub pos: Vec2,
    pub raw: u32,
    pub cooked: u32,
    pub cook_t: f32,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SState {
    Walking,
    Queue,
    Happy,
    ToTent,
    Leaving,
}

pub struct Survivor {
    pub pos: Vec2,
    pub target: Vec2,
    pub state: SState,
    pub want: u32,
    pub got: u32,
    pub warmth: f32,
    pub coat: u8,
    pub t: f32,
    pub walk_t: f32,
    pub face: f32,
    pub gone: bool,
    pub frozen_once: bool,
    /// VIPs wear gold, want more and pay triple.
    pub vip: bool,
}

pub struct Worker {
    pub kind: WKind,
    pub home: Vec2,
    pub pos: Vec2,
    pub stack: Vec<Item>,
    pub target: Option<usize>,
    pub swing: f32,
    pub swing_anim: f32,
    pub walk_t: f32,
    pub face: f32,
    pub moving: bool,
    pub xfer: f32,
    /// Committed to unloading: stays true until the stack is empty.
    pub delivering: bool,
}

pub struct Player {
    pub pos: Vec2,
    pub vel: Vec2,
    pub face: f32,
    pub stack: Vec<Item>,
    pub swing: f32,
    pub swing_anim: f32,
    pub swing_dir: Vec2,
    pub lean: f32,
    pub lean_v: f32,
    pub walk_t: f32,
    pub xfer: f32,
    pub coin_xfer: f32,
    pub pad_xfer: f32,
    pub hurt: f32,
    /// Biggest stack size since arriving at a station: unloading keeps that pace.
    pub unload_peak: usize,
}

pub struct Pickup {
    pub pos: Vec2,
    pub z: f32,
    pub vz: f32,
    pub vel: Vec2,
    pub item: Item,
    pub delay: f32,
    pub age: f32,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum FlyTo {
    Player,
    Worker(usize),
    At(Vec2, f32),
}

pub struct Flyer {
    /// None means a coin.
    pub item: Option<Item>,
    pub from: Vec2,
    pub from_h: f32,
    pub to: FlyTo,
    pub t: f32,
    pub dur: f32,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Snd {
    Pop(f32),
    Drop,
    Chop,
    Hit,
    Coin,
    Pay,
    Unlock,
    Level,
    Blizzard,
    Spill,
    Freeze,
    Kill,
    Thaw,
    Roar,
    Rescue,
    Crate,
    Quest,
    Splash,
    Step,
    Bark,
    Arrow,
}

pub enum Fx {
    Puff(Vec2, Color, u32),
    Text(Vec2, String, Color),
    Toast(String, String),
    Shake(f32),
    Ring(Vec2, Color),
    Vibrate(u32),
    /// Coins fly from this world position up into the HUD counter.
    CoinBurst(Vec2, u32),
}

#[derive(Default, Clone, Copy)]
pub struct Input {
    pub dir: Vec2,
}

#[derive(Default)]
pub struct Stats {
    pub served: u64,
    pub logs: u64,
    pub meat: u64,
    pub kills: u64,
    pub coins_earned: u64,
    pub boss_kills: u64,
    pub rescued: u64,
    pub crates: u64,
    pub quests: u64,
    pub fish: u64,
}

// ───────────────────────────── rescues, supply drops, quests ─────────────────────────────

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum StrState {
    Frozen,
    Following,
    Home,
}

/// A survivor frozen out in the wilds. Thaw them, then lead them to the fire.
pub struct Stranger {
    pub pos: Vec2,
    pub thaw: f32,
    pub state: StrState,
    pub coat: u8,
    pub walk_t: f32,
    pub face: f32,
    pub t: f32,
    pub target: Vec2,
    pub gone: bool,
}

/// A supply crate that parachutes into a random unlocked spot.
pub struct Crate {
    pub pos: Vec2,
    pub z: f32,
    pub landed: bool,
    pub t: f32,
    pub opened: bool,
    pub open_t: f32,
}
pub const CRATE_LIFETIME: f32 = 150.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum QKind {
    Serve,
    Hunt,
    Fuel,
    Rescue,
    Crate,
    Earn,
}
impl QKind {
    pub const ALL: [QKind; 6] = [QKind::Serve, QKind::Hunt, QKind::Fuel, QKind::Rescue, QKind::Crate, QKind::Earn];
    pub fn idx(self) -> usize {
        QKind::ALL.iter().position(|k| *k == self).unwrap_or(0)
    }
}

pub struct Quest {
    pub kind: QKind,
    pub target: u64,
    pub base: u64,
    pub reward: u64,
    /// 0 while active; counts up after completion until it is replaced.
    pub done_t: f32,
}
impl Quest {
    pub fn text(&self) -> String {
        let n = self.target;
        let pl = |one: &str, many: &str| if n == 1 { one.to_string() } else { many.to_string() };
        match self.kind {
            QKind::Serve => format!("Feed {n} survivors"),
            QKind::Hunt => format!("Hunt {n} beasts"),
            QKind::Fuel => format!("Burn {n} fuel"),
            QKind::Rescue => format!("Rescue {n} frozen {}", pl("survivor", "survivors")),
            QKind::Crate => format!("Open {n} supply {}", pl("crate", "crates")),
            QKind::Earn => format!("Earn {n} coins"),
        }
    }
}

pub struct Blizzard {
    pub timer: f32,
    pub active: f32,
    pub warned: bool,
}

pub struct Tutorial {
    pub fed_hearth: bool,
    pub cooked: bool,
    pub served: bool,
    pub got_coins: bool,
    pub bought: bool,
}

// ───────────────────────────── the game ─────────────────────────────

pub struct Game {
    pub rng: Rng,
    pub time: f32,
    pub player: Player,
    pub hearth: Hearth,
    pub grills: Vec<Grill>,
    pub counter_meat: u32,
    pub coin_pile: u64,
    pub coins: u64,
    pub survivors: Vec<Survivor>,
    pub spawn_t: f32,
    pub residents: u32,
    pub incoming_residents: u32,
    pub tent_cap: u32,
    pub income_t: f32,
    pub animals: Vec<Animal>,
    pub nodes: Vec<Node>,
    pub pickups: Vec<Pickup>,
    pub flyers: Vec<Flyer>,
    pub workers: Vec<Worker>,
    pub pad_paid: Vec<u64>,
    pub pad_done: Vec<bool>,
    pub zones: [bool; NZ],
    pub pack_lv: usize,
    pub boots_lv: usize,
    pub axe_lv: usize,
    pub stats: Stats,
    pub blizzard: Blizzard,
    pub tut: Tutorial,
    pub thaw: bool,
    /// Prestige: how many camps came before this one.
    pub camp: u32,
    /// Set when the Journey North pad completes; main starts a new camp.
    pub journey: bool,
    pub cold: bool,
    pub sounds: Vec<Snd>,
    pub fx: Vec<Fx>,
    pub strangers: Vec<Stranger>,
    pub stranger_t: f32,
    pub crates: Vec<Crate>,
    pub crate_t: f32,
    pub quests: Vec<Quest>,
    /// Frost Fort records: best wave survived and number of victories.
    pub fort_best: u32,
    pub fort_wins: u32,
    pub pet: Option<Pet>,
    /// Second currency, earned from goals and events; spent on heroes.
    pub stars: u64,
    /// Hero levels (0 = not recruited).
    pub heroes: [u8; 6],
    pub orbs: Vec<Orb>,
    pub orb_t: f32,
    /// Seconds left on each boost (indexed by Boost::idx).
    pub boosts: [f32; 3],
    pub hunt: Hunt,
    /// Last calendar day a daily gift was claimed, and the streak (1-7).
    pub daily_day: i64,
    pub daily_streak: u8,
    /// Fishing progress (0..1) per lake hole.
    pub fishing: [f32; 4],
    step_acc: f32,
}


impl Game {
    pub fn new(seed: u64) -> Game {
        let mut rng = Rng(seed.max(1) ^ 0x9E37_79B9_7F4A_7C15);
        let mut nodes = Vec::new();
        let mut animals = Vec::new();

        let place = |rng: &mut Rng, nodes: &mut Vec<Node>, kind: NodeKind, area: Rect, n: usize, zone: usize| {
            let mut placed = 0;
            let mut tries = 0;
            while placed < n && tries < n * 60 {
                tries += 1;
                let p = rng.in_rect(area);
                if nodes.iter().any(|o: &Node| o.pos.distance(p) < 58.0) {
                    continue;
                }
                // keep pads / buildings clear
                if PADS.iter().any(|pd| pd.pos.distance(p) < 80.0) {
                    continue;
                }
                // nothing grows on the frozen lakes
                if on_lake(p, 40.0) {
                    continue;
                }
                nodes.push(Node { kind, pos: p, hp: kind.hp(), regrow: 0.0, shake: 0.0, zone, pop: 0.0 });
                placed += 1;
            }
        };
        place(&mut rng, &mut nodes, NodeKind::Pine, Rect::new(-770.0, -670.0, 420.0, 560.0), 26, 0);
        place(&mut rng, &mut nodes, NodeKind::Pine, Rect::new(-780.0, -1480.0, 1560.0, 740.0), 38, 1);
        place(&mut rng, &mut nodes, NodeKind::CoalRock, Rect::new(840.0, -660.0, 720.0, 1120.0), 18, 2);
        place(&mut rng, &mut nodes, NodeKind::BigPine, Rect::new(-1570.0, -670.0, 720.0, 1120.0), 24, 3);
        place(&mut rng, &mut nodes, NodeKind::BigPine, Rect::new(-780.0, 560.0, 1560.0, 720.0), 14, 4);
        place(&mut rng, &mut nodes, NodeKind::Pine, Rect::new(-780.0, 560.0, 1560.0, 720.0), 10, 4);
        place(&mut rng, &mut nodes, NodeKind::BigPine, Rect::new(-1570.0, 530.0, 740.0, 740.0), 24, 6);
        place(&mut rng, &mut nodes, NodeKind::Pine, Rect::new(-1570.0, 530.0, 740.0, 740.0), 8, 6);
        place(&mut rng, &mut nodes, NodeKind::Crystal, Rect::new(840.0, 540.0, 720.0, 720.0), 16, 7);
        place(&mut rng, &mut nodes, NodeKind::CoalRock, Rect::new(840.0, 540.0, 720.0, 720.0), 6, 7);
        place(&mut rng, &mut nodes, NodeKind::CoalRock, Rect::new(-1570.0, -1470.0, 740.0, 740.0), 10, 8);
        place(&mut rng, &mut nodes, NodeKind::BigPine, Rect::new(-1570.0, -1470.0, 740.0, 740.0), 10, 8);

        let spawn = |rng: &mut Rng, animals: &mut Vec<Animal>, kind: Beast, area: Rect, n: usize| {
            for _ in 0..n {
                let pos = rng.in_rect(area);
                animals.push(Animal {
                    max_hp: kind.hp(),
                    kind,
                    pos,
                    vel: Vec2::ZERO,
                    hp: kind.hp(),
                    alive: true,
                    flash: 0.0,
                    wander_t: rng.range(0.0, 2.0),
                    swipe_cd: 1.0,
                    swipe_anim: 0.0,
                    face: 1.0,
                    area,
                    respawn: 0.0,
                    walk_t: rng.range(0.0, 10.0),
                    windup: 0.0,
                    windup_max: 1.0,
                    attack: 0,
                    slam_cd: 4.0,
                });
            }
        };
        spawn(&mut rng, &mut animals, Beast::Rabbit, Rect::new(220.0, -660.0, 540.0, 440.0), 7);
        spawn(&mut rng, &mut animals, Beast::Rabbit, Rect::new(-760.0, -1460.0, 1520.0, 700.0), 4);
        spawn(&mut rng, &mut animals, Beast::Wolf, Rect::new(-760.0, -1460.0, 1520.0, 700.0), 6);
        spawn(&mut rng, &mut animals, Beast::Wolf, Rect::new(850.0, -650.0, 700.0, 1100.0), 4);
        spawn(&mut rng, &mut animals, Beast::Bear, Rect::new(-1560.0, -650.0, 700.0, 1100.0), 5);
        spawn(&mut rng, &mut animals, Beast::Rabbit, Rect::new(-1560.0, -650.0, 700.0, 1100.0), 3);
        spawn(&mut rng, &mut animals, Beast::Elk, Rect::new(-760.0, 560.0, 1520.0, 700.0), 7);
        spawn(&mut rng, &mut animals, Beast::Rabbit, Rect::new(-760.0, 560.0, 1520.0, 700.0), 5);
        spawn(&mut rng, &mut animals, Beast::Bear, Rect::new(850.0, -1450.0, 700.0, 300.0), 2);
        spawn(&mut rng, &mut animals, Beast::Boss, Rect::new(1100.0, -1250.0, 250.0, 250.0), 1);
        spawn(&mut rng, &mut animals, Beast::Moose, Rect::new(-1560.0, 540.0, 720.0, 720.0), 5);
        spawn(&mut rng, &mut animals, Beast::Wolf, Rect::new(-1560.0, 540.0, 720.0, 720.0), 3);
        spawn(&mut rng, &mut animals, Beast::Wolf, Rect::new(850.0, 550.0, 700.0, 700.0), 5);
        spawn(&mut rng, &mut animals, Beast::Elk, Rect::new(850.0, 550.0, 700.0, 700.0), 3);
        spawn(&mut rng, &mut animals, Beast::Bear, Rect::new(-1560.0, -1460.0, 720.0, 720.0), 3);
        spawn(&mut rng, &mut animals, Beast::Yeti, Rect::new(-1320.0, -1260.0, 220.0, 220.0), 1);

        Game {
            rng,
            time: 0.0,
            player: Player {
                pos: vec2(0.0, 110.0),
                vel: Vec2::ZERO,
                face: 1.0,
                stack: Vec::new(),
                swing: 0.0,
                swing_anim: 0.0,
                swing_dir: vec2(1.0, 0.0),
                lean: 0.0,
                lean_v: 0.0,
                walk_t: 0.0,
                xfer: 0.0,
                coin_xfer: 0.0,
                pad_xfer: 0.0,
                hurt: 0.0,
                unload_peak: 0,
            },
            hearth: Hearth { fuel: 18.0, xp: 0, level: 1 },
            grills: vec![Grill { pos: GRILL_POS[0], raw: 0, cooked: 0, cook_t: 0.0 }],
            counter_meat: 0,
            coin_pile: 0,
            coins: 0,
            survivors: Vec::new(),
            spawn_t: 4.0,
            residents: 0,
            incoming_residents: 0,
            tent_cap: 0,
            income_t: 0.0,
            animals,
            nodes,
            pickups: Vec::new(),
            flyers: Vec::new(),
            workers: Vec::new(),
            pad_paid: vec![0; PADS.len()],
            pad_done: vec![false; PADS.len()],
            zones: [true, false, false, false, false, false, false, false, false],
            pack_lv: 0,
            boots_lv: 0,
            axe_lv: 0,
            stats: Stats::default(),
            blizzard: Blizzard { timer: 200.0, active: 0.0, warned: false },
            tut: Tutorial { fed_hearth: false, cooked: false, served: false, got_coins: false, bought: false },
            thaw: false,
            camp: 0,
            journey: false,
            cold: false,
            sounds: Vec::new(),
            fx: Vec::new(),
            strangers: Vec::new(),
            stranger_t: 25.0,
            crates: Vec::new(),
            crate_t: 60.0,
            quests: Vec::new(),
            fort_best: 0,
            fort_wins: 0,
            pet: None,
            stars: 0,
            heroes: [0; 6],
            orbs: Vec::new(),
            orb_t: 70.0,
            boosts: [0.0; 3],
            hunt: Hunt { t: 240.0, active: 0.0, warned: false, dmg: 0.0, max: 1.0, bear: None },
            daily_day: 0,
            daily_streak: 0,
            fishing: [0.0; 4],
            step_acc: 0.0,
        }
    }

    // ── derived stats ──
    pub fn cap(&self) -> usize {
        PACK[self.pack_lv]
    }
    pub fn speed(&self) -> f32 {
        SPEED[self.boots_lv] * if self.boosts[Boost::Speed.idx()] > 0.0 { 1.5 } else { 1.0 }
    }
    pub fn magnet(&self) -> f32 {
        if self.boosts[Boost::Magnet.idx()] > 0.0 { 240.0 } else { 75.0 }
    }
    pub fn hero(&self, i: usize) -> f32 {
        self.heroes[i] as f32
    }
    /// Stars needed to recruit (level 0) or level up a hero; None at max.
    pub fn hero_cost(&self, i: usize) -> Option<u64> {
        let lv = self.heroes[i];
        if lv == 0 {
            Some(HEROES[i].recruit)
        } else if lv < HERO_MAX {
            Some(10 + 15 * (lv as u64 - 1) * lv as u64)
        } else {
            None
        }
    }
    pub fn upgrade_hero(&mut self, i: usize) -> bool {
        let Some(cost) = self.hero_cost(i) else { return false };
        if self.stars < cost {
            return false;
        }
        self.stars -= cost;
        self.heroes[i] += 1;
        let h = &HEROES[i];
        let title = if self.heroes[i] == 1 { format!("{} JOINS!", h.name.to_uppercase()) } else { format!("{} LEVEL {}", h.name.to_uppercase(), self.heroes[i]) };
        self.fx.push(Fx::Toast(title, hero_effect(i, self.heroes[i])));
        self.fx.push(Fx::Ring(h.pos, Color::new(1.0, 0.85, 0.3, 1.0)));
        self.fx.push(Fx::Vibrate(120));
        self.snd(Snd::Level);
        true
    }
    pub fn daily_claimable(&self, today: i64) -> bool {
        today > self.daily_day
    }
    /// Which calendar slot (0-6) today's claim would give.
    pub fn daily_index(&self, today: i64) -> usize {
        if today == self.daily_day + 1 { self.daily_streak as usize % 7 } else { 0 }
    }
    pub fn claim_daily(&mut self, today: i64) -> Option<usize> {
        if !self.daily_claimable(today) {
            return None;
        }
        let idx = self.daily_index(today);
        let price = self.price().max(3);
        let p = self.player.pos;
        match DAILY[idx] {
            DailyReward::Coins(k) => {
                self.coins += k * price;
                self.fx.push(Fx::CoinBurst(p, 20));
            }
            DailyReward::Stars(n) => self.stars += n,
            DailyReward::BoostAll(secs) => {
                for b in &mut self.boosts {
                    *b = b.max(secs);
                }
            }
            DailyReward::Combo(st, k) => {
                self.stars += st;
                self.coins += k * price;
                self.fx.push(Fx::CoinBurst(p, 30));
            }
        }
        self.daily_streak = (idx + 1) as u8;
        self.daily_day = today;
        self.snd(Snd::Quest);
        self.fx.push(Fx::Vibrate(100));
        Some(idx)
    }
    pub fn worker_cap(&self) -> usize {
        8 + 2 * self.hearth.level as usize
    }
    pub fn cook_time(&self) -> f32 {
        1.1 / (1.0 + 0.15 * (self.hearth.level as f32 - 1.0)) / (1.0 + 0.15 * self.hero(H_COOK))
    }
    pub fn price(&self) -> u64 {
        let base = price(self.hearth.level) * (2 + self.camp as u64) / 2;
        let traded = (base as f32 * (1.0 + 0.08 * self.hero(H_TRADER))).round() as u64;
        traded * if self.boosts[Boost::Gold.idx()] > 0.0 { 2 } else { 1 }
    }
    /// Pad cost (Journey North gets pricier every camp).
    pub fn pad_cost(&self, i: usize) -> u64 {
        if PADS[i].effect == Effect::NewCamp { PADS[i].cost * (1 + self.camp as u64) } else { PADS[i].cost }
    }
    /// Approximate idle income per second while the player is away.
    pub fn offline_rate(&self) -> f64 {
        let p = self.price() as f64;
        let rent = self.residents as f64 * (p / 2.0).max(1.0) / 10.0;
        let mut work = 0.0;
        for w in &self.workers {
            work += match w.kind {
                WKind::Runner => 0.35,
                WKind::Hunter | WKind::Fisher => 0.15,
                _ => 0.04,
            };
        }
        // a modest fraction of active play, so coming back feels like a gift, not a skip
        (rent + work * p) * 0.08 * (1.0 + 0.25 * self.hero(H_QUARTER) as f64)
    }
    /// A brand-new game in the same world, `camp` generations in.
    pub fn new_camp(seed: u64, camp: u32) -> Game {
        let mut g = Game::new(seed);
        g.camp = camp;
        // permanent perk: start with a bigger pack each journey
        g.pack_lv = (camp as usize).min(3);
        for id in ["pack1", "pack2", "pack3"].iter().take(g.pack_lv) {
            if let Some(i) = pad_index(id) {
                g.pad_done[i] = true;
                g.pad_paid[i] = PADS[i].cost;
            }
        }
        g
    }
    /// Opening scene for a fresh game: the fire is low and people are already freezing.
    pub fn with_intro(mut self) -> Game {
        self.hearth.fuel = 10.0;
        for k in 0..3 {
            let coat = self.rng.int(6) as u8;
            self.survivors.push(Survivor {
                pos: QUEUE0 + vec2(k as f32 * 34.0, 0.0),
                target: QUEUE0 + vec2(k as f32 * 34.0, 0.0),
                state: SState::Queue,
                want: 1,
                got: 0,
                warmth: 0.35,
                coat,
                t: 0.0,
                walk_t: 0.0,
                face: -1.0,
                gone: false,
                frozen_once: false,
                vip: false,
            });
        }
        self.spawn_t = 12.0;
        let title = if self.camp == 0 { "THE FIRE IS DYING".to_string() } else { format!("CAMP {}", roman(self.camp + 1)) };
        let sub = if self.camp == 0 { "Chop wood and save the freezing survivors!".to_string() } else { format!("Colder land - meat sells for x{:.1}", (2 + self.camp) as f32 / 2.0) };
        self.fx.push(Fx::Toast(title, sub));
        self
    }
    pub fn xp_need(&self) -> Option<u64> {
        if self.hearth.level >= MAX_LEVEL { None } else { Some(XP_NEED[self.hearth.level as usize - 1]) }
    }
    pub fn count(&self, it: Item) -> usize {
        self.player.stack.iter().filter(|&&i| i == it).count()
    }
    pub fn inbound_player(&self) -> usize {
        self.flyers.iter().filter(|f| f.to == FlyTo::Player && f.item.is_some()).count()
    }
    pub fn inbound_worker(&self, w: usize) -> usize {
        self.flyers.iter().filter(|f| f.to == FlyTo::Worker(w) && f.item.is_some()).count()
    }
    pub fn pad_visible(&self, i: usize) -> bool {
        if PADS[i].effect == Effect::NewCamp && !self.thaw {
            return false;
        }
        !self.pad_done[i] && PADS[i].req.iter().all(|r| pad_index(r).map(|j| self.pad_done[j]).unwrap_or(true))
    }
    pub fn pad_ready(&self, i: usize) -> bool {
        self.pad_visible(i) && self.hearth.level >= PADS[i].level
    }
    pub fn in_unlocked(&self, p: Vec2) -> bool {
        (0..NZ).any(|i| self.zones[i] && zone_rect(i).contains(p))
    }
    pub fn queue_len(&self) -> usize {
        self.survivors.iter().filter(|s| matches!(s.state, SState::Walking | SState::Queue)).count()
    }

    fn snd(&mut self, s: Snd) {
        if self.sounds.len() < 64 {
            self.sounds.push(s);
        }
    }
    fn text(&mut self, p: Vec2, s: impl Into<String>, c: Color) {
        if self.fx.len() < 400 {
            self.fx.push(Fx::Text(p, s.into(), c));
        }
    }

    // ───────────────────── main update ─────────────────────
    pub fn update(&mut self, input: &Input, dt: f32) {
        let dt = dt.min(0.05);
        self.time += dt;
        self.update_player(input, dt);
        self.update_pickups(dt);
        self.update_stations(dt);
        self.update_pads(dt);
        self.update_hearth(dt);
        self.update_grills(dt);
        self.update_survivors(dt);
        self.update_animals(dt);
        self.update_nodes(dt);
        self.update_workers(dt);
        self.update_flyers(dt);
        self.update_blizzard(dt);
        self.update_strangers(dt);
        self.update_crates(dt);
        self.update_quests(dt);
        self.update_fishing(dt);
        self.update_pet(dt);
        self.update_orbs(dt);
        self.update_hunt(dt);
    }

    fn update_orbs(&mut self, dt: f32) {
        for b in &mut self.boosts {
            *b = (*b - dt).max(0.0);
        }
        if self.hearth.level >= 2 && self.tut.bought {
            self.orb_t -= dt;
            if self.orb_t <= 0.0 {
                self.orb_t = self.rng.range(70.0, 110.0);
                if self.orbs.len() < 2 {
                    for _ in 0..20 {
                        let p = self.player.pos + self.rng.dir() * self.rng.range(200.0, 420.0);
                        if self.in_unlocked(p) && !on_lake(p, 10.0) && p.distance(HEARTH) > 90.0 {
                            let kind = Boost::ALL[self.rng.int(3) as usize];
                            self.orbs.push(Orb { pos: p, kind, t: 0.0 });
                            break;
                        }
                    }
                }
            }
        }
        let ppos = self.player.pos;
        let mut picked: Vec<(Boost, Vec2)> = Vec::new();
        self.orbs.retain_mut(|o| {
            o.t += dt;
            if o.pos.distance(ppos) < 36.0 {
                picked.push((o.kind, o.pos));
                return false;
            }
            o.t < 45.0
        });
        for (k, p) in picked {
            self.boosts[k.idx()] = self.boosts[k.idx()].max(k.duration());
            self.snd(Snd::Unlock);
            self.fx.push(Fx::Ring(p, Color::new(0.5, 0.9, 1.0, 1.0)));
            self.fx.push(Fx::Text(p + vec2(0.0, -60.0), format!("{}!", k.label()), Color::new(0.6, 0.95, 1.0, 1.0)));
            self.fx.push(Fx::Vibrate(60));
        }
    }

    fn update_hunt(&mut self, dt: f32) {
        if self.hearth.level < 3 || !self.tut.bought {
            return;
        }
        if self.hunt.active > 0.0 {
            self.hunt.active -= dt;
            let dead = self.hunt.bear.is_some_and(|b| !self.animals[b].alive);
            if self.hunt.active <= 0.0 || dead {
                self.finish_hunt();
            }
            return;
        }
        self.hunt.t -= dt;
        if self.hunt.t < 15.0 && !self.hunt.warned {
            self.hunt.warned = true;
            self.fx.push(Fx::Toast("BEAR HUNT SOON".into(), "A raging bear is coming to the trap!".into()));
            self.snd(Snd::Roar);
        }
        if self.hunt.t <= 0.0 {
            self.start_hunt();
        }
    }

    /// Hit points scale with your damage output so every hunt is a race.
    pub fn hunt_hp(&self) -> f32 {
        let hunters = self.workers.iter().filter(|w| w.kind == WKind::Hunter).count() as f32;
        let dps = AXE_DMG[self.axe_lv] as f32 / SWING[self.axe_lv] + hunters * 1.5 / 0.6;
        (dps * 48.0).max(60.0)
    }

    pub fn start_hunt(&mut self) {
        let hp = self.hunt_hp();
        let area = Rect::new(TRAP.x - 110.0, TRAP.y - 110.0, 220.0, 220.0);
        let animal = Animal {
            max_hp: hp,
            kind: Beast::Raging,
            pos: TRAP,
            vel: Vec2::ZERO,
            hp,
            alive: true,
            flash: 0.0,
            wander_t: 0.0,
            swipe_cd: 2.0,
            swipe_anim: 0.0,
            face: -1.0,
            area,
            respawn: f32::INFINITY,
            walk_t: 0.0,
            windup: 0.0,
            windup_max: 1.0,
            attack: 0,
            slam_cd: 99.0,
        };
        let idx = match self.hunt.bear {
            Some(b) => {
                self.animals[b] = animal;
                b
            }
            None => {
                self.animals.push(animal);
                self.animals.len() - 1
            }
        };
        self.hunt.bear = Some(idx);
        self.hunt.active = HUNT_LEN;
        self.hunt.dmg = 0.0;
        self.hunt.max = hp;
        self.fx.push(Fx::Toast("BEAR HUNT!".into(), "Hit the Raging Bear before time runs out".into()));
        self.fx.push(Fx::Shake(0.4));
        self.snd(Snd::Roar);
    }

    pub fn hunt_tier(&self) -> usize {
        let f = self.hunt.dmg / self.hunt.max.max(1.0);
        HUNT_TIERS.iter().filter(|t| f >= **t - 0.001).count()
    }

    fn finish_hunt(&mut self) {
        let tier = self.hunt_tier();
        if let Some(b) = self.hunt.bear {
            let a = &mut self.animals[b];
            if a.alive {
                a.alive = false;
                self.fx.push(Fx::Puff(a.pos, Color::new(0.9, 0.95, 1.0, 1.0), 18));
            }
            a.respawn = f32::INFINITY;
        }
        self.hunt.active = 0.0;
        self.hunt.warned = false;
        self.hunt.t = self.rng.range(540.0, 660.0);
        if tier == 0 {
            self.fx.push(Fx::Toast("THE BEAR ESCAPED".into(), "Deal more damage next time".into()));
            return;
        }
        let stars = [1u64, 3, 6, 10][tier - 1];
        let coins = self.price() * [20u64, 50, 100, 200][tier - 1];
        self.stars += stars;
        self.coins += coins;
        self.fx.push(Fx::Toast(format!("BEAR HUNT: TIER {tier}!"), format!("+{coins} coins and +{stars} stars")));
        self.fx.push(Fx::CoinBurst(self.player.pos, 24));
        self.snd(Snd::Quest);
    }

    fn update_fishing(&mut self, dt: f32) {
        let room = self.player.stack.len() + self.inbound_player() < self.cap();
        for i in 0..LAKES.len() {
            let hp = hole_pos(i);
            if !self.in_unlocked(hp) {
                continue;
            }
            if room && self.player.pos.distance(hp) < 42.0 {
                self.fishing[i] += dt / 1.0;
                if self.fishing[i] >= 1.0 {
                    self.fishing[i] = 0.0;
                    let d = self.rng.dir();
                    self.pickups.push(Pickup { pos: hp, z: 6.0, vz: 300.0, vel: d * 30.0, item: Item::Fish, delay: 0.35, age: 0.0 });
                    self.stats.fish += 1;
                    self.snd(Snd::Splash);
                    self.fx.push(Fx::Puff(hp, Color::new(0.75, 0.9, 1.0, 1.0), 6));
                }
            } else {
                self.fishing[i] = (self.fishing[i] - dt * 0.5).max(0.0);
            }
        }
    }

    fn update_pet(&mut self, dt: f32) {
        let Some(mut pet) = self.pet.take() else { return };
        let ppos = self.player.pos;
        let room = self.player.stack.len() + self.inbound_player() < self.cap();
        pet.bark_t -= dt;
        pet.wag += dt * if pet.moving { 14.0 } else { 9.0 };
        let speed = (self.speed() * 1.35).max(280.0);
        // deliver what we carry
        if let Some(it) = pet.carry {
            pet.target = Some(ppos);
            if pet.pos.distance(ppos) < 36.0 {
                if room {
                    self.player.stack.push(it);
                    self.flyers.push(Flyer { item: Some(it), from: pet.pos, from_h: 8.0, to: FlyTo::Player, t: 0.0, dur: 0.25 });
                    let fill = self.player.stack.len() as f32 / self.cap() as f32;
                    self.snd(Snd::Pop(fill));
                } else {
                    // drop it at your feet for later
                    self.pickups.push(Pickup { pos: pet.pos, z: 4.0, vz: 60.0, vel: Vec2::ZERO, item: it, delay: 2.0, age: 0.0 });
                }
                pet.carry = None;
                pet.target = None;
            }
        } else if room {
            // fetch the nearest loose item near you
            let mut best: Option<(usize, f32)> = None;
            for (i, pk) in self.pickups.iter().enumerate() {
                if pk.delay > 0.0 || pk.z > 2.0 {
                    continue;
                }
                let d = pk.pos.distance(ppos);
                if d < 300.0 && d > 70.0 && best.is_none_or(|b| d < b.1) {
                    best = Some((i, d));
                }
            }
            match best {
                Some((i, _)) => {
                    let pk_pos = self.pickups[i].pos;
                    pet.target = Some(pk_pos);
                    if pet.pos.distance(pk_pos) < 18.0 {
                        let pk = self.pickups.swap_remove(i);
                        pet.carry = Some(pk.item);
                        if pet.bark_t <= 0.0 {
                            pet.bark_t = 6.0;
                            self.snd(Snd::Bark);
                            self.fx.push(Fx::Text(pet.pos + vec2(0.0, -34.0), "Woof!".into(), Color::new(1.0, 1.0, 1.0, 1.0)));
                        }
                    }
                }
                None => pet.target = None,
            }
        }
        // move: towards the target, or heel beside the player
        let goal = pet.target.unwrap_or(ppos + vec2(-28.0 * self.player.face, 12.0));
        let d = goal - pet.pos;
        let len = d.length();
        let slack = if pet.target.is_some() { 4.0 } else { 18.0 };
        pet.moving = len > slack;
        if pet.moving {
            let sp = if pet.target.is_some() { speed } else { (len * 4.0).min(speed) };
            pet.pos += d / len * (sp * dt).min(len);
            pet.walk_t += dt * 16.0;
            if d.x.abs() > 1.0 {
                pet.face = d.x.signum();
            }
        } else if (self.player.pos - pet.pos).x.abs() > 2.0 {
            pet.face = (self.player.pos - pet.pos).x.signum();
        }
        self.pet = Some(pet);
    }

    fn random_wild_spot(&mut self, min_d: f32, max_d: f32) -> Option<Vec2> {
        for _ in 0..40 {
            let z = self.rng.int(NZ as u32) as usize;
            if !self.zones[z] {
                continue;
            }
            let r = zone_rect(z);
            let inner = Rect::new(r.x + 70.0, r.y + 70.0, r.w - 140.0, r.h - 140.0);
            let p = self.rng.in_rect(inner);
            let d = p.distance(HEARTH);
            if d < min_d || d > max_d || !self.in_unlocked(p) {
                continue;
            }
            if self.nodes.iter().any(|n| n.alive() && n.pos.distance(p) < 45.0) {
                continue;
            }
            // never inside the camp itself (queue, tents, huts, stations)
            if Rect::new(-620.0, -260.0, 1420.0, 760.0).contains(p) {
                continue;
            }
            if PADS.iter().any(|pd| pd.pos.distance(p) < 70.0) {
                continue;
            }
            return Some(p);
        }
        None
    }

    fn update_strangers(&mut self, dt: f32) {
        if self.tut.bought {
            self.stranger_t -= dt * (1.0 + 0.2 * self.hero(H_TRACKER));
            if self.stranger_t <= 0.0 {
                self.stranger_t = self.rng.range(35.0, 65.0);
                let frozen = self.strangers.iter().filter(|s| s.state == StrState::Frozen).count();
                if frozen < 2 {
                    if let Some(p) = self.random_wild_spot(430.0, 1500.0) {
                        let coat = self.rng.int(6) as u8;
                        self.strangers.push(Stranger { pos: p, thaw: 0.0, state: StrState::Frozen, coat, walk_t: 0.0, face: 1.0, t: 0.0, target: p, gone: false });
                    }
                }
            }
        }
        let ppos = self.player.pos;
        let follow_speed = self.speed() * 1.08;
        let mut lead = ppos;
        let price = self.price();
        let wr = warm_radius(self.hearth.level);
        for i in 0..self.strangers.len() {
            let s = &mut self.strangers[i];
            s.t += dt;
            match s.state {
                StrState::Frozen => {
                    if ppos.distance(s.pos) < 62.0 {
                        let before = s.thaw;
                        s.thaw = (s.thaw + dt / 1.5).min(1.0);
                        if (before * 6.0) as i32 != (s.thaw * 6.0) as i32 {
                            self.sounds.push(Snd::Pop(s.thaw));
                        }
                    } else {
                        s.thaw = (s.thaw - dt * 0.25).max(0.0);
                    }
                    if s.thaw >= 1.0 {
                        s.state = StrState::Following;
                        let p = s.pos;
                        self.sounds.push(Snd::Rescue);
                        self.fx.push(Fx::Puff(p + vec2(0.0, -25.0), Color::new(0.75, 0.92, 1.0, 1.0), 22));
                        self.fx.push(Fx::Text(p + vec2(0.0, -70.0), "Rescued!".into(), Color::new(0.6, 0.95, 1.0, 1.0)));
                        self.fx.push(Fx::Vibrate(80));
                    }
                }
                StrState::Following => {
                    let d = lead - s.pos;
                    let len = d.length();
                    let gap = 30.0;
                    if len > gap {
                        let sp = follow_speed * ((len - gap) / 40.0).clamp(0.2, 1.4);
                        let step = (sp * dt).min(len - gap);
                        s.pos += d / len * step;
                        s.walk_t += dt * 9.0;
                        if d.x.abs() > 2.0 {
                            s.face = d.x.signum();
                        }
                    }
                    lead = s.pos;
                    if s.pos.distance(HEARTH) < wr {
                        s.state = StrState::Home;
                        s.t = 0.0;
                        let reward = ((price * 12) as f32 * (1.0 + 0.15 * self.heroes[H_TRACKER] as f32)) as u64;
                        self.stars += 1;
                        self.coin_pile += reward;
                        self.stats.coins_earned += reward;
                        self.stats.rescued += 1;
                        let p = s.pos;
                        self.fx.push(Fx::Text(p + vec2(0.0, -70.0), format!("Safe! +{reward}"), Color::new(1.0, 0.85, 0.2, 1.0)));
                        self.fx.push(Fx::Ring(p, Color::new(1.0, 0.8, 0.4, 1.0)));
                        self.sounds.push(Snd::Level);
                        if self.residents + self.incoming_residents < self.tent_cap {
                            self.incoming_residents += 1;
                            let ti = (self.residents + self.incoming_residents - 1) as usize / 3;
                            s.target = tent_pos(ti) + vec2(0.0, 20.0);
                        } else {
                            s.target = QUEUE0 + vec2(500.0, 200.0);
                            s.face = 1.0;
                        }
                    }
                }
                StrState::Home => {
                    let d = s.target - s.pos;
                    let len = d.length();
                    if len > 4.0 {
                        s.pos += d / len * (110.0 * dt).min(len);
                        s.walk_t += dt * 8.0;
                        if d.x.abs() > 2.0 {
                            s.face = d.x.signum();
                        }
                    } else {
                        s.gone = true;
                        if s.target.x < 700.0 {
                            self.incoming_residents = self.incoming_residents.saturating_sub(1);
                            self.residents += 1;
                        }
                    }
                }
            }
        }
        self.strangers.retain(|s| !s.gone);
    }

    fn update_crates(&mut self, dt: f32) {
        if self.hearth.level >= 2 {
            self.crate_t -= dt * (1.0 + 0.2 * self.hero(H_TRACKER));
            if self.crate_t <= 0.0 {
                self.crate_t = self.rng.range(80.0, 140.0);
                if self.crates.len() < 2 {
                    if let Some(p) = self.random_wild_spot(260.0, 1400.0) {
                        self.crates.push(Crate { pos: p, z: 520.0, landed: false, t: 0.0, opened: false, open_t: 0.0 });
                        self.fx.push(Fx::Text(self.player.pos + vec2(0.0, -90.0), "Supply drop incoming!".into(), Color::new(1.0, 0.75, 0.35, 1.0)));
                    }
                }
            }
        }
        let ppos = self.player.pos;
        let price = self.price();
        for i in 0..self.crates.len() {
            let c = &mut self.crates[i];
            c.t += dt;
            if !c.landed {
                c.z -= 75.0 * dt;
                if c.z <= 0.0 {
                    c.z = 0.0;
                    c.landed = true;
                    let p = c.pos;
                    self.fx.push(Fx::Puff(p, Color::new(1.0, 1.0, 1.0, 1.0), 16));
                    self.sounds.push(Snd::Hit);
                }
            } else if !c.opened {
                if ppos.distance(c.pos) < 48.0 {
                    c.opened = true;
                    let p = c.pos;
                    let reward = ((price * 25) as f32 * (1.0 + 0.15 * self.heroes[H_TRACKER] as f32)) as u64;
                    self.stars += 2;
                    self.coins += reward;
                    self.stats.coins_earned += reward;
                    self.stats.crates += 1;
                    self.sounds.push(Snd::Crate);
                    self.fx.push(Fx::CoinBurst(p, 20));
                    self.fx.push(Fx::Toast("SUPPLY CRATE!".into(), format!("+{reward} coins and supplies")));
                    self.fx.push(Fx::Ring(p, Color::new(1.0, 0.85, 0.3, 1.0)));
                    self.fx.push(Fx::Vibrate(120));
                    // supplies spill out
                    for k in 0..10 {
                        let it = if k % 2 == 0 { Item::Log } else { Item::Cooked };
                        let d = self.rng.dir();
                        let sp = self.rng.range(60.0, 140.0);
                        self.pickups.push(Pickup { pos: p, z: 20.0, vz: self.rng.range(160.0, 260.0), vel: d * sp, item: it, delay: 0.5, age: 0.0 });
                    }
                }
            } else {
                c.open_t += dt;
            }
        }
        self.crates.retain(|c| !(c.opened && c.open_t > 1.0) && !(c.landed && !c.opened && c.t > CRATE_LIFETIME));
    }

    fn quest_stat(&self, k: QKind) -> u64 {
        match k {
            QKind::Serve => self.stats.served,
            QKind::Hunt => self.stats.kills,
            QKind::Fuel => self.stats.logs,
            QKind::Rescue => self.stats.rescued,
            QKind::Crate => self.stats.crates,
            QKind::Earn => self.stats.coins_earned,
        }
    }

    fn new_quest(&mut self) -> Quest {
        let lv = self.hearth.level as u64;
        let price = self.price();
        let used: Vec<QKind> = self.quests.iter().map(|q| q.kind).collect();
        let mut pool: Vec<QKind> = vec![QKind::Serve, QKind::Hunt, QKind::Fuel, QKind::Earn];
        if lv >= 2 {
            pool.push(QKind::Rescue);
            pool.push(QKind::Crate);
        }
        pool.retain(|k| !used.contains(k));
        let kind = pool[self.rng.int(pool.len() as u32) as usize];
        let (target, reward) = match kind {
            QKind::Serve => {
                let t = 8 + 4 * lv;
                (t, t * price)
            }
            QKind::Hunt => {
                let t = 5 + 3 * lv;
                (t, t * price)
            }
            QKind::Fuel => {
                let t = 40 + 60 * lv;
                (t, t * price / 6)
            }
            QKind::Rescue => {
                let t = 1 + lv / 4;
                (t, t * price * 30)
            }
            QKind::Crate => (1, price * 30),
            QKind::Earn => {
                let t = (price * 40 * lv).max(100) / 10 * 10;
                (t, t / 6)
            }
        };
        let base = self.quest_stat(kind);
        Quest { kind, target, base, reward, done_t: 0.0 }
    }

    pub fn quest_progress(&self, q: &Quest) -> u64 {
        self.quest_stat(q.kind).saturating_sub(q.base).min(q.target)
    }

    fn update_quests(&mut self, dt: f32) {
        if !self.tut.bought {
            return;
        }
        while self.quests.len() < 3 {
            let q = self.new_quest();
            self.quests.push(q);
        }
        for i in 0..self.quests.len() {
            if self.quests[i].done_t > 0.0 {
                self.quests[i].done_t += dt;
                if self.quests[i].done_t > 2.2 {
                    let q = self.new_quest_replacing(i);
                    self.quests[i] = q;
                }
                continue;
            }
            if self.quest_progress(&self.quests[i]) >= self.quests[i].target {
                self.quests[i].done_t = 0.001;
                let reward = self.quests[i].reward;
                self.coins += reward;
                self.stats.quests += 1;
                self.stars += 2 + self.hearth.level as u64 / 4;
                let p = self.player.pos;
                self.sounds.push(Snd::Quest);
                self.fx.push(Fx::CoinBurst(p, 14));
                self.fx.push(Fx::Text(p + vec2(0.0, -95.0), format!("Quest complete! +{reward}"), Color::new(0.55, 1.0, 0.55, 1.0)));
                self.fx.push(Fx::Vibrate(100));
            }
        }
    }

    fn new_quest_replacing(&mut self, i: usize) -> Quest {
        let old = self.quests.remove(i);
        let q = self.new_quest();
        self.quests.insert(i, Quest { kind: old.kind, target: 0, base: 0, reward: 0, done_t: 0.0 });
        q
    }

    pub fn obstacles(&self) -> Vec<(Vec2, f32)> {
        let mut v = vec![(HEARTH, 46.0), (COUNTER, 32.0)];
        for g in &self.grills {
            v.push((g.pos, 30.0));
        }
        for n in &self.nodes {
            if n.alive() {
                v.push((n.pos, n.kind.radius() * 0.75));
            }
        }
        if self.workers.iter().any(|w| w.kind == WKind::Lumber) {
            v.push((LUMBER_HUT, 44.0));
        }
        if self.workers.iter().any(|w| w.kind == WKind::Hunter) {
            v.push((HUNTER_LODGE, 44.0));
        }
        if self.workers.iter().any(|w| w.kind == WKind::Runner) {
            v.push((RUNNER_SHACK, 40.0));
        }
        if self.workers.iter().any(|w| w.kind == WKind::Fisher) {
            v.push((FISHER_HUT, 44.0));
        }
        if self.workers.iter().any(|w| w.kind == WKind::Miner) {
            v.push((MINER_HUT, 44.0));
        }
        v
    }

    fn update_player(&mut self, input: &Input, dt: f32) {
        let speed = self.speed();
        let mut dir = input.dir;
        if dir.length() > 1.0 {
            dir = dir.normalize();
        }
        let target_v = dir * speed;
        let prev_v = self.player.vel;
        // snappy: ~95% of target velocity within 0.1s, near-instant stops
        let rate = if dir.length() < 0.05 { 34.0 } else { 26.0 };
        self.player.vel = prev_v + (target_v - prev_v) * (1.0 - (-rate * dt).exp());
        let accel_x = (self.player.vel.x - prev_v.x) / dt.max(1e-4);

        // stack lean spring: leans opposite to acceleration
        let p = &mut self.player;
        let stiff = 40.0;
        let damp = 7.0;
        p.lean_v += (-p.lean * stiff - p.lean_v * damp - accel_x * 0.0009) * dt;
        p.lean += p.lean_v * dt;
        p.lean = p.lean.clamp(-0.6, 0.6);

        if self.player.vel.length() > 5.0 {
            self.step_acc += self.player.vel.length() * dt;
            if self.step_acc > 40.0 {
                self.step_acc = 0.0;
                self.snd(Snd::Step);
            }
            self.player.walk_t += dt * (6.0 + self.player.vel.length() / 25.0);
            if self.player.vel.x.abs() > 4.0 {
                self.player.face = self.player.vel.x.signum();
            }
        }
        let old = self.player.pos;
        let step = self.player.vel * dt;
        let mut np = old + step;
        // zone clamp, per axis for sliding
        if !self.in_unlocked(np) {
            let tx = vec2(old.x + step.x, old.y);
            let ty = vec2(old.x, old.y + step.y);
            np = if self.in_unlocked(tx) {
                tx
            } else if self.in_unlocked(ty) {
                ty
            } else {
                old
            };
        }
        for (c, r) in self.obstacles() {
            let d = np - c;
            let min = r + PLAYER_R;
            let len = d.length();
            if len < min && len > 0.001 {
                np = c + d / len * min;
            }
        }
        if !self.in_unlocked(np) {
            np = old;
        }
        self.player.pos = np;

        // attacks
        self.player.swing -= dt;
        self.player.swing_anim = (self.player.swing_anim - dt * 4.0).max(0.0);
        self.player.hurt = (self.player.hurt - dt).max(0.0);
        if self.player.swing <= 0.0 {
            let full = self.player.stack.len() + self.inbound_player() >= self.cap();
            let pos = self.player.pos;
            let reach = 34.0;
            let mut best: Option<(bool, usize, f32)> = None;
            for (i, a) in self.animals.iter().enumerate() {
                if !a.alive || !self.in_unlocked(a.pos) {
                    continue;
                }
                let d = a.pos.distance(pos) - a.kind.radius();
                if d < reach && best.map(|b| d < b.2).unwrap_or(true) {
                    best = Some((true, i, d));
                }
            }
            if best.is_none() && !full {
                for (i, n) in self.nodes.iter().enumerate() {
                    if !n.alive() {
                        continue;
                    }
                    let d = n.pos.distance(pos) - n.kind.radius();
                    if d < reach && best.map(|b| d < b.2).unwrap_or(true) {
                        best = Some((false, i, d));
                    }
                }
            }
            if let Some((is_animal, i, _)) = best {
                let dmg = AXE_DMG[self.axe_lv];
                let tp = if is_animal { self.animals[i].pos } else { self.nodes[i].pos };
                self.player.swing = SWING[self.axe_lv];
                self.player.swing_anim = 1.0;
                self.player.swing_dir = (tp - pos).normalize_or_zero();
                if (tp.x - pos.x).abs() > 3.0 {
                    self.player.face = (tp.x - pos.x).signum();
                }
                if is_animal {
                    self.hit_animal(i, dmg as f32, pos);
                } else {
                    self.hit_node(i, dmg);
                }
            }
        }
    }

    pub fn hit_node(&mut self, i: usize, dmg: i32) {
        let n = &mut self.nodes[i];
        let d = dmg.min(n.hp);
        n.hp -= d;
        n.shake = 1.0;
        let item = n.kind.item();
        let mut count = d as u32 * n.kind.per_hp();
        let wood_lv = self.heroes[H_WOODSMAN] as f32;
        if wood_lv > 0.0 && self.rng.f() < 0.12 * wood_lv {
            count += 1;
        }
        let n = &mut self.nodes[i];
        let pos = n.pos;
        let dead = n.hp <= 0;
        if dead {
            n.regrow = n.kind.regrow();
        }
        for _ in 0..count {
            self.spawn_pickup(pos + vec2(0.0, 4.0), item, 0.12);
        }
        self.snd(Snd::Chop);
        let c = if item == Item::Coal { Color::new(0.3, 0.3, 0.35, 1.0) } else { Color::new(0.55, 0.4, 0.25, 1.0) };
        self.fx.push(Fx::Puff(pos + vec2(0.0, -10.0), c, 4));
        if dead {
            self.fx.push(Fx::Puff(pos + vec2(0.0, -30.0), Color::new(1.0, 1.0, 1.0, 1.0), 10));
        }
    }

    pub fn hit_animal(&mut self, i: usize, dmg: f32, from: Vec2) {
        if self.animals[i].kind == Beast::Raging {
            self.hunt.dmg += dmg.min(self.animals[i].hp.max(0.0));
        }
        let a = &mut self.animals[i];
        a.hp -= dmg;
        a.flash = 1.0;
        let push = (a.pos - from).normalize_or_zero();
        if !a.kind.is_boss() {
            a.vel += push * 120.0;
        }
        let pos = a.pos;
        let kind = a.kind;
        let dead = a.hp <= 0.0;
        if dead {
            a.alive = false;
            a.windup = 0.0;
            a.respawn = match kind {
                Beast::Boss => 240.0,
                Beast::Yeti => 300.0,
                Beast::Raging => f32::INFINITY,
                Beast::Bear | Beast::Moose => 30.0,
                _ => 12.0,
            };
        }
        self.snd(Snd::Hit);
        self.fx.push(Fx::Puff(pos, Color::new(1.0, 1.0, 1.0, 1.0), 3));
        if dead {
            self.stats.kills += 1;
            if kind.is_boss() {
                self.stats.boss_kills += 1;
                self.stars += if kind == Beast::Yeti { 12 } else { 8 };
                if kind == Beast::Yeti {
                    self.fx.push(Fx::Toast("THE YETI FALLS!".into(), "Crystals and a mountain of meat!".into()));
                    for _ in 0..24 {
                        self.spawn_pickup(pos, Item::Crystal, 0.3);
                    }
                } else {
                    self.fx.push(Fx::Toast("FROSTJAW DEFEATED!".into(), "A mountain of meat!".into()));
                }
                self.fx.push(Fx::Shake(1.0));
                self.fx.push(Fx::Vibrate(300));
                self.snd(Snd::Roar);
            }
            self.snd(Snd::Kill);
            self.fx.push(Fx::Puff(pos, Color::new(0.9, 0.95, 1.0, 1.0), 14));
            for _ in 0..kind.meat() {
                self.spawn_pickup(pos, Item::Raw, 0.2);
            }
        }
    }

    fn spawn_pickup(&mut self, pos: Vec2, item: Item, delay: f32) {
        if self.pickups.len() > 1500 {
            return;
        }
        let d = self.rng.dir();
        let sp = self.rng.range(30.0, 110.0);
        let vz = self.rng.range(140.0, 260.0);
        self.pickups.push(Pickup { pos, z: 10.0, vz, vel: d * sp, item, delay, age: 0.0 });
    }

    fn spill(&mut self, n: usize) {
        let mut spilled = 0;
        for _ in 0..n {
            if let Some(it) = self.player.stack.pop() {
                let pos = self.player.pos;
                let d = self.rng.dir();
                let h = stack_top_h(self.player.stack.len());
                self.pickups.push(Pickup {
                    pos,
                    z: h,
                    vz: 120.0,
                    vel: d * self.rng.range(80.0, 180.0),
                    item: it,
                    delay: 1.2,
                    age: 0.0,
                });
                spilled += 1;
            }
        }
        if spilled > 0 {
            self.snd(Snd::Spill);
            self.fx.push(Fx::Shake(0.35));
            self.fx.push(Fx::Vibrate(60));
            let p = self.player.pos;
            self.text(p + vec2(0.0, -40.0), format!("-{spilled}"), Color::new(1.0, 0.3, 0.3, 1.0));
        }
    }

    fn update_pickups(&mut self, dt: f32) {
        let cap = self.cap();
        let magnet = self.magnet();
        let mut inbound = self.inbound_player();
        let ppos = self.player.pos;
        let mut i = 0;
        while i < self.pickups.len() {
            let pk = &mut self.pickups[i];
            pk.age += dt;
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
            } else {
                pk.vel *= (1.0 - 6.0 * dt).max(0.0);
                pk.pos += pk.vel * dt;
            }
            if pk.age > 120.0 {
                self.pickups.swap_remove(i);
                continue;
            }
            // player magnet
            if pk.delay <= 0.0 && pk.pos.distance(ppos) < magnet && self.player.stack.len() + inbound < cap {
                let it = pk.item;
                let from = pk.pos;
                let from_h = pk.z;
                self.pickups.swap_remove(i);
                self.player.stack.push(it);
                inbound += 1;
                self.flyers.push(Flyer { item: Some(it), from, from_h, to: FlyTo::Player, t: 0.0, dur: 0.28 });
                let fill = self.player.stack.len() as f32 / cap as f32;
                self.snd(Snd::Pop(fill));
                if it == Item::Raw && !self.tut.cooked {
                    // nothing; tutorial advances at grill
                }
                continue;
            }
            i += 1;
        }
    }

    fn xfer_rate(n: usize) -> f32 {
        (10.0 + n as f32 * 1.2).min(900.0)
    }

    /// Remove the top-most item of a kind from the player's stack.
    fn take_from_stack(stack: &mut Vec<Item>, pred: impl Fn(Item) -> bool) -> Option<(Item, usize)> {
        let idx = stack.iter().rposition(|&i| pred(i))?;
        Some((stack.remove(idx), idx))
    }

    fn update_stations(&mut self, dt: f32) {
        let ppos = self.player.pos;
        let n = self.player.stack.len();
        let at_station = ppos.distance(HEARTH) < 100.0 || ppos.distance(COUNTER) < 80.0 || self.grills.iter().any(|g| ppos.distance(g.pos) < 72.0);
        self.player.unload_peak = if at_station { self.player.unload_peak.max(n) } else { 0 };
        let rate = Self::xfer_rate(self.player.unload_peak.max(n));
        let mut budget_used = false;
        self.player.xfer += dt * rate;
        let mut did = false;

        // hearth: logs + coal
        if ppos.distance(HEARTH) < 100.0 {
            while self.player.xfer >= 1.0 {
                let Some((it, idx)) = Self::take_from_stack(&mut self.player.stack, |i| i.fuel() > 0.0) else { break };
                self.player.xfer -= 1.0;
                did = true;
                let h = SHOULDER_H + (idx / stack_cols(n).max(1)) as f32 * ITEM_H;
                self.flyers.push(Flyer { item: Some(it), from: ppos, from_h: h, to: FlyTo::At(HEARTH, 30.0), t: 0.0, dur: 0.35 });
                self.feed_hearth(it);
                self.snd(Snd::Drop);
            }
            budget_used = true;
        }
        // grills: raw in, cooked out
        for gi in 0..self.grills.len() {
            let gp = self.grills[gi].pos;
            if ppos.distance(gp) >= 72.0 {
                continue;
            }
            budget_used = true;
            while self.player.xfer >= 1.0 {
                let Some((it, idx)) = Self::take_from_stack(&mut self.player.stack, |i| i.grillable()) else { break };
                self.player.xfer -= 1.0;
                did = true;
                let h = SHOULDER_H + (idx / stack_cols(n).max(1)) as f32 * ITEM_H;
                self.flyers.push(Flyer { item: Some(it), from: ppos, from_h: h, to: FlyTo::At(gp, 22.0), t: 0.0, dur: 0.3 });
                self.grills[gi].raw += if it == Item::Fish { 2 } else { 1 };
                self.snd(Snd::Drop);
            }
            let cap = self.cap();
            while self.player.xfer >= 1.0 && self.grills[gi].cooked > 0 && self.player.stack.len() + self.inbound_player() < cap {
                self.player.xfer -= 1.0;
                did = true;
                self.grills[gi].cooked -= 1;
                self.player.stack.push(Item::Cooked);
                self.flyers.push(Flyer { item: Some(Item::Cooked), from: gp + vec2(0.0, 26.0), from_h: 10.0, to: FlyTo::Player, t: 0.0, dur: 0.25 });
                let fill = self.player.stack.len() as f32 / cap as f32;
                self.snd(Snd::Pop(fill));
            }
        }
        // counter: cooked in
        if ppos.distance(COUNTER) < 80.0 {
            budget_used = true;
            while self.player.xfer >= 1.0 {
                let Some((it, idx)) = Self::take_from_stack(&mut self.player.stack, |i| i == Item::Cooked) else { break };
                self.player.xfer -= 1.0;
                did = true;
                let h = SHOULDER_H + (idx / stack_cols(n).max(1)) as f32 * ITEM_H;
                self.flyers.push(Flyer { item: Some(it), from: ppos, from_h: h, to: FlyTo::At(COUNTER, 26.0), t: 0.0, dur: 0.3 });
                self.counter_meat += 1;
                self.snd(Snd::Drop);
            }
        }
        if !did || !budget_used {
            self.player.xfer = self.player.xfer.min(1.0);
        }

        // coin pile
        if ppos.distance(COIN_PILE) < 62.0 && self.coin_pile > 0 {
            let rate = (15.0 + self.coin_pile as f32 * 1.5).min(5000.0);
            self.player.coin_xfer += dt * rate;
            let take = (self.player.coin_xfer as u64).min(self.coin_pile);
            if take > 0 {
                self.player.coin_xfer -= take as f32;
                self.coin_pile -= take;
                self.coins += take;
                self.tut.got_coins = true;
                let visual = take.min(6);
                for _ in 0..visual {
                    if self.flyers.len() < 500 {
                        let off = vec2(self.rng.range(-14.0, 14.0), self.rng.range(-8.0, 8.0));
                        self.flyers.push(Flyer { item: None, from: COIN_PILE + off, from_h: 6.0, to: FlyTo::Player, t: 0.0, dur: 0.3 });
                    }
                }
                self.snd(Snd::Coin);
            }
        } else {
            self.player.coin_xfer = 0.0;
        }
    }

    fn feed_hearth(&mut self, it: Item) {
        let cap = fuel_cap(self.hearth.level);
        self.hearth.fuel = (self.hearth.fuel + it.fuel()).min(cap);
        self.hearth.xp += it.fuel() as u64;
        self.stats.logs += 1;
        self.tut.fed_hearth = true;
        while let Some(need) = self.xp_need() {
            if self.hearth.xp < need {
                break;
            }
            self.hearth.xp -= need;
            self.hearth.level += 1;
            let lv = self.hearth.level;
            self.stars += lv as u64;
            self.hearth.fuel = fuel_cap(lv);
            self.snd(Snd::Level);
            self.fx.push(Fx::Ring(HEARTH, Color::new(1.0, 0.7, 0.2, 1.0)));
            self.fx.push(Fx::Vibrate(200));
            if lv >= MAX_LEVEL {
                self.thaw = true;
                self.snd(Snd::Thaw);
                self.fx.push(Fx::Toast("THE THAW!".into(), "The hearth burns so bright the snow melts!".into()));
            } else {
                let unlock = ZONES.iter().find(|z| z.level == lv).map(|z| format!("{} can be unlocked", z.name));
                self.fx.push(Fx::Toast(format!("HEARTH LEVEL {lv}"), unlock.unwrap_or_else(|| "Warmer camp, hungrier survivors".into())));
            }
        }
    }

    fn update_pads(&mut self, dt: f32) {
        let ppos = self.player.pos;
        let mut on = None;
        for i in 0..PADS.len() {
            if !self.pad_ready(i) {
                continue;
            }
            let d = ppos - PADS[i].pos;
            let half = if matches!(PADS[i].effect, Effect::Zone(_)) { PAD_HALF * 1.3 } else { PAD_HALF };
            if d.x.abs() < half && d.y.abs() < half {
                on = Some(i);
                break;
            }
        }
        let Some(i) = on else {
            self.player.pad_xfer = 0.0;
            return;
        };
        if self.coins == 0 {
            return;
        }
        let remaining = self.pad_cost(i) - self.pad_paid[i];
        // drain the whole cost in about 1.6 seconds, minimum 20/s
        let rate = (self.pad_cost(i) as f32 / 1.6).max(20.0);
        self.player.pad_xfer += dt * rate;
        let pay = (self.player.pad_xfer as u64).min(remaining).min(self.coins);
        if pay == 0 {
            return;
        }
        self.player.pad_xfer -= pay as f32;
        self.coins -= pay;
        self.pad_paid[i] += pay;
        if self.flyers.len() < 500 {
            self.flyers.push(Flyer { item: None, from: ppos, from_h: 40.0, to: FlyTo::At(PADS[i].pos, 0.0), t: 0.0, dur: 0.3 });
        }
        self.snd(Snd::Pay);
        if self.pad_paid[i] >= self.pad_cost(i) {
            self.complete_pad(i, true);
        }
    }

    pub fn complete_pad(&mut self, i: usize, announce: bool) {
        self.pad_done[i] = true;
        self.pad_paid[i] = self.pad_cost(i);
        let def = &PADS[i];
        match def.effect {
            Effect::Pack(l) => self.pack_lv = self.pack_lv.max(l),
            Effect::Boots(l) => self.boots_lv = self.boots_lv.max(l),
            Effect::Axe(l) => self.axe_lv = self.axe_lv.max(l),
            Effect::Grill => {
                let n = self.grills.len();
                if n < GRILL_POS.len() {
                    self.grills.push(Grill { pos: GRILL_POS[n], raw: 0, cooked: 0, cook_t: 0.0 });
                }
            }
            Effect::Worker(k) => {
                let home = match k {
                    WKind::Lumber => LUMBER_HUT,
                    WKind::Hunter => HUNTER_LODGE,
                    WKind::Runner => RUNNER_SHACK,
                    WKind::Miner => MINER_HUT,
                    WKind::Fisher => FISHER_HUT,
                };
                self.workers.push(Worker {
                    kind: k,
                    home,
                    pos: home + vec2(0.0, 40.0),
                    stack: Vec::new(),
                    target: None,
                    swing: 0.0,
                    swing_anim: 0.0,
                    walk_t: 0.0,
                    face: 1.0,
                    moving: false,
                    xfer: 0.0,
                    delivering: false,
                });
            }
            Effect::Tent(n) => self.tent_cap += n,
            Effect::Zone(z) => self.zones[z] = true,
            Effect::NewCamp => self.journey = true,
            Effect::Pet => {
                self.pet = Some(Pet { pos: PADS[i].pos, face: 1.0, walk_t: 0.0, moving: false, target: None, carry: None, bark_t: 1.0, wag: 0.0 });
            }
        }
        if announce {
            self.tut.bought = true;
            self.snd(Snd::Unlock);
            self.fx.push(Fx::Ring(def.pos, Color::new(1.0, 0.85, 0.3, 1.0)));
            self.fx.push(Fx::Puff(def.pos, Color::new(1.0, 0.9, 0.5, 1.0), 18));
            self.fx.push(Fx::Vibrate(120));
            let sub = match def.effect {
                Effect::Pack(l) => format!("Carry up to {} items!", PACK[l]),
                Effect::Boots(_) => "You run faster".into(),
                Effect::Axe(_) => "Chop and hunt faster".into(),
                Effect::Grill => "Cook more meat".into(),
                Effect::Worker(WKind::Lumber) => "A lumberjack feeds the hearth".into(),
                Effect::Worker(WKind::Hunter) => "A hunter brings meat to the grills".into(),
                Effect::Worker(WKind::Runner) => "A runner serves cooked meat".into(),
                Effect::Worker(WKind::Miner) => "A miner brings coal to the hearth".into(),
                Effect::Worker(WKind::Fisher) => "A fisher brings fish to the grills".into(),
                Effect::Tent(n) => format!("Room for {n} more residents"),
                Effect::Zone(_) => "New land to explore!".into(),
                Effect::NewCamp => "A colder land awaits...".into(),
                Effect::Pet => "Your pup fetches loose items for you!".into(),
            };
            self.fx.push(Fx::Toast(format!("UNLOCKED: {}", def.label), sub));
        }
    }

    fn update_hearth(&mut self, dt: f32) {
        let mul = if self.blizzard.active > 0.0 { 3.0 } else { 1.0 };
        let was = self.hearth.fuel > 0.0;
        let colder = 1.0 + 0.12 * self.camp as f32;
        let stoked = 1.0 - 0.06 * self.hero(H_STOKER);
        self.hearth.fuel = (self.hearth.fuel - burn_rate(self.hearth.level) * mul * colder * stoked * dt).max(0.0);
        self.cold = self.hearth.fuel <= 0.0;
        if was && self.cold {
            self.fx.push(Fx::Toast("THE HEARTH WENT OUT!".into(), "Survivors are freezing - bring logs!".into()));
            self.snd(Snd::Freeze);
        }
    }

    fn update_grills(&mut self, dt: f32) {
        let ct = self.cook_time();
        for g in &mut self.grills {
            if g.raw > 0 {
                g.cook_t += dt;
                while g.cook_t >= ct && g.raw > 0 {
                    g.cook_t -= ct;
                    g.raw -= 1;
                    g.cooked += 1;
                    self.stats.meat += 1;
                    self.tut.cooked = true;
                }
            } else {
                g.cook_t = 0.0;
            }
        }
    }

    fn update_survivors(&mut self, dt: f32) {
        let lv = self.hearth.level;
        // spawning
        self.spawn_t -= dt;
        let max_q = 5 + lv as usize;
        if self.spawn_t <= 0.0 {
            self.spawn_t = (8.0 - 0.5 * lv as f32).max(2.5) * self.rng.range(0.8, 1.2);
            let group = 1 + self.rng.int(1 + lv as u32 / 3) as usize;
            for k in 0..group {
                if self.queue_len() >= max_q {
                    break;
                }
                let vip = lv >= 2 && self.rng.f() < 0.12;
                let want = 1 + self.rng.int(1 + lv as u32 / 2) + if vip { 2 } else { 0 };
                let coat = self.rng.int(6) as u8;
                self.survivors.push(Survivor {
                    pos: vec2(830.0 + k as f32 * 30.0, QUEUE0.y + self.rng.range(-20.0, 20.0)),
                    target: QUEUE0,
                    state: SState::Walking,
                    want,
                    got: 0,
                    warmth: 1.0,
                    coat,
                    t: 0.0,
                    walk_t: self.rng.range(0.0, 5.0),
                    face: -1.0,
                    gone: false,
                    frozen_once: false,
                    vip,
                });
            }
        }
        // queue targets
        let mut slot = 0;
        let cold = self.cold;
        let price = self.price();
        let mut eat_budget = true;
        for i in 0..self.survivors.len() {
            let s = &mut self.survivors[i];
            s.t += dt;
            match s.state {
                SState::Walking | SState::Queue => {
                    s.target = QUEUE0 + vec2(slot as f32 * 34.0, 0.0);
                    slot += 1;
                    if cold {
                        s.warmth = (s.warmth - dt / 9.0).max(0.0);
                    } else {
                        s.warmth = (s.warmth + dt / 2.5).min(1.0);
                    }
                    if s.warmth <= 0.0 && !s.frozen_once {
                        s.frozen_once = true;
                        self.sounds.push(Snd::Freeze);
                    }
                    if s.warmth > 0.3 {
                        s.frozen_once = false;
                    }
                }
                _ => {}
            }
            let s = &mut self.survivors[i];
            let frozen = s.warmth <= 0.0;
            if !frozen {
                let d = s.target - s.pos;
                let spd = if s.state == SState::Leaving || s.state == SState::ToTent { 110.0 } else { 90.0 };
                if d.length() > 3.0 {
                    let mv = d.normalize() * spd * dt;
                    s.pos += if mv.length() > d.length() { d } else { mv };
                    s.walk_t += dt * 8.0;
                    if d.x.abs() > 2.0 {
                        s.face = d.x.signum();
                    }
                } else if s.state == SState::Walking {
                    s.state = SState::Queue;
                }
            }
            // front of the line eats
            let s = &mut self.survivors[i];
            if s.state == SState::Queue && slot == 1 && eat_budget && !frozen && s.pos.distance(QUEUE0) < 6.0 {
                eat_budget = false;
                if self.counter_meat > 0 {
                    s.t += 0.0;
                    // eat at a steady pace
                    if s.t >= 0.18 {
                        s.t = 0.0;
                        self.counter_meat -= 1;
                        s.got += 1;
                        let pay = if s.vip { price * 3 } else { price };
                        self.coin_pile += pay;
                        self.stats.coins_earned += pay;
                        self.flyers.push(Flyer { item: Some(Item::Cooked), from: COUNTER, from_h: 26.0, to: FlyTo::At(s.pos, 30.0), t: 0.0, dur: 0.22 });
                        if self.flyers.len() < 500 {
                            self.flyers.push(Flyer { item: None, from: s.pos, from_h: 30.0, to: FlyTo::At(COIN_PILE, 4.0), t: 0.0, dur: 0.35 });
                        }
                        if s.got >= s.want {
                            s.state = SState::Happy;
                            s.t = 0.0;
                            self.stats.served += 1;
                            self.tut.served = true;
                            let p = s.pos;
                            self.sounds.push(Snd::Coin);
                            let total = price * s.want as u64 * if s.vip { 3 } else { 1 };
                            let label = if s.vip { format!("VIP +{total}") } else { format!("+{total}") };
                            self.fx.push(Fx::Text(p + vec2(0.0, -50.0), label, Color::new(1.0, 0.85, 0.2, 1.0)));
                            if s.vip {
                                self.stars += 1;
                            }
                        }
                    }
                }
            }
            let s = &mut self.survivors[i];
            match s.state {
                SState::Happy if s.t > 0.7 => {
                    if self.residents + self.incoming_residents < self.tent_cap {
                        self.incoming_residents += 1;
                        let ti = (self.residents + self.incoming_residents - 1) as usize / 3;
                        s.state = SState::ToTent;
                        s.target = tent_pos(ti) + vec2(0.0, 20.0);
                    } else {
                        s.state = SState::Leaving;
                        s.target = vec2(860.0, 300.0);
                    }
                }
                SState::ToTent if s.pos.distance(s.target) < 5.0 => {
                    s.gone = true;
                    self.incoming_residents -= 1;
                    self.residents += 1;
                }
                SState::Leaving if s.pos.distance(s.target) < 5.0 => s.gone = true,
                _ => {}
            }
        }
        self.survivors.retain(|s| !s.gone);

        // resident income
        if self.residents > 0 {
            self.income_t += dt;
            if self.income_t >= 10.0 {
                self.income_t = 0.0;
                let amt = ((self.residents as u64 * price / 2).max(1) as f32 * (1.0 + 0.12 * self.hero(H_QUARTER))) as u64;
                self.coin_pile += amt;
                self.stats.coins_earned += amt;
                self.text(COIN_PILE + vec2(0.0, -30.0), format!("+{amt} rent"), Color::new(1.0, 0.85, 0.2, 1.0));
            }
        }
    }

    fn update_animals(&mut self, dt: f32) {
        let ppos = self.player.pos;
        let player_in = self.in_unlocked(ppos);
        let mut swipes: Vec<(usize, Beast, u8, Vec2)> = Vec::new();
        let mut snds: Vec<Snd> = Vec::new();
        for i in 0..self.animals.len() {
            let a = &mut self.animals[i];
            a.flash = (a.flash - dt * 5.0).max(0.0);
            a.swipe_anim = (a.swipe_anim - dt * 3.0).max(0.0);
            if !a.alive {
                a.respawn -= dt;
                if a.respawn <= 0.0 {
                    a.alive = true;
                    a.hp = a.kind.hp();
                    a.max_hp = a.hp;
                    let p = self.rng.in_rect(a.area);
                    a.pos = p;
                    a.vel = Vec2::ZERO;
                    self.fx.push(Fx::Puff(p, Color::new(1.0, 1.0, 1.0, 1.0), 6));
                }
                continue;
            }
            let to_p = ppos - a.pos;
            let dist = to_p.length();
            let speed = a.kind.speed();
            a.wander_t -= dt;
            let mut desired = a.vel;
            match a.kind {
                Beast::Rabbit if dist < 130.0 && player_in => {
                    desired = -to_p.normalize_or_zero() * speed * 1.4;
                }
                Beast::Raging if dist < 420.0 && player_in => {
                    desired = to_p.normalize_or_zero() * speed;
                }
                Beast::Wolf | Beast::Bear if dist < 170.0 && player_in => {
                    desired = to_p.normalize_or_zero() * speed;
                }
                Beast::Boss | Beast::Yeti if dist < 260.0 && player_in => {
                    desired = to_p.normalize_or_zero() * speed;
                }
                _ => {
                    if a.wander_t <= 0.0 {
                        a.wander_t = self.rng.range(1.5, 4.0);
                        desired = if self.rng.f() < 0.35 { Vec2::ZERO } else { self.rng.dir() * speed * 0.5 };
                        a.vel = desired;
                    }
                }
            }
            if a.windup > 0.0 {
                desired = Vec2::ZERO;
                if to_p.x.abs() > 2.0 {
                    a.face = to_p.x.signum();
                }
            }
            a.vel += (desired - a.vel) * (1.0 - (-if a.windup > 0.0 { 12.0 } else { 4.0 } * dt).exp());
            let mut np = a.pos + a.vel * dt;
            // stay in area (and out of camp center)
            let ar = a.area;
            if !ar.contains(np) {
                np = vec2(np.x.clamp(ar.x, ar.x + ar.w), np.y.clamp(ar.y, ar.y + ar.h));
                a.vel = -a.vel * 0.5;
                a.wander_t = 0.0;
            }
            a.pos = np;
            if a.vel.length() > 4.0 {
                a.walk_t += dt * (4.0 + a.vel.length() / 15.0);
                if a.vel.x.abs() > 2.0 {
                    a.face = a.vel.x.signum();
                }
            }
            // telegraphed attacks: wind up (a warning zone appears), then strike
            a.swipe_cd -= dt;
            a.slam_cd -= dt;
            let k = a.kind.swipe();
            if a.windup > 0.0 {
                a.windup -= dt;
                if a.windup <= 0.0 {
                    a.windup = 0.0;
                    a.swipe_anim = 1.0;
                    let r = if a.attack == 1 { SLAM_R } else { a.kind.radius() + PLAYER_R + a.kind.reach() };
                    let hit = player_in && dist < r;
                    let amount = if a.attack == 1 { k * 2 } else { k };
                    swipes.push((if hit { amount } else { 0 }, a.kind, a.attack, a.pos));
                }
            } else if k > 0 && player_in {
                if a.kind.is_boss() && a.slam_cd <= 0.0 && dist < SLAM_R * 0.9 {
                    a.attack = 1;
                    a.windup_max = 1.3;
                    a.windup = a.windup_max;
                    a.slam_cd = 7.0;
                    a.swipe_cd = a.swipe_cd.max(1.5);
                    snds.push(Snd::Roar);
                } else if dist < a.kind.radius() + PLAYER_R + a.kind.reach() * 0.6 && a.swipe_cd <= 0.0 {
                    a.attack = 0;
                    a.windup_max = match a.kind {
                        Beast::Boss | Beast::Yeti => 0.75,
                        Beast::Bear | Beast::Moose | Beast::Raging => 0.65,
                        _ => 0.5,
                    };
                    a.windup = a.windup_max;
                    a.swipe_cd = if a.kind.is_boss() { 2.0 } else { 2.4 };
                }
            }
        }
        for s in snds {
            self.snd(s);
        }
        for (k, kind, attack, pos) in swipes {
            if attack == 1 {
                self.fx.push(Fx::Shake(0.6));
                self.fx.push(Fx::Ring(pos, Color::new(0.6, 0.85, 1.0, 1.0)));
                self.fx.push(Fx::Puff(pos, Color::new(0.92, 0.96, 1.0, 1.0), 24));
                self.snd(Snd::Hit);
            }
            if k == 0 {
                if kind != Beast::Wolf || attack == 1 {
                    let p = self.player.pos;
                    self.text(p + vec2(0.0, -60.0), "Dodged!", Color::new(0.6, 0.95, 1.0, 1.0));
                }
                continue;
            }
            if kind.is_boss() {
                self.snd(Snd::Roar);
            }
            self.player.hurt = 0.4;
            self.spill(k);
        }
    }

    fn update_nodes(&mut self, dt: f32) {
        for n in &mut self.nodes {
            n.shake = (n.shake - dt * 4.0).max(0.0);
            n.pop = (n.pop - dt * 3.0).max(0.0);
            if !n.alive() {
                n.regrow -= dt;
                if n.regrow <= 0.0 {
                    n.hp = n.kind.hp();
                    n.pop = 1.0;
                }
            }
        }
    }

    fn update_workers(&mut self, dt: f32) {
        let cap = self.worker_cap();
        let wspeed = 115.0 + 6.0 * self.hearth.level as f32;
        for wi in 0..self.workers.len() {
            let kind = self.workers[wi].kind;
            self.workers[wi].swing -= dt;
            self.workers[wi].swing_anim = (self.workers[wi].swing_anim - dt * 4.0).max(0.0);
            let wpos = self.workers[wi].pos;
            let load = self.workers[wi].stack.len() + self.inbound_worker(wi);

            // collect matching pickups nearby
            let wants = |it: Item| match kind {
                WKind::Lumber => it == Item::Log,
                WKind::Miner => it == Item::Coal || it == Item::Crystal,
                WKind::Hunter => it == Item::Raw,
                WKind::Fisher => it == Item::Fish,
                WKind::Runner => false,
            };
            if kind != WKind::Runner {
                let mut l = load;
                let mut i = 0;
                while i < self.pickups.len() && l < cap {
                    let pk = &self.pickups[i];
                    if wants(pk.item) && pk.delay <= 0.0 && pk.pos.distance(wpos) < 60.0 {
                        let from = pk.pos;
                        let fh = pk.z;
                        let wanted = pk.item;
                        self.pickups.swap_remove(i);
                        self.workers[wi].stack.push(wanted);
                        self.flyers.push(Flyer { item: Some(wanted), from, from_h: fh, to: FlyTo::Worker(wi), t: 0.0, dur: 0.28 });
                        l += 1;
                        continue;
                    }
                    i += 1;
                }
            }
            let load = self.workers[wi].stack.len();
            let full = load >= cap;

            // decide destination
            let mut dest: Option<Vec2> = None;
            let mut arrive_r = 8.0;
            match kind {
                WKind::Fisher => {
                    let deliver_to = self.grills.iter().min_by_key(|g| g.raw).map(|g| g.pos).unwrap_or(GRILL_POS[0]);
                    let hole = (0..LAKES.len()).filter(|&i| self.in_unlocked(hole_pos(i))).min_by(|&a, &b| hole_pos(a).distance(wpos).total_cmp(&hole_pos(b).distance(wpos)));
                    if full || (load > 0 && hole.is_none()) {
                        self.workers[wi].delivering = true;
                    }
                    if self.workers[wi].delivering && load == 0 {
                        self.workers[wi].delivering = false;
                    }
                    if self.workers[wi].delivering {
                        dest = Some(deliver_to);
                        arrive_r = 60.0;
                        if wpos.distance(deliver_to) < 62.0 {
                            self.workers[wi].xfer += dt * (14.0 + load as f32 * 1.5);
                            while self.workers[wi].xfer >= 1.0 {
                                self.workers[wi].xfer -= 1.0;
                                let Some(it) = self.workers[wi].stack.pop() else { break };
                                let h = stack_top_h(self.workers[wi].stack.len());
                                self.flyers.push(Flyer { item: Some(it), from: wpos, from_h: h, to: FlyTo::At(deliver_to, 24.0), t: 0.0, dur: 0.3 });
                                if let Some(g) = self.grills.iter_mut().min_by_key(|g| g.raw) {
                                    g.raw += 2;
                                }
                            }
                            if self.workers[wi].stack.is_empty() {
                                self.workers[wi].xfer = 0.0;
                                self.workers[wi].delivering = false;
                            }
                        }
                    } else if let Some(h) = hole {
                        let stand = hole_pos(h) + vec2(-30.0 + (wi % 2) as f32 * 60.0, 14.0);
                        if wpos.distance(stand) > 10.0 {
                            dest = Some(stand);
                        } else {
                            self.workers[wi].face = (hole_pos(h).x - wpos.x).signum();
                            if self.workers[wi].swing <= 0.0 {
                                self.workers[wi].swing = 1.7;
                                self.workers[wi].swing_anim = 1.0;
                                self.workers[wi].stack.push(Item::Fish);
                                self.flyers.push(Flyer { item: Some(Item::Fish), from: hole_pos(h), from_h: 4.0, to: FlyTo::Worker(wi), t: 0.0, dur: 0.4 });
                                self.stats.fish += 1;
                            }
                        }
                    } else {
                        dest = Some(self.workers[wi].home + vec2(0.0, 50.0));
                    }
                }
                WKind::Lumber | WKind::Miner | WKind::Hunter => {
                    let deliver_to = if kind == WKind::Hunter {
                        // grill with least raw
                        self.grills.iter().min_by_key(|g| g.raw).map(|g| g.pos).unwrap_or(GRILL_POS[0])
                    } else {
                        HEARTH
                    };
                    let has_target = self.workers[wi].target.is_some_and(|t| {
                        if kind == WKind::Hunter {
                            t < self.animals.len() && self.animals[t].alive && self.in_unlocked(self.animals[t].pos)
                        } else {
                            t < self.nodes.len() && self.nodes[t].alive()
                        }
                    });
                    if full || (load > 0 && !has_target && self.find_worker_target(wi).is_none()) {
                        self.workers[wi].delivering = true;
                    }
                    if self.workers[wi].delivering && load == 0 {
                        self.workers[wi].delivering = false;
                    }
                    if self.workers[wi].delivering {
                        dest = Some(deliver_to);
                        arrive_r = if kind == WKind::Hunter { 60.0 } else { 85.0 };
                        if wpos.distance(deliver_to) < arrive_r + 2.0 {
                            // deposit
                            // unload the whole stack in about a second, like the player does
                            self.workers[wi].xfer += dt * (14.0 + load as f32 * 1.5);
                            while self.workers[wi].xfer >= 1.0 {
                                self.workers[wi].xfer -= 1.0;
                                let Some(it) = self.workers[wi].stack.pop() else { break };
                                let h = stack_top_h(self.workers[wi].stack.len());
                                self.flyers.push(Flyer { item: Some(it), from: wpos, from_h: h, to: FlyTo::At(deliver_to, 24.0), t: 0.0, dur: 0.3 });
                                if kind == WKind::Hunter {
                                    if let Some(g) = self.grills.iter_mut().min_by_key(|g| g.raw) {
                                        g.raw += 1;
                                    }
                                } else {
                                    self.feed_hearth(it);
                                }
                            }
                            if self.workers[wi].stack.is_empty() {
                                self.workers[wi].xfer = 0.0;
                                self.workers[wi].delivering = false;
                            }
                        }
                    } else {
                        if !has_target {
                            self.workers[wi].target = self.find_worker_target(wi);
                        }
                        if let Some(t) = self.workers[wi].target {
                            let (tp, tr) = if kind == WKind::Hunter {
                                (self.animals[t].pos, self.animals[t].kind.radius())
                            } else {
                                (self.nodes[t].pos, self.nodes[t].kind.radius())
                            };
                            let d = tp.distance(wpos) - tr;
                            if d < 30.0 {
                                if self.workers[wi].swing <= 0.0 {
                                    self.workers[wi].swing = 0.6;
                                    self.workers[wi].swing_anim = 1.0;
                                    if (tp.x - wpos.x).abs() > 2.0 {
                                        self.workers[wi].face = (tp.x - wpos.x).signum();
                                    }
                                    if kind == WKind::Hunter {
                                        self.hit_animal(t, 1.5, wpos);
                                    } else {
                                        self.hit_node(t, 1);
                                    }
                                }
                            } else {
                                dest = Some(tp);
                                arrive_r = tr + 20.0;
                            }
                        } else {
                            dest = Some(self.workers[wi].home + vec2(0.0, 50.0));
                        }
                    }
                }
                WKind::Runner => {
                    if load == 0 {
                        // go to grill with most cooked
                        let best = self.grills.iter().enumerate().max_by_key(|(_, g)| g.cooked).map(|(i, g)| (i, g.cooked));
                        match best {
                            Some((gi, c)) if c > 0 => {
                                let gp = self.grills[gi].pos;
                                dest = Some(gp + vec2(55.0, 0.0));
                                if wpos.distance(gp) < 75.0 {
                                    let take = (self.grills[gi].cooked as usize).min(cap);
                                    self.grills[gi].cooked -= take as u32;
                                    for k in 0..take {
                                        self.workers[wi].stack.push(Item::Cooked);
                                        if k < 12 {
                                            self.flyers.push(Flyer { item: Some(Item::Cooked), from: gp, from_h: 15.0, to: FlyTo::Worker(wi), t: -(k as f32) * 0.04, dur: 0.25 });
                                        }
                                    }
                                }
                            }
                            _ => dest = Some(self.workers[wi].home + vec2(0.0, 50.0)),
                        }
                    } else {
                        dest = Some(COUNTER + vec2(-10.0, 55.0));
                        if wpos.distance(COUNTER) < 80.0 {
                            self.workers[wi].xfer += dt * 16.0;
                            while self.workers[wi].xfer >= 1.0 {
                                self.workers[wi].xfer -= 1.0;
                                let Some(it) = self.workers[wi].stack.pop() else { break };
                                let h = stack_top_h(self.workers[wi].stack.len());
                                self.flyers.push(Flyer { item: Some(it), from: wpos, from_h: h, to: FlyTo::At(COUNTER, 26.0), t: 0.0, dur: 0.3 });
                                self.counter_meat += 1;
                            }
                        }
                    }
                }
            }
            let w = &mut self.workers[wi];
            w.moving = false;
            if let Some(d) = dest {
                let v = d - w.pos;
                let len = v.length();
                if len > arrive_r.min(10.0) {
                    let step = (wspeed * dt).min(len);
                    w.pos += v / len * step;
                    w.walk_t += dt * 9.0;
                    w.moving = true;
                    if v.x.abs() > 2.0 {
                        w.face = v.x.signum();
                    }
                }
            }
        }
    }

    fn find_worker_target(&self, wi: usize) -> Option<usize> {
        let w = &self.workers[wi];
        let taken: Vec<usize> = self.workers.iter().enumerate().filter(|(j, o)| *j != wi && o.kind == w.kind).filter_map(|(_, o)| o.target).collect();
        let mut best: Option<(usize, f32)> = None;
        if w.kind == WKind::Hunter {
            for (i, a) in self.animals.iter().enumerate() {
                if !a.alive || a.kind.is_boss() || !self.in_unlocked(a.pos) || taken.contains(&i) {
                    continue;
                }
                let d = a.pos.distance(w.pos);
                if best.is_none_or(|b| d < b.1) {
                    best = Some((i, d));
                }
            }
        } else {
            let want = if w.kind == WKind::Miner { NodeKind::CoalRock } else { NodeKind::Pine };
            for (i, n) in self.nodes.iter().enumerate() {
                let ok_kind = if want == NodeKind::Pine { !n.kind.is_rock() } else { n.kind.is_rock() };
                if !n.alive() || !ok_kind || !self.zones[n.zone] || taken.contains(&i) {
                    continue;
                }
                let d = n.pos.distance(w.pos);
                if best.is_none_or(|b| d < b.1) {
                    best = Some((i, d));
                }
            }
        }
        best.map(|b| b.0)
    }

    fn update_flyers(&mut self, dt: f32) {
        for f in &mut self.flyers {
            f.t += dt / f.dur;
        }
        self.flyers.retain(|f| f.t < 1.0);
    }

    fn update_blizzard(&mut self, dt: f32) {
        if self.hearth.level < 2 {
            return;
        }
        let b = &mut self.blizzard;
        if b.active > 0.0 {
            b.active -= dt;
            if b.active <= 0.0 {
                b.timer = self.rng.range(170.0, 240.0);
                b.warned = false;
            }
            return;
        }
        b.timer -= dt;
        if b.timer < 10.0 && !b.warned {
            b.warned = true;
            self.fx.push(Fx::Toast("BLIZZARD INCOMING".into(), "The hearth will burn 3x faster - stock up!".into()));
            self.sounds.push(Snd::Blizzard);
        }
        if b.timer <= 0.0 {
            b.active = 30.0;
        }
    }

    // ───────────────────── guidance ─────────────────────

    /// The current objective text and where to point.
    pub fn objective(&self) -> Option<(String, Vec2)> {
        let logs = self.count(Item::Log) + self.count(Item::Coal);
        let raw = self.count(Item::Raw);
        let cooked = self.count(Item::Cooked);
        let fuel_frac = self.hearth.fuel / fuel_cap(self.hearth.level);
        if self.cold {
            return Some(("The hearth is out! Bring logs!".into(), HEARTH));
        }
        if self.hunt.active > 0.0 {
            if let Some(b) = self.hunt.bear {
                if self.animals[b].alive {
                    return Some(("Bear Hunt! Hit the Raging Bear".into(), self.animals[b].pos));
                }
            }
        }
        let following = self.strangers.iter().filter(|s| s.state == StrState::Following).count();
        if following > 0 {
            let who = if following == 1 { "the survivor".to_string() } else { format!("{following} survivors") };
            return Some((format!("Lead {who} to the fire"), HEARTH));
        }
        if fuel_frac < 0.2 && self.tut.bought {
            return Some(("Hearth is running low - feed it logs".into(), HEARTH));
        }
        if self.thaw {
            if let Some(i) = pad_index("journey") {
                if self.pad_visible(i) && self.coins + self.coin_pile >= self.pad_cost(i) / 2 {
                    return Some(("Journey North to found a new camp".into(), PADS[i].pos));
                }
            }
        }
        if !self.tut.fed_hearth {
            if logs >= 3 {
                return Some(("Carry the logs to the hearth".into(), HEARTH));
            }
            return self.nearest_node(NodeKind::Pine).map(|p| ("Walk into trees to chop wood".to_string(), p));
        }
        if !self.tut.cooked {
            if raw > 0 {
                return Some(("Drop the raw meat on the grill".into(), self.grills[0].pos));
            }
            if self.grills[0].raw > 0 {
                return Some(("Wait for the meat to cook".into(), self.grills[0].pos));
            }
            return self.nearest_animal().map(|p| ("Hunt rabbits for meat".to_string(), p));
        }
        if !self.tut.served {
            if cooked > 0 {
                return Some(("Serve the freezing survivors".into(), COUNTER));
            }
            if self.grills.iter().any(|g| g.cooked > 0) {
                return Some(("Pick up the cooked meat".into(), self.grills[0].pos));
            }
            if raw > 0 {
                return Some(("Drop the raw meat on the grill".into(), self.grills[0].pos));
            }
            return self.nearest_animal().map(|p| ("Hunt for more meat".to_string(), p));
        }
        if !self.tut.got_coins && self.coin_pile > 0 {
            return Some(("Collect your coins".into(), COIN_PILE));
        }
        if !self.tut.bought {
            if let Some(i) = (0..PADS.len()).find(|&i| self.pad_ready(i)) {
                if self.coins >= self.pad_cost(i) - self.pad_paid[i] {
                    return Some((format!("Stand on the pad: {}", PADS[i].label), PADS[i].pos));
                }
            }
            return Some(("Earn coins: cook and serve meat".into(), COUNTER));
        }
        None
    }

    fn nearest_node(&self, kind: NodeKind) -> Option<Vec2> {
        let p = self.player.pos;
        self.nodes.iter().filter(|n| n.alive() && n.kind == kind && self.zones[n.zone]).min_by(|a, b| a.pos.distance(p).total_cmp(&b.pos.distance(p))).map(|n| n.pos)
    }
    fn nearest_animal(&self) -> Option<Vec2> {
        let p = self.player.pos;
        self.animals
            .iter()
            .filter(|a| a.alive && !a.kind.is_boss() && self.in_unlocked(a.pos))
            .min_by(|a, b| a.pos.distance(p).total_cmp(&b.pos.distance(p)))
            .map(|a| a.pos)
    }

    // ───────────────────── save / load ─────────────────────

    pub fn to_save(&self) -> String {
        let mut s = String::new();
        s.push_str("v 1\n");
        s.push_str(&format!("coins {}\n", self.coins));
        s.push_str(&format!("pile {}\n", self.coin_pile));
        s.push_str(&format!("hearth {} {} {}\n", self.hearth.level, self.hearth.xp, self.hearth.fuel));
        s.push_str(&format!("counter {}\n", self.counter_meat));
        s.push_str(&format!("residents {}\n", self.residents));
        s.push_str(&format!("time {}\n", self.time));
        s.push_str(&format!(
            "stats {} {} {} {} {} {} {} {} {} {}\n",
            self.stats.served,
            self.stats.logs,
            self.stats.meat,
            self.stats.kills,
            self.stats.coins_earned,
            self.stats.boss_kills,
            self.stats.rescued,
            self.stats.crates,
            self.stats.quests,
            self.stats.fish
        ));
        for q in &self.quests {
            if q.done_t == 0.0 {
                s.push_str(&format!("quest {} {} {} {}\n", q.kind.idx(), q.target, q.base, q.reward));
            }
        }
        let stack: String = self.player.stack.iter().map(|i| i.code()).collect();
        s.push_str(&format!("stack {stack}\n"));
        for (i, g) in self.grills.iter().enumerate() {
            s.push_str(&format!("grill {i} {} {}\n", g.raw, g.cooked));
        }
        for (i, p) in PADS.iter().enumerate() {
            if self.pad_paid[i] > 0 {
                s.push_str(&format!("pad {} {} {}\n", p.id, self.pad_paid[i], self.pad_done[i] as u8));
            }
        }
        let t = &self.tut;
        s.push_str(&format!("camp {}\n", self.camp));
        s.push_str(&format!("stars {}\n", self.stars));
        s.push_str(&format!("fort {} {}\n", self.fort_best, self.fort_wins));
        let h = &self.heroes;
        s.push_str(&format!("heroes {} {} {} {} {} {}\n", h[0], h[1], h[2], h[3], h[4], h[5]));
        s.push_str(&format!("daily {} {}\n", self.daily_day, self.daily_streak));
        s.push_str(&format!("tut {} {} {} {} {}\n", t.fed_hearth as u8, t.cooked as u8, t.served as u8, t.got_coins as u8, t.bought as u8));
        s
    }

    pub fn load(save: &str, seed: u64) -> Option<Game> {
        let mut g = Game::new(seed);
        let mut ok = false;
        let mut grills: Vec<(usize, u32, u32)> = Vec::new();
        // first pass: pads (they rebuild structures)
        for line in save.lines() {
            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.first() == Some(&"pad") && parts.len() >= 4 {
                if let Some(i) = pad_index(parts[1]) {
                    let paid: u64 = parts[2].parse().unwrap_or(0);
                    if parts[3] == "1" {
                        g.complete_pad(i, false);
                    } else {
                        g.pad_paid[i] = paid.min(PADS[i].cost.saturating_sub(1));
                    }
                }
            }
        }
        for line in save.lines() {
            let p: Vec<&str> = line.split_whitespace().collect();
            let num = |k: usize| -> f64 { p.get(k).and_then(|v| v.parse::<f64>().ok()).unwrap_or(0.0) };
            match p.first().copied() {
                Some("v") => ok = true,
                Some("coins") => g.coins = num(1) as u64,
                Some("pile") => g.coin_pile = num(1) as u64,
                Some("hearth") => {
                    g.hearth.level = (num(1) as u8).clamp(1, MAX_LEVEL);
                    g.hearth.xp = num(2) as u64;
                    g.hearth.fuel = num(3) as f32;
                    g.thaw = g.hearth.level >= MAX_LEVEL;
                }
                Some("counter") => g.counter_meat = num(1) as u32,
                Some("residents") => g.residents = (num(1) as u32).min(g.tent_cap),
                Some("time") => g.time = num(1) as f32,
                Some("stats") => {
                    g.stats.served = num(1) as u64;
                    g.stats.logs = num(2) as u64;
                    g.stats.meat = num(3) as u64;
                    g.stats.kills = num(4) as u64;
                    g.stats.coins_earned = num(5) as u64;
                    g.stats.boss_kills = num(6) as u64;
                    g.stats.rescued = num(7) as u64;
                    g.stats.crates = num(8) as u64;
                    g.stats.quests = num(9) as u64;
                    g.stats.fish = num(10) as u64;
                }
                Some("quest") => {
                    let kind = QKind::ALL[(num(1) as usize).min(5)];
                    g.quests.push(Quest { kind, target: (num(2) as u64).max(1), base: num(3) as u64, reward: num(4) as u64, done_t: 0.0 });
                }
                Some("stack") => {
                    if let Some(s) = p.get(1) {
                        g.player.stack = s.chars().filter_map(Item::from_code).collect();
                        let cap = g.cap();
                        g.player.stack.truncate(cap);
                    }
                }
                Some("grill") => grills.push((num(1) as usize, num(2) as u32, num(3) as u32)),
                Some("camp") => {
                    g.camp = num(1) as u32;
                }
                Some("stars") => g.stars = num(1) as u64,
                Some("fort") => {
                    g.fort_best = num(1) as u32;
                    g.fort_wins = num(2) as u32;
                }
                Some("heroes") => {
                    for k in 0..6 {
                        g.heroes[k] = (num(k + 1) as u8).min(HERO_MAX);
                    }
                }
                Some("daily") => {
                    g.daily_day = num(1) as i64;
                    g.daily_streak = (num(2) as u8).min(7);
                }
                Some("tut") => {
                    g.tut.fed_hearth = num(1) > 0.0;
                    g.tut.cooked = num(2) > 0.0;
                    g.tut.served = num(3) > 0.0;
                    g.tut.got_coins = num(4) > 0.0;
                    g.tut.bought = num(5) > 0.0;
                }
                _ => {}
            }
        }
        for (i, r, c) in grills {
            if let Some(gr) = g.grills.get_mut(i) {
                gr.raw = r;
                gr.cooked = c;
            }
        }
        if ok { Some(g) } else { None }
    }

    pub fn drain_sounds(&mut self) -> Vec<Snd> {
        std::mem::take(&mut self.sounds)
    }
    pub fn drain_fx(&mut self) -> Vec<Fx> {
        std::mem::take(&mut self.fx)
    }
}

// ───────────────────────────── autoplay bot ─────────────────────────────

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Goal {
    None,
    Hearth,
    Counter,
    Coins,
    Pad(usize),
    Grill(usize),
    Chop,
    Hunt,
}

/// A greedy autoplayer. Used by the balance test and the title-screen attract mode.
pub struct Bot {
    pub goal: Goal,
    pub t: f32,
    target: Option<usize>,
    last_pos: Vec2,
    still: f32,
    detour: f32,
    detour_dir: Vec2,
    rng: Rng,
}

impl Default for Bot {
    fn default() -> Self {
        Bot { goal: Goal::None, t: 0.0, target: None, last_pos: Vec2::ZERO, still: 0.0, detour: 0.0, detour_dir: Vec2::ZERO, rng: Rng(99) }
    }
}

impl Bot {
    pub fn input(&mut self, g: &Game, dt: f32) -> Input {
        self.t += dt;
        if self.done(g) || self.t > 40.0 {
            self.goal = self.choose(g);
            self.t = 0.0;
            self.target = None;
        }
        let p = g.player.pos;
        let dest = match self.goal {
            Goal::None => None,
            Goal::Hearth => Some(HEARTH + (p - HEARTH).normalize_or_zero() * 60.0),
            Goal::Counter => Some(COUNTER + vec2(0.0, 50.0)),
            Goal::Coins => Some(COIN_PILE),
            Goal::Pad(i) => Some(PADS[i].pos),
            Goal::Grill(i) => Some(g.grills[i].pos + vec2(50.0, 0.0)),
            Goal::Chop => {
                let valid = self.target.is_some_and(|t| t < g.nodes.len() && g.nodes[t].alive());
                if !valid {
                    let want_coal = g.zones[2] && g.count(Item::Coal) < g.count(Item::Log);
                    self.target = g
                        .nodes
                        .iter()
                        .enumerate()
                        .filter(|(_, n)| n.alive() && g.zones[n.zone] && n.kind.is_rock() == want_coal)
                        .min_by(|a, b| a.1.pos.distance(p).total_cmp(&b.1.pos.distance(p)))
                        .map(|(i, _)| i)
                        .or_else(|| {
                            g.nodes
                                .iter()
                                .enumerate()
                                .filter(|(_, n)| n.alive() && g.zones[n.zone])
                                .min_by(|a, b| a.1.pos.distance(p).total_cmp(&b.1.pos.distance(p)))
                                .map(|(i, _)| i)
                        });
                }
                self.target.map(|t| g.nodes[t].pos)
            }
            Goal::Hunt => {
                let valid = self.target.is_some_and(|t| g.animals[t].alive && g.in_unlocked(g.animals[t].pos));
                if !valid {
                    let boss_ok = g.cap() >= 1000;
                    self.target = g
                        .animals
                        .iter()
                        .enumerate()
                        .filter(|(_, a)| a.alive && g.in_unlocked(a.pos) && (!a.kind.is_boss() || boss_ok))
                        .min_by(|a, b| {
                            let sa = a.1.pos.distance(p) / (a.1.kind.meat() as f32).sqrt();
                            let sb = b.1.pos.distance(p) / (b.1.kind.meat() as f32).sqrt();
                            sa.total_cmp(&sb)
                        })
                        .map(|(i, _)| i);
                }
                // also scoop up loose meat
                let loose = g.pickups.iter().filter(|pk| pk.item == Item::Raw).min_by(|a, b| a.pos.distance(p).total_cmp(&b.pos.distance(p)));
                match (loose, self.target) {
                    (Some(pk), _) if pk.pos.distance(p) < 250.0 => Some(pk.pos),
                    (_, Some(t)) => Some(g.animals[t].pos),
                    (Some(pk), None) => Some(pk.pos),
                    _ => None,
                }
            }
        };
        let mut dir = match dest {
            Some(d) if d.distance(p) > 6.0 => (d - p).normalize(),
            _ => Vec2::ZERO,
        };
        // steer around obstacles that sit between us and the destination
        if dir != Vec2::ZERO {
            let to_dest = dest.unwrap().distance(p);
            let mut steer = Vec2::ZERO;
            for (c, r) in g.obstacles() {
                let v = c - p;
                let d = v.length();
                let clear = r + PLAYER_R + 18.0;
                if d < clear + 30.0 && d < to_dest && v.dot(dir) > 0.0 {
                    let perp = vec2(-v.y, v.x) / d.max(0.01);
                    let side = if perp.dot(dir) >= 0.0 { 1.0 } else { -1.0 };
                    let lateral = (v - dir * v.dot(dir)).length();
                    if lateral < clear {
                        steer += perp * side * (1.0 - lateral / clear) * 2.0;
                    }
                }
            }
            dir = (dir + steer).normalize_or_zero();
        }
        // stuck detection: if we want to move but are not, take a random detour
        let moved = p.distance(self.last_pos);
        self.last_pos = p;
        if dir != Vec2::ZERO && moved < 0.5 {
            self.still += dt;
        } else {
            self.still = 0.0;
        }
        if self.still > 0.6 {
            self.still = 0.0;
            self.detour = 0.8;
            let side = if self.rng.f() < 0.5 { 1.0 } else { -1.0 };
            self.detour_dir = (vec2(-dir.y, dir.x) * side - dir * 0.3).normalize_or_zero();
        }
        if self.detour > 0.0 {
            self.detour -= dt;
            dir = self.detour_dir;
        }
        Input { dir }
    }

    fn done(&self, g: &Game) -> bool {
        let full = g.player.stack.len() >= g.cap();
        match self.goal {
            Goal::None => true,
            Goal::Hearth => g.player.stack.iter().all(|i| i.fuel() <= 0.0),
            Goal::Counter => g.count(Item::Cooked) == 0,
            Goal::Coins => g.coin_pile == 0,
            Goal::Pad(i) => g.pad_done[i] || g.coins == 0,
            Goal::Grill(i) => g.count(Item::Raw) + g.count(Item::Fish) == 0 && (g.grills[i].cooked == 0 || full),
            Goal::Chop | Goal::Hunt => full || (self.t > 25.0 && !g.player.stack.is_empty()),
        }
    }

    fn choose(&self, g: &Game) -> Goal {
        let logs = g.player.stack.iter().filter(|i| i.fuel() > 0.0).count();
        let raw = g.count(Item::Raw) + g.count(Item::Fish);
        let cooked = g.count(Item::Cooked);
        let cap = g.cap();
        let fuel_frac = g.hearth.fuel / fuel_cap(g.hearth.level);
        if fuel_frac < 0.15 && logs == 0 && g.player.stack.len() < cap {
            return Goal::Chop;
        }
        if logs > 0 && fuel_frac < 0.4 {
            return Goal::Hearth;
        }
        // cheapest affordable pad comes before routine chores
        let mut best: Option<(usize, u64)> = None;
        for i in 0..PADS.len() {
            if g.pad_ready(i) && PADS[i].effect != Effect::NewCamp {
                let rem = g.pad_cost(i) - g.pad_paid[i];
                if g.coins >= rem && best.is_none_or(|b| rem < b.1) {
                    best = Some((i, rem));
                }
            }
        }
        if let Some((i, _)) = best {
            return Goal::Pad(i);
        }
        if logs > 0 && logs * 2 >= g.player.stack.len() {
            return Goal::Hearth;
        }
        if cooked > 0 {
            return Goal::Counter;
        }
        if g.coin_pile > 0 && (g.coin_pile >= 20 || g.player.stack.is_empty()) {
            return Goal::Coins;
        }
        if raw > 0 {
            let gi = (0..g.grills.len()).min_by_key(|&i| g.grills[i].raw).unwrap_or(0);
            return Goal::Grill(gi);
        }
        if let Some(gi) = (0..g.grills.len()).filter(|&i| g.grills[i].cooked >= 4).max_by_key(|&i| g.grills[i].cooked) {
            if g.player.stack.len() < cap {
                return Goal::Grill(gi);
            }
        }
        if logs > 0 {
            return Goal::Hearth;
        }
        let meat_supply: u32 = g.grills.iter().map(|gr| gr.raw + gr.cooked).sum::<u32>() + g.counter_meat;
        let hungry = g.queue_len() > 0;
        if fuel_frac < 0.5 || (!hungry && meat_supply > 20) || (meat_supply > 60) {
            Goal::Chop
        } else {
            Goal::Hunt
        }
    }
}

// ───────────────────────────── tests ─────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pad_requirements_exist() {
        for p in PADS {
            for r in p.req {
                assert!(pad_index(r).is_some(), "pad {} requires missing {}", p.id, r);
            }
        }
    }

    #[test]
    fn journey_north_starts_a_better_camp() {
        let mut g = Game::new(3);
        let j = pad_index("journey").unwrap();
        assert!(!g.pad_visible(j), "hidden before the thaw");
        g.thaw = true;
        g.hearth.level = MAX_LEVEL;
        assert!(g.pad_ready(j));
        assert_eq!(g.pad_cost(j), 500000);
        g.complete_pad(j, true);
        assert!(g.journey);
        let next = Game::new_camp(3, 1).with_intro();
        assert_eq!(next.camp, 1);
        assert_eq!(next.pack_lv, 1);
        assert!(next.price() > Game::new(3).price());
        assert_eq!(next.pad_cost(j), 1000000);
        assert_eq!(next.survivors.len(), 3);
        let back = Game::load(&next.to_save(), 3).unwrap();
        assert_eq!(back.camp, 1);
    }

    fn wolf_next_to_player(g: &mut Game) -> usize {
        let i = g.animals.iter().position(|a| a.kind == Beast::Wolf).unwrap();
        let p = g.player.pos;
        let a = &mut g.animals[i];
        a.pos = p + vec2(30.0, 0.0);
        a.area = Rect::new(p.x - 400.0, p.y - 400.0, 800.0, 800.0);
        a.swipe_cd = 0.0;
        i
    }

    #[test]
    fn telegraphed_attack_hits_if_you_stand_still() {
        let mut g = Game::new(5);
        g.player.stack = vec![Item::Log; 10];
        let w = wolf_next_to_player(&mut g);
        let mut saw_windup = false;
        for _ in 0..30 {
            g.update(&Input::default(), 1.0 / 30.0);
            saw_windup |= g.animals[w].windup > 0.0;
            g.animals[w].hp = 99.0; // keep it alive despite auto-attacks
        }
        assert!(saw_windup, "wolf should telegraph");
        assert!(g.player.stack.len() < 10, "standing still gets you hit");
    }

    #[test]
    fn telegraphed_attack_can_be_dodged() {
        let mut g = Game::new(5);
        g.player.stack = vec![Item::Log; 10];
        let w = wolf_next_to_player(&mut g);
        // let the wind-up start, then run away
        for _ in 0..40 {
            let dir = if g.animals[w].windup > 0.0 || g.player.pos.x < -10.0 { vec2(-1.0, 0.0) } else { Vec2::ZERO };
            g.update(&Input { dir }, 1.0 / 30.0);
            g.animals[w].hp = 99.0;
            if g.player.pos.x < -60.0 {
                break;
            }
        }
        assert_eq!(g.player.stack.len(), 10, "running out of the zone dodges the swipe");
    }

    #[test]
    fn helpers_unload_their_whole_stack() {
        let mut g = Game::new(9);
        let i = pad_index("lumber1").unwrap();
        g.complete_pad(i, false);
        let cap = g.worker_cap();
        let mut trips = 0;
        let mut was_delivering = false;
        let mut max_dropped = 0;
        let mut before = 0;
        for _ in 0..(30 * 240) {
            g.update(&Input::default(), 1.0 / 30.0);
            let w = &g.workers[0];
            if w.delivering && !was_delivering {
                before = w.stack.len();
            }
            if !w.delivering && was_delivering {
                trips += 1;
                max_dropped = max_dropped.max(before - w.stack.len());
            }
            was_delivering = w.delivering;
        }
        assert!(trips >= 3, "lumberjack should make several trips (made {trips})");
        assert!(max_dropped >= cap, "each trip should unload the full stack (dropped {max_dropped}, cap {cap})");
    }

    #[test]
    fn rescue_thaw_follow_and_reward() {
        let mut g = Game::new(11);
        g.tut.bought = true;
        let spot = g.player.pos + vec2(0.0, -300.0);
        g.strangers.push(Stranger { pos: spot, thaw: 0.0, state: StrState::Frozen, coat: 0, walk_t: 0.0, face: 1.0, t: 0.0, target: spot, gone: false });
        g.player.pos = spot + vec2(20.0, 0.0);
        for _ in 0..60 {
            g.update(&Input::default(), 1.0 / 30.0);
        }
        assert_eq!(g.strangers[0].state, StrState::Following, "standing next to them thaws them");
        let pile = g.coin_pile;
        // walk back to the hearth; they should follow and be rewarded
        for _ in 0..(30 * 6) {
            let dir = (HEARTH + vec2(0.0, 90.0) - g.player.pos).normalize_or_zero();
            g.update(&Input { dir }, 1.0 / 30.0);
        }
        assert_eq!(g.stats.rescued, 1);
        assert!(g.coin_pile > pile);
    }

    #[test]
    fn supply_crate_lands_and_opens() {
        let mut g = Game::new(12);
        let p = g.player.pos + vec2(150.0, 0.0);
        g.crates.push(Crate { pos: p, z: 100.0, landed: false, t: 0.0, opened: false, open_t: 0.0 });
        for _ in 0..60 {
            g.update(&Input::default(), 1.0 / 30.0);
        }
        assert!(g.crates[0].landed);
        let coins = g.coins;
        g.player.pos = p;
        g.update(&Input::default(), 1.0 / 30.0);
        assert!(g.coins > coins);
        assert_eq!(g.stats.crates, 1);
    }

    #[test]
    fn quests_complete_and_refresh() {
        let mut g = Game::new(13);
        g.tut.bought = true;
        g.update(&Input::default(), 1.0 / 30.0);
        assert_eq!(g.quests.len(), 3);
        let kinds: Vec<QKind> = g.quests.iter().map(|q| q.kind).collect();
        assert!(kinds[0] != kinds[1] && kinds[1] != kinds[2] && kinds[0] != kinds[2]);
        // fake progress on the first quest
        let q = &g.quests[0];
        let (kind, target) = (q.kind, q.target);
        match kind {
            QKind::Serve => g.stats.served += target,
            QKind::Hunt => g.stats.kills += target,
            QKind::Fuel => g.stats.logs += target,
            QKind::Rescue => g.stats.rescued += target,
            QKind::Crate => g.stats.crates += target,
            QKind::Earn => g.stats.coins_earned += target,
        }
        let coins = g.coins;
        g.update(&Input::default(), 1.0 / 30.0);
        assert!(g.coins > coins, "reward paid");
        for _ in 0..(30 * 3) {
            g.update(&Input::default(), 1.0 / 30.0);
        }
        assert_eq!(g.stats.quests, 1);
        assert!(g.quests.iter().all(|q| q.done_t == 0.0 && q.target > 0), "completed quest replaced");
        let back = Game::load(&g.to_save(), 13).unwrap();
        assert_eq!(back.quests.len(), 3);
    }

    #[test]
    fn counter_has_no_maximum() {
        let mut g = Game::new(21);
        g.pack_lv = 5;
        g.player.stack = vec![Item::Cooked; 600];
        g.counter_meat = 400;
        g.player.pos = COUNTER + vec2(0.0, 50.0);
        g.survivors.clear();
        g.spawn_t = 999.0;
        for _ in 0..(30 * 4) {
            g.update(&Input::default(), 1.0 / 30.0);
        }
        assert_eq!(g.counter_meat, 1000, "every cooked item lands on the table");
        assert!(g.player.stack.is_empty());
    }

    #[test]
    fn ice_fishing_catches_fish_that_cook_double() {
        let mut g = Game::new(31);
        g.zones = [true; NZ];
        let hp = hole_pos(0);
        g.player.pos = hp + vec2(10.0, 0.0);
        for _ in 0..(30 * 4) {
            g.player.pos = hp + vec2(10.0, 0.0);
            g.update(&Input::default(), 1.0 / 30.0);
        }
        let fish = g.count(Item::Fish);
        assert!(fish >= 2, "standing at the hole lands fish (got {fish})");
        // fish count double on the grill
        g.player.stack = vec![Item::Fish; 3];
        g.player.pos = g.grills[0].pos + vec2(50.0, 0.0);
        for _ in 0..15 {
            g.update(&Input::default(), 1.0 / 30.0);
        }
        assert!(g.grills[0].raw + g.grills[0].cooked >= 6 - 1);
    }

    #[test]
    fn husky_fetches_loose_items() {
        let mut g = Game::new(32);
        g.complete_pad(pad_index("husky").unwrap(), false);
        assert!(g.pet.is_some());
        let p = g.player.pos;
        for k in 0..5 {
            g.pickups.push(Pickup { pos: p + vec2(150.0 + k as f32 * 10.0, 40.0), z: 0.0, vz: 0.0, vel: Vec2::ZERO, item: Item::Log, delay: 0.0, age: 0.0 });
        }
        for _ in 0..(30 * 8) {
            g.update(&Input::default(), 1.0 / 30.0);
        }
        assert_eq!(g.count(Item::Log), 5, "pup brought every log");
        assert!(Game::load(&g.to_save(), 32).unwrap().pet.is_some(), "pup survives save/load");
    }

    #[test]
    fn grills_have_no_maximum() {
        let mut g = Game::new(33);
        g.pack_lv = 5;
        g.player.stack = vec![Item::Raw; 500];
        g.player.pos = g.grills[0].pos + vec2(50.0, 0.0);
        for _ in 0..(30 * 2) {
            g.update(&Input::default(), 1.0 / 30.0);
        }
        assert_eq!(g.count(Item::Raw), 0, "grill takes everything");
    }

    #[test]
    fn lakes_are_clear_of_trees_and_rocks() {
        let g = Game::new(20261128);
        assert!(g.nodes.iter().all(|n| !on_lake(n.pos, 20.0)));
    }

    #[test]
    fn heroes_cost_stars_and_boost_the_camp() {
        let mut g = Game::new(41);
        let base = g.price();
        assert!(!g.upgrade_hero(H_TRADER), "no stars, no hero");
        g.stars = 1000;
        assert!(g.upgrade_hero(H_TRADER));
        assert_eq!(g.heroes[H_TRADER], 1);
        for _ in 0..10 {
            g.upgrade_hero(H_TRADER);
        }
        assert_eq!(g.heroes[H_TRADER], HERO_MAX);
        assert!(g.hero_cost(H_TRADER).is_none());
        assert!(g.price() > base);
        let ct = g.cook_time();
        g.upgrade_hero(H_COOK);
        assert!(g.cook_time() < ct);
        let back = Game::load(&g.to_save(), 41).unwrap();
        assert_eq!(back.heroes, g.heroes);
        assert_eq!(back.stars, g.stars);
    }

    #[test]
    fn daily_calendar_streaks_and_resets() {
        let mut g = Game::new(42);
        assert_eq!(g.claim_daily(20000), Some(0));
        assert_eq!(g.claim_daily(20000), None, "once per day");
        assert_eq!(g.claim_daily(20001), Some(1), "next day continues the streak");
        assert_eq!(g.claim_daily(20002), Some(2));
        assert!(g.boosts.iter().all(|b| *b > 0.0), "day 3 gives every boost");
        assert_eq!(g.claim_daily(20005), Some(0), "a missed day resets the streak");
        let stars = g.stars;
        g.daily_streak = 6;
        g.daily_day = 20009;
        assert_eq!(g.claim_daily(20010), Some(6));
        assert!(g.stars >= stars + 25);
    }

    #[test]
    fn bear_hunt_rewards_tiers() {
        let mut g = Game::new(43);
        g.tut.bought = true;
        g.hearth.level = 3;
        g.hunt.t = 0.01;
        g.update(&Input::default(), 1.0 / 30.0);
        assert!(g.hunt.active > 0.0, "hunt started");
        let b = g.hunt.bear.unwrap();
        assert_eq!(g.animals[b].kind, Beast::Raging);
        let hp = g.hunt.max;
        g.hit_animal(b, hp * 0.6, g.animals[b].pos + vec2(10.0, 0.0));
        assert_eq!(g.hunt_tier(), 2);
        let (stars, coins) = (g.stars, g.coins);
        g.hunt.active = 0.01;
        g.update(&Input::default(), 1.0 / 30.0);
        assert_eq!(g.hunt.active, 0.0);
        assert!(g.stars > stars && g.coins > coins);
        assert!(!g.animals[b].alive);
    }

    #[test]
    fn vips_pay_triple_and_orbs_boost() {
        let mut g = Game::new(44);
        g.survivors.clear();
        g.spawn_t = 999.0;
        g.counter_meat = 10;
        g.survivors.push(Survivor { pos: QUEUE0, target: QUEUE0, state: SState::Queue, want: 1, got: 0, warmth: 1.0, coat: 0, t: 0.0, walk_t: 0.0, face: -1.0, gone: false, frozen_once: false, vip: true });
        let price = g.price();
        for _ in 0..10 {
            g.update(&Input::default(), 1.0 / 30.0);
        }
        assert_eq!(g.coin_pile, price * 3);
        let speed = g.speed();
        g.orbs.push(Orb { pos: g.player.pos + vec2(5.0, 0.0), kind: Boost::Speed, t: 0.0 });
        g.update(&Input::default(), 1.0 / 30.0);
        assert!(g.speed() > speed);
    }

    #[test]
    fn save_roundtrip() {
        let mut g = Game::new(7);
        g.coins = 1234;
        g.complete_pad(0, false);
        g.player.stack = vec![Item::Log, Item::Raw, Item::Cooked];
        g.hearth.level = 3;
        let s = g.to_save();
        let h = Game::load(&s, 7).expect("load");
        assert_eq!(h.coins, 1234);
        assert_eq!(h.pack_lv, 1);
        assert_eq!(h.player.stack.len(), 3);
        assert_eq!(h.hearth.level, 3);
    }

    /// Plays the whole game with the greedy bot and prints a pacing report.
    /// Run with: cargo test --release bot_plays -- --nocapture
    #[test]
    fn bot_plays_through() {
        let mut g = Game::new(42);
        let mut bot = Bot::default();
        let dt = 1.0 / 30.0;
        let mut last_level = 1;
        let mut done_count = 0;
        let minutes = 180.0;
        let mut cold_time = 0.0;
        let mut t = 0.0;
        while t < minutes * 60.0 {
            let inp = bot.input(&g, dt);
            g.update(&inp, dt);
            g.sounds.clear();
            g.fx.clear();
            t += dt;
            if g.cold {
                cold_time += dt;
            }
            if std::env::var("BOT_TRACE").is_ok() && (t as u32) % 20 == 0 && ((t - dt) as u32) % 20 != 0 {
                println!("  t={:.0}s goal={:?} pos=({:.0},{:.0}) stack={} fuel={:.1} coins={} pile={} counter={} q={}", t, bot.goal, g.player.pos.x, g.player.pos.y, g.player.stack.len(), g.hearth.fuel, g.coins, g.coin_pile, g.counter_meat, g.queue_len());
            }
            if g.hearth.level != last_level {
                last_level = g.hearth.level;
                println!("{:6.1} min  HEARTH LEVEL {}  coins {}  served {}", t / 60.0, last_level, g.coins, g.stats.served);
            }
            let d = g.pad_done.iter().filter(|d| **d).count();
            if d != done_count {
                done_count = d;
                let last = (0..PADS.len()).filter(|&i| g.pad_done[i]).max_by_key(|&i| g.pad_paid[i]).unwrap();
                let _ = last;
                println!("{:6.1} min  pads done {:2}  (stack cap {})", t / 60.0, d, g.cap());
            }
            if g.thaw && (0..PADS.len()).all(|i| g.pad_done[i] || PADS[i].effect == Effect::NewCamp) {
                break;
            }
        }
        let missing: Vec<&str> = (0..PADS.len()).filter(|&i| !g.pad_done[i]).map(|i| PADS[i].id).collect();
        println!("missing pads: {missing:?} visible: {:?}", (0..PADS.len()).filter(|&i| g.pad_visible(i)).map(|i| PADS[i].id).collect::<Vec<_>>());
        println!(
            "END {:.1} min: level {} pads {}/{} coins {} served {} logs {} kills {} boss {} cold {:.0}s residents {}",
            t / 60.0,
            g.hearth.level,
            done_count,
            PADS.len(),
            g.coins,
            g.stats.served,
            g.stats.logs,
            g.stats.kills,
            g.stats.boss_kills,
            cold_time,
            g.residents
        );
        assert!(g.hearth.level >= 5, "bot should make real progress");
    }
}
