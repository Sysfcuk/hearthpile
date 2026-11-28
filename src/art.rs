//! Procedural artwork. Every sprite in the game is drawn here from primitives.
//! All functions take a screen-space ground anchor `o` and a scale `s`
//! (screen pixels per world unit); local coordinates are world units with
//! negative y pointing up.

use crate::sim::{Beast, Icon, Item};
use macroquad::prelude::*;

// ───────────── palette ─────────────
pub const SNOW: Color = Color::new(0.93, 0.96, 1.0, 1.0);
pub const SNOW_SHADE: Color = Color::new(0.80, 0.87, 0.96, 1.0);
pub const SHADOW: Color = Color::new(0.35, 0.45, 0.65, 0.28);
pub const INK: Color = Color::new(0.12, 0.14, 0.22, 1.0);
pub const BARK: Color = Color::new(0.48, 0.30, 0.17, 1.0);
pub const BARK_LIGHT: Color = Color::new(0.62, 0.42, 0.24, 1.0);
pub const WOOD_END: Color = Color::new(0.92, 0.77, 0.52, 1.0);
pub const PINE_DARK: Color = Color::new(0.09, 0.31, 0.29, 1.0);
pub const PINE_LIGHT: Color = Color::new(0.15, 0.44, 0.37, 1.0);
pub const STONE: Color = Color::new(0.47, 0.50, 0.57, 1.0);
pub const STONE_LIGHT: Color = Color::new(0.64, 0.67, 0.74, 1.0);
pub const GOLD: Color = Color::new(1.0, 0.78, 0.16, 1.0);
pub const GOLD_LIGHT: Color = Color::new(1.0, 0.92, 0.48, 1.0);
pub const GOLD_DARK: Color = Color::new(0.78, 0.52, 0.08, 1.0);
pub const FIRE_OUT: Color = Color::new(1.0, 0.42, 0.10, 1.0);
pub const FIRE_MID: Color = Color::new(1.0, 0.68, 0.18, 1.0);
pub const FIRE_IN: Color = Color::new(1.0, 0.95, 0.62, 1.0);
pub const RAW: Color = Color::new(0.88, 0.27, 0.33, 1.0);
pub const RAW_LIGHT: Color = Color::new(0.99, 0.62, 0.62, 1.0);
pub const COOKED: Color = Color::new(0.60, 0.31, 0.13, 1.0);
pub const COOKED_LIGHT: Color = Color::new(0.84, 0.52, 0.24, 1.0);
pub const ICE: Color = Color::new(0.70, 0.90, 1.0, 0.55);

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

// ───────────── primitive helpers in local space ─────────────
#[inline]
fn at(o: Vec2, s: f32, x: f32, y: f32) -> Vec2 {
    vec2(o.x + x * s, o.y + y * s)
}
#[inline]
pub fn ell(o: Vec2, s: f32, x: f32, y: f32, rx: f32, ry: f32, c: Color) {
    draw_ellipse(o.x + x * s, o.y + y * s, rx * s, ry * s, 0.0, c);
}
#[inline]
pub fn ell_rot(o: Vec2, s: f32, x: f32, y: f32, rx: f32, ry: f32, rot_deg: f32, c: Color) {
    draw_ellipse(o.x + x * s, o.y + y * s, rx * s, ry * s, rot_deg, c);
}
#[inline]
pub fn circ(o: Vec2, s: f32, x: f32, y: f32, r: f32, c: Color) {
    draw_circle(o.x + x * s, o.y + y * s, r * s, c);
}
#[inline]
pub fn rect(o: Vec2, s: f32, x: f32, y: f32, w: f32, h: f32, c: Color) {
    draw_rectangle(o.x + x * s, o.y + y * s, w * s, h * s, c);
}
#[inline]
pub fn rect_rot(o: Vec2, s: f32, x: f32, y: f32, w: f32, h: f32, rot: f32, c: Color) {
    draw_rectangle_ex(
        o.x + x * s,
        o.y + y * s,
        w * s,
        h * s,
        DrawRectangleParams { offset: vec2(0.5, 0.5), rotation: rot, color: c },
    );
}
#[inline]
pub fn tri(o: Vec2, s: f32, a: (f32, f32), b: (f32, f32), c: (f32, f32), col: Color) {
    draw_triangle(at(o, s, a.0, a.1), at(o, s, b.0, b.1), at(o, s, c.0, c.1), col);
}
#[inline]
pub fn line(o: Vec2, s: f32, x1: f32, y1: f32, x2: f32, y2: f32, th: f32, c: Color) {
    draw_line(o.x + x1 * s, o.y + y1 * s, o.x + x2 * s, o.y + y2 * s, th * s, c);
}

pub fn shadow(o: Vec2, s: f32, rx: f32, ry: f32) {
    ell(o, s, 0.0, 0.0, rx, ry, SHADOW);
}

// ───────────── items ─────────────

