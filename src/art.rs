//! Procedural artwork. Every sprite in the game is drawn here from shaded
//! primitives (see gfx.rs). All functions take a screen-space ground anchor
//! `o` and a scale `s` (screen pixels per world unit); local coordinates are
//! world units with negative y pointing up. Light comes from the top-left.

use crate::gfx;
use crate::sim::{Beast, Icon, Item};
use macroquad::prelude::*;

// ───────────── palette ─────────────
pub const SNOW: Color = Color::new(0.93, 0.96, 1.0, 1.0);
pub const SNOW_SHADE: Color = Color::new(0.78, 0.85, 0.96, 1.0);
pub const SNOW_LIT: Color = Color::new(0.99, 1.0, 1.0, 1.0);
pub const SHADOW: Color = Color::new(0.25, 0.34, 0.58, 0.40);
pub const INK: Color = Color::new(0.10, 0.12, 0.20, 1.0);
pub const BARK: Color = Color::new(0.46, 0.29, 0.16, 1.0);
pub const BARK_LIGHT: Color = Color::new(0.66, 0.45, 0.26, 1.0);
pub const BARK_DARK: Color = Color::new(0.30, 0.18, 0.10, 1.0);
pub const WOOD_END: Color = Color::new(0.95, 0.80, 0.55, 1.0);
pub const PINE_DARK: Color = Color::new(0.06, 0.26, 0.26, 1.0);
pub const PINE_LIGHT: Color = Color::new(0.16, 0.47, 0.38, 1.0);
pub const STONE: Color = Color::new(0.47, 0.50, 0.58, 1.0);
pub const STONE_LIGHT: Color = Color::new(0.66, 0.69, 0.77, 1.0);
pub const GOLD: Color = Color::new(1.0, 0.76, 0.14, 1.0);
pub const GOLD_LIGHT: Color = Color::new(1.0, 0.93, 0.52, 1.0);
pub const GOLD_DARK: Color = Color::new(0.74, 0.46, 0.06, 1.0);
pub const FIRE_OUT: Color = Color::new(1.0, 0.36, 0.08, 1.0);
pub const FIRE_MID: Color = Color::new(1.0, 0.64, 0.16, 1.0);
pub const FIRE_IN: Color = Color::new(1.0, 0.96, 0.66, 1.0);
pub const RAW: Color = Color::new(0.86, 0.25, 0.32, 1.0);
pub const RAW_LIGHT: Color = Color::new(1.0, 0.66, 0.66, 1.0);
pub const COOKED: Color = Color::new(0.62, 0.32, 0.12, 1.0);
pub const COOKED_LIGHT: Color = Color::new(0.90, 0.58, 0.26, 1.0);

pub fn rgb(r: f32, g: f32, b: f32) -> Color {
    Color::new(r, g, b, 1.0)
}
pub fn mix(a: Color, b: Color, t: f32) -> Color {
    let t = t.clamp(0.0, 1.0);
    Color::new(a.r + (b.r - a.r) * t, a.g + (b.g - a.g) * t, a.b + (b.b - a.b) * t, a.a + (b.a - a.a) * t)
}
pub fn alpha(c: Color, a: f32) -> Color {
    Color::new(c.r, c.g, c.b, c.a * a)
}
pub fn darken(c: Color, k: f32) -> Color {
    Color::new(c.r * k, c.g * k, c.b * k, c.a)
}
pub fn lighten(c: Color, k: f32) -> Color {
    mix(c, WHITE, k)
}

// ───────────── local-space helpers ─────────────
#[inline]
pub fn at(o: Vec2, s: f32, x: f32, y: f32) -> Vec2 {
    vec2(o.x + x * s, o.y + y * s)
}
#[inline]
pub fn ell(o: Vec2, s: f32, x: f32, y: f32, rx: f32, ry: f32, c: Color) {
    gfx::disc(at(o, s, x, y), rx * s, ry * s, c);
}
#[inline]
pub fn ell_rot(o: Vec2, s: f32, x: f32, y: f32, rx: f32, ry: f32, rot_deg: f32, c: Color) {
    gfx::disc_rot(at(o, s, x, y), rx * s, ry * s, rot_deg.to_radians(), c);
}
#[inline]
pub fn ball(o: Vec2, s: f32, x: f32, y: f32, rx: f32, ry: f32, c: Color) {
    gfx::ball(at(o, s, x, y), rx * s, ry * s, c);
}
#[inline]
pub fn ball_rot(o: Vec2, s: f32, x: f32, y: f32, rx: f32, ry: f32, rot_deg: f32, c: Color) {
    gfx::ball_rot(at(o, s, x, y), rx * s, ry * s, rot_deg.to_radians(), c);
}
#[inline]
pub fn circ(o: Vec2, s: f32, x: f32, y: f32, r: f32, c: Color) {
    gfx::disc(at(o, s, x, y), r * s, r * s, c);
}
#[inline]
pub fn rect(o: Vec2, s: f32, x: f32, y: f32, w: f32, h: f32, c: Color) {
    gfx::rect(o.x + x * s, o.y + y * s, w * s, h * s, c);
}
#[inline]
pub fn rectv(o: Vec2, s: f32, x: f32, y: f32, w: f32, h: f32, top: Color, bot: Color) {
    gfx::rect_v(o.x + x * s, o.y + y * s, w * s, h * s, top, bot);
}
#[inline]
pub fn recth(o: Vec2, s: f32, x: f32, y: f32, w: f32, h: f32, l: Color, r: Color) {
    gfx::rect_h(o.x + x * s, o.y + y * s, w * s, h * s, l, r);
}
#[inline]
pub fn tri(o: Vec2, s: f32, a: (f32, f32), b: (f32, f32), c: (f32, f32), col: Color) {
    gfx::tri(at(o, s, a.0, a.1), at(o, s, b.0, b.1), at(o, s, c.0, c.1), col);
}
#[inline]
pub fn tri3(o: Vec2, s: f32, a: (f32, f32), b: (f32, f32), c: (f32, f32), ca: Color, cb: Color, cc: Color) {
    gfx::tri3(at(o, s, a.0, a.1), at(o, s, b.0, b.1), at(o, s, c.0, c.1), ca, cb, cc);
}
#[inline]
pub fn line(o: Vec2, s: f32, x1: f32, y1: f32, x2: f32, y2: f32, th: f32, c: Color) {
    gfx::stroke(at(o, s, x1, y1), at(o, s, x2, y2), th * s, c);
}
thread_local! {
    /// (x offset per unit radius, horizontal stretch, alpha) from the sun's position.
    static SUN: std::cell::Cell<(f32, f32, f32)> = const { std::cell::Cell::new((0.15, 0.1, 1.0)) };
}
pub fn set_sun(dx: f32, stretch: f32, alpha: f32) {
    SUN.with(|c| c.set((dx, stretch, alpha)));
}
pub fn shadow(o: Vec2, s: f32, rx: f32, ry: f32) {
    let (dx, st, a) = SUN.with(|c| c.get());
    let w = rx * s * 1.25 * (1.0 + st);
    gfx::soft(o + vec2(dx * rx * s, 0.0), w, ry * s * 1.4, alpha(SHADOW, a));
}

// ───────────── items ─────────────

pub fn item(it: Item, o: Vec2, s: f32, rot: f32) {
    let (sn, cs) = rot.sin_cos();
    let rp = |x: f32, y: f32| vec2(o.x + (x * cs - y * sn) * s, o.y + (x * sn + y * cs) * s);
    match it {
        Item::Log => {
            gfx::rect_rot_v(o, 24.0 * s, 9.0 * s, rot, BARK_LIGHT, BARK_DARK);
            let t = rp(-1.0, -1.8);
            gfx::rect_rot(t, 20.0 * s, 1.0 * s, rot, alpha(lighten(BARK_LIGHT, 0.3), 0.8));
            let t2 = rp(-3.0, 1.6);
            gfx::rect_rot(t2, 15.0 * s, 0.9 * s, rot, alpha(BARK_DARK, 0.8));
            let e = rp(12.0, 0.0);
            gfx::disc_rot(e, 3.4 * s, 4.6 * s, rot, darken(WOOD_END, 0.75));
            gfx::disc_rot(e + vec2(-0.3, -0.3) * s, 3.0 * s, 4.1 * s, rot, WOOD_END);
            gfx::ring(e, 2.0 * s, 2.8 * s, alpha(BARK_LIGHT, 0.9));
            gfx::disc(e, 0.7 * s, 0.9 * s, BARK_LIGHT);
        }
        Item::Raw | Item::Cooked => {
            let (base, light) = if it == Item::Raw { (RAW, RAW_LIGHT) } else { (COOKED, COOKED_LIGHT) };
            let b0 = rp(4.0, 0.0);
            let b1 = rp(12.5, 0.0);
            gfx::line(b0, b1, 3.4 * s, rgb(0.92, 0.90, 0.86));
            gfx::line(b0 + vec2(0.0, -0.8 * s), b1 + vec2(0.0, -0.8 * s), 1.2 * s, WHITE);
            gfx::ball(rp(13.2, -2.0), 2.5 * s, 2.5 * s, rgb(0.97, 0.95, 0.9));
            gfx::ball(rp(13.2, 2.0), 2.5 * s, 2.5 * s, rgb(0.97, 0.95, 0.9));
            gfx::ball_rot(rp(-2.0, 0.0), 10.0 * s, 7.0 * s, rot, base);
            gfx::disc_rot(rp(-4.5, -2.6), 4.2 * s, 1.6 * s, rot, alpha(light, 0.75));
            if it == Item::Raw {
                gfx::disc_rot(rp(1.0, 1.5), 2.6 * s, 1.0 * s, rot, alpha(RAW_LIGHT, 0.5));
            } else {
                for k in 0..3 {
                    let a = rp(-8.0 + k as f32 * 4.5, -4.0);
                    let b = rp(-10.0 + k as f32 * 4.5, 4.0);
                    gfx::line(a, b, 1.1 * s, alpha(darken(base, 0.45), 0.8));
                }
            }
        }
        Item::Crystal => {
            gfx::poly_g(o, 6, 5.5 * s, 8.5 * s, rot.to_degrees() + 90.0, rgb(0.80, 0.98, 1.0), rgb(0.25, 0.70, 0.95));
            gfx::poly_g(rp(-1.5, -2.0), 4, 2.0 * s, 3.5 * s, 45.0, WHITE, rgb(0.6, 0.9, 1.0));
            gfx::glow(o, 9.0 * s, Color::new(0.4, 0.85, 1.0, 0.35));
        }
        Item::Fish => {
            // tail
            let t0 = rp(9.0, 0.0);
            gfx::tri3(t0, rp(15.0, -5.0), rp(15.0, 5.0), rgb(0.45, 0.62, 0.80), rgb(0.62, 0.80, 0.95), rgb(0.40, 0.55, 0.75));
            gfx::ball_rot(rp(-1.0, 0.0), 11.0 * s, 5.6 * s, rot, rgb(0.62, 0.78, 0.92));
            gfx::disc_rot(rp(-1.0, 1.8), 8.5 * s, 2.2 * s, rot, alpha(rgb(0.95, 0.97, 1.0), 0.8));
            gfx::disc_rot(rp(-2.0, -2.4), 6.0 * s, 1.2 * s, rot, alpha(rgb(0.35, 0.55, 0.85), 0.8));
            gfx::disc(rp(-7.5, -1.0), 1.3 * s, 1.3 * s, INK);
            gfx::disc(rp(-7.8, -1.4), 0.45 * s, 0.45 * s, WHITE);
        }
        Item::Coal => {
            gfx::poly_g(o, 6, 7.5 * s, 6.5 * s, rot.to_degrees() * 3.0, rgb(0.22, 0.22, 0.27), rgb(0.07, 0.07, 0.09));
            gfx::poly(o + vec2(-2.0, -2.0) * s, 4, 2.6 * s, 30.0, rgb(0.45, 0.48, 0.58));
        }
    }
}

pub fn coin(o: Vec2, s: f32) {
    gfx::disc(o + vec2(0.0, 1.4 * s), 6.6 * s, 4.3 * s, GOLD_DARK);
    gfx::ball(o, 6.6 * s, 4.3 * s, GOLD);
    gfx::ring(o, 4.4 * s, 2.8 * s, alpha(GOLD_DARK, 0.7));
    gfx::soft(o + vec2(-2.0, -1.4) * s, 2.4 * s, 1.2 * s, alpha(WHITE, 0.85));
}

/// Upright coin used in UI.
pub fn coin_icon(o: Vec2, r: f32) {
    gfx::disc(o + vec2(0.0, r * 0.14), r, r, GOLD_DARK);
    gfx::ball(o, r, r, GOLD);
    gfx::ring(o, r * 0.72, r * 0.72, alpha(GOLD_DARK, 0.65));
    gfx::rect(o.x - r * 0.12, o.y - r * 0.38, r * 0.24, r * 0.76, alpha(GOLD_DARK, 0.85));
    gfx::soft(o + vec2(-r * 0.38, -r * 0.42), r * 0.32, r * 0.22, alpha(WHITE, 0.9));
}

