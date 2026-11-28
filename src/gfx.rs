//! Low-level batched renderer. Every primitive is emitted as raw geometry
//! that samples one procedurally generated atlas texture, so a whole frame
//! of sprites collapses into a handful of draw calls. The atlas holds
//! anti-aliased discs, lit spheres, soft shadows, glows and sparkle stars.

use macroquad::miniquad::{BlendFactor, BlendState, BlendValue, Equation};
use macroquad::models::Vertex;
use macroquad::prelude::*;
use std::cell::{OnceCell, RefCell};

const ATLAS: usize = 512;

pub struct Atlas {
    pub tex: Texture2D,
    white: Vec2,
    disc: Rect,
    ball: Rect,
    soft: Rect,
    glow: Rect,
    star: Rect,
    ring: Rect,
}

pub struct Mats {
    pub additive: Material,
    pub composite: Material,
}

thread_local! {
    static A: OnceCell<Atlas> = const { OnceCell::new() };
    static M: OnceCell<Mats> = const { OnceCell::new() };
    static GLOWS: RefCell<Vec<(Vec2, f32, f32, Color, u8)>> = const { RefCell::new(Vec::new()) };
    static LIGHTS: RefCell<Vec<(Vec2, f32, Color)>> = const { RefCell::new(Vec::new()) };
}

fn smooth(e0: f32, e1: f32, x: f32) -> f32 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Build the atlas and shader materials. Call once at start-up.
pub fn init() {
    let mut px = vec![0u8; ATLAS * ATLAS * 4];
    let mut put = |x: usize, y: usize, r: f32, g: f32, b: f32, a: f32| {
        let i = (y * ATLAS + x) * 4;
        px[i] = (r.clamp(0.0, 1.0) * 255.0) as u8;
        px[i + 1] = (g.clamp(0.0, 1.0) * 255.0) as u8;
        px[i + 2] = (b.clamp(0.0, 1.0) * 255.0) as u8;
        px[i + 3] = (a.clamp(0.0, 1.0) * 255.0) as u8;
    };
    // white block
    for y in 0..16 {
        for x in 0..16 {
            put(x, y, 1.0, 1.0, 1.0, 1.0);
        }
    }
    let cell = 128usize;
    let light = vec3(-0.45, -0.62, 0.64).normalize();
    for y in 0..cell {
        for x in 0..cell {
            let nx = (x as f32 + 0.5) / cell as f32 * 2.0 - 1.0;
            let ny = (y as f32 + 0.5) / cell as f32 * 2.0 - 1.0;
            let r = (nx * nx + ny * ny).sqrt();
            let edge = ((1.0 - r) * cell as f32 * 0.5).clamp(0.0, 1.0);
            // disc (row 0, col 1)
            put(16 + x, y, 1.0, 1.0, 1.0, edge);
            // lit sphere (row 0, col 2)
            let nz = (1.0 - r * r).max(0.0).sqrt();
            let n = vec3(nx, ny, nz);
            let diff = n.dot(light).max(0.0);
            let rim = smooth(0.55, 1.0, r) * 0.10;
            let ao = smooth(0.1, 1.0, ny) * 0.12;
            let v = (0.58 + 0.42 * diff - ao - rim).clamp(0.0, 1.0);
            put(144 + x, y, v, v, v, edge);
            // soft blob / shadow (row 0, col 3)
            let a = smooth(1.0, 0.25, r);
            put(272 + x, y, 1.0, 1.0, 1.0, a);
            // glow (row 1, col 0)
            let g = (1.0 - r).max(0.0);
            put(x, 128 + y, 1.0, 1.0, 1.0, g * g);
            // sparkle star (row 1, col 1)
            let ax = nx.abs();
            let ay = ny.abs();
            let star = ((1.0 - (ax * 10.0).min(1.0)) * (1.0 - ay)).max((1.0 - (ay * 10.0).min(1.0)) * (1.0 - ax)) + (1.0 - r * 3.0).max(0.0);
            put(128 + x, 128 + y, 1.0, 1.0, 1.0, star.clamp(0.0, 1.0));
            // ring (row 1, col 2)
            let ring = ((1.0 - ((r - 0.86).abs() * cell as f32 * 0.25)).clamp(0.0, 1.0)) * edge.max(0.0);
            put(256 + x, 128 + y, 1.0, 1.0, 1.0, ring);
        }
    }
    let tex = Texture2D::from_rgba8(ATLAS as u16, ATLAS as u16, &px);
    tex.set_filter(FilterMode::Linear);
    let s = ATLAS as f32;
    let uv = |x: f32, y: f32, w: f32, h: f32| Rect::new((x + 0.5) / s, (y + 0.5) / s, (w - 1.0) / s, (h - 1.0) / s);
    let atlas = Atlas {
        tex,
        white: vec2(8.0 / s, 8.0 / s),
        disc: uv(16.0, 0.0, 128.0, 128.0),
        ball: uv(144.0, 0.0, 128.0, 128.0),
        soft: uv(272.0, 0.0, 128.0, 128.0),
        glow: uv(0.0, 128.0, 128.0, 128.0),
        star: uv(128.0, 128.0, 128.0, 128.0),
        ring: uv(256.0, 128.0, 128.0, 128.0),
    };
    A.with(|a| {
        let _ = a.set(atlas);
    });

    let additive = load_material(
        ShaderSource::Glsl { vertex: VERT, fragment: FRAG_TEX },
        MaterialParams {
            pipeline_params: PipelineParams {
                color_blend: Some(BlendState::new(Equation::Add, BlendFactor::Value(BlendValue::SourceAlpha), BlendFactor::One)),
                ..Default::default()
            },
            ..Default::default()
        },
    )
    .expect("additive material");
    let composite = load_material(
        ShaderSource::Glsl { vertex: VERT, fragment: FRAG_COMPOSITE },
        MaterialParams {
            uniforms: vec![UniformDesc::new("grade", UniformType::Float4), UniformDesc::new("tint", UniformType::Float4)],
            textures: vec!["light".to_string()],
            ..Default::default()
        },
    )
    .expect("composite material");
    M.with(|m| {
        let _ = m.set(Mats { additive, composite });
    });
}