pub fn item(it: Item, o: Vec2, s: f32, rot: f32) {
    let (sn, cs) = rot.sin_cos();
    let rp = |x: f32, y: f32| vec2(o.x + (x * cs - y * sn) * s, o.y + (x * sn + y * cs) * s);
    match it {
        Item::Log => {
            draw_rectangle_ex(o.x, o.y, 24.0 * s, 8.0 * s, DrawRectangleParams { offset: vec2(0.5, 0.5), rotation: rot, color: BARK });
            let t = rp(-1.0, -2.0);
            draw_rectangle_ex(t.x, t.y, 22.0 * s, 2.6 * s, DrawRectangleParams { offset: vec2(0.5, 0.5), rotation: rot, color: BARK_LIGHT });
            let e = rp(12.0, 0.0);
            draw_ellipse(e.x, e.y, 3.2 * s, 4.2 * s, rot.to_degrees(), WOOD_END);
            draw_ellipse(e.x, e.y, 1.6 * s, 2.2 * s, rot.to_degrees(), BARK_LIGHT);
        }
        Item::Raw | Item::Cooked => {
            let (base, light) = if it == Item::Raw { (RAW, RAW_LIGHT) } else { (COOKED, COOKED_LIGHT) };
            let b0 = rp(5.0, 0.0);
            let b1 = rp(12.5, 0.0);
            draw_line(b0.x, b0.y, b1.x, b1.y, 3.2 * s, WHITE);
            let k1 = rp(13.0, -1.8);
            let k2 = rp(13.0, 1.8);
            draw_circle(k1.x, k1.y, 2.2 * s, WHITE);
            draw_circle(k2.x, k2.y, 2.2 * s, WHITE);
            let m = rp(-2.0, 0.0);
            draw_ellipse(m.x, m.y, 9.5 * s, 6.5 * s, rot.to_degrees(), darken(base, 0.8));
            let m2 = rp(-2.5, -0.8);
            draw_ellipse(m2.x, m2.y, 8.5 * s, 5.4 * s, rot.to_degrees(), base);
            let h = rp(-4.5, -2.2);
            draw_ellipse(h.x, h.y, 4.0 * s, 1.8 * s, rot.to_degrees(), light);
            if it == Item::Cooked {
                for k in 0..2 {
                    let a = rp(-6.0 + k as f32 * 5.0, -3.0);
                    let b = rp(-8.0 + k as f32 * 5.0, 3.0);
                    draw_line(a.x, a.y, b.x, b.y, 1.2 * s, darken(base, 0.55));
                }
            }
        }
        Item::Coal => {
            draw_poly(o.x, o.y, 6, 7.0 * s, rot.to_degrees() * 3.0, rgb(0.13, 0.13, 0.16));
            draw_poly(o.x - 1.5 * s, o.y - 1.5 * s, 5, 3.5 * s, 20.0, rgb(0.35, 0.36, 0.42));
        }
    }
}

pub fn coin(o: Vec2, s: f32) {
    draw_ellipse(o.x, o.y + 1.2 * s, 6.5 * s, 4.2 * s, 0.0, GOLD_DARK);
    draw_ellipse(o.x, o.y, 6.5 * s, 4.2 * s, 0.0, GOLD);
    draw_ellipse(o.x, o.y, 4.2 * s, 2.6 * s, 0.0, GOLD_LIGHT);
    draw_ellipse(o.x - 1.5 * s, o.y - 0.8 * s, 1.6 * s, 0.9 * s, 0.0, WHITE);
}

/// Upright coin used in UI.
pub fn coin_icon(o: Vec2, r: f32) {
    draw_circle(o.x, o.y + r * 0.12, r, GOLD_DARK);
    draw_circle(o.x, o.y, r, GOLD);
    draw_circle(o.x, o.y, r * 0.68, GOLD_LIGHT);
    draw_rectangle(o.x - r * 0.12, o.y - r * 0.42, r * 0.24, r * 0.84, GOLD_DARK);
    draw_circle(o.x - r * 0.35, o.y - r * 0.4, r * 0.18, WHITE);
}

/// A pile of items on the ground (stacked columns). `count` may be huge;
/// only `max_vis` are drawn.
pub fn item_pile(it: Option<Item>, o: Vec2, s: f32, count: u32, cols: u32, max_vis: u32) {
    let n = count.min(max_vis);
    let cols = cols.max(1);
    let h = if it.is_none() { 3.2 } else { 6.5 };
    let w = if it.is_none() { 12.0 } else { 20.0 };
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
}

pub const PLAYER_LOOK: Look = Look { coat: Color::new(0.90, 0.25, 0.20, 1.0), trim: Color::new(0.98, 0.95, 0.88, 1.0), hat: Color::new(0.98, 0.80, 0.20, 1.0), skin: Color::new(1.0, 0.82, 0.68, 1.0) };

pub fn survivor_look(coat: u8) -> Look {
    let coats = [rgb(0.42, 0.46, 0.56), rgb(0.36, 0.52, 0.62), rgb(0.55, 0.45, 0.62), rgb(0.50, 0.42, 0.35), rgb(0.35, 0.50, 0.42), rgb(0.62, 0.50, 0.40)];
    let skins = [rgb(1.0, 0.84, 0.72), rgb(0.86, 0.64, 0.48), rgb(0.62, 0.43, 0.30), rgb(0.95, 0.76, 0.60)];
    Look { coat: coats[coat as usize % 6], trim: rgb(0.88, 0.86, 0.82), hat: rgb(0.70, 0.70, 0.75), skin: skins[(coat as usize * 3 + 1) % 4] }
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
}