/// A pile of items on the ground (stacked columns).
pub fn item_pile(it: Option<Item>, o: Vec2, s: f32, count: u32, cols: u32, max_vis: u32) {
    let n = count.min(max_vis);
    let cols = cols.max(1);
    let h = if it.is_none() { 3.2 } else { 6.5 };
    let w = if it.is_none() { 12.0 } else { 20.0 };
    if n > 0 {
        gfx::soft(o + vec2(0.0, 2.0 * s), w * cols as f32 * 0.7 * s, 6.0 * s, SHADOW);
    }
    for i in 0..n {
        let c = i % cols;
        let r = i / cols;
        let x = (c as f32 - (cols - 1) as f32 * 0.5) * w;
        let y = -(r as f32) * h;
        let p = at(o, s, x, y);
        match it {
            Some(it) => item(it, p, s, ((i * 7919) % 11) as f32 * 0.02 - 0.1),
            None => coin(p, s),
        }
    }
}

// ───────────── people ─────────────

#[derive(Clone, Copy)]
pub struct Look {
    pub coat: Color,
    pub trim: Color,
    pub hat: Color,
    pub skin: Color,
    pub scarf: Color,
}

pub const PLAYER_LOOK: Look = Look {
    coat: Color::new(0.88, 0.22, 0.18, 1.0),
    trim: Color::new(0.98, 0.95, 0.88, 1.0),
    hat: Color::new(0.99, 0.78, 0.18, 1.0),
    skin: Color::new(1.0, 0.82, 0.68, 1.0),
    scarf: Color::new(0.20, 0.55, 0.85, 1.0),
};