pub fn with_mats<R>(f: impl FnOnce(&Mats) -> R) -> R {
    M.with(|m| f(m.get().expect("gfx::init")))
}

#[inline]
fn emit(v: &[Vertex], i: &[u16]) {
    let gl = unsafe { get_internal_gl() }.quad_gl;
    A.with(|a| gl.texture(Some(&a.get().expect("gfx::init").tex)));
    gl.draw_mode(DrawMode::Triangles);
    gl.geometry(v, i);
}

#[inline]
fn vx(p: Vec2, uv: Vec2, c: Color) -> Vertex {
    Vertex::new(p.x, p.y, 0.0, uv.x, uv.y, c)
}

fn white() -> Vec2 {
    A.with(|a| a.get().expect("gfx::init").white)
}

#[derive(Clone, Copy)]
pub enum Tex {
    Disc,
    Ball,
    Soft,
    Glow,
    Star,
    Ring,
}

fn region(t: Tex) -> Rect {
    A.with(|a| {
        let a = a.get().expect("gfx::init");
        match t {
            Tex::Disc => a.disc,
            Tex::Ball => a.ball,
            Tex::Soft => a.soft,
            Tex::Glow => a.glow,
            Tex::Star => a.star,
            Tex::Ring => a.ring,
        }
    })
}

/// Textured quad centred at `c` with half-extents (rx, ry), rotated by `rot` radians.
pub fn sprite(t: Tex, c: Vec2, rx: f32, ry: f32, rot: f32, col: Color) {
    let r = region(t);
    let (s, co) = rot.sin_cos();
    let ax = vec2(co, s) * rx;
    let ay = vec2(-s, co) * ry;
    let v = [
        vx(c - ax - ay, vec2(r.x, r.y), col),
        vx(c + ax - ay, vec2(r.x + r.w, r.y), col),
        vx(c + ax + ay, vec2(r.x + r.w, r.y + r.h), col),
        vx(c - ax + ay, vec2(r.x, r.y + r.h), col),
    ];
    emit(&v, &[0, 1, 2, 0, 2, 3]);
}