pub fn person(o: Vec2, s: f32, look: &Look, p: &Pose) {
    let shiver = (p.t * 55.0).sin() * 1.4 * p.shiver;
    let bob = if p.moving { -(p.walk_t.sin()).abs() * 2.5 } else { 0.0 } - p.happy * ((p.t * 14.0).sin().abs() * 8.0);
    let o = vec2(o.x + shiver * s, o.y);
    shadow(o, s, 13.0, 5.0);
    let f = p.face;
    let coat = if p.hurt > 0.0 { mix(look.coat, WHITE, p.hurt * 1.5) } else { look.coat };
    let coat_dark = darken(coat, 0.72);
    // boots
    let l1 = if p.moving { p.walk_t.sin() * 3.0 } else { 0.0 };
    ell(o, s, -5.0 + l1, -2.5 - l1.max(0.0) * 0.6, 4.5, 3.0, INK);
    ell(o, s, 5.0 - l1, -2.5 - (-l1).max(0.0) * 0.6, 4.5, 3.0, INK);
    let o2 = vec2(o.x, o.y + bob * s);
    // body
    ell(o2, s, 0.0, -13.0, 11.5, 12.0, coat_dark);
    ell(o2, s, -1.0 * f, -14.5, 9.8, 10.5, coat);
    rect(o2, s, -10.0, -9.0, 20.0, 2.6, darken(coat, 0.5));
    // zip / buttons
    circ(o2, s, 2.5 * f, -16.0, 1.2, look.trim);
    circ(o2, s, 2.5 * f, -12.0, 1.2, look.trim);
    // arms
    if p.carrying {
        ell(o2, s, -9.5, -24.0, 4.0, 3.6, coat_dark);
        ell(o2, s, 9.5, -24.0, 4.0, 3.6, coat_dark);
        circ(o2, s, -9.5, -27.0, 2.8, look.hat);
        circ(o2, s, 9.5, -27.0, 2.8, look.hat);
    } else {
        let sw = if p.moving { p.walk_t.sin() * 2.0 } else { 0.0 };
        ell(o2, s, -11.0, -14.0 + sw, 3.6, 5.5, coat_dark);
        ell(o2, s, 11.0, -14.0 - sw, 3.6, 5.5, coat_dark);
    }
    // head with hood
    circ(o2, s, 0.0, -31.0, 10.5, coat_dark);
    circ(o2, s, -0.8 * f, -31.5, 9.6, coat);
    circ(o2, s, 2.2 * f, -30.0, 7.6, look.trim);
    circ(o2, s, 2.6 * f, -30.0, 6.0, look.skin);
    // eyes
    let blink = if (p.t * 0.7 + o.x * 0.01).fract() < 0.04 { 0.25 } else { 1.0 };
    if p.frozen > 0.5 {
        line(o2, s, 0.5 * f, -31.0, 2.8 * f, -31.0, 1.0, INK);
        line(o2, s, 4.2 * f, -31.0, 6.5 * f, -31.0, 1.0, INK);
    } else {
        ell(o2, s, 1.4 * f + 0.4, -31.0, 1.1, 1.4 * blink, INK);
        ell(o2, s, 4.9 * f + 0.4, -31.0, 1.1, 1.4 * blink, INK);
    }
    ell(o2, s, 0.0 * f, -27.8, 1.6, 1.0, Color::new(1.0, 0.5, 0.5, 0.55));
    ell(o2, s, 6.0 * f, -27.8, 1.6, 1.0, Color::new(1.0, 0.5, 0.5, 0.55));
    if p.happy > 0.0 {
        draw_arc(o2.x + 3.5 * f * s, o2.y - 28.0 * s, 8, 2.2 * s, 20.0, 0.9 * s, 140.0, INK);
    }
    // pom-pom
    circ(o2, s, -1.0 * f, -42.0, 3.4, look.hat);

    // tool swing
    if p.swing > 0.0 && p.tool != Tool::None {
        let base = p.swing_dir.y.atan2(p.swing_dir.x);
        let a = base - 1.4 + (1.0 - p.swing) * 2.4;
        let hand = vec2(8.0 * f, -20.0);
        let len = 18.0;
        let tip = vec2(hand.x + a.cos() * len, hand.y + a.sin() * len * 0.7 - 4.0);
        line(o2, s, hand.x, hand.y, tip.x, tip.y, 2.6, BARK);
        match p.tool {
            Tool::Axe => {
                let perp = vec2(-a.sin(), a.cos());
                let h0 = tip - perp * 5.0;
                let h1 = tip + perp * 2.0;
                line(o2, s, h0.x, h0.y, h1.x, h1.y, 6.0, rgb(0.75, 0.78, 0.85));
                line(o2, s, h0.x, h0.y, h0.x + 0.5, h0.y + 0.5, 6.0, rgb(0.95, 0.96, 1.0));
            }
            Tool::Pick => {
                let perp = vec2(-a.sin(), a.cos());
                let h0 = tip - perp * 7.0;
                let h1 = tip + perp * 7.0;
                line(o2, s, h0.x, h0.y, h1.x, h1.y, 3.0, rgb(0.55, 0.58, 0.65));
            }
            Tool::Bow => {
                circ(o2, s, tip.x, tip.y, 3.0, rgb(0.8, 0.8, 0.85));
            }
            Tool::None => {}
        }
    }
    // ice block
    if p.frozen > 0.0 {
        let a = p.frozen.min(1.0);
        rect(o, s, -15.0, -50.0, 30.0, 50.0, alpha(ICE, a));
        rect(o, s, -15.0, -50.0, 30.0, 4.0, alpha(Color::new(0.9, 0.98, 1.0, 0.8), a));
        line(o, s, -10.0, -44.0, -4.0, -30.0, 1.5, alpha(WHITE, 0.8 * a));
        line(o, s, -8.0, -24.0, -5.0, -18.0, 1.2, alpha(WHITE, 0.7 * a));
        draw_rectangle_lines(o.x - 15.0 * s, o.y - 50.0 * s, 30.0 * s, 50.0 * s, 1.5 * s, alpha(rgb(0.6, 0.85, 1.0), a));
    }
}