pub fn survivor_look(coat: u8) -> Look {
    let coats = [rgb(0.42, 0.46, 0.56), rgb(0.36, 0.52, 0.62), rgb(0.55, 0.45, 0.62), rgb(0.50, 0.42, 0.35), rgb(0.35, 0.50, 0.42), rgb(0.62, 0.50, 0.40)];
    let skins = [rgb(1.0, 0.84, 0.72), rgb(0.86, 0.64, 0.48), rgb(0.62, 0.43, 0.30), rgb(0.95, 0.76, 0.60)];
    let scarves = [rgb(0.75, 0.30, 0.30), rgb(0.85, 0.70, 0.30), rgb(0.40, 0.60, 0.40), rgb(0.55, 0.40, 0.65)];
    Look { coat: coats[coat as usize % 6], trim: rgb(0.88, 0.86, 0.82), hat: rgb(0.70, 0.70, 0.75), skin: skins[(coat as usize * 3 + 1) % 4], scarf: scarves[coat as usize % 4] }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Tool {
    None,
    Axe,
    Bow,
    Pick,
}

pub struct Pose {
    pub walk_t: f32,
    pub moving: bool,
    pub face: f32,
    pub frozen: f32,
    pub shiver: f32,
    pub carrying: bool,
    pub swing: f32,
    pub swing_dir: Vec2,
    pub tool: Tool,
    pub happy: f32,
    pub hurt: f32,
    pub t: f32,
    /// Boots / axe upgrade level (0-3), shown on the character.
    pub boots: u8,
    pub axe: u8,
}

pub fn person(o: Vec2, s: f32, look: &Look, p: &Pose) {
    let shiver = (p.t * 55.0).sin() * 1.4 * p.shiver;
    let step = if p.moving { p.walk_t.sin() } else { 0.0 };
    let bob = if p.moving { -(p.walk_t.sin()).abs() * 2.5 } else { (p.t * 2.2).sin() * 0.5 } - p.happy * ((p.t * 14.0).sin().abs() * 8.0);
    // squash & stretch with the walk cycle
    let sq = if p.moving { 1.0 + (p.walk_t * 2.0).cos() * 0.04 } else { 1.0 + (p.t * 2.2).sin() * 0.015 };
    let o = vec2(o.x + shiver * s, o.y);
    shadow(o, s, 13.0, 5.0);
    let f = p.face;
    let coat = if p.hurt > 0.0 { mix(look.coat, WHITE, p.hurt * 1.5) } else { look.coat };
    let coat_dark = darken(coat, 0.68);
    // boots (look changes with upgrades)
    let l1 = step * 3.0;
    let (boot, cuff) = match p.boots {
        1 => (rgb(0.48, 0.30, 0.16), Some(rgb(0.96, 0.94, 0.88))),
        2 => (rgb(0.92, 0.94, 0.98), Some(rgb(0.45, 0.65, 0.95))),
        3 => (rgb(0.22, 0.42, 0.95), Some(rgb(1.0, 0.82, 0.25))),
        _ => (rgb(0.20, 0.17, 0.18), None),
    };
    for (bx, lift) in [(-5.0 + l1, l1.max(0.0)), (5.0 - l1, (-l1).max(0.0))] {
        ball(o, s, bx, -2.6 - lift * 0.6, 4.6, 3.2, boot);
        if let Some(c) = cuff {
            ball(o, s, bx, -5.2 - lift * 0.6, 4.2, 1.6, c);
        }
        if p.boots == 3 && p.moving {
            gfx::glow(at(o, s, bx, -1.0), 7.0 * s, Color::new(0.4, 0.7, 1.0, 0.5));
        }
    }
    let o2 = vec2(o.x, o.y + bob * s);
    let sy = s * sq;
    let sx = s / sq.sqrt();
    // body
    gfx::ball(vec2(o2.x, o2.y - 14.0 * sy), 11.8 * sx, 12.4 * sy, coat);
    // coat hem + belt
    gfx::rect_v(o2.x - 10.0 * sx, o2.y - 9.5 * sy, 20.0 * sx, 2.4 * sy, darken(coat, 0.45), darken(coat, 0.55));
    gfx::disc(vec2(o2.x + 2.5 * f * sx, o2.y - 8.3 * sy), 1.6 * s, 1.3 * s, GOLD);
    // zip toggles
    circ(o2, s, 2.8 * f, -17.0 * sq, 1.1, look.trim);
    circ(o2, s, 2.8 * f, -13.0 * sq, 1.1, look.trim);
    // arms
    if p.carrying {
        ball(o2, s, -9.8, -24.0 * sq, 4.0, 3.8, coat_dark);
        ball(o2, s, 9.8, -24.0 * sq, 4.0, 3.8, coat_dark);
        ball(o2, s, -9.8, -27.5 * sq, 3.0, 2.8, look.hat);
        ball(o2, s, 9.8, -27.5 * sq, 3.0, 2.8, look.hat);
    } else {
        let sw = step * 2.0;
        ball(o2, s, -11.2, -14.5 * sq + sw, 3.8, 5.8, coat_dark);
        ball(o2, s, 11.2, -14.5 * sq - sw, 3.8, 5.8, coat_dark);
        ball(o2, s, -11.6, -9.0 * sq + sw, 2.8, 2.6, look.hat);
        ball(o2, s, 11.6, -9.0 * sq - sw, 2.8, 2.6, look.hat);
    }
    let hy = -31.0 * sq;
    // scarf
    ball(o2, s, 0.0, hy + 8.5, 9.0, 3.6, look.scarf);
    let flap = (p.t * 5.0 + o.x * 0.01).sin() * 1.5 + if p.moving { 2.0 } else { 0.0 };
    ball_rot(o2, s, -6.0 * f - flap * f, hy + 13.0, 2.4, 5.0, 20.0 * f, darken(look.scarf, 0.85));
    // head with hood
    ball(o2, s, 0.0, hy, 10.8, 10.6, coat);
    ball(o2, s, 2.2 * f, hy + 1.0, 7.9, 7.7, look.trim);
    ball(o2, s, 2.6 * f, hy + 1.0, 6.2, 6.0, look.skin);
    // eyes with catchlights
    let blink = if (p.t * 0.7 + o.x * 0.01).fract() < 0.04 { 0.2 } else { 1.0 };
    if p.frozen > 0.5 {
        line(o2, s, 0.6 * f, hy, 2.6 * f, hy, 0.9, INK);
        line(o2, s, 4.3 * f, hy, 6.3 * f, hy, 0.9, INK);
    } else {
        ell(o2, s, 1.5 * f + 0.4, hy, 1.15, 1.5 * blink, INK);
        ell(o2, s, 5.0 * f + 0.4, hy, 1.15, 1.5 * blink, INK);
        if blink > 0.5 {
            circ(o2, s, 1.5 * f + 0.0, hy - 0.6, 0.45, WHITE);
            circ(o2, s, 5.0 * f + 0.0, hy - 0.6, 0.45, WHITE);
        }
    }
    gfx::soft(at(o2, s, 0.0 * f, hy + 3.2), 2.2 * s, 1.3 * s, Color::new(1.0, 0.45, 0.45, 0.55));
    gfx::soft(at(o2, s, 6.2 * f, hy + 3.2), 2.2 * s, 1.3 * s, Color::new(1.0, 0.45, 0.45, 0.55));
    if p.happy > 0.0 {
        gfx::arc(at(o2, s, 3.4 * f, hy + 2.0), 2.2 * s, 0.9 * s, 20.0, 140.0, INK);
    }
    // pom-pom
    ball(o2, s, -1.0 * f, hy - 11.5, 3.6, 3.6, look.hat);

    // tool swing with a motion arc
    if p.swing > 0.0 && p.tool != Tool::None {
        let base = p.swing_dir.y.atan2(p.swing_dir.x);
        let a = base - 1.4 + (1.0 - p.swing) * 2.4;
        let hand = vec2(8.0 * f, -20.0);
        let len = 18.0;
        let tip = vec2(hand.x + a.cos() * len, hand.y + a.sin() * len * 0.7 - 4.0);
        // swoosh trail
        if p.swing > 0.35 {
            for k in 1..5 {
                let ak = a - k as f32 * 0.22;
                let tk = vec2(hand.x + ak.cos() * len, hand.y + ak.sin() * len * 0.7 - 4.0);
                circ(o2, s, tk.x, tk.y, 3.2 - k as f32 * 0.5, Color::new(1.0, 1.0, 1.0, 0.35 * p.swing / k as f32));
            }
        }
        line(o2, s, hand.x, hand.y, tip.x, tip.y, 2.6, BARK);
        match p.tool {
            Tool::Axe => {
                let perp = vec2(-a.sin(), a.cos());
                let h0 = tip - perp * 5.0;
                let h1 = tip + perp * 2.0;
                let head = match p.axe {
                    1 => rgb(0.55, 0.72, 0.95),
                    2 => GOLD,
                    3 => rgb(1.0, 0.42, 0.10),
                    _ => rgb(0.62, 0.66, 0.74),
                };
                line(o2, s, h0.x, h0.y, h1.x, h1.y, 6.0 + p.axe as f32 * 0.6, head);
                line(o2, s, h0.x, h0.y, h0.x + 0.6, h0.y + 0.6, 4.0, rgb(0.97, 0.98, 1.0));
                if p.axe == 3 {
                    gfx::glow(at(o2, s, tip.x, tip.y), 14.0 * s, Color::new(1.0, 0.5, 0.1, 0.6));
                } else if p.axe == 2 {
                    gfx::glint(at(o2, s, h0.x, h0.y), 6.0 * s, Color::new(1.0, 0.95, 0.6, 0.8));
                }
            }
            Tool::Pick => {
                let perp = vec2(-a.sin(), a.cos());
                let h0 = tip - perp * 7.0;
                let h1 = tip + perp * 7.0;
                line(o2, s, h0.x, h0.y, h1.x, h1.y, 3.0, rgb(0.55, 0.58, 0.65));
            }
            Tool::Bow => {
                ball(o2, s, tip.x, tip.y, 3.0, 3.0, rgb(0.8, 0.8, 0.85));
            }
            Tool::None => {}
        }
    }
    // ice block
    if p.frozen > 0.0 {
        let a = p.frozen.min(1.0);
        gfx::rrect(o.x - 16.0 * s, o.y - 52.0 * s, 32.0 * s, 52.0 * s, 4.0 * s, alpha(rgb(0.80, 0.95, 1.0), 0.70 * a), alpha(rgb(0.55, 0.80, 0.98), 0.62 * a));
        line(o, s, -11.0, -46.0, -5.0, -30.0, 1.5, alpha(WHITE, 0.85 * a));
        line(o, s, -9.0, -24.0, -6.0, -18.0, 1.2, alpha(WHITE, 0.7 * a));
        line(o, s, 9.0, -40.0, 11.0, -36.0, 1.0, alpha(WHITE, 0.6 * a));
        gfx::glint(at(o, s, -9.0, -44.0), 6.0 * s, alpha(WHITE, 0.6 * a));
    }
}

/// The carried stack on someone's back. Returns the screen position of the top.
pub fn stack(o: Vec2, s: f32, items: &[Item], n_vis: usize, lean: f32, face: f32, t: f32, screen_h: f32, pop: f32) -> Vec2 {
    let n = n_vis.min(items.len());
    let total = items.len().max(1);
    let cols = crate::sim::stack_cols(total);
    let tall = crate::sim::stack_rows(total) as f32 * crate::sim::ITEM_H;
    let mut top = at(o, s, -face * 3.0, -crate::sim::SHOULDER_H + 8.0);
    let lean_eff = lean / (1.0 + tall / 900.0);
    for i in 0..n {
        let col = i % cols;
        let row = i / cols;
        let h = row as f32 * crate::sim::ITEM_H;
        let sway = lean_eff * h.powf(1.3) * 0.12 + (t * 1.7 + h * 0.004).sin() * h * 0.004;
        let x = -face * 3.0 + (col as f32 - (cols - 1) as f32 * 0.5) * 21.0 + sway;
        let y = -crate::sim::SHOULDER_H + 8.0 - h;
        let p = at(o, s, x, y);
        if p.y < -40.0 || p.y > screen_h + 40.0 {
            top = p;
            continue;
        }
        let rot = (((i * 7919) % 13) as f32 - 6.0) * 0.018 + lean_eff * 0.15;
        // the newest item pops in
        let k = if i + 1 == n { 1.0 + pop * 0.35 } else { 1.0 };
        item(items[i], p, s * k, rot);
        top = p;
    }
    top
}

// ───────────── animals ─────────────

pub fn beast(kind: Beast, o: Vec2, s: f32, face: f32, walk_t: f32, moving: bool, flash: f32, swipe: f32, t: f32) {
    let f = face;
    let fl = |c: Color| mix(c, WHITE, flash * 0.9);
    let leg = |ph: f32| if moving { (walk_t + ph).sin() * 3.0 } else { 0.0 };
    let lunge = swipe * 10.0 * f;
    let breathe = 1.0 + (t * 2.5 + o.x * 0.05).sin() * 0.02;
    let o = vec2(o.x + lunge * s, o.y);
    match kind {
        Beast::Rabbit => {
            let hop = if moving { -(walk_t * 1.3).sin().abs() * 7.0 } else { 0.0 };
            shadow(o, s, 10.0, 4.0);
            let o2 = vec2(o.x, o.y + hop * s);
            let body = fl(rgb(0.97, 0.97, 1.0));
            ball(o2, s, -9.0 * f, -9.0, 3.6, 3.6, body);
            ball(o2, s, 0.0, -8.5, 10.0 * breathe, 7.5, body);
            ball(o2, s, 7.0 * f, -13.0, 6.2, 6.0, body);
            ball_rot(o2, s, 5.0 * f, -23.0, 2.3, 7.8, -12.0 * f, body);
            ball_rot(o2, s, 8.5 * f, -23.0, 2.3, 7.8, 12.0 * f, body);
            ell_rot(o2, s, 5.0 * f, -23.0, 1.0, 5.0, -12.0 * f, rgb(1.0, 0.72, 0.78));
            circ(o2, s, 9.5 * f, -14.0, 1.25, INK);
            circ(o2, s, 9.2 * f, -14.5, 0.45, WHITE);
            ball(o2, s, 12.6 * f, -12.0, 1.2, 1.1, rgb(1.0, 0.55, 0.62));
        }
        Beast::Wolf => {
            shadow(o, s, 20.0, 6.0);
            let fur = fl(rgb(0.52, 0.56, 0.64));
            let dark = fl(rgb(0.34, 0.37, 0.45));
            let belly = fl(rgb(0.84, 0.86, 0.92));
            for (k, ph) in [(-11.0, 0.0), (-5.0, 3.1), (6.0, 1.5), (12.0, 4.6)] {
                rectv(o, s, k * f - 2.0, -10.0 + leg(ph).min(0.0), 4.0, 10.0, dark, darken(dark, 0.7));
            }
            ball_rot(o, s, -20.0 * f, -20.0, 10.0, 4.2, -25.0 * f, dark);
            ball(o, s, 0.0, -15.0, 18.0 * breathe, 8.8, fur);
            ball(o, s, 1.0 * f, -11.5, 12.0, 4.0, belly);
            ball(o, s, 15.0 * f, -21.0, 8.2, 8.0, fur);
            ball(o, s, 22.0 * f, -18.5, 6.5, 4.2, belly);
            ball(o, s, 27.8 * f, -19.5, 1.9, 1.7, INK);
            tri3(o, s, (10.0 * f, -26.0), (14.0 * f, -27.0), (11.0 * f, -34.0), dark, dark, darken(dark, 0.6));
            tri3(o, s, (16.0 * f, -27.0), (20.0 * f, -26.0), (18.0 * f, -34.0), dark, dark, darken(dark, 0.6));
            circ(o, s, 17.5 * f, -23.0, 1.6, rgb(1.0, 0.82, 0.2));
            gfx::glow(at(o, s, 17.5 * f, -23.0), 3.5 * s, Color::new(1.0, 0.8, 0.2, 0.35));
            if swipe > 0.0 {
                tri(o, s, (24.0 * f, -16.0), (28.0 * f, -16.0), (26.0 * f, -12.0), WHITE);
            }
        }
        Beast::Bear | Beast::Boss | Beast::Raging => {
            let k = match kind {
                Beast::Boss => 2.2,
                Beast::Raging => 1.7,
                _ => 1.0,
            };
            if kind == Beast::Raging {
                let pulse = 0.6 + 0.4 * (t * 6.0).sin();
                gfx::soft(o, 60.0 * s * k, 22.0 * s * k, Color::new(1.0, 0.2, 0.1, 0.25 * pulse));
            }
            let s2 = s * k;
            shadow(o, s2, 30.0, 9.0);
            let (furc, darkc) = match kind {
                Beast::Boss => (rgb(0.94, 0.96, 1.0), rgb(0.66, 0.76, 0.92)),
                Beast::Raging => (rgb(0.46, 0.20, 0.14), rgb(0.26, 0.10, 0.07)),
                _ => (rgb(0.48, 0.32, 0.20), rgb(0.30, 0.19, 0.11)),
            };
            let fur = fl(furc);
            let dark = fl(darkc);
            for (kx, ph) in [(-16.0, 0.0), (-8.0, 3.1), (9.0, 1.5), (17.0, 4.6)] {
                ball(o, s2, kx * f, -6.0 + leg(ph).min(0.0), 5.6, 7.2, dark);
            }
            ball(o, s2, -1.5 * f, -23.0, 27.0 * breathe, 16.5, fur);
            if kind == Beast::Boss {
                for i in 0..5 {
                    let x = -16.0 + i as f32 * 7.0;
                    let h = 9.0 + ((i * 3) % 4) as f32 * 2.0;
                    tri3(o, s2, (x - 3.5, -35.0), (x + 3.5, -35.0), (x + 1.0, -35.0 - h), fl(rgb(0.45, 0.78, 1.0)), fl(rgb(0.55, 0.85, 1.0)), fl(rgb(0.92, 0.99, 1.0)));
                    gfx::glow(at(o, s2, x + 1.0, -35.0 - h * 0.6), 6.0 * s2, Color::new(0.5, 0.85, 1.0, 0.25));
                }
            }
            ball(o, s2, 23.0 * f, -30.0, 11.2, 10.8, fur);
            ball(o, s2, 18.0 * f, -40.0, 4.2, 4.0, dark);
            ball(o, s2, 28.0 * f, -40.0, 4.2, 4.0, dark);
            ball(o, s2, 31.0 * f, -27.0, 6.2, 4.6, if kind == Beast::Boss { fl(rgb(0.86, 0.89, 0.96)) } else { fl(rgb(0.64, 0.47, 0.33)) });
            ball(o, s2, 36.0 * f, -28.0, 2.3, 2.0, INK);
            let eye = if kind == Beast::Boss || kind == Beast::Raging { rgb(1.0, 0.25, 0.3) } else { INK };
            if kind == Beast::Raging {
                gfx::glow(at(o, s2, 26.0 * f, -33.0), 5.0 * s2, Color::new(1.0, 0.2, 0.1, 0.7));
            }
            circ(o, s2, 26.0 * f, -33.0, 1.8, eye);
            if kind == Beast::Boss {
                gfx::glow(at(o, s2, 26.0 * f, -33.0), 6.0 * s2, Color::new(1.0, 0.2, 0.25, 0.6));
                let a = 0.3 + 0.2 * (t * 3.0).sin();
                gfx::soft(at(o, s2, 42.0 * f, -27.0), 7.0 * s2, 4.0 * s2, Color::new(0.85, 0.97, 1.0, a));
            } else {
                circ(o, s2, 25.7 * f, -33.5, 0.6, WHITE);
            }
            if swipe > 0.0 {
                for i in 0..3 {
                    let y = -30.0 + i as f32 * 6.0;
                    line(o, s2, 34.0 * f, y, 46.0 * f, y + 7.0, 1.8, alpha(WHITE, swipe));
                }
            }
        }
        Beast::Moose => {
            shadow(o, s, 30.0, 8.0);
            let fur = fl(rgb(0.36, 0.25, 0.17));
            let dark = fl(rgb(0.22, 0.15, 0.10));
            for (kx, ph) in [(-17.0, 0.0), (-10.0, 3.1), (11.0, 1.5), (18.0, 4.6)] {
                let l = leg(ph);
                line(o, s, kx * f, -26.0, kx * f + l * 0.6, -1.0, 3.6, dark);
            }
            ball(o, s, 0.0, -32.0, 27.0 * breathe, 13.5, fur);
            ball(o, s, 4.0 * f, -42.0, 13.0, 7.0, fur);
            line(o, s, 20.0 * f, -36.0, 27.0 * f, -46.0, 9.0, fur);
            ball(o, s, 31.0 * f, -44.0, 9.0, 6.5, fur);
            ball(o, s, 37.0 * f, -40.5, 5.0, 4.5, fl(rgb(0.30, 0.20, 0.14)));
            circ(o, s, 31.0 * f, -47.0, 1.5, INK);
            // palmate antlers
            let ant = fl(rgb(0.92, 0.85, 0.66));
            for side in [-1.0f32, 1.0] {
                let bx = 26.0 * f + side * 5.0;
                ball_rot(o, s, bx + side * 9.0, -60.0, 10.0, 4.5, side * 25.0, ant);
                for k in 0..3 {
                    let tx = bx + side * (4.0 + k as f32 * 5.0);
                    tri(o, s, (tx - 1.5, -62.0), (tx + 1.5, -62.0), (tx + side * 1.0, -70.0), ant);
                }
                line(o, s, bx, -52.0, bx + side * 4.0, -58.0, 2.0, ant);
            }
            // beard (dewlap)
            ball(o, s, 30.0 * f, -36.0, 2.5, 4.0, dark);
        }
        Beast::Yeti => {
            let k = 2.3;
            let s2 = s * k;
            shadow(o, s2, 26.0, 9.0);
            let fur = fl(rgb(0.95, 0.96, 1.0));
            let shade = fl(rgb(0.70, 0.78, 0.92));
            let face = fl(rgb(0.45, 0.62, 0.90));
            let step = if moving { walk_t.sin() * 3.0 } else { 0.0 };
            ball(o, s2, -8.0, -6.0 - step.max(0.0), 7.0, 6.0, shade);
            ball(o, s2, 8.0, -6.0 - (-step).max(0.0), 7.0, 6.0, shade);
            ball(o, s2, 0.0, -26.0, 19.0 * breathe, 21.0, shade);
            ball(o, s2, -1.5 * f, -28.0, 17.0, 19.0, fur);
            // shaggy fringe
            for i in 0..7 {
                let x = -15.0 + i as f32 * 5.0;
                tri(o, s2, (x - 3.0, -12.0), (x + 3.0, -12.0), (x, -6.0), fur);
            }
            // arms (raised during a swipe)
            let up = swipe * 14.0;
            ball_rot(o, s2, -19.0, -26.0 - up, 6.5, 13.0, 20.0, shade);
            ball_rot(o, s2, 19.0, -26.0 - up, 6.5, 13.0, -20.0, fur);
            // head
            ball(o, s2, 2.0 * f, -48.0, 12.0, 11.0, fur);
            ball(o, s2, 4.0 * f, -46.0, 8.0, 7.0, face);
            for side in [-1.0f32, 1.0] {
                tri3(o, s2, (side * 8.0, -54.0), (side * 11.0, -52.0), (side * 15.0, -64.0), fl(rgb(0.75, 0.72, 0.65)), fl(rgb(0.85, 0.82, 0.75)), fl(rgb(0.98, 0.96, 0.9)));
            }
            for ex in [1.5f32, 6.5] {
                circ(o, s2, ex * f, -48.0, 1.6, rgb(0.6, 0.95, 1.0));
                gfx::glow(at(o, s2, ex * f, -48.0), 5.0 * s2, Color::new(0.5, 0.9, 1.0, 0.6));
            }
            ell(o, s2, 4.0 * f, -42.5, 3.5, 1.4 + swipe * 1.5, INK);
            if swipe > 0.0 {
                for i in 0..3 {
                    let y = -40.0 + i as f32 * 7.0;
                    line(o, s2, 22.0 * f, y, 34.0 * f, y + 8.0, 2.0, alpha(WHITE, swipe));
                }
            }
        }
        Beast::Elk => {
            shadow(o, s, 22.0, 6.0);
            let fur = fl(rgb(0.60, 0.43, 0.28));
            let dark = fl(rgb(0.38, 0.26, 0.16));
            for (kx, ph) in [(-14.0, 0.0), (-8.0, 3.1), (9.0, 1.5), (15.0, 4.6)] {
                let l = leg(ph);
                line(o, s, kx * f, -20.0, kx * f + l * 0.6, -1.0, 2.8, dark);
            }
            ball(o, s, 0.0, -25.0, 21.0 * breathe, 10.5, fur);
            ball(o, s, -12.0 * f, -24.0, 7.0, 7.0, fl(rgb(0.88, 0.81, 0.68)));
            line(o, s, 15.0 * f, -28.0, 22.0 * f, -40.0, 6.5, fur);
            ball(o, s, 25.0 * f, -42.0, 7.2, 5.2, fur);
            circ(o, s, 27.0 * f, -44.0, 1.4, INK);
            let ant = fl(rgb(0.93, 0.87, 0.72));
            line(o, s, 21.0 * f, -46.0, 16.0 * f, -60.0, 1.9, ant);
            line(o, s, 18.0 * f, -54.0, 11.0 * f, -56.0, 1.5, ant);
            line(o, s, 24.0 * f, -46.0, 30.0 * f, -60.0, 1.9, ant);
            line(o, s, 27.0 * f, -54.0, 34.0 * f, -55.0, 1.5, ant);
        }
    }
}

// ───────────── nature ─────────────

pub fn pine(o: Vec2, s: f32, big: bool, shake: f32, t: f32, pop: f32, seed: f32) {
    let k = if big { 1.45 } else { 1.0 } * (1.0 - pop * 0.5);
    let sx = (t * 45.0).sin() * shake * 3.0;
    let wind = (t * 1.1 + seed * 7.0).sin() * 1.2 + (t * 2.7 + seed * 3.0).sin() * 0.4;
    shadow(o + vec2(6.0 * s * k, 0.0), s, 30.0 * k, 10.0 * k);
    recth(o, s, -4.5 * k, -16.0 * k, 9.0 * k, 16.0 * k, BARK_DARK, BARK_LIGHT);
    let dark = if big { darken(PINE_DARK, 0.85) } else { PINE_DARK };
    let light = if big { darken(PINE_LIGHT, 0.9) } else { PINE_LIGHT };
    let tint = (seed * 13.7).fract() * 0.06;
    let light = Color::new(light.r + tint, light.g + tint * 0.5, light.b, 1.0);
    let deep = darken(dark, 0.6);
    for i in 0..3 {
        let fi = i as f32;
        let by = (-12.0 - fi * 19.0) * k;
        let w = (32.0 - fi * 8.0) * k;
        let h = 32.0 * k;
        let cx = sx * (fi + 1.0) * 0.5 + wind * fi * 0.6;
        let tipx = cx + wind * 0.8;
        // underside shadow band
        ell(o, s, cx, by + 1.0 * k, w * 0.92, 3.4 * k, alpha(deep, 0.9));
        tri3(o, s, (cx - w, by), (cx, by + 2.0 * k), (tipx, by - h), deep, dark, mix(dark, light, 0.5));
        tri3(o, s, (cx, by + 2.0 * k), (cx + w, by), (tipx, by - h), dark, light, lighten(light, 0.15));
        // snow cap (lit)
        tri3(o, s, (cx - w * 0.40, by - h * 0.56), (cx + w * 0.40, by - h * 0.56), (tipx, by - h - 1.0), SNOW_SHADE, SNOW_LIT, SNOW_LIT);
        ball(o, s, cx - w * 0.5, by - 1.4, w * 0.30, 2.8 * k, SNOW);
        ball(o, s, cx + w * 0.42, by - 0.8, w * 0.24, 2.4 * k, SNOW_SHADE);
        ball(o, s, cx - w * 0.05, by - h * 0.56, w * 0.36, 2.4 * k, SNOW_LIT);
    }
}

pub fn stump(o: Vec2, s: f32, big: bool) {
    let k = if big { 1.45 } else { 1.0 };
    shadow(o, s, 12.0 * k, 5.0 * k);
    recth(o, s, -6.0 * k, -8.0 * k, 12.0 * k, 8.0 * k, BARK_DARK, BARK_LIGHT);
    ell(o, s, 0.0, -8.0 * k, 6.0 * k, 3.0 * k, WOOD_END);
    gfx::ring(at(o, s, 0.0, -8.0 * k), 3.6 * k * s, 1.8 * k * s, alpha(BARK_LIGHT, 0.9));
    ball(o, s, -3.0 * k, -9.0 * k, 3.4 * k, 1.4 * k, SNOW);
}

pub fn coal_rock(o: Vec2, s: f32, alive: bool, shake: f32, t: f32, pop: f32) {
    let sx = (t * 50.0).sin() * shake * 2.5;
    let o = vec2(o.x + sx * s, o.y);
    if !alive {
        shadow(o, s, 14.0, 5.0);
        gfx::poly_g(at(o, s, 0.0, -4.0), 6, 8.0 * s, 7.0 * s, 10.0, STONE_LIGHT, STONE);
        gfx::poly_g(at(o, s, 8.0, -2.0), 5, 5.0 * s, 4.0 * s, 30.0, STONE, darken(STONE, 0.7));
        return;
    }
    let k = 1.0 - pop * 0.5;
    shadow(o, s, 30.0 * k, 10.0 * k);
    gfx::poly_g(at(o, s, 0.0, -16.0 * k), 7, 24.0 * s * k, 21.0 * s * k, 8.0, darken(STONE, 0.8), darken(STONE, 0.55));
    gfx::poly_g(at(o, s, -3.0 * k, -19.0 * k), 7, 20.0 * s * k, 18.0 * s * k, 20.0, STONE_LIGHT, STONE);
    for (x, y, r) in [(-8.0, -14.0, 4.5), (6.0, -20.0, 5.5), (3.0, -9.0, 3.5), (-4.0, -24.0, 3.0)] {
        gfx::poly_g(at(o, s, x * k, y * k), 5, r * s * k, r * s * k, x * 7.0, rgb(0.20, 0.20, 0.25), rgb(0.05, 0.05, 0.07));
        circ(o, s, x * k - 1.0, y * k - 1.2, r * 0.28 * k, rgb(0.55, 0.60, 0.72));
    }
    ball(o, s, -4.0 * k, -34.0 * k, 13.5 * k, 5.2 * k, SNOW);
}

pub fn decal(o: Vec2, s: f32, kind: u8, seed: f32) {
    match kind {
        0 => gfx::soft(o, (60.0 + seed * 50.0) * s, (20.0 + seed * 12.0) * s, Color::new(0.70, 0.80, 0.95, 0.30)),
        1 => {
            shadow(o, s, 8.0, 3.0);
            gfx::poly_g(at(o, s, 0.0, -3.0), 5, 6.5 * s, 5.5 * s, seed * 90.0, STONE_LIGHT, darken(STONE, 0.8));
            ball(o, s, -1.0, -6.5, 4.0, 1.6, SNOW);
        }
        2 => {
            for i in 0..4 {
                let x = (i as f32 - 1.5) * 3.0;
                line(o, s, x, 0.0, x + (i as f32 - 1.5) * 1.5, -7.0 - (i % 2) as f32 * 3.0, 1.3, rgb(0.42, 0.52, 0.38));
            }
        }
        3 => {
            shadow(o, s, 14.0, 4.0);
            ball(o, s, -6.0, -6.0, 7.5, 7.0, PINE_DARK);
            ball(o, s, 5.0, -7.0, 8.5, 8.0, PINE_LIGHT);
            ball(o, s, 0.0, -12.5, 9.5, 3.2, SNOW);
        }
        _ => {}
    }
}

// ───────────── buildings ─────────────

pub fn hearth(o: Vec2, s: f32, level: u8, fuel_frac: f32, t: f32) {
    let k = 1.0 + level as f32 * 0.04;
    shadow(o, s, 64.0 * k, 24.0 * k);
    // stone base
    ell(o, s, 0.0, -6.0, 57.0 * k, 31.0 * k, darken(STONE, 0.6));
    gfx::poly_g(at(o, s, 0.0, -10.0), 40, 54.0 * k * s, 27.0 * k * s, 0.0, STONE_LIGHT, STONE);
    // pit, glowing when lit
    let lit = fuel_frac > 0.0;
    let ember = if lit { 0.75 + 0.25 * (t * 6.0).sin() * (t * 2.3).cos() } else { 0.0 };
    gfx::poly_g(at(o, s, 0.0, -12.0), 32, 40.0 * k * s, 18.0 * k * s, 0.0, mix(rgb(0.18, 0.10, 0.08), rgb(1.0, 0.45, 0.1), ember * 0.7), rgb(0.14, 0.09, 0.08));
    // stones on rim, back half first
    for pass in 0..2 {
        for i in 0..14 {
            let a = i as f32 / 14.0 * std::f32::consts::TAU;
            let front = a.sin() > 0.0;
            if (pass == 0) == front {
                continue;
            }
            let x = a.cos() * 47.0 * k;
            let y = -10.0 + a.sin() * 23.0 * k;
            let c = if i % 3 == 0 { STONE_LIGHT } else { mix(STONE, STONE_LIGHT, 0.45) };
            ball(o, s, x, y, 9.0, 6.6, c);
            if a.sin() < -0.3 {
                ball(o, s, x - 1.0, y - 4.8, 5.4, 2.2, SNOW);
            }
            if lit && !front {
                // warm rim light on stones facing the fire
                gfx::soft(at(o, s, x * 0.92, y + 1.5), 6.0 * s, 3.5 * s, Color::new(1.0, 0.6, 0.25, 0.45 * ember));
            }
        }
        if pass == 0 {
            // logs between back and front stones
            gfx::rect_rot_v(at(o, s, -8.0, -16.0), 52.0 * s, 9.0 * s, 0.35, BARK_LIGHT, BARK_DARK);
            gfx::rect_rot_v(at(o, s, 8.0, -16.0), 52.0 * s, 9.0 * s, -0.35, BARK, BARK_DARK);
            if lit {
                let f = (0.45 + 0.55 * fuel_frac) * k;
                for i in 0..6 {
                    let fi = i as f32;
                    let x = (fi - 2.5) * 8.5 * f;
                    let fl = (t * (8.0 + fi * 1.7) + fi * 2.1).sin();
                    let h = (44.0 + fl * 12.0 - (fi - 2.5).abs() * 8.0) * f;
                    let base = at(o, s, x, -15.0);
                    let tip = at(o, s, x + (t * 5.0 + fi).sin() * 5.0 * f, -15.0 - h);
                    gfx::flame(base, tip, 9.5 * f * s, FIRE_MID, FIRE_OUT);
                }
                for i in 0..4 {
                    let fi = i as f32;
                    let x = (fi - 1.5) * 7.0 * f;
                    let fl = (t * (10.0 + fi * 2.3) + fi).sin();
                    let h = (26.0 + fl * 8.0 - (fi - 1.5).abs() * 5.0) * f;
                    gfx::flame(at(o, s, x, -14.0), at(o, s, x + fl * 2.0, -14.0 - h), 6.0 * f * s, FIRE_IN, FIRE_MID);
                }
                let g = 0.85 + 0.15 * (t * 9.0).sin();
                gfx::glow(at(o, s, 0.0, -30.0 * f), 64.0 * f * s * g, Color::new(1.0, 0.45, 0.10, 0.28));
                gfx::glow(at(o, s, 0.0, -22.0 * f), 24.0 * f * s, Color::new(1.0, 0.8, 0.4, 0.30));
            } else {
                for i in 0..5 {
                    let fi = i as f32;
                    let p = at(o, s, (fi - 2.0) * 8.0, -16.0);
                    let a = 0.5 + 0.5 * (t * 3.0 + fi).sin().abs();
                    gfx::disc(p, 3.0 * s, 2.2 * s, Color::new(0.8, 0.2, 0.05, a));
                    gfx::glow(p, 7.0 * s, Color::new(1.0, 0.3, 0.05, 0.35 * a));
                }
            }
        }
    }
    // level ornaments: iron frame and golden ring
    if level >= 4 {
        for x in [-38.0 * k, 38.0 * k] {
            recth(o, s, x - 3.0, -72.0, 6.0, 62.0, rgb(0.30, 0.30, 0.36), rgb(0.16, 0.16, 0.20));
            ball(o, s, x, -73.0, 4.5, 4.5, rgb(0.35, 0.35, 0.42));
        }
        rectv(o, s, -38.0 * k, -75.0, 76.0 * k, 6.0, rgb(0.40, 0.40, 0.48), rgb(0.18, 0.18, 0.22));
        // hanging pot
        line(o, s, 0.0, -70.0, 0.0, -60.0, 1.2, rgb(0.3, 0.3, 0.35));
    }
    if level >= 7 {
        gfx::ell_ring(at(o, s, 0.0, -12.0), 58.0 * k * s, 30.0 * k * s, 3.2 * s, GOLD);
        gfx::ell_ring(at(o, s, 0.0, -13.0), 58.0 * k * s, 30.0 * k * s, 1.0 * s, GOLD_LIGHT);
    }
}

pub fn grill(o: Vec2, s: f32, raw: u32, cooking: bool, t: f32) {
    shadow(o, s, 42.0, 13.0);
    rectv(o, s, -32.0, -24.0, 64.0, 24.0, rgb(0.70, 0.40, 0.30), rgb(0.48, 0.25, 0.19));
    for r in 0..3 {
        let y = -24.0 + r as f32 * 8.0;
        rect(o, s, -32.0, y, 64.0, 0.9, rgb(0.40, 0.21, 0.16));
        for c in 0..4 {
            let x = -32.0 + c as f32 * 16.0 + if r % 2 == 0 { 8.0 } else { 0.0 };
            rect(o, s, x, y, 0.9, 8.0, rgb(0.40, 0.21, 0.16));
        }
    }
    if cooking {
        let a = 0.6 + 0.3 * (t * 12.0).sin();
        rectv(o, s, -26.0, -31.0, 52.0, 6.0, Color::new(1.0, 0.85, 0.3, a), Color::new(1.0, 0.35, 0.05, a));
        gfx::glow(at(o, s, 0.0, -30.0), 34.0 * s, Color::new(1.0, 0.45, 0.1, 0.35 * a));
    }
    rectv(o, s, -34.0, -35.0, 68.0, 10.0, rgb(0.30, 0.30, 0.35), rgb(0.12, 0.12, 0.15));
    for i in 0..8 {
        let x = -30.0 + i as f32 * 8.5;
        rect(o, s, x, -35.0, 1.4, 9.0, rgb(0.50, 0.50, 0.56));
    }
    let shown = raw.min(4);
    for i in 0..shown {
        let x = -20.0 + i as f32 * 13.5;
        let wob = if cooking { (t * 20.0 + i as f32).sin() * 0.5 } else { 0.0 };
        let done = if cooking { ((t * 0.9 + i as f32 * 0.3).fract()).min(1.0) } else { 0.0 };
        let it = if done > 0.6 { Item::Cooked } else { Item::Raw };
        item(it, at(o, s, x, -37.0 + wob), s * 0.75, 0.3);
    }
    recth(o, s, 22.0, -58.0, 8.0, 24.0, rgb(0.38, 0.38, 0.44), rgb(0.20, 0.20, 0.25));
}

pub fn counter(o: Vec2, s: f32) {
    shadow(o, s, 52.0, 13.0);
    rectv(o, s, -44.0, -22.0, 88.0, 22.0, rgb(0.62, 0.41, 0.23), rgb(0.40, 0.25, 0.13));
    for i in 0..4 {
        let x = -44.0 + i as f32 * 22.0;
        rect(o, s, x, -22.0, 1.0, 22.0, rgb(0.36, 0.22, 0.12));
    }
    rectv(o, s, -48.0, -31.0, 96.0, 10.0, rgb(0.92, 0.70, 0.44), rgb(0.70, 0.49, 0.28));
    rect(o, s, -48.0, -31.0, 96.0, 2.0, rgb(1.0, 0.85, 0.62));
    ball(o, s, -30.0, -31.5, 12.0, 2.6, SNOW);
    // sign
    recth(o, s, -51.0, -74.0, 4.0, 46.0, BARK_DARK, BARK_LIGHT);
    gfx::rrect(o.x - 68.0 * s, o.y - 88.0 * s, 40.0 * s, 25.0 * s, 4.0 * s, rgb(0.98, 0.88, 0.68), rgb(0.86, 0.72, 0.50));
    ball(o, s, -60.0, -89.0, 9.0, 2.4, SNOW);
    item(Item::Cooked, at(o, s, -50.0, -75.5), s * 0.95, -0.2);
}

pub fn cabin(o: Vec2, s: f32, roof: Color, icon_kind: Icon, t: f32) {
    shadow(o + vec2(8.0 * s, 0.0), s, 56.0, 15.0);
    rectv(o, s, -40.0, -42.0, 80.0, 42.0, BARK_LIGHT, BARK_DARK);
    for i in 0..6 {
        let y = -42.0 + i as f32 * 7.0;
        rect(o, s, -40.0, y, 80.0, 1.2, darken(BARK, 0.6));
        ball(o, s, -40.0, y + 3.5, 3.6, 3.5, WOOD_END);
        ball(o, s, 40.0, y + 3.5, 3.6, 3.5, WOOD_END);
    }
    rectv(o, s, -10.0, -27.0, 20.0, 27.0, rgb(0.32, 0.20, 0.12), rgb(0.18, 0.10, 0.06));
    circ(o, s, 5.0, -13.0, 1.4, GOLD);
    // warm window
    let flick = 0.9 + 0.1 * (t * 7.0 + o.x).sin();
    rectv(o, s, 17.0, -33.0, 16.0, 12.0, rgb(1.0, 0.92 * flick, 0.55), rgb(1.0, 0.62, 0.25));
    rect(o, s, 24.4, -33.0, 1.2, 12.0, BARK_DARK);
    rect(o, s, 17.0, -27.6, 16.0, 1.2, BARK_DARK);
    gfx::glow(at(o, s, 25.0, -27.0), 22.0 * s, Color::new(1.0, 0.7, 0.3, 0.35 * flick));
    // chimney
    recth(o, s, 18.0, -82.0, 11.0, 24.0, STONE_LIGHT, darken(STONE, 0.7));
    // roof
    tri3(o, s, (-52.0, -40.0), (0.0, -40.0), (0.0, -78.0), darken(roof, 0.55), darken(roof, 0.7), darken(roof, 0.85));
    tri3(o, s, (0.0, -40.0), (52.0, -40.0), (0.0, -78.0), roof, lighten(roof, 0.1), lighten(roof, 0.2));
    tri3(o, s, (-32.0, -54.0), (32.0, -54.0), (0.0, -79.0), SNOW_SHADE, SNOW_LIT, SNOW_LIT);
    ball(o, s, -36.0, -42.0, 17.0, 3.4, SNOW);
    ball(o, s, 30.0, -42.0, 19.0, 3.2, SNOW_LIT);
    // icicles
    for i in 0..7 {
        let x = -46.0 + i as f32 * 14.0;
        let h = 5.0 + ((i * 7) % 5) as f32 * 1.6;
        tri3(o, s, (x - 1.8, -39.0), (x + 1.8, -39.0), (x, -39.0 + h), rgb(0.85, 0.95, 1.0), rgb(0.85, 0.95, 1.0), Color::new(0.7, 0.9, 1.0, 0.5));
    }
    // sign
    gfx::rrect(o.x - 37.0 * s, o.y - 37.0 * s, 24.0 * s, 19.0 * s, 3.0 * s, rgb(0.98, 0.90, 0.72), rgb(0.86, 0.74, 0.54));
    icon(icon_kind, at(o, s, -25.0, -27.5), 8.0 * s, t);
}

pub fn tent(o: Vec2, s: f32, color: Color, lit: bool, t: f32) {
    shadow(o, s, 36.0, 11.0);
    tri3(o, s, (-32.0, 0.0), (0.0, 0.0), (0.0, -46.0), darken(color, 0.55), darken(color, 0.72), darken(color, 0.9));
    tri3(o, s, (0.0, 0.0), (32.0, 0.0), (0.0, -46.0), color, lighten(color, 0.1), lighten(color, 0.2));
    let door = if lit { rgb(1.0, 0.82, 0.45) } else { rgb(0.18, 0.12, 0.10) };
    tri3(o, s, (-9.0, 0.0), (9.0, 0.0), (0.0, -25.0), door, door, if lit { rgb(1.0, 0.65, 0.3) } else { door });
    if lit {
        gfx::glow(at(o, s, 0.0, -8.0), 18.0 * s, Color::new(1.0, 0.65, 0.25, 0.35 + 0.08 * (t * 5.0 + o.x).sin()));
    }
    tri3(o, s, (-11.0, -31.0), (11.0, -31.0), (0.0, -47.0), SNOW_SHADE, SNOW_LIT, SNOW_LIT);
    line(o, s, 0.0, -46.0, 0.0, -54.0, 1.5, BARK);
    line(o, s, -32.0, 0.0, -40.0, 4.0, 0.8, BARK_LIGHT);
    line(o, s, 32.0, 0.0, 40.0, 4.0, 0.8, BARK_LIGHT);
}

// ───────────── icons (UI and pads) ─────────────

pub fn icon(kind: Icon, c: Vec2, r: f32, t: f32) {
    let s = r / 10.0;
    let o = c;
    match kind {
        Icon::Pack => {
            gfx::rrect(o.x - 7.5 * s, o.y - 8.0 * s, 15.0 * s, 16.5 * s, 3.0 * s, rgb(0.72, 0.50, 0.30), rgb(0.48, 0.32, 0.18));
            gfx::rrect(o.x - 4.5 * s, o.y + 0.5 * s, 9.0 * s, 5.5 * s, 1.5 * s, rgb(0.55, 0.37, 0.22), rgb(0.42, 0.28, 0.16));
            gfx::arc(o + vec2(0.0, -8.0) * s, 4.0 * s, 1.8 * s, 180.0, 180.0, rgb(0.42, 0.28, 0.16));
            circ(o, s, 0.0, 3.0, 1.0, GOLD);
        }
        Icon::Boots => {
            gfx::rrect(o.x - 5.0 * s, o.y - 9.0 * s, 8.0 * s, 13.0 * s, 1.5 * s, rgb(0.62, 0.38, 0.22), rgb(0.45, 0.26, 0.14));
            ball(o, s, 1.0, 5.0, 9.0, 4.0, rgb(0.42, 0.24, 0.13));
            gfx::rrect(o.x - 6.5 * s, o.y - 11.0 * s, 11.0 * s, 4.0 * s, 2.0 * s, WHITE, rgb(0.85, 0.85, 0.85));
            line(o, s, -11.0, -2.0, -15.0, -2.0, 1.4, alpha(rgb(0.6, 0.75, 1.0), 0.9));
            line(o, s, -11.0, 2.0, -16.0, 2.0, 1.4, alpha(rgb(0.6, 0.75, 1.0), 0.9));
        }
        Icon::Axe => {
            line(o, s, -7.0, 9.0, 6.0, -8.0, 2.6, BARK_LIGHT);
            tri3(o, s, (2.0, -11.0), (11.0, -6.0), (4.0, -1.0), rgb(0.95, 0.97, 1.0), rgb(0.60, 0.65, 0.74), rgb(0.70, 0.74, 0.82));
        }
        Icon::Grill => {
            rectv(o, s, -10.0, -2.0, 20.0, 9.0, rgb(0.72, 0.40, 0.30), rgb(0.5, 0.26, 0.2));
            rect(o, s, -11.0, -5.0, 22.0, 3.0, rgb(0.25, 0.25, 0.3));
            item(Item::Cooked, at(o, s, -1.0, -8.0), s * 0.8, 0.0);
        }
        Icon::Lumber => {
            item(Item::Log, at(o, s, 0.0, 4.0), s * 0.75, 0.0);
            item(Item::Log, at(o, s, 0.0, -3.0), s * 0.75, 0.05);
            line(o, s, -9.0, 4.0, 5.0, -10.0, 2.0, BARK_LIGHT);
            tri(o, s, (2.0, -12.0), (9.0, -8.0), (4.0, -5.0), rgb(0.8, 0.82, 0.9));
        }
        Icon::Hunter => {
            gfx::arc(o, 9.0 * s, 2.2 * s, -70.0, 140.0, BARK_LIGHT);
            line(o, s, 3.0, -8.5, 3.0, 8.5, 0.7, WHITE);
            line(o, s, -9.0, 0.0, 8.0, 0.0, 1.4, rgb(0.85, 0.85, 0.85));
            tri(o, s, (-12.0, 0.0), (-7.0, -2.8), (-7.0, 2.8), rgb(0.6, 0.6, 0.65));
        }
        Icon::Runner => {
            item(Item::Cooked, at(o, s, -2.0, 0.0), s * 0.9, 0.0);
            for (y, x) in [(-4.0, -14.0), (1.0, -15.0), (6.0, -14.0)] {
                line(o, s, x, y, x + 5.0, y, 1.4, rgb(0.5, 0.75, 1.0));
            }
        }
        Icon::Miner => {
            item(Item::Coal, at(o, s, 3.0, 4.0), s * 0.9, 0.0);
            line(o, s, -8.0, 9.0, 4.0, -7.0, 2.2, BARK_LIGHT);
            gfx::arc(o + vec2(4.0, -7.0) * s, 7.0 * s, 2.4 * s, 150.0, 120.0, rgb(0.6, 0.62, 0.7));
        }
        Icon::Tent => {
            tri3(o, s, (-11.0, 8.0), (11.0, 8.0), (0.0, -10.0), rgb(0.7, 0.35, 0.22), rgb(0.95, 0.55, 0.38), rgb(0.95, 0.55, 0.38));
            tri(o, s, (-3.0, 8.0), (3.0, 8.0), (0.0, -1.0), rgb(1.0, 0.85, 0.45));
        }
        Icon::Fisher => {
            item(Item::Fish, at(o, s, -1.0, 4.0), s * 0.95, -0.3);
            line(o, s, 5.0, 10.0, 9.0, -10.0, 1.6, BARK_LIGHT);
            line(o, s, 9.0, -10.0, 2.0, 0.0, 0.6, WHITE);
        }
        Icon::Pet => {
            ball(o, s, 0.0, 2.0, 9.0, 7.5, rgb(0.62, 0.66, 0.74));
            ball(o, s, 0.0, 4.0, 5.5, 4.5, WHITE);
            tri(o, s, (-8.0, -2.0), (-3.0, -4.0), (-7.0, -11.0), rgb(0.45, 0.48, 0.56));
            tri(o, s, (8.0, -2.0), (3.0, -4.0), (7.0, -11.0), rgb(0.45, 0.48, 0.56));
            circ(o, s, -3.5, 0.5, 1.3, rgb(0.3, 0.6, 1.0));
            circ(o, s, 3.5, 0.5, 1.3, rgb(0.3, 0.6, 1.0));
            ball(o, s, 0.0, 4.0, 1.8, 1.4, INK);
        }
        Icon::Journey => {
            // snowy mountains with a north arrow
            tri3(o, s, (-12.0, 9.0), (2.0, 9.0), (-5.0, -6.0), rgb(0.45, 0.55, 0.72), rgb(0.35, 0.45, 0.62), rgb(0.85, 0.92, 1.0));
            tri3(o, s, (-4.0, 9.0), (12.0, 9.0), (4.0, -10.0), rgb(0.55, 0.65, 0.82), rgb(0.40, 0.50, 0.70), WHITE);
            tri(o, s, (1.5, -5.0), (6.5, -5.0), (4.0, -10.0), WHITE);
            tri3(o, s, (7.0, -4.0), (13.0, -4.0), (10.0, -13.0), GOLD_LIGHT, GOLD_LIGHT, GOLD);
        }
        Icon::Zone => {
            line(o, s, -6.0, 10.0, -6.0, -10.0, 2.0, BARK);
            let wave = (t * 6.0).sin() * 1.5;
            tri3(o, s, (-6.0, -10.0), (10.0, -6.0 + wave), (-6.0, -1.0), rgb(1.0, 0.40, 0.32), rgb(0.85, 0.20, 0.18), rgb(0.80, 0.18, 0.16));
        }
    }
}

/// Floor unlock pad (foreshortened rounded square) with fill progress.
pub fn pad(o: Vec2, s: f32, half: f32, frac: f32, ready: bool, t: f32) {
    let w = half * 2.0 * s;
    let h = half * 1.4 * s;
    let x = o.x - w / 2.0;
    let y = o.y - h / 2.0;
    let r = 9.0 * s;
    let pulse = if ready { 0.6 + 0.4 * (t * 4.0).sin() } else { 0.3 };
    if ready {
        gfx::glow_ell(o, w * 0.75, h * 0.8, Color::new(1.0, 0.8, 0.3, 0.18 * pulse));
    }
    let edge = if ready { Color::new(1.0, 0.95, 0.75, 0.55 + 0.35 * pulse) } else { Color::new(0.85, 0.88, 0.95, 0.45) };
    gfx::rrect(x - 2.5 * s, y - 2.5 * s, w + 5.0 * s, h + 5.0 * s, r + 2.0 * s, edge, edge);
    let (top, bot) = if ready { (Color::new(0.22, 0.32, 0.62, 0.92), Color::new(0.10, 0.16, 0.38, 0.92)) } else { (Color::new(0.42, 0.45, 0.55, 0.75), Color::new(0.30, 0.32, 0.42, 0.75)) };
    gfx::rrect(x, y, w, h, r, top, bot);
    if frac > 0.0 {
        let fh = (h * frac).max(r * 0.5);
        gfx::rrect(x, y + h - fh, w, fh, r.min(fh * 0.5), rgb(1.0, 0.88, 0.40), rgb(0.98, 0.62, 0.12));
    }
    // moving shine
    if ready {
        let sweep = ((t * 0.6).fract() * 1.8 - 0.4) * w;
        let sx = x + sweep;
        if sx > x && sx < x + w - 6.0 * s {
            gfx::quad4(
                [vec2(sx, y + 2.0), vec2(sx + 8.0 * s, y + 2.0), vec2(sx + 2.0 * s, y + h - 2.0), vec2(sx - 6.0 * s, y + h - 2.0)],
                [Color::new(1.0, 1.0, 1.0, 0.16); 4],
            );
        }
    }
}

pub fn lock(c: Vec2, r: f32) {
    gfx::arc(c + vec2(0.0, -r * 0.35), r * 0.55, r * 0.22, 180.0, 180.0, rgb(0.62, 0.68, 0.80));
    gfx::rrect(c.x - r * 0.72, c.y - r * 0.38, r * 1.44, r * 1.14, r * 0.25, rgb(1.0, 0.84, 0.35), rgb(0.86, 0.58, 0.14));
    gfx::disc(c + vec2(0.0, r * 0.08), r * 0.18, r * 0.18, INK);
    gfx::rect(c.x - r * 0.06, c.y + r * 0.08, r * 0.12, r * 0.36, INK);
}

pub fn flame_icon(c: Vec2, r: f32, t: f32, lit: bool) {
    let (a, b) = if lit { (FIRE_OUT, FIRE_IN) } else { (rgb(0.45, 0.5, 0.6), rgb(0.85, 0.88, 0.95)) };
    let w = (t * 9.0).sin() * r * 0.1;
    let base = c + vec2(0.0, r * 0.55);
    gfx::flame(base, c + vec2(w, -r * 1.0), r * 0.62, mix(a, b, 0.4), a);
    gfx::flame(base, c + vec2(-w * 0.5, -r * 0.35), r * 0.36, b, mix(a, b, 0.5));
    if lit {
        gfx::glow(c, r * 1.8, Color::new(1.0, 0.55, 0.15, 0.35));
    }
}

pub fn snowflake(c: Vec2, r: f32, col: Color) {
    for i in 0..3 {
        let a = i as f32 * std::f32::consts::PI / 3.0;
        let d = vec2(a.cos(), a.sin()) * r;
        gfx::stroke(c - d, c + d, r * 0.2, col);
    }
    gfx::disc(c, r * 0.22, r * 0.22, col);
}


// ───────────── props, events ─────────────

/// Wooden supply crate with iron bands. `pop` (0..1) scales it up as it bursts open.
pub fn supply_crate(o: Vec2, s: f32, pop: f32) {
    let k = 1.0 + pop * 0.4;
    let a = (1.0 - pop).max(0.0);
    let sk = s * k;
    rectv(o, sk, -16.0, -26.0, 32.0, 26.0, alpha(rgb(0.78, 0.52, 0.28), a), alpha(rgb(0.52, 0.32, 0.16), a));
    rectv(o, sk, -17.0, -31.0, 34.0, 6.0, alpha(rgb(0.90, 0.66, 0.40), a), alpha(rgb(0.70, 0.46, 0.24), a));
    for x in [-16.0, 13.0] {
        rect(o, sk, x, -31.0, 3.0, 31.0, alpha(rgb(0.30, 0.30, 0.36), a));
    }
    rect(o, sk, -16.0, -15.0, 32.0, 3.0, alpha(rgb(0.30, 0.30, 0.36), a));
    gfx::ball(at(o, sk, 0.0, -14.0), 4.0 * sk, 4.0 * sk, alpha(GOLD, a));
    ball(o, sk, -6.0, -32.0, 11.0, 2.4, alpha(SNOW, a));
}

/// Striped parachute canopy above `top` with ropes down to it.
pub fn parachute(top: Vec2, s: f32, t: f32) {
    let sway = (t * 1.6).sin() * 4.0;
    let c = top + vec2(sway * s, -46.0 * s);
    let r = 34.0 * s;
    for side in [-1.0f32, 1.0] {
        gfx::line(top + vec2(side * 12.0 * s, 0.0), c + vec2(side * r * 0.95, 0.0), 1.0 * s, rgb(0.85, 0.85, 0.85));
    }
    gfx::line(top, c + vec2(0.0, 0.0), 1.0 * s, rgb(0.85, 0.85, 0.85));
    let n = 8;
    for i in 0..n {
        let a0 = std::f32::consts::PI + i as f32 / n as f32 * std::f32::consts::PI;
        let a1 = std::f32::consts::PI + (i + 1) as f32 / n as f32 * std::f32::consts::PI;
        let col = if i % 2 == 0 { rgb(0.95, 0.30, 0.25) } else { rgb(0.98, 0.95, 0.92) };
        let p0 = c + vec2(a0.cos() * r, a0.sin() * r * 0.75);
        let p1 = c + vec2(a1.cos() * r, a1.sin() * r * 0.75);
        gfx::tri3(c + vec2(0.0, 4.0 * s), p0, p1, darken(col, 0.8), col, col);
    }
}

/// Vertical light beam marking something worth walking to.
pub fn beacon(o: Vec2, s: f32, t: f32, col: Color) {
    let pulse = 0.7 + 0.3 * (t * 4.0).sin();
    let h = 220.0 * s;
    let w = 12.0 * s;
    gfx::quad4(
        [o + vec2(-w, -h), o + vec2(w, -h), o + vec2(w * 0.6, 0.0), o + vec2(-w * 0.6, 0.0)],
        [alpha(col, 0.0), alpha(col, 0.0), alpha(col, 0.35 * pulse), alpha(col, 0.35 * pulse)],
    );
    gfx::glow_ell(o, 40.0 * s, 16.0 * s, alpha(col, 0.5 * pulse));
}

pub fn lantern_post(o: Vec2, s: f32, t: f32) {
    shadow(o, s, 8.0, 3.0);
    recth(o, s, -2.2, -58.0, 4.4, 58.0, BARK_DARK, BARK_LIGHT);
    rect(o, s, -2.2, -58.0, 14.0, 3.0, BARK_DARK);
    line(o, s, 10.0, -55.0, 10.0, -50.0, 0.8, INK);
    let flick = 0.85 + 0.15 * (t * 9.0 + o.x).sin();
    gfx::rrect(o.x + 5.5 * s, o.y - 50.0 * s, 9.0 * s, 12.0 * s, 2.0 * s, rgb(1.0, 0.9 * flick, 0.55), rgb(1.0, 0.6, 0.25));
    rect(o, s, 5.0, -51.0, 10.0, 2.0, rgb(0.25, 0.25, 0.3));
    rect(o, s, 5.0, -38.5, 10.0, 1.8, rgb(0.25, 0.25, 0.3));
    gfx::glow(at(o, s, 10.0, -44.0), 22.0 * s, Color::new(1.0, 0.7, 0.3, 0.45 * flick));
    ball(o, s, 1.0, -59.0, 6.0, 1.8, SNOW);
}

pub fn barrel(o: Vec2, s: f32) {
    shadow(o, s, 11.0, 4.0);
    recth(o, s, -9.0, -22.0, 18.0, 22.0, rgb(0.42, 0.26, 0.14), rgb(0.70, 0.48, 0.28));
    for y in [-19.0, -5.0] {
        rect(o, s, -9.5, y, 19.0, 2.2, rgb(0.30, 0.30, 0.36));
    }
    ell(o, s, 0.0, -22.0, 9.0, 3.0, rgb(0.55, 0.36, 0.20));
    ball(o, s, -1.0, -23.0, 8.0, 2.8, SNOW);
}

pub fn snowman(o: Vec2, s: f32, t: f32) {
    shadow(o, s, 16.0, 5.0);
    ball(o, s, 0.0, -11.0, 14.0, 12.0, SNOW);
    ball(o, s, 0.0, -30.0, 10.0, 9.0, SNOW);
    ball(o, s, 0.0, -45.0, 7.5, 7.0, SNOW);
    circ(o, s, -2.5, -47.0, 1.0, INK);
    circ(o, s, 2.5, -47.0, 1.0, INK);
    tri(o, s, (0.0, -45.5), (0.0, -43.5), (7.0, -44.0), rgb(1.0, 0.55, 0.15));
    for y in [-34.0, -28.0, -22.0] {
        circ(o, s, 0.0, y, 1.1, INK);
    }
    let wave = (t * 2.0).sin() * 4.0;
    line(o, s, 8.0, -31.0, 18.0, -38.0 + wave, 1.4, BARK);
    line(o, s, -8.0, -31.0, -17.0, -36.0, 1.4, BARK);
    rectv(o, s, -6.0, -58.0, 12.0, 9.0, rgb(0.2, 0.2, 0.25), rgb(0.1, 0.1, 0.12));
    rect(o, s, -8.5, -50.0, 17.0, 2.0, rgb(0.15, 0.15, 0.18));
    ball(o, s, 0.0, -38.5, 8.0, 2.5, rgb(0.85, 0.25, 0.25));
}

pub fn banner(o: Vec2, s: f32, col: Color, t: f32) {
    shadow(o, s, 8.0, 3.0);
    recth(o, s, -1.8, -90.0, 3.6, 90.0, rgb(0.35, 0.35, 0.40), rgb(0.60, 0.60, 0.66));
    ball(o, s, 0.0, -91.0, 3.0, 3.0, GOLD);
    // waving cloth as a strip of quads
    let n = 8;
    for i in 0..n {
        let x0 = i as f32 * 4.0;
        let x1 = x0 + 4.0;
        let w0 = (t * 4.0 - x0 * 0.25).sin() * (x0 * 0.12);
        let w1 = (t * 4.0 - x1 * 0.25).sin() * (x1 * 0.12);
        let c = if (t * 4.0 - x0 * 0.25).cos() > 0.0 { col } else { darken(col, 0.8) };
        gfx::quad4([at(o, s, 2.0 + x0, -86.0 + w0), at(o, s, 2.0 + x1, -86.0 + w1), at(o, s, 2.0 + x1, -64.0 + w1), at(o, s, 2.0 + x0, -64.0 + w0)], [c; 4]);
    }
    gfx::ball(at(o, s, 12.0, -75.0 + (t * 4.0 - 10.0 * 0.25).sin() * 1.2), 3.5 * s, 3.5 * s, GOLD_LIGHT);
}

/// Frozen lake: glassy ice with reflections and cracks.
pub fn ice_lake(o: Vec2, s: f32, rx: f32, ry: f32, t: f32) {
    gfx::soft(o, rx * s * 1.15, ry * s * 1.2, Color::new(0.70, 0.82, 0.95, 0.6));
    gfx::poly_g(o, 40, rx * s, ry * s, 0.0, rgb(0.62, 0.84, 0.96), rgb(0.42, 0.66, 0.88));
    for k in 0..3 {
        let fk = k as f32;
        let x = -rx * 0.5 + fk * rx * 0.35;
        let sweep = ((t * 0.15 + fk * 0.3).fract() - 0.5) * rx * 0.6;
        gfx::quad4(
            [at(o, s, x + sweep, -ry * 0.55), at(o, s, x + sweep + 8.0, -ry * 0.55), at(o, s, x + sweep - 18.0, ry * 0.5), at(o, s, x + sweep - 26.0, ry * 0.5)],
            [Color::new(1.0, 1.0, 1.0, 0.18); 4],
        );
    }
    line(o, s, -rx * 0.3, -ry * 0.1, rx * 0.05, ry * 0.2, 0.8, Color::new(1.0, 1.0, 1.0, 0.5));
    line(o, s, rx * 0.05, ry * 0.2, rx * 0.25, ry * 0.05, 0.8, Color::new(1.0, 1.0, 1.0, 0.5));
    gfx::ell_ring(o, rx * s, ry * s, 2.0 * s, Color::new(0.92, 0.97, 1.0, 0.8));
}


/// Husky pup. `carry` is drawn in its mouth.
pub fn husky(o: Vec2, s: f32, face: f32, walk_t: f32, moving: bool, wag: f32, carry: Option<Item>) {
    let f = face;
    let hop = if moving { -(walk_t * 0.5).sin().abs() * 3.0 } else { 0.0 };
    shadow(o, s, 14.0, 4.5);
    let o2 = vec2(o.x, o.y + hop * s);
    let fur = rgb(0.58, 0.62, 0.70);
    let dark = rgb(0.38, 0.41, 0.49);
    let belly = rgb(0.97, 0.97, 1.0);
    let leg = |ph: f32| if moving { (walk_t + ph).sin() * 2.5 } else { 0.0 };
    for (kx, ph) in [(-8.0, 0.0), (-4.0, 3.1), (5.0, 1.5), (9.0, 4.6)] {
        let l = leg(ph);
        rectv(o, s, kx * f - 1.6, -7.0 + l.min(0.0), 3.2, 7.0, belly, rgb(0.85, 0.86, 0.9));
    }
    // curled tail, wagging
    let w = wag.sin() * 18.0;
    ball_rot(o2, s, -12.0 * f, -16.0, 6.0, 3.6, (-40.0 + w) * f, dark);
    ball_rot(o2, s, -13.5 * f, -17.5, 3.2, 2.2, (-40.0 + w) * f, belly);
    ball(o2, s, 0.0, -11.0, 13.0, 7.0, fur);
    ball(o2, s, 1.0 * f, -8.5, 9.0, 3.6, belly);
    // head
    ball(o2, s, 11.0 * f, -17.0, 7.5, 7.0, fur);
    ball(o2, s, 13.0 * f, -14.5, 5.5, 4.0, belly);
    tri(o2, s, (7.0 * f, -21.0), (10.5 * f, -22.0), (8.0 * f, -29.0), dark);
    tri(o2, s, (12.5 * f, -22.0), (16.0 * f, -21.0), (14.5 * f, -29.0), dark);
    tri(o2, s, (8.5 * f, -22.0), (10.0 * f, -22.5), (8.8 * f, -26.5), rgb(1.0, 0.75, 0.8));
    circ(o2, s, 13.0 * f, -18.5, 1.4, rgb(0.25, 0.55, 1.0));
    circ(o2, s, 12.7 * f, -19.0, 0.5, WHITE);
    ball(o2, s, 18.0 * f, -15.5, 1.8, 1.5, INK);
    if let Some(it) = carry {
        item(it, at(o2, s, 17.0 * f, -12.0), s * 0.7, 0.2 * f);
    } else if !moving {
        // tongue out
        ell(o2, s, 15.5 * f, -12.0, 1.6, 2.4, rgb(1.0, 0.45, 0.55));
    }
}

/// Ice-fishing hole with a little rod and bobbing float.
pub fn fishing_hole(o: Vec2, s: f32, t: f32, progress: f32) {
    gfx::soft(o, 34.0 * s, 14.0 * s, Color::new(0.85, 0.93, 1.0, 0.9));
    gfx::disc(o, 22.0 * s, 10.0 * s, rgb(0.92, 0.97, 1.0));
    gfx::poly_g(o, 24, 17.0 * s, 7.5 * s, 0.0, rgb(0.05, 0.18, 0.32), rgb(0.12, 0.32, 0.50));
    let rip = (t * 1.5).fract();
    gfx::ell_ring(o, (5.0 + rip * 11.0) * s, (2.2 + rip * 5.0) * s, 1.0 * s, Color::new(0.7, 0.9, 1.0, 0.6 * (1.0 - rip)));
    // rod on a stand
    rect(o, s, 20.0, -14.0, 2.5, 14.0, BARK);
    line(o, s, 21.0, -14.0, 2.0, -32.0, 1.2, BARK_LIGHT);
    let bob = (t * 3.0).sin() * 1.2 - progress * 3.0 * (t * 20.0).sin().abs();
    line(o, s, 2.0, -32.0, 1.0, -2.0 + bob, 0.5, Color::new(1.0, 1.0, 1.0, 0.7));
    ball(o, s, 1.0, -1.5 + bob, 2.0, 2.0, rgb(1.0, 0.3, 0.25));
    // spare fish on the ice
    item(Item::Fish, at(o, s, -24.0, 6.0), s * 0.8, 0.4);
}

/// Pointing hand for the "drag to move" hint.
pub fn hand(o: Vec2, r: f32, press: f32) {
    let s = r / 10.0;
    let skin = rgb(1.0, 0.86, 0.74);
    let k = 1.0 - press * 0.12;
    gfx::soft(o + vec2(2.0, 14.0) * s, 9.0 * s, 4.0 * s, Color::new(0.0, 0.0, 0.1, 0.25 * (1.0 - press)));
    gfx::rrect(o.x - 1.8 * s * k, o.y - 1.0 * s, 3.6 * s * k, 9.0 * s, 1.8 * s, skin, darken(skin, 0.9));
    gfx::ball(o + vec2(0.5, 9.5) * s * k, 6.5 * s * k, 5.5 * s * k, skin);
    for (x, y) in [(3.2, 7.0), (5.6, 8.0), (7.4, 9.5)] {
        gfx::ball(o + vec2(x, y) * s * k, 1.9 * s, 2.4 * s, darken(skin, 0.95));
    }
    gfx::rrect(o.x - 1.9 * s * k, o.y - 1.0 * s, 3.8 * s * k, 2.6 * s, 1.5 * s, rgb(1.0, 0.92, 0.88), rgb(1.0, 0.9, 0.85));
}


/// Glowing ice-crystal cluster (mined for super-fuel).
pub fn crystal_node(o: Vec2, s: f32, alive: bool, shake: f32, t: f32, pop: f32) {
    let sx = (t * 50.0).sin() * shake * 2.5;
    let o = vec2(o.x + sx * s, o.y);
    if !alive {
        shadow(o, s, 12.0, 4.0);
        for (x, h) in [(-6.0, 6.0), (2.0, 9.0), (8.0, 5.0)] {
            tri3(o, s, (x - 3.0, 0.0), (x + 3.0, 0.0), (x, -h), rgb(0.45, 0.70, 0.88), rgb(0.35, 0.60, 0.80), rgb(0.75, 0.92, 1.0));
        }
        return;
    }
    let k = (1.0 - pop * 0.5) * 1.45;
    shadow(o, s, 26.0 * k, 8.0 * k);
    let glow = 0.6 + 0.4 * (t * 2.0 + o.x * 0.01).sin();
    gfx::glow(at(o, s, 0.0, -18.0 * k), 40.0 * s * k, Color::new(0.35, 0.85, 1.0, 0.30 * glow));
    let shards = [(-14.0, 22.0, -12.0), (-5.0, 38.0, -4.0), (5.0, 30.0, 6.0), (13.0, 20.0, 14.0), (0.0, 16.0, 0.0)];
    for (x, h, lean) in shards {
        let (x, h, lean) = (x * k, h * k, lean * 0.4 * k);
        let w = 5.5 * k;
        tri3(o, s, (x - w, 0.0), (x, 0.0), (x + lean, -h), rgb(0.12, 0.45, 0.85), rgb(0.25, 0.65, 0.98), rgb(0.75, 0.95, 1.0));
        tri3(o, s, (x, 0.0), (x + w, 0.0), (x + lean, -h), rgb(0.35, 0.80, 1.0), rgb(0.20, 0.58, 0.92), rgb(0.92, 1.0, 1.0));
    }
    gfx::glint(at(o, s, -4.0 * k, -32.0 * k), 7.0 * s, Color::new(1.0, 1.0, 1.0, 0.5 + 0.5 * glow));
    ball(o, s, -10.0 * k, -2.0, 9.0 * k, 2.6, SNOW);
}


/// Five-point star (the Stars currency).
pub fn star_icon(c: Vec2, r: f32, col: Color) {
    let mut pts = Vec::with_capacity(10);
    for i in 0..10 {
        let a = -std::f32::consts::FRAC_PI_2 + i as f32 * std::f32::consts::PI / 5.0;
        let rr = if i % 2 == 0 { r } else { r * 0.45 };
        pts.push(c + vec2(a.cos(), a.sin()) * rr);
    }
    let inner = mix(col, WHITE, 0.45);
    for i in 0..10 {
        gfx::tri3(c, pts[i], pts[(i + 1) % 10], inner, col, darken(col, 0.85));
    }
}

pub fn bolt_icon(c: Vec2, r: f32, col: Color) {
    let s = r / 10.0;
    tri(c, s, (2.0, -10.0), (-6.0, 2.0), (1.0, 1.0), col);
    tri(c, s, (-1.0, -1.0), (6.0, -2.0), (-2.0, 10.0), col);
}

pub fn magnet_icon(c: Vec2, r: f32) {
    gfx::arc(c + vec2(0.0, -r * 0.1), r * 0.55, r * 0.32, 180.0, 180.0, rgb(0.9, 0.2, 0.2));
    gfx::rect(c.x - r * 0.71, c.y - r * 0.1, r * 0.32, r * 0.5, rgb(0.9, 0.2, 0.2));
    gfx::rect(c.x + r * 0.39, c.y - r * 0.1, r * 0.32, r * 0.5, rgb(0.9, 0.2, 0.2));
    gfx::rect(c.x - r * 0.71, c.y + r * 0.3, r * 0.32, r * 0.2, WHITE);
    gfx::rect(c.x + r * 0.39, c.y + r * 0.3, r * 0.32, r * 0.2, WHITE);
}

/// Icon for a boost kind, centred at `c`.
pub fn boost_icon(k: crate::sim::Boost, c: Vec2, r: f32) {
    match k {
        crate::sim::Boost::Speed => bolt_icon(c, r, rgb(0.55, 0.85, 1.0)),
        crate::sim::Boost::Magnet => magnet_icon(c, r),
        crate::sim::Boost::Gold => coin_icon(c, r * 0.8),
    }
}

pub fn boost_color(k: crate::sim::Boost) -> Color {
    match k {
        crate::sim::Boost::Speed => rgb(0.35, 0.75, 1.0),
        crate::sim::Boost::Magnet => rgb(1.0, 0.35, 0.40),
        crate::sim::Boost::Gold => rgb(1.0, 0.80, 0.25),
    }
}

/// Floating power-up orb.
pub fn orb(o: Vec2, s: f32, k: crate::sim::Boost, t: f32) {
    let bob = (t * 3.0).sin() * 5.0;
    let c = at(o, s, 0.0, -30.0 + bob);
    let col = boost_color(k);
    gfx::soft(o, 14.0 * s, 5.0 * s, SHADOW);
    gfx::quad4([o + vec2(-6.0, 0.0) * s, o + vec2(6.0, 0.0) * s, c + vec2(3.0, 0.0) * s, c + vec2(-3.0, 0.0) * s], [alpha(col, 0.3), alpha(col, 0.3), alpha(col, 0.0), alpha(col, 0.0)]);
    gfx::glow(c, 34.0 * s, alpha(col, 0.55));
    gfx::ball(c, 15.0 * s, 15.0 * s, mix(col, WHITE, 0.55));
    gfx::ring(c, 15.0 * s, 15.0 * s, col);
    boost_icon(k, c, 10.0 * s);
    gfx::glint(c + vec2(-6.0, -7.0) * s, 6.0 * s, Color::new(1.0, 1.0, 1.0, 0.8));
}

/// The bear-hunt trap arena: a ring of sharpened stakes.
pub fn trap_ring(o: Vec2, s: f32, active: bool, t: f32) {
    if active {
        let p = 0.5 + 0.5 * (t * 5.0).sin();
        gfx::soft(o, 130.0 * s, 60.0 * s, Color::new(1.0, 0.25, 0.15, 0.18 + 0.12 * p));
        gfx::ell_ring(o, 118.0 * s, 56.0 * s, 3.0 * s, Color::new(1.0, 0.35, 0.2, 0.6 + 0.3 * p));
    } else {
        gfx::ell_ring(o, 118.0 * s, 56.0 * s, 2.0 * s, Color::new(0.45, 0.35, 0.3, 0.45));
    }
}
pub fn stake(o: Vec2, s: f32) {
    shadow(o, s, 5.0, 2.0);
    recth(o, s, -2.5, -22.0, 5.0, 22.0, BARK_DARK, BARK_LIGHT);
    tri(o, s, (-2.5, -22.0), (2.5, -22.0), (0.0, -29.0), BARK_LIGHT);
    ball(o, s, 0.0, -21.0, 3.0, 1.2, SNOW);
}

pub fn crown(c: Vec2, s: f32) {
    let base = c;
    gfx::rect(base.x - 6.0 * s, base.y - 3.0 * s, 12.0 * s, 4.0 * s, GOLD);
    for x in [-6.0f32, 0.0, 6.0] {
        gfx::tri(base + vec2(x - 2.5, -2.5) * s, base + vec2(x + 2.5, -2.5) * s, base + vec2(x, -9.0) * s, GOLD);
        gfx::disc(base + vec2(x, -9.0) * s, 1.3 * s, 1.3 * s, GOLD_LIGHT);
    }
    gfx::disc(base + vec2(0.0, -1.0) * s, 1.4 * s, 1.4 * s, rgb(0.9, 0.2, 0.3));
}

// ───────────── Frost Fort ─────────────

/// Polar bear for the fort (scale `k`).
pub fn polar_bear(o: Vec2, s: f32, k: f32, face: f32, walk_t: f32, moving: bool, flash: f32, swipe: f32, t: f32) {
    let f = face;
    let s2 = s * k;
    let fl = |c: Color| mix(c, WHITE, flash * 0.9);
    let leg = |ph: f32| if moving { (walk_t + ph).sin() * 3.0 } else { 0.0 };
    let lunge = swipe * 10.0 * f;
    let o = vec2(o.x + lunge * s, o.y);
    let breathe = 1.0 + (t * 2.5 + o.x * 0.05).sin() * 0.02;
    shadow(o, s2, 30.0, 9.0);
    let fur = fl(rgb(0.96, 0.97, 1.0));
    let dark = fl(rgb(0.74, 0.80, 0.92));
    for (kx, ph) in [(-16.0, 0.0), (-8.0, 3.1), (9.0, 1.5), (17.0, 4.6)] {
        ball(o, s2, kx * f, -6.0 + leg(ph).min(0.0), 5.6, 7.2, dark);
    }
    ball(o, s2, -1.5 * f, -23.0, 27.0 * breathe, 16.5, fur);
    ball(o, s2, 23.0 * f, -30.0, 11.0, 10.5, fur);
    ball(o, s2, 18.0 * f, -40.0, 3.8, 3.6, dark);
    ball(o, s2, 31.0 * f, -27.0, 6.2, 4.6, fl(rgb(0.88, 0.90, 0.96)));
    ball(o, s2, 36.0 * f, -28.0, 2.3, 2.0, INK);
    circ(o, s2, 26.0 * f, -33.0, 1.7, INK);
    if swipe > 0.0 {
        for i in 0..3 {
            let y = -30.0 + i as f32 * 6.0;
            line(o, s2, 34.0 * f, y, 46.0 * f, y + 7.0, 1.8, alpha(WHITE, swipe));
        }
    }
}

/// The Keep at the heart of the fort.
pub fn keep(o: Vec2, s: f32, level: u8, flash: f32, t: f32) {
    let lv = level as f32;
    shadow(o, s, 74.0, 26.0);
    gfx::poly_g(at(o, s, 0.0, -6.0), 8, 68.0 * s, 36.0 * s, 22.5, STONE_LIGHT, darken(STONE, 0.75));
    let post = |o: Vec2, a: f32| {
        let x = a.cos() * 58.0;
        let y = -8.0 + a.sin() * 30.0;
        recth(o, s, x - 4.0, y - 28.0, 8.0, 28.0, BARK_DARK, BARK_LIGHT);
        tri(o, s, (x - 4.0, y - 28.0), (x + 4.0, y - 28.0), (x, y - 35.0), BARK_LIGHT);
        if level >= 3 {
            rect(o, s, x - 4.0, y - 18.0, 8.0, 2.0, rgb(0.3, 0.3, 0.36));
        }
    };
    for i in 0..18 {
        let a = std::f32::consts::PI + i as f32 / 18.0 * std::f32::consts::PI;
        post(o, a);
    }
    let wall_top = if level >= 2 { STONE_LIGHT } else { BARK_LIGHT };
    let wall_bot = if level >= 2 { darken(STONE, 0.8) } else { BARK_DARK };
    rectv(o, s, -34.0, -52.0, 68.0, 40.0, wall_top, wall_bot);
    rectv(o, s, -8.0, -32.0, 16.0, 20.0, rgb(0.32, 0.20, 0.12), rgb(0.18, 0.10, 0.06));
    let glow = 0.85 + 0.15 * (t * 7.0).sin();
    rectv(o, s, -26.0, -44.0, 12.0, 10.0, rgb(1.0, 0.9 * glow, 0.5), rgb(1.0, 0.6, 0.2));
    rectv(o, s, 14.0, -44.0, 12.0, 10.0, rgb(1.0, 0.9 * glow, 0.5), rgb(1.0, 0.6, 0.2));
    let roof = match level {
        1 => rgb(0.55, 0.30, 0.20),
        2 => rgb(0.30, 0.40, 0.65),
        3 => rgb(0.55, 0.22, 0.28),
        _ => rgb(0.80, 0.62, 0.18),
    };
    tri3(o, s, (-44.0, -50.0), (0.0, -50.0), (0.0, -86.0), darken(roof, 0.6), darken(roof, 0.75), darken(roof, 0.9));
    tri3(o, s, (0.0, -50.0), (44.0, -50.0), (0.0, -86.0), roof, lighten(roof, 0.1), lighten(roof, 0.2));
    tri3(o, s, (-24.0, -66.0), (24.0, -66.0), (0.0, -87.0), SNOW_SHADE, SNOW_LIT, SNOW_LIT);
    rect(o, s, -6.0, -98.0, 12.0, 10.0, rgb(0.3, 0.3, 0.35));
    let fl = (t * 9.0).sin();
    gfx::flame(at(o, s, 0.0, -98.0), at(o, s, fl * 2.0, -118.0 - fl * 3.0), 6.0 * s, FIRE_MID, FIRE_OUT);
    gfx::glow(at(o, s, 0.0, -104.0), 30.0 * s, Color::new(1.0, 0.55, 0.15, 0.45));
    for k in 0..(level as usize).min(4) {
        let x = -30.0 + k as f32 * 20.0;
        let c = [rgb(0.85, 0.22, 0.2), rgb(0.22, 0.45, 0.85), rgb(0.95, 0.75, 0.2), rgb(0.35, 0.7, 0.4)][k];
        line(o, s, x, -52.0, x, -76.0 - lv, 1.2, rgb(0.35, 0.35, 0.4));
        let w = (t * 4.0 + k as f32).sin() * 1.5;
        tri(o, s, (x, -76.0 - lv), (x + 10.0, -72.0 - lv + w), (x, -68.0 - lv), c);
    }
    for i in 0..18 {
        let a = i as f32 / 18.0 * std::f32::consts::PI;
        post(o, a);
    }
    if flash > 0.0 {
        gfx::soft(at(o, s, 0.0, -40.0), 80.0 * s, 60.0 * s, Color::new(1.0, 0.2, 0.15, 0.35 * flash));
    }
}

/// Watchtower that shoots arrows at bears.
pub fn watchtower(o: Vec2, s: f32, level: u8, aim: Vec2, recoil: f32, t: f32) {
    let lv = level.max(1) as f32;
    let h = 58.0 + 8.0 * lv;
    shadow(o, s, 26.0, 9.0);
    let (wood_l, wood_d) = if level >= 3 { (STONE_LIGHT, darken(STONE, 0.7)) } else { (BARK_LIGHT, BARK_DARK) };
    for (x0, x1) in [(-16.0, -10.0), (16.0, 10.0)] {
        line(o, s, x0, 0.0, x1, -h, 4.5, wood_d);
        line(o, s, x0 * 0.6, 2.0, x1 * 0.6, -h, 3.5, wood_l);
    }
    line(o, s, -14.0, -h * 0.35, 13.0, -h * 0.7, 2.0, wood_d);
    line(o, s, 14.0, -h * 0.35, -13.0, -h * 0.7, 2.0, wood_d);
    rectv(o, s, -20.0, -h - 6.0, 40.0, 8.0, wood_l, wood_d);
    if level >= 2 {
        rect(o, s, -20.0, -h - 2.5, 40.0, 1.5, rgb(0.30, 0.30, 0.36));
    }
    let a = aim.normalize_or_zero();
    let face = if a.x < 0.0 { -1.0 } else { 1.0 };
    ball(o, s, 0.0, -h - 14.0, 6.5, 7.0, rgb(0.30, 0.50, 0.32));
    ball(o, s, 0.0, -h - 24.0, 5.5, 5.5, rgb(1.0, 0.84, 0.70));
    ball(o, s, 0.0, -h - 27.0, 5.8, 3.0, rgb(0.25, 0.4, 0.25));
    let bow = vec2(a.x * 9.0, -h - 18.0 + a.y * 4.0) - vec2(a.x, a.y * 0.5) * recoil * 3.0;
    gfx::arc(at(o, s, bow.x, bow.y), 6.0 * s, 1.4 * s, if face > 0.0 { -70.0 } else { 110.0 }, 140.0, BARK_LIGHT);
    rect(o, s, -20.0, -h - 13.0, 3.0, 9.0, wood_d);
    rect(o, s, 17.0, -h - 13.0, 3.0, 9.0, wood_d);
    let roof = match level {
        1 => rgb(0.55, 0.32, 0.20),
        2 => rgb(0.70, 0.22, 0.20),
        _ => GOLD,
    };
    line(o, s, -18.0, -h - 6.0, -18.0, -h - 36.0, 1.6, wood_d);
    line(o, s, 18.0, -h - 6.0, 18.0, -h - 36.0, 1.6, wood_d);
    tri3(o, s, (-26.0, -h - 34.0), (26.0, -h - 34.0), (0.0, -h - 52.0), darken(roof, 0.7), roof, lighten(roof, 0.25));
    tri(o, s, (-12.0, -h - 43.0), (12.0, -h - 43.0), (0.0, -h - 53.0), SNOW);
    let fl = (t * 10.0 + o.x).sin();
    gfx::flame(at(o, s, 20.0, -h - 8.0), at(o, s, 20.0 + fl, -h - 18.0), 2.6 * s, FIRE_MID, FIRE_OUT);
    gfx::glow(at(o, s, 20.0, -h - 12.0), 14.0 * s, Color::new(1.0, 0.55, 0.2, 0.4));
}

/// Barricade of sharpened logs across a lane.
pub fn barricade(o: Vec2, s: f32, level: u8, across_x: bool, hp_frac: f32) {
    let n = 7;
    let lean_hurt = (1.0 - hp_frac).max(0.0);
    for i in 0..n {
        let k = i as f32 - (n - 1) as f32 * 0.5;
        if hp_frac < 0.35 && i % 3 == 1 {
            continue;
        }
        let (dx, dy) = if across_x { (k * 20.0, 0.0) } else { (0.0, k * 12.0) };
        let p = at(o, s, dx, dy);
        let tilt = if i % 2 == 0 { lean_hurt * 0.3 } else { -lean_hurt * 0.2 };
        let hgt = 34.0 - (i % 2) as f32 * 5.0;
        shadow(p, s, 9.0, 3.0);
        let top = p + vec2(tilt * 30.0, -hgt) * s;
        gfx::line(p, top, 8.0 * s, BARK_DARK);
        gfx::line(p + vec2(-1.5, 0.0) * s, top + vec2(-1.5, 0.0) * s, 4.0 * s, BARK_LIGHT);
        gfx::tri(top + vec2(-4.0, 0.0) * s, top + vec2(4.0, 0.0) * s, top + vec2(tilt * 10.0, -9.0) * s, WOOD_END);
        if level >= 2 {
            gfx::rect(p.x - 4.0 * s, p.y - 14.0 * s, 8.0 * s, 2.5 * s, rgb(0.30, 0.30, 0.36));
        }
        if level >= 3 {
            gfx::poly_g(p, 6, 8.0 * s, 4.5 * s, 0.0, STONE_LIGHT, STONE);
        }
        gfx::ball(top + vec2(0.0, 5.0) * s, 3.5 * s, 1.5 * s, SNOW);
    }
}

/// Rocky den where the bears come from.
pub fn bear_den(o: Vec2, s: f32, t: f32) {
    gfx::soft(o, 70.0 * s, 26.0 * s, SHADOW);
    for (x, y, r) in [(-40.0, -10.0, 26.0), (38.0, -8.0, 24.0), (0.0, -26.0, 30.0), (-20.0, -36.0, 18.0), (22.0, -38.0, 17.0)] {
        gfx::poly_g(at(o, s, x, y), 7, r * s, r * 0.8 * s, x, STONE_LIGHT, darken(STONE, 0.7));
    }
    ell(o, s, 0.0, -10.0, 24.0, 16.0, rgb(0.06, 0.06, 0.10));
    let blink = if (t * 0.7 + o.x * 0.01).fract() < 0.05 { 1.0 } else { 0.0 };
    for x in [-6.0, 6.0] {
        circ(o, s, x, -12.0, 1.6 * (1.0 - blink), rgb(1.0, 0.3, 0.2));
    }
    ball(o, s, 0.0, -50.0, 30.0, 8.0, SNOW);
}