pub fn disc(c: Vec2, rx: f32, ry: f32, col: Color) {
    sprite(Tex::Disc, c, rx, ry, 0.0, col);
}
pub fn disc_rot(c: Vec2, rx: f32, ry: f32, rot: f32, col: Color) {
    sprite(Tex::Disc, c, rx, ry, rot, col);
}
/// Shaded sphere / ellipsoid, lit from the top-left.
pub fn ball(c: Vec2, rx: f32, ry: f32, col: Color) {
    let col = Color::new((col.r * 1.18).min(1.0), (col.g * 1.18).min(1.0), (col.b * 1.18).min(1.0), col.a);
    sprite(Tex::Ball, c, rx, ry, 0.0, col);
}
pub fn ball_rot(c: Vec2, rx: f32, ry: f32, rot: f32, col: Color) {
    let col = Color::new((col.r * 1.18).min(1.0), (col.g * 1.18).min(1.0), (col.b * 1.18).min(1.0), col.a);
    sprite(Tex::Ball, c, rx, ry, rot, col);
}
pub fn soft(c: Vec2, rx: f32, ry: f32, col: Color) {
    sprite(Tex::Soft, c, rx, ry, 0.0, col);
}
pub fn ring(c: Vec2, rx: f32, ry: f32, col: Color) {
    sprite(Tex::Ring, c, rx, ry, 0.0, col);
}

/// Queue an additive glow, flushed at the end of the scene pass.
pub fn glow(c: Vec2, r: f32, col: Color) {
    GLOWS.with(|g| g.borrow_mut().push((c, r, r, col, 0)));
}
pub fn glow_ell(c: Vec2, rx: f32, ry: f32, col: Color) {
    GLOWS.with(|g| g.borrow_mut().push((c, rx, ry, col, 0)));
}
pub fn glint(c: Vec2, r: f32, col: Color) {
    GLOWS.with(|g| g.borrow_mut().push((c, r, r, col, 1)));
}
pub fn flush_glows() {
    let list = GLOWS.with(|g| std::mem::take(&mut *g.borrow_mut()));
    if list.is_empty() {
        return;
    }
    with_mats(|m| gl_use_material(&m.additive));
    for (c, rx, ry, col, kind) in list {
        let t = if kind == 1 { Tex::Star } else { Tex::Glow };
        sprite(t, c, rx, ry, 0.0, col);
    }
    gl_use_default_material();
}

/// Queue a light for the light-map pass (screen space).
pub fn light(c: Vec2, r: f32, col: Color) {
    LIGHTS.with(|l| l.borrow_mut().push((c, r, col)));
}
pub fn flush_lights(scale: f32) {
    let list = LIGHTS.with(|l| std::mem::take(&mut *l.borrow_mut()));
    with_mats(|m| gl_use_material(&m.additive));
    for (c, r, col) in list {
        sprite(Tex::Glow, c * scale, r * scale, r * scale, 0.0, col);
    }
    gl_use_default_material();
}

/// Frosty border around the screen (used when the camp is freezing).
pub fn sprite_ring_frame(w: f32, h: f32, e: f32, col: Color) {
    let n = 9;
    for i in 0..=n {
        let f = i as f32 / n as f32;
        soft(vec2(f * w, 0.0), e * 0.16, e * 0.10, col);
        soft(vec2(f * w, h), e * 0.16, e * 0.10, col);
        soft(vec2(0.0, f * h), e * 0.10, e * 0.16, col);
        soft(vec2(w, f * h), e * 0.10, e * 0.16, col);
    }
}

/// Run `f` with additive blending (for light ribbons etc.).
pub fn additive(f: impl FnOnce()) {
    with_mats(|m| gl_use_material(&m.additive));
    f();
    gl_use_default_material();
}