/// The carried stack on someone's back. `n_vis` items are drawn (the rest are still flying in).
pub fn stack(o: Vec2, s: f32, items: &[Item], n_vis: usize, lean: f32, face: f32, t: f32, screen_h: f32) -> Vec2 {
    let n = n_vis.min(items.len());
    let total = items.len().max(1);
    let cols = crate::sim::stack_cols(total);
    let tall = crate::sim::stack_rows(total) as f32 * crate::sim::ITEM_H;
    let mut top = at(o, s, -face * 3.0, -crate::sim::SHOULDER_H + 8.0);
    for i in 0..n {
        let col = i % cols;
        let row = i / cols;
        let h = row as f32 * crate::sim::ITEM_H;
        let lean_eff = lean / (1.0 + tall / 900.0);
        let sway = lean_eff * h.powf(1.3) * 0.12 + (t * 1.7 + h * 0.004).sin() * h * 0.004;
        let x = -face * 3.0 + (col as f32 - (cols - 1) as f32 * 0.5) * 21.0 + sway;
        let y = -crate::sim::SHOULDER_H + 8.0 - h;
        let p = at(o, s, x, y);
        if p.y < -40.0 || p.y > screen_h + 40.0 {
            if row as f32 * crate::sim::ITEM_H > 0.0 {
                top = p;
            }
            continue;
        }
        let rot = (((i * 7919) % 13) as f32 - 6.0) * 0.018 + lean_eff * 0.15;
        item(items[i], p, s, rot);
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
    let o = vec2(o.x + lunge * s, o.y);
    match kind {
        Beast::Rabbit => {
            let hop = if moving { -(walk_t * 1.3).sin().abs() * 7.0 } else { 0.0 };
            shadow(o, s, 10.0, 4.0);
            let o2 = vec2(o.x, o.y + hop * s);
            let body = fl(rgb(0.97, 0.97, 1.0));
            let shade = fl(rgb(0.80, 0.84, 0.93));
            circ(o2, s, -9.0 * f, -9.0, 3.4, body);
            ell(o2, s, 0.0, -8.0, 10.0, 7.5, shade);
            ell(o2, s, -0.5 * f, -9.0, 9.0, 6.4, body);
            circ(o2, s, 7.0 * f, -13.0, 6.0, body);
            ell_rot(o2, s, 5.0 * f, -23.0, 2.2, 7.5, -12.0 * f, body);
            ell_rot(o2, s, 8.5 * f, -23.0, 2.2, 7.5, 12.0 * f, body);
            ell_rot(o2, s, 5.0 * f, -23.0, 1.0, 5.0, -12.0 * f, rgb(1.0, 0.7, 0.75));
            circ(o2, s, 9.5 * f, -14.0, 1.2, INK);
            circ(o2, s, 12.5 * f, -12.0, 1.1, rgb(1.0, 0.55, 0.6));
        }
        Beast::Wolf => {
            shadow(o, s, 20.0, 6.0);
            let fur = fl(rgb(0.50, 0.54, 0.62));
            let dark = fl(rgb(0.36, 0.39, 0.47));
            let belly = fl(rgb(0.82, 0.84, 0.90));
            for (k, ph) in [(-11.0, 0.0), (-5.0, 3.1), (6.0, 1.5), (12.0, 4.6)] {
                rect(o, s, k * f - 2.0, -10.0 + leg(ph).min(0.0), 4.0, 10.0, dark);
            }
            ell_rot(o, s, -20.0 * f, -20.0, 10.0, 4.0, -25.0 * f, dark);
            ell(o, s, 0.0, -15.0, 18.0, 8.5, fur);
            ell(o, s, 1.0 * f, -11.5, 12.0, 4.0, belly);
            circ(o, s, 15.0 * f, -21.0, 8.0, fur);
            ell(o, s, 22.0 * f, -18.5, 6.5, 4.0, belly);
            circ(o, s, 27.5 * f, -19.5, 1.8, INK);
            tri(o, s, (10.0 * f, -26.0), (14.0 * f, -27.0), (11.0 * f, -34.0), dark);
            tri(o, s, (16.0 * f, -27.0), (20.0 * f, -26.0), (18.0 * f, -34.0), dark);
            circ(o, s, 17.5 * f, -23.0, 1.5, rgb(1.0, 0.85, 0.2));
            if swipe > 0.0 {
                tri(o, s, (24.0 * f, -16.0), (28.0 * f, -16.0), (26.0 * f, -12.0), WHITE);
            }
        }
        Beast::Bear | Beast::Boss => {
            let k = if kind == Beast::Boss { 2.2 } else { 1.0 };
            let s2 = s * k;
            shadow(o, s2, 30.0, 9.0);
            let (furc, darkc) = if kind == Beast::Boss { (rgb(0.94, 0.96, 1.0), rgb(0.72, 0.80, 0.93)) } else { (rgb(0.46, 0.31, 0.20), rgb(0.33, 0.21, 0.13)) };
            let fur = fl(furc);
            let dark = fl(darkc);
            for (kx, ph) in [(-16.0, 0.0), (-8.0, 3.1), (9.0, 1.5), (17.0, 4.6)] {
                ell(o, s2, kx * f, -6.0 + leg(ph).min(0.0), 5.5, 7.0, dark);
            }
            ell(o, s2, 0.0, -22.0, 28.0, 17.0, dark);
            ell(o, s2, -1.5 * f, -24.0, 25.0, 14.5, fur);
            if kind == Beast::Boss {
                for i in 0..5 {
                    let x = -16.0 + i as f32 * 7.0;
                    let h = 9.0 + ((i * 3) % 4) as f32 * 2.0;
                    tri(o, s2, (x - 3.5, -35.0), (x + 3.5, -35.0), (x + 1.0, -35.0 - h), fl(rgb(0.55, 0.85, 1.0)));
                    tri(o, s2, (x - 1.0, -35.0), (x + 3.5, -35.0), (x + 1.0, -35.0 - h), fl(rgb(0.80, 0.95, 1.0)));
                }
            }
            circ(o, s2, 23.0 * f, -30.0, 11.0, fur);
            circ(o, s2, 18.0 * f, -40.0, 4.0, dark);
            circ(o, s2, 28.0 * f, -40.0, 4.0, dark);
            ell(o, s2, 31.0 * f, -27.0, 6.0, 4.5, if kind == Beast::Boss { fl(rgb(0.85, 0.88, 0.95)) } else { fl(rgb(0.62, 0.45, 0.32)) });
            circ(o, s2, 36.0 * f, -28.0, 2.2, INK);
            let eye = if kind == Beast::Boss { rgb(0.9, 0.15, 0.2) } else { INK };
            circ(o, s2, 26.0 * f, -33.0, 1.8, eye);
            if kind == Beast::Boss {
                // glowing breath
                let a = 0.3 + 0.2 * (t * 3.0).sin();
                ell(o, s2, 40.0 * f, -27.0, 5.0, 3.0, Color::new(0.8, 0.95, 1.0, a));
            }
            if swipe > 0.0 {
                for i in 0..3 {
                    let y = -30.0 + i as f32 * 6.0;
                    line(o, s2, 34.0 * f, y, 44.0 * f, y + 6.0, 1.6, alpha(WHITE, swipe));
                }
            }
        }
        Beast::Elk => {
            shadow(o, s, 22.0, 6.0);
            let fur = fl(rgb(0.58, 0.42, 0.28));
            let dark = fl(rgb(0.40, 0.28, 0.18));
            for (kx, ph) in [(-14.0, 0.0), (-8.0, 3.1), (9.0, 1.5), (15.0, 4.6)] {
                let l = leg(ph);
                line(o, s, kx * f, -20.0, kx * f + l * 0.6, -1.0, 2.6, dark);
            }
            ell(o, s, 0.0, -25.0, 21.0, 10.0, fur);
            ell(o, s, -12.0 * f, -24.0, 7.0, 7.0, fl(rgb(0.85, 0.78, 0.66)));
            line(o, s, 15.0 * f, -28.0, 22.0 * f, -40.0, 6.0, fur);
            ell(o, s, 25.0 * f, -42.0, 7.0, 5.0, fur);
            circ(o, s, 27.0 * f, -44.0, 1.4, INK);
            let ant = fl(rgb(0.90, 0.84, 0.70));
            line(o, s, 21.0 * f, -46.0, 16.0 * f, -60.0, 1.8, ant);
            line(o, s, 18.0 * f, -54.0, 11.0 * f, -56.0, 1.5, ant);
            line(o, s, 24.0 * f, -46.0, 30.0 * f, -60.0, 1.8, ant);
            line(o, s, 27.0 * f, -54.0, 34.0 * f, -55.0, 1.5, ant);
        }
    }
}

// ───────────── nature ─────────────

pub fn pine(o: Vec2, s: f32, big: bool, shake: f32, t: f32, pop: f32, seed: f32) {
    let k = if big { 1.45 } else { 1.0 } * (1.0 - pop * 0.5);
    let sx = (t * 45.0).sin() * shake * 3.0;
    shadow(o, s, 26.0 * k, 9.0 * k);
    rect(o, s, -4.0 * k, -16.0 * k, 8.0 * k, 16.0 * k, BARK);
    rect(o, s, -4.0 * k, -16.0 * k, 3.0 * k, 16.0 * k, darken(BARK, 0.75));
    let dark = if big { darken(PINE_DARK, 0.85) } else { PINE_DARK };
    let light = if big { darken(PINE_LIGHT, 0.88) } else { PINE_LIGHT };
    let tint = (seed * 13.7).fract() * 0.08;
    let light = Color::new(light.r + tint, light.g + tint * 0.5, light.b, 1.0);
    for i in 0..3 {
        let fi = i as f32;
        let by = (-12.0 - fi * 19.0) * k;
        let w = (32.0 - fi * 8.0) * k;
        let h = 32.0 * k;
        let cx = sx * (fi + 1.0) * 0.5;
        tri(o, s, (cx - w, by), (cx, by + 2.0 * k), (cx, by - h), dark);
        tri(o, s, (cx, by + 2.0 * k), (cx + w, by), (cx, by - h), light);
        // snow
        tri(o, s, (cx - w * 0.38, by - h * 0.58), (cx + w * 0.38, by - h * 0.58), (cx, by - h - 1.0), SNOW);
        ell(o, s, cx - w * 0.55, by - 1.0, w * 0.28, 2.6 * k, SNOW);
        ell(o, s, cx + w * 0.45, by - 0.5, w * 0.22, 2.2 * k, SNOW_SHADE);
    }
}

pub fn stump(o: Vec2, s: f32, big: bool) {
    let k = if big { 1.45 } else { 1.0 };
    shadow(o, s, 12.0 * k, 5.0 * k);
    rect(o, s, -6.0 * k, -8.0 * k, 12.0 * k, 8.0 * k, BARK);
    ell(o, s, 0.0, -8.0 * k, 6.0 * k, 3.0 * k, WOOD_END);
    ell(o, s, 0.0, -8.0 * k, 3.0 * k, 1.5 * k, BARK_LIGHT);
    ell(o, s, -3.0 * k, -9.0 * k, 3.0 * k, 1.2 * k, SNOW);
}

pub fn coal_rock(o: Vec2, s: f32, alive: bool, shake: f32, t: f32, pop: f32) {
    let sx = (t * 50.0).sin() * shake * 2.5;
    let o = vec2(o.x + sx * s, o.y);
    if !alive {
        shadow(o, s, 14.0, 5.0);
        draw_poly(o.x, o.y - 4.0 * s, 6, 8.0 * s, 10.0, STONE);
        draw_poly(o.x + 8.0 * s, o.y - 2.0 * s, 5, 5.0 * s, 30.0, darken(STONE, 0.8));
        return;
    }
    let k = 1.0 - pop * 0.5;
    shadow(o, s, 28.0 * k, 9.0 * k);
    draw_poly(o.x, o.y - 16.0 * s * k, 7, 24.0 * s * k, 8.0, darken(STONE, 0.75));
    draw_poly(o.x - 3.0 * s * k, o.y - 19.0 * s * k, 7, 20.0 * s * k, 20.0, STONE);
    for (x, y, r) in [(-8.0, -14.0, 4.5), (6.0, -20.0, 5.5), (3.0, -9.0, 3.5), (-4.0, -24.0, 3.0)] {
        draw_poly(o.x + x * s * k, o.y + y * s * k, 5, r * s * k, x * 7.0, rgb(0.10, 0.10, 0.13));
        circ(o, s, x * k - 1.0, y * k - 1.0, r * 0.3 * k, rgb(0.38, 0.38, 0.45));
    }
    ell(o, s, -4.0 * k, -34.0 * k, 13.0 * k, 5.0 * k, SNOW);
}

pub fn decal(o: Vec2, s: f32, kind: u8, seed: f32) {
    match kind {
        0 => ell(o, s, 0.0, 0.0, 40.0 + seed * 30.0, 14.0 + seed * 8.0, Color::new(0.82, 0.88, 0.97, 0.5)),
        1 => {
            // little rock
            ell(o, s, 0.0, 0.0, 8.0, 3.0, SHADOW);
            draw_poly(o.x, o.y - 3.0 * s, 5, 6.0 * s, seed * 90.0, STONE);
            ell(o, s, -1.0, -6.0, 4.0, 1.6, SNOW);
        }
        2 => {
            // grass tufts poking through the snow
            for i in 0..4 {
                let x = (i as f32 - 1.5) * 3.0;
                line(o, s, x, 0.0, x + (i as f32 - 1.5) * 1.5, -7.0 - (i % 2) as f32 * 3.0, 1.4, rgb(0.45, 0.55, 0.40));
            }
        }
        3 => {
            // snowy bush
            ell(o, s, 0.0, 0.0, 14.0, 4.0, SHADOW);
            circ(o, s, -6.0, -6.0, 7.0, PINE_DARK);
            circ(o, s, 5.0, -7.0, 8.0, PINE_LIGHT);
            ell(o, s, 0.0, -12.0, 9.0, 3.0, SNOW);
        }
        _ => {
            // sparkle
            let a = 0.6;
            line(o, s, -3.0, 0.0, 3.0, 0.0, 1.0, alpha(WHITE, a));
            line(o, s, 0.0, -3.0, 0.0, 3.0, 1.0, alpha(WHITE, a));
        }
    }
}

// ───────────── buildings ─────────────

pub fn hearth(o: Vec2, s: f32, level: u8, fuel_frac: f32, t: f32) {
    let lv = level as f32;
    let k = 1.0 + lv * 0.04;
    shadow(o, s, 62.0 * k, 22.0 * k);
    // stone base
    ell(o, s, 0.0, -6.0, 56.0 * k, 30.0 * k, darken(STONE, 0.7));
    ell(o, s, 0.0, -10.0, 54.0 * k, 27.0 * k, STONE);
    ell(o, s, 0.0, -12.0, 40.0 * k, 18.0 * k, rgb(0.20, 0.13, 0.11));
    // stones on rim
    for i in 0..14 {
        let a = i as f32 / 14.0 * std::f32::consts::TAU;
        let x = a.cos() * 47.0 * k;
        let y = -10.0 + a.sin() * 23.0 * k;
        let c = if i % 3 == 0 { STONE_LIGHT } else { mix(STONE, STONE_LIGHT, 0.4) };
        ell(o, s, x, y, 8.5, 6.0, darken(c, 0.8));
        ell(o, s, x - 1.0, y - 1.5, 7.0, 4.6, c);
        if a.sin() < -0.3 {
            ell(o, s, x - 1.0, y - 4.5, 5.0, 2.0, SNOW);
        }
    }
    // level ornaments: iron frame and golden ring
    if level >= 4 {
        ell(o, s, 0.0, -14.0, 44.0 * k, 20.0 * k, Color::new(0.25, 0.25, 0.3, 0.0));
        for x in [-36.0 * k, 36.0 * k] {
            rect(o, s, x - 2.5, -70.0, 5.0, 60.0, rgb(0.24, 0.24, 0.29));
        }
        rect(o, s, -38.0 * k, -72.0, 76.0 * k, 5.0, rgb(0.28, 0.28, 0.34));
    }
    if level >= 7 {
        draw_ellipse_lines(o.x, o.y - 12.0 * s, 58.0 * k * s, 30.0 * k * s, 0.0, 3.0 * s, GOLD);
    }
    // logs
    rect_rot(o, s, -8.0, -16.0, 50.0, 8.0, 0.35, BARK);
    rect_rot(o, s, 8.0, -16.0, 50.0, 8.0, -0.35, darken(BARK, 0.85));
    if fuel_frac > 0.0 {
        let f = (0.45 + 0.55 * fuel_frac) * k;
        for (layer, col, wmul, hmul) in [(0, FIRE_OUT, 1.0, 1.0), (1, FIRE_MID, 0.72, 0.75), (2, FIRE_IN, 0.42, 0.5)] {
            for i in 0..5 {
                let fi = i as f32;
                let x = (fi - 2.0) * 10.0 * f;
                let fl = (t * (8.0 + fi * 1.7) + fi * 2.1 + layer as f32).sin();
                let h = (38.0 + fl * 10.0 - (fi - 2.0).abs() * 7.0) * f * hmul;
                let w = 10.0 * f * wmul;
                let base = -16.0;
                let tipx = x + (t * 5.0 + fi).sin() * 4.0 * f;
                tri(o, s, (x - w, base), (x + w, base), (tipx, base - h), col);
                circ(o, s, x, base - 2.0, w * 0.95, col);
            }
        }
    } else {
        // smouldering
        for i in 0..4 {
            let fi = i as f32;
            circ(o, s, (fi - 1.5) * 9.0, -16.0, 3.0, Color::new(0.6 + 0.3 * (t * 3.0 + fi).sin().abs(), 0.15, 0.08, 1.0));
        }
    }
}

pub fn grill(o: Vec2, s: f32, raw: u32, cooking: bool, t: f32) {
    shadow(o, s, 40.0, 12.0);
    // brick base
    rect(o, s, -32.0, -24.0, 64.0, 24.0, rgb(0.60, 0.33, 0.25));
    for r in 0..3 {
        let y = -24.0 + r as f32 * 8.0;
        line(o, s, -32.0, y, 32.0, y, 0.8, rgb(0.45, 0.24, 0.18));
        for c in 0..4 {
            let x = -32.0 + c as f32 * 16.0 + if r % 2 == 0 { 8.0 } else { 0.0 };
            line(o, s, x, y, x, y + 8.0, 0.8, rgb(0.45, 0.24, 0.18));
        }
    }
    // fire glow under grate
    if cooking {
        let a = 0.6 + 0.3 * (t * 12.0).sin();
        rect(o, s, -26.0, -31.0, 52.0, 6.0, Color::new(1.0, 0.5, 0.1, a));
    }
    // grate
    rect(o, s, -34.0, -34.0, 68.0, 9.0, rgb(0.20, 0.20, 0.24));
    for i in 0..8 {
        let x = -30.0 + i as f32 * 8.5;
        line(o, s, x, -34.0, x, -25.0, 1.2, rgb(0.42, 0.42, 0.48));
    }
    let shown = raw.min(4);
    for i in 0..shown {
        let x = -20.0 + i as f32 * 13.5;
        let wob = if cooking { (t * 20.0 + i as f32).sin() * 0.5 } else { 0.0 };
        item(Item::Raw, at(o, s, x, -36.0 + wob), s * 0.75, 0.3);
    }
    // little chimney
    rect(o, s, 22.0, -56.0, 8.0, 22.0, rgb(0.30, 0.30, 0.34));
}

pub fn counter(o: Vec2, s: f32) {
    shadow(o, s, 50.0, 12.0);
    rect(o, s, -44.0, -22.0, 88.0, 22.0, rgb(0.55, 0.36, 0.20));
    for i in 0..4 {
        let x = -44.0 + i as f32 * 22.0;
        line(o, s, x, -22.0, x, 0.0, 1.0, rgb(0.42, 0.26, 0.14));
    }
    rect(o, s, -48.0, -30.0, 96.0, 10.0, rgb(0.78, 0.56, 0.32));
    rect(o, s, -48.0, -30.0, 96.0, 3.0, rgb(0.88, 0.70, 0.45));
    ell(o, s, -30.0, -31.0, 12.0, 2.5, SNOW);
    // sign post with a meat icon
    rect(o, s, -50.0, -72.0, 4.0, 44.0, BARK);
    rect(o, s, -66.0, -84.0, 36.0, 22.0, rgb(0.90, 0.80, 0.60));
    draw_rectangle_lines(o.x - 66.0 * s, o.y - 84.0 * s, 36.0 * s, 22.0 * s, 2.0 * s, BARK);
    item(Item::Cooked, at(o, s, -49.0, -73.0), s * 0.9, -0.2);
}

pub fn cabin(o: Vec2, s: f32, roof: Color, icon_kind: Icon, t: f32) {
    shadow(o, s, 52.0, 14.0);
    rect(o, s, -40.0, -42.0, 80.0, 42.0, BARK);
    for i in 0..6 {
        let y = -42.0 + i as f32 * 7.0;
        rect(o, s, -40.0, y, 80.0, 1.4, darken(BARK, 0.7));
        circ(o, s, -40.0, y + 3.5, 3.4, WOOD_END);
        circ(o, s, 40.0, y + 3.5, 3.4, WOOD_END);
    }
    rect(o, s, -9.0, -26.0, 18.0, 26.0, rgb(0.25, 0.15, 0.09));
    circ(o, s, 5.0, -13.0, 1.4, GOLD);
    // window glow
    rect(o, s, 18.0, -32.0, 14.0, 11.0, rgb(1.0, 0.82, 0.4));
    line(o, s, 25.0, -32.0, 25.0, -21.0, 1.2, BARK);
    // chimney
    rect(o, s, 18.0, -80.0, 10.0, 22.0, STONE);
    // roof
    tri(o, s, (-50.0, -40.0), (0.0, -40.0), (0.0, -76.0), darken(roof, 0.8));
    tri(o, s, (0.0, -40.0), (50.0, -40.0), (0.0, -76.0), roof);
    tri(o, s, (-30.0, -54.0), (30.0, -54.0), (0.0, -77.0), SNOW);
    ell(o, s, -35.0, -42.0, 16.0, 3.0, SNOW);
    ell(o, s, 30.0, -42.0, 18.0, 3.0, SNOW_SHADE);
    // sign
    rect(o, s, -36.0, -36.0, 22.0, 18.0, rgb(0.92, 0.84, 0.66));
    icon(icon_kind, at(o, s, -25.0, -27.0), 8.0 * s, t);
}

pub fn tent(o: Vec2, s: f32, color: Color, lit: bool) {
    shadow(o, s, 34.0, 10.0);
    tri(o, s, (-32.0, 0.0), (0.0, 0.0), (0.0, -44.0), darken(color, 0.78));
    tri(o, s, (0.0, 0.0), (32.0, 0.0), (0.0, -44.0), color);
    tri(o, s, (-9.0, 0.0), (9.0, 0.0), (0.0, -24.0), if lit { rgb(1.0, 0.8, 0.4) } else { rgb(0.2, 0.15, 0.12) });
    tri(o, s, (-11.0, -30.0), (11.0, -30.0), (0.0, -45.0), SNOW);
    line(o, s, 0.0, -44.0, 0.0, -52.0, 1.5, BARK);
    line(o, s, -32.0, 0.0, -40.0, 4.0, 0.8, BARK_LIGHT);
    line(o, s, 32.0, 0.0, 40.0, 4.0, 0.8, BARK_LIGHT);
}

// ───────────── icons (UI and pads) ─────────────

pub fn icon(kind: Icon, c: Vec2, r: f32, t: f32) {
    let s = r / 10.0;
    let o = c;
    match kind {
        Icon::Pack => {
            rect(o, s, -7.0, -8.0, 14.0, 16.0, rgb(0.55, 0.38, 0.22));
            rect(o, s, -7.0, -8.0, 14.0, 5.0, rgb(0.70, 0.50, 0.30));
            rect(o, s, -4.0, 1.0, 8.0, 5.0, rgb(0.45, 0.30, 0.18));
            line(o, s, -4.0, -8.0, -4.0, -11.0, 2.0, rgb(0.45, 0.30, 0.18));
            line(o, s, 4.0, -8.0, 4.0, -11.0, 2.0, rgb(0.45, 0.30, 0.18));
            line(o, s, -4.0, -11.0, 4.0, -11.0, 2.0, rgb(0.45, 0.30, 0.18));
        }
        Icon::Boots => {
            rect(o, s, -5.0, -9.0, 8.0, 13.0, rgb(0.50, 0.30, 0.18));
            ell(o, s, 1.0, 5.0, 9.0, 4.0, rgb(0.40, 0.22, 0.12));
            rect(o, s, -6.0, -10.0, 10.0, 3.0, rgb(0.95, 0.92, 0.85));
            line(o, s, -11.0, -2.0, -15.0, -2.0, 1.5, WHITE);
            line(o, s, -11.0, 2.0, -16.0, 2.0, 1.5, WHITE);
        }
        Icon::Axe => {
            line(o, s, -7.0, 9.0, 6.0, -8.0, 2.6, BARK_LIGHT);
            tri(o, s, (2.0, -11.0), (11.0, -6.0), (4.0, -1.0), rgb(0.75, 0.78, 0.86));
            tri(o, s, (2.0, -11.0), (6.0, -9.0), (4.0, -1.0), rgb(0.95, 0.96, 1.0));
        }
        Icon::Grill => {
            rect(o, s, -10.0, -2.0, 20.0, 9.0, rgb(0.6, 0.33, 0.25));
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
            draw_arc(o.x, o.y, 12, 9.0 * s, -70.0, 2.0 * s, 140.0, BARK_LIGHT);
            line(o, s, 3.0, -8.5, 3.0, 8.5, 0.8, WHITE);
            line(o, s, -9.0, 0.0, 8.0, 0.0, 1.5, rgb(0.85, 0.85, 0.85));
            tri(o, s, (-11.0, 0.0), (-7.0, -2.5), (-7.0, 2.5), rgb(0.6, 0.6, 0.65));
        }
        Icon::Runner => {
            item(Item::Cooked, at(o, s, -2.0, 0.0), s * 0.9, 0.0);
            line(o, s, -14.0, -4.0, -9.0, -4.0, 1.5, WHITE);
            line(o, s, -15.0, 1.0, -10.0, 1.0, 1.5, WHITE);
            line(o, s, -14.0, 6.0, -9.0, 6.0, 1.5, WHITE);
        }
        Icon::Miner => {
            item(Item::Coal, at(o, s, 3.0, 4.0), s * 0.9, 0.0);
            line(o, s, -8.0, 9.0, 4.0, -7.0, 2.2, BARK_LIGHT);
            draw_arc(o.x + 4.0 * s, o.y - 7.0 * s, 10, 7.0 * s, 150.0, 2.4 * s, 120.0, rgb(0.6, 0.62, 0.7));
        }
        Icon::Tent => {
            tri(o, s, (-11.0, 8.0), (11.0, 8.0), (0.0, -10.0), rgb(0.85, 0.45, 0.3));
            tri(o, s, (-3.0, 8.0), (3.0, 8.0), (0.0, -1.0), rgb(1.0, 0.85, 0.45));
        }
        Icon::Zone => {
            line(o, s, -6.0, 10.0, -6.0, -10.0, 2.0, BARK);
            let wave = (t * 6.0).sin() * 1.5;
            tri(o, s, (-6.0, -10.0), (10.0, -6.0 + wave), (-6.0, -1.0), rgb(0.95, 0.30, 0.25));
        }
    }
}

/// Floor unlock pad (foreshortened square) with fill progress.
pub fn pad(o: Vec2, s: f32, half: f32, frac: f32, ready: bool, t: f32) {
    let w = half * 2.0 * s;
    let h = half * 1.4 * s;
    let x = o.x - w / 2.0;
    let y = o.y - h / 2.0;
    let base = if ready { Color::new(0.15, 0.25, 0.50, 0.42) } else { Color::new(0.30, 0.32, 0.40, 0.30) };
    draw_rectangle(x, y, w, h, base);
    if frac > 0.0 {
        draw_rectangle(x, y + h * (1.0 - frac), w, h * frac, Color::new(1.0, 0.80, 0.20, 0.75));
    }
    let pulse = if ready { 0.65 + 0.35 * (t * 4.0).sin() } else { 0.35 };
    let edge = Color::new(1.0, 1.0, 1.0, pulse);
    // dashed border
    let dash = 8.0 * s;
    let th = 2.5 * s;
    let mut d = 0.0;
    while d < w {
        let l = dash.min(w - d);
        draw_line(x + d, y, x + d + l * 0.6, y, th, edge);
        draw_line(x + d, y + h, x + d + l * 0.6, y + h, th, edge);
        d += dash;
    }
    let mut d = 0.0;
    while d < h {
        let l = dash.min(h - d);
        draw_line(x, y + d, x, y + d + l * 0.6, th, edge);
        draw_line(x + w, y + d, x + w, y + d + l * 0.6, th, edge);
        d += dash;
    }
}

pub fn lock(c: Vec2, r: f32) {
    draw_arc(c.x, c.y - r * 0.35, 12, r * 0.55, 180.0, r * 0.2, 180.0, rgb(0.6, 0.65, 0.75));
    draw_rectangle(c.x - r * 0.7, c.y - r * 0.35, r * 1.4, r * 1.1, rgb(0.95, 0.75, 0.25));
    draw_circle(c.x, c.y + r * 0.1, r * 0.17, INK);
    draw_rectangle(c.x - r * 0.06, c.y + r * 0.1, r * 0.12, r * 0.35, INK);
}

pub fn flame_icon(c: Vec2, r: f32, t: f32, lit: bool) {
    let (a, b, cc) = if lit { (FIRE_OUT, FIRE_MID, FIRE_IN) } else { (rgb(0.45, 0.5, 0.6), rgb(0.6, 0.65, 0.75), rgb(0.8, 0.85, 0.9)) };
    let w = (t * 9.0).sin() * r * 0.08;
    for (col, k) in [(a, 1.0), (b, 0.7), (cc, 0.42)] {
        draw_circle(c.x, c.y + r * 0.35 * (1.0 - k) + r * 0.25, r * 0.55 * k, col);
        draw_triangle(vec2(c.x - r * 0.55 * k, c.y + r * 0.25), vec2(c.x + r * 0.55 * k, c.y + r * 0.25), vec2(c.x + w, c.y - r * 0.9 * k), col);
    }
}

pub fn snowflake(c: Vec2, r: f32, col: Color) {
    for i in 0..3 {
        let a = i as f32 * std::f32::consts::PI / 3.0;
        let d = vec2(a.cos(), a.sin()) * r;
        draw_line(c.x - d.x, c.y - d.y, c.x + d.x, c.y + d.y, r * 0.18, col);
    }
    draw_circle(c.x, c.y, r * 0.2, col);
}