/// A soft horizontal band through `pts` (centre, half-height): transparent at
/// the edges, `col` in the middle. Used for the aurora.
pub fn band(pts: &[(Vec2, f32)], col: Color, col2: Color) {
    if pts.len() < 2 {
        return;
    }
    let w = white();
    let clear = Color::new(col.r, col.g, col.b, 0.0);
    let clear2 = Color::new(col2.r, col2.g, col2.b, 0.0);
    let mut v = Vec::with_capacity(pts.len() * 3);
    let mut idx = Vec::with_capacity(pts.len() * 12);
    for (i, (c, h)) in pts.iter().enumerate() {
        let k = i as f32 / (pts.len() - 1) as f32;
        let mid = Color::new(col.r + (col2.r - col.r) * k, col.g + (col2.g - col.g) * k, col.b + (col2.b - col.b) * k, col.a + (col2.a - col.a) * k);
        v.push(vx(*c - vec2(0.0, *h * 1.8), w, if k < 0.5 { clear } else { clear2 }));
        v.push(vx(*c, w, mid));
        v.push(vx(*c + vec2(0.0, *h * 0.5), w, if k < 0.5 { clear } else { clear2 }));
        if i + 1 < pts.len() {
            let b = (i * 3) as u16;
            idx.extend_from_slice(&[b, b + 3, b + 4, b, b + 4, b + 1, b + 1, b + 4, b + 5, b + 1, b + 5, b + 2]);
        }
    }
    emit(&v, &idx);
}

// ───────────── flat geometry ─────────────

pub fn tri(a: Vec2, b: Vec2, c: Vec2, col: Color) {
    let w = white();
    emit(&[vx(a, w, col), vx(b, w, col), vx(c, w, col)], &[0, 1, 2]);
}
pub fn tri3(a: Vec2, b: Vec2, c: Vec2, ca: Color, cb: Color, cc: Color) {
    let w = white();
    emit(&[vx(a, w, ca), vx(b, w, cb), vx(c, w, cc)], &[0, 1, 2]);
}
pub fn quad4(p: [Vec2; 4], c: [Color; 4]) {
    let w = white();
    emit(&[vx(p[0], w, c[0]), vx(p[1], w, c[1]), vx(p[2], w, c[2]), vx(p[3], w, c[3])], &[0, 1, 2, 0, 2, 3]);
}
pub fn rect(x: f32, y: f32, w: f32, h: f32, col: Color) {
    quad4([vec2(x, y), vec2(x + w, y), vec2(x + w, y + h), vec2(x, y + h)], [col; 4]);
}
/// Vertical gradient rectangle.
pub fn rect_v(x: f32, y: f32, w: f32, h: f32, top: Color, bot: Color) {
    quad4([vec2(x, y), vec2(x + w, y), vec2(x + w, y + h), vec2(x, y + h)], [top, top, bot, bot]);
}
/// Horizontal gradient rectangle.
pub fn rect_h(x: f32, y: f32, w: f32, h: f32, left: Color, right: Color) {
    quad4([vec2(x, y), vec2(x + w, y), vec2(x + w, y + h), vec2(x, y + h)], [left, right, right, left]);
}
pub fn rect_rot(c: Vec2, w: f32, h: f32, rot: f32, col: Color) {
    let (s, co) = rot.sin_cos();
    let ax = vec2(co, s) * w * 0.5;
    let ay = vec2(-s, co) * h * 0.5;
    quad4([c - ax - ay, c + ax - ay, c + ax + ay, c - ax + ay], [col; 4]);
}
pub fn rect_rot_v(c: Vec2, w: f32, h: f32, rot: f32, top: Color, bot: Color) {
    let (s, co) = rot.sin_cos();
    let ax = vec2(co, s) * w * 0.5;
    let ay = vec2(-s, co) * h * 0.5;
    quad4([c - ax - ay, c + ax - ay, c + ax + ay, c - ax + ay], [top, top, bot, bot]);
}
pub fn line(a: Vec2, b: Vec2, th: f32, col: Color) {
    let d = b - a;
    let len = d.length();
    if len < 0.001 {
        return;
    }
    let n = vec2(-d.y, d.x) / len * th * 0.5;
    quad4([a + n, b + n, b - n, a - n], [col; 4]);
}
/// Line with round caps.
pub fn stroke(a: Vec2, b: Vec2, th: f32, col: Color) {
    line(a, b, th, col);
    disc(a, th * 0.5, th * 0.5, col);
    disc(b, th * 0.5, th * 0.5, col);
}
pub fn poly(c: Vec2, sides: usize, r: f32, rot_deg: f32, col: Color) {
    poly_g(c, sides, r, r, rot_deg, col, col);
}
/// Regular polygon with a centre->edge gradient.
pub fn poly_g(c: Vec2, sides: usize, rx: f32, ry: f32, rot_deg: f32, inner: Color, outer: Color) {
    let w = white();
    let mut v = Vec::with_capacity(sides + 1);
    let mut idx = Vec::with_capacity(sides * 3);
    v.push(vx(c, w, inner));
    let r0 = rot_deg.to_radians();
    for i in 0..sides {
        let a = r0 + i as f32 / sides as f32 * std::f32::consts::TAU;
        v.push(vx(c + vec2(a.cos() * rx, a.sin() * ry), w, outer));
        idx.extend_from_slice(&[0, (i + 1) as u16, ((i + 1) % sides + 1) as u16]);
    }
    emit(&v, &idx);
}
pub fn arc(c: Vec2, r: f32, th: f32, start_deg: f32, sweep_deg: f32, col: Color) {
    let w = white();
    let n = ((sweep_deg.abs() / 8.0).ceil() as usize).max(3);
    let mut v = Vec::with_capacity((n + 1) * 2);
    let mut idx = Vec::with_capacity(n * 6);
    for i in 0..=n {
        let a = (start_deg + sweep_deg * i as f32 / n as f32).to_radians();
        let d = vec2(a.cos(), a.sin());
        v.push(vx(c + d * (r - th * 0.5), w, col));
        v.push(vx(c + d * (r + th * 0.5), w, col));
        if i < n {
            let k = (i * 2) as u16;
            idx.extend_from_slice(&[k, k + 1, k + 3, k, k + 3, k + 2]);
        }
    }
    emit(&v, &idx);
}
pub fn ell_ring(c: Vec2, rx: f32, ry: f32, th: f32, col: Color) {
    let w = white();
    let n = 40usize;
    let mut v = Vec::with_capacity(n * 2);
    let mut idx = Vec::with_capacity(n * 6);
    for i in 0..n {
        let a = i as f32 / n as f32 * std::f32::consts::TAU;
        let d = vec2(a.cos(), a.sin());
        v.push(vx(c + vec2(d.x * (rx - th * 0.5), d.y * (ry - th * 0.5)), w, col));
        v.push(vx(c + vec2(d.x * (rx + th * 0.5), d.y * (ry + th * 0.5)), w, col));
        let k = (i * 2) as u16;
        let k2 = (((i + 1) % n) * 2) as u16;
        idx.extend_from_slice(&[k, k + 1, k2 + 1, k, k2 + 1, k2]);
    }
    emit(&v, &idx);
}
/// Rounded rectangle with vertical gradient (single convex fan).
pub fn rrect(x: f32, y: f32, w: f32, h: f32, r: f32, top: Color, bot: Color) {
    let r = r.min(w * 0.5).min(h * 0.5).max(0.0);
    let wt = white();
    let lerp_c = |yy: f32| {
        let t = ((yy - y) / h.max(0.001)).clamp(0.0, 1.0);
        Color::new(top.r + (bot.r - top.r) * t, top.g + (bot.g - top.g) * t, top.b + (bot.b - top.b) * t, top.a + (bot.a - top.a) * t)
    };
    let seg = 6;
    let mut pts: Vec<Vec2> = Vec::with_capacity(seg * 4 + 4);
    let corners = [(x + w - r, y + r, -90.0f32), (x + w - r, y + h - r, 0.0), (x + r, y + h - r, 90.0), (x + r, y + r, 180.0)];
    for (cx, cy, a0) in corners {
        for i in 0..=seg {
            let a = (a0 + 90.0 * i as f32 / seg as f32).to_radians();
            pts.push(vec2(cx + a.cos() * r, cy + a.sin() * r));
        }
    }
    let center = vec2(x + w * 0.5, y + h * 0.5);
    let mut v = Vec::with_capacity(pts.len() + 1);
    v.push(vx(center, wt, lerp_c(center.y)));
    for p in &pts {
        v.push(vx(*p, wt, lerp_c(p.y)));
    }
    let n = pts.len();
    let mut idx = Vec::with_capacity(n * 3);
    for i in 0..n {
        idx.extend_from_slice(&[0, (i + 1) as u16, ((i + 1) % n + 1) as u16]);
    }
    emit(&v, &idx);
}

/// Flame tongue: a gradient teardrop from `base` towards `tip`.
pub fn flame(base: Vec2, tip: Vec2, w: f32, inner: Color, outer: Color) {
    let d = tip - base;
    let len = d.length().max(0.001);
    let n = vec2(-d.y, d.x) / len;
    let mid = base + d * 0.35;
    let clear = Color::new(outer.r, outer.g, outer.b, 0.0);
    quad4([base - n * w, mid - n * w * 0.95, tip, base], [outer, outer, clear, inner]);
    quad4([base, tip, mid + n * w * 0.95, base + n * w], [inner, clear, outer, outer]);
    disc(base, w, w * 0.8, outer);
    disc(base + d * 0.12, w * 0.6, w * 0.5, inner);
}

// ───────────── shaders ─────────────

pub const VERT: &str = r#"#version 100
attribute vec3 position;
attribute vec2 texcoord;
attribute vec4 color0;
varying lowp vec4 color;
varying mediump vec2 uv;
uniform mat4 Model;
uniform mat4 Projection;
void main() {
    gl_Position = Projection * Model * vec4(position, 1);
    color = color0 / 255.0;
    uv = texcoord;
}
"#;

pub const FRAG_TEX: &str = r#"#version 100
precision mediump float;
varying lowp vec4 color;
varying mediump vec2 uv;
uniform sampler2D Texture;
void main() {
    gl_FragColor = color * texture2D(Texture, uv);
}
"#;

/// Composite: scene * light-map, soft bloom from bright lights, colour
/// grading (saturation, contrast, split toning), vignette, tint and grain.
pub const FRAG_COMPOSITE: &str = r#"#version 100
precision mediump float;
varying lowp vec4 color;
varying mediump vec2 uv;
uniform sampler2D Texture;
uniform sampler2D light;
uniform vec4 grade;
uniform vec4 tint;
void main() {
    vec3 s = texture2D(Texture, uv).rgb;
    vec3 l = texture2D(light, uv).rgb * 2.0;
    vec3 c = s * l;
    // highlight shoulder: keeps detail where warm light hits white snow
    vec3 over = max(c - vec3(0.78), vec3(0.0));
    c = min(c, vec3(0.78)) + 0.22 * (vec3(1.0) - exp(-over / 0.22));
    c += max(l - vec3(1.15), vec3(0.0)) * 0.12;
    float lum = dot(c, vec3(0.299, 0.587, 0.114));
    c = mix(vec3(lum), c, grade.x);
    c = (c - 0.5) * grade.y + 0.5;
    c += (1.0 - lum) * vec3(-0.015, 0.0, 0.045) + lum * vec3(0.03, 0.012, -0.02);
    vec2 d = uv - 0.5;
    c *= 1.0 - dot(d, d) * grade.z;
    c = mix(c, tint.rgb, tint.a);
    float n = fract(sin(dot(uv * 431.7 + grade.w, vec2(12.9898, 78.233))) * 43758.5453);
    c += (n - 0.5) * 0.022;
    gl_FragColor = vec4(c, 1.0);
}
"#;
