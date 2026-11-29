//! Hearthpile — stack it, burn it, survive.

mod art;
mod fort;
mod gfx;
mod platform;
mod render;
mod sfx;
mod sim;

use macroquad::prelude::*;
use render::{Renderer, button, pill};
use sim::{Bot, Game, Input, PADS};

const WORLD_SEED: u64 = 20261128;

fn conf() -> Conf {
    Conf {
        window_title: "Hearthpile".to_owned(),
        window_width: 430,
        window_height: 860,
        high_dpi: true,
        sample_count: 4,
        window_resizable: true,
        ..Default::default()
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Panel {
    Heroes,
    Gifts,
}

fn today() -> i64 {
    (platform::now_secs() / 86400.0).floor() as i64
}

/// Round hub button on the left edge. Returns true when tapped.
fn hub_button(r: &Renderer, c: Vec2, label: &str, dot: bool, pressed: Option<Vec2>, draw_icon: impl Fn(Vec2, f32)) -> bool {
    let u = r.u;
    let rad = 24.0 * u;
    gfx::soft(c + vec2(0.0, 5.0 * u), rad * 1.3, rad * 1.1, Color::new(0.0, 0.02, 0.1, 0.35));
    gfx::disc(c, rad + 2.0 * u, rad + 2.0 * u, Color::new(0.55, 0.68, 0.95, 0.95));
    gfx::ball(c, rad, rad, Color::new(0.20, 0.30, 0.58, 1.0));
    draw_icon(c + vec2(0.0, -3.0 * u), 13.0 * u);
    r.text(label, c.x, c.y + rad - 2.0 * u, 10.0 * u, WHITE, 0.5, true);
    if dot {
        let pulse = 1.0 + (r.t * 5.0).sin() * 0.12;
        gfx::ball(c + vec2(rad * 0.75, -rad * 0.75), 7.0 * u * pulse, 7.0 * u * pulse, Color::new(1.0, 0.25, 0.2, 1.0));
        r.text("!", c.x + rad * 0.75, c.y - rad * 0.75, 10.0 * u, WHITE, 0.5, false);
    }
    gfx::flush_glows();
    pressed.is_some_and(|p| p.distance(c) < rad + 6.0 * u)
}

fn panel_frame(r: &Renderer, title: &str, h: f32) -> (Rect, Rect) {
    let (sw, sh) = (screen_width(), screen_height());
    let u = r.u;
    gfx::rect_v(0.0, 0.0, sw, sh, Color::new(0.03, 0.05, 0.14, 0.80), Color::new(0.03, 0.05, 0.14, 0.65));
    let w = (360.0 * u).min(sw - 16.0);
    let x = sw / 2.0 - w / 2.0;
    let y = ((sh - h) / 2.0).max(60.0 * u);
    gfx::rrect(x - 3.0 * u, y - 3.0 * u, w + 6.0 * u, h + 6.0 * u, 22.0 * u, Color::new(1.0, 0.85, 0.4, 1.0), Color::new(0.85, 0.5, 0.12, 1.0));
    gfx::rrect(x, y, w, h, 20.0 * u, Color::new(0.17, 0.25, 0.50, 0.98), Color::new(0.06, 0.09, 0.22, 0.98));
    r.text(title, sw / 2.0, y + 26.0 * u, 26.0 * u, Color::new(1.0, 0.88, 0.35, 1.0), 0.5, true);
    let close = Rect::new(x + w - 40.0 * u, y + 8.0 * u, 32.0 * u, 32.0 * u);
    gfx::ball(close.center(), 15.0 * u, 15.0 * u, Color::new(0.75, 0.22, 0.2, 1.0));
    r.text("X", close.center().x, close.center().y, 15.0 * u, WHITE, 0.5, false);
    (Rect::new(x, y, w, h), close)
}

/// Heroes panel. Returns true when it should close.
fn heroes_panel(r: &Renderer, g: &mut Game, pressed: Option<Vec2>, down: Option<Vec2>) -> bool {
    let u = r.u;
    let (frame, close) = panel_frame(r, "HEROES", 520.0 * u);
    let mut y = frame.y + 50.0 * u;
    let stars = format!("{} stars - earn them from quests, rescues, crates, hunts and gifts", render::fmt_num(g.stars));
    r.text(&stars, frame.center().x, y, 10.5 * u, Color::new(0.85, 0.9, 1.0, 1.0), 0.5, false);
    y += 16.0 * u;
    let gap = 8.0 * u;
    let cw = (frame.w - 3.0 * gap) / 2.0;
    let ch = 140.0 * u;
    let mut upgrade: Option<usize> = None;
    for i in 0..sim::HEROES.len() {
        let col = (i % 2) as f32;
        let row = (i / 2) as f32;
        let cx = frame.x + gap + col * (cw + gap);
        let cy = y + row * (ch + gap);
        let lv = g.heroes[i];
        let (top, bot) = if lv > 0 { (Color::new(0.26, 0.38, 0.70, 1.0), Color::new(0.12, 0.18, 0.40, 1.0)) } else { (Color::new(0.24, 0.26, 0.34, 1.0), Color::new(0.12, 0.13, 0.20, 1.0)) };
        gfx::rrect(cx, cy, cw, ch, 14.0 * u, top, bot);
        // portrait
        let (look, tool) = render::hero_look(i);
        let pose = art::Pose { walk_t: 0.0, moving: false, face: 1.0, frozen: 0.0, shiver: 0.0, carrying: false, swing: 0.0, swing_dir: Vec2::X, tool, happy: 0.0, hurt: 0.0, t: r.t + i as f32, boots: 2, axe: 1 };
        let pp = vec2(cx + 30.0 * u, cy + 70.0 * u);
        gfx::glow(pp + vec2(0.0, -20.0 * u), 30.0 * u, Color::new(1.0, 0.85, 0.4, if lv > 0 { 0.25 } else { 0.0 }));
        art::person(pp, 1.25 * u, &look, &pose);
        let h = &sim::HEROES[i];
        r.text(h.name, cx + 58.0 * u, cy + 18.0 * u, 16.0 * u, art::GOLD_LIGHT, 0.0, true);
        r.text(h.title, cx + 58.0 * u, cy + 36.0 * u, 10.5 * u, Color::new(0.8, 0.88, 1.0, 1.0), 0.0, false);
        for k in 0..sim::HERO_MAX {
            let c = if k < lv { art::GOLD } else { Color::new(0.35, 0.38, 0.48, 1.0) };
            art::star_icon(vec2(cx + 64.0 * u + k as f32 * 13.0 * u, cy + 52.0 * u), 5.5 * u, c);
        }
        let eff = sim::hero_effect(i, lv.max(1));
        r.text(&eff, cx + 8.0 * u, cy + 90.0 * u, 9.5 * u, if lv > 0 { WHITE } else { Color::new(0.7, 0.72, 0.8, 1.0) }, 0.0, false);
        let br = Rect::new(cx + 8.0 * u, cy + ch - 38.0 * u, cw - 16.0 * u, 30.0 * u);
        match g.hero_cost(i) {
            Some(cost) => {
                let ok = g.stars >= cost;
                let label = if lv == 0 { format!("RECRUIT {cost}") } else { format!("LEVEL UP {cost}") };
                let colr = if ok { Color::new(0.95, 0.55, 0.15, 1.0) } else { Color::new(0.35, 0.37, 0.45, 1.0) };
                gfx::rrect(br.x, br.y + 3.0 * u, br.w, br.h, 9.0 * u, art::darken(colr, 0.5), art::darken(colr, 0.4));
                gfx::rrect(br.x, br.y, br.w, br.h, 9.0 * u, art::lighten(colr, 0.15), art::darken(colr, 0.85));
                let tw = r.text_width(&label, 12.0 * u);
                r.text(&label, br.center().x - 6.0 * u, br.center().y, 12.0 * u, WHITE, 0.5, true);
                art::star_icon(vec2(br.center().x + tw / 2.0 + 2.0 * u, br.center().y), 6.0 * u, art::GOLD);
                if ok && pressed.is_some_and(|p| br.contains(p)) {
                    upgrade = Some(i);
                }
            }
            None => {
                r.text("MAX LEVEL", br.center().x, br.center().y, 13.0 * u, art::GOLD_LIGHT, 0.5, true);
            }
        }
    }
    gfx::flush_glows();
    let _ = down;
    if let Some(i) = upgrade {
        g.upgrade_hero(i);
    }
    pressed.is_some_and(|p| close.contains(p) || !frame.contains(p))
}

/// Daily gifts calendar. Returns true when it should close.
fn gifts_panel(r: &Renderer, g: &mut Game, pressed: Option<Vec2>, down: Option<Vec2>) -> bool {
    let u = r.u;
    let (frame, close) = panel_frame(r, "DAILY GIFTS", 430.0 * u);
    let day = today();
    let claimable = g.daily_claimable(day);
    let next = g.daily_index(day);
    let done_upto = if claimable { next } else { g.daily_streak as usize };
    r.text("Come back every day - the 7th day is the best!", frame.center().x, frame.y + 52.0 * u, 11.0 * u, Color::new(0.85, 0.9, 1.0, 1.0), 0.5, false);
    let gap = 7.0 * u;
    let cw = (frame.w - 5.0 * gap) / 4.0;
    let ch = 108.0 * u;
    let price = g.price().max(3);
    for i in 0..7usize {
        let (col, row) = if i < 4 { (i as f32, 0.0) } else { ((i - 4) as f32, 1.0) };
        let w = if i == 6 { cw * 2.0 + gap } else { cw };
        let cx = frame.x + gap + col * (cw + gap);
        let cy = frame.y + 70.0 * u + row * (ch + gap);
        let claimed = i < done_upto;
        let today_card = claimable && i == next;
        if today_card {
            let pulse = 0.5 + 0.5 * (r.t * 4.0).sin();
            gfx::rrect(cx - 3.0 * u, cy - 3.0 * u, w + 6.0 * u, ch + 6.0 * u, 14.0 * u, Color::new(1.0, 0.85, 0.3, 0.6 + 0.4 * pulse), Color::new(1.0, 0.6, 0.1, 0.6 + 0.4 * pulse));
        }
        let (top, bot) = if claimed { (Color::new(0.20, 0.42, 0.28, 1.0), Color::new(0.10, 0.25, 0.15, 1.0)) } else { (Color::new(0.26, 0.36, 0.66, 1.0), Color::new(0.12, 0.17, 0.38, 1.0)) };
        gfx::rrect(cx, cy, w, ch, 12.0 * u, top, bot);
        r.text(&format!("DAY {}", i + 1), cx + w / 2.0, cy + 14.0 * u, 12.0 * u, Color::new(0.9, 0.93, 1.0, 1.0), 0.5, false);
        let ic = vec2(cx + w / 2.0, cy + 50.0 * u);
        let label = match sim::DAILY[i] {
            sim::DailyReward::Coins(k) => {
                art::coin_icon(ic, 16.0 * u);
                render::fmt_num(k * price)
            }
            sim::DailyReward::Stars(n) => {
                art::star_icon(ic, 17.0 * u, art::GOLD);
                format!("{n}")
            }
            sim::DailyReward::BoostAll(secs) => {
                art::bolt_icon(ic, 18.0 * u, Color::new(0.55, 0.85, 1.0, 1.0));
                format!("Boosts {}m", (secs / 60.0) as u32)
            }
            sim::DailyReward::Combo(st, k) => {
                art::star_icon(ic + vec2(-22.0 * u, 0.0), 17.0 * u, art::GOLD);
                art::coin_icon(ic + vec2(22.0 * u, 0.0), 16.0 * u);
                format!("{st} + {}", render::fmt_num(k * price))
            }
        };
        r.text(&label, cx + w / 2.0, cy + 86.0 * u, 13.0 * u, WHITE, 0.5, true);
        if claimed {
            gfx::ball(vec2(cx + w - 14.0 * u, cy + 14.0 * u), 9.0 * u, 9.0 * u, Color::new(0.3, 0.85, 0.4, 1.0));
            r.text("OK", cx + w - 14.0 * u, cy + 14.0 * u, 8.0 * u, WHITE, 0.5, false);
        }
    }
    let br = Rect::new(frame.center().x - 110.0 * u, frame.y + frame.h - 70.0 * u, 220.0 * u, 52.0 * u);
    if claimable {
        if button(r, br, "CLAIM", Color::new(0.98, 0.5, 0.14, 1.0), pressed, down) {
            g.claim_daily(day);
        }
    } else {
        r.text("Come back tomorrow!", br.center().x, br.center().y, 16.0 * u, Color::new(0.8, 0.85, 0.95, 1.0), 0.5, true);
    }
    gfx::flush_glows();
    pressed.is_some_and(|p| close.contains(p) || !frame.contains(p))
}

#[derive(PartialEq)]
enum Screen {
    Title,
    Play,
    Fort,
}

struct Pointer {
    pressed: Option<Vec2>,
    down: Option<Vec2>,
}

/// Reads touch (or mouse) input in logical screen points.
///
/// Two mobile pitfalls are handled here:
/// * the web loader reports touches in *physical* pixels (multiplied by the
///   device pixel ratio) while everything is drawn in logical points, so taps
///   on phones landed 2-3x too far from the top-left; we divide it back out.
/// * a quick tap can begin and end between two frames, so we only ever see it
///   as "ended"; a touch we never saw start is treated as a press.
fn read_pointer(seen: &mut Vec<u64>) -> Pointer {
    let ts = touches();
    let dpi = screen_dpi_scale().max(0.01);
    if let Some(t) = ts.first() {
        let pos = t.position / dpi;
        let fresh = !seen.contains(&t.id);
        let ptr = match t.phase {
            TouchPhase::Started => Pointer { pressed: Some(pos), down: Some(pos) },
            TouchPhase::Moved | TouchPhase::Stationary => Pointer { pressed: if fresh { Some(pos) } else { None }, down: Some(pos) },
            _ => Pointer { pressed: if fresh { Some(pos) } else { None }, down: None },
        };
        match t.phase {
            TouchPhase::Ended | TouchPhase::Cancelled => seen.retain(|id| *id != t.id),
            _ => {
                if fresh {
                    seen.push(t.id);
                }
            }
        }
        return ptr;
    }
    seen.clear();
    let m = Vec2::from(mouse_position());
    Pointer {
        pressed: if is_mouse_button_pressed(MouseButton::Left) { Some(m) } else { None },
        down: if is_mouse_button_down(MouseButton::Left) { Some(m) } else { None },
    }
}

/// Floating virtual joystick: rests semi-transparent at the bottom of the
/// screen, jumps under the thumb on touch, follows if dragged past its rim,
/// and springs back home on release.
struct Stick {
    active: bool,
    origin: Vec2,
    cur: Vec2,
    vis_origin: Vec2,
    vis_knob: Vec2,
    alpha: f32,
}

impl Stick {
    fn new() -> Stick {
        Stick { active: false, origin: Vec2::ZERO, cur: Vec2::ZERO, vis_origin: Vec2::ZERO, vis_knob: Vec2::ZERO, alpha: 0.0 }
    }
    fn radius(u: f32) -> f32 {
        52.0 * u
    }
    fn rest(sw: f32, sh: f32, u: f32) -> Vec2 {
        vec2(sw * 0.5, sh - 118.0 * u)
    }
    /// Returns the movement vector (length 0..=1).
    fn update(&mut self, pressed: Option<Vec2>, down: Option<Vec2>, enabled: bool, dt: f32, u: f32) -> Vec2 {
        let (sw, sh) = (screen_width(), screen_height());
        let r = Self::radius(u);
        if !enabled {
            self.active = false;
        } else if let Some(p) = pressed {
            self.active = true;
            self.origin = p;
            self.cur = p;
        }
        let mut out = Vec2::ZERO;
        if self.active {
            match down {
                Some(cur) => {
                    self.cur = cur;
                    let d = cur - self.origin;
                    if d.length() > r {
                        self.origin = cur - d.normalize() * r;
                    }
                    let v = (self.cur - self.origin) / r;
                    let m = v.length();
                    // small dead zone, then reach full speed at ~55% deflection
                    let dead = 0.08;
                    if m > dead {
                        let k = ((m - dead) / (0.55 - dead)).min(1.0);
                        out = v / m * (0.35 + 0.65 * k);
                    }
                }
                None => self.active = false,
            }
        }
        // visuals: snap to the thumb, ease back to rest
        let rest = Self::rest(sw, sh, u);
        if self.active {
            self.vis_origin = self.origin;
            self.vis_knob = (self.cur - self.origin).clamp_length_max(r);
        } else {
            if self.vis_origin == Vec2::ZERO {
                self.vis_origin = rest;
            }
            let k = 1.0 - (-14.0 * dt).exp();
            self.vis_origin += (rest - self.vis_origin) * k;
            self.vis_knob += (Vec2::ZERO - self.vis_knob) * (1.0 - (-20.0 * dt).exp());
        }
        let target_a = if !enabled { 0.0 } else if self.active { 1.0 } else { 0.55 };
        self.alpha += (target_a - self.alpha) * (1.0 - (-12.0 * dt).exp());
        out
    }
}

fn keyboard_dir() -> Vec2 {
    let mut d = Vec2::ZERO;
    if is_key_down(KeyCode::A) || is_key_down(KeyCode::Left) {
        d.x -= 1.0;
    }
    if is_key_down(KeyCode::D) || is_key_down(KeyCode::Right) {
        d.x += 1.0;
    }
    if is_key_down(KeyCode::W) || is_key_down(KeyCode::Up) {
        d.y -= 1.0;
    }
    if is_key_down(KeyCode::S) || is_key_down(KeyCode::Down) {
        d.y += 1.0;
    }
    d.normalize_or_zero()
}

fn demo_game() -> Game {
    let mut g = Game::new(WORLD_SEED);
    for id in ["pack1", "grill2", "boots1", "tent1", "axe1", "lumber1", "pack2", "runner1"] {
        if let Some(i) = sim::pad_index(id) {
            g.complete_pad(i, false);
        }
    }
    g.hearth.level = 3;
    g.hearth.fuel = 60.0;
    g.residents = 4;
    g.counter_meat = 12;
    g.coin_pile = 40;
    g.tut.fed_hearth = true;
    g.tut.cooked = true;
    g.tut.served = true;
    g.tut.got_coins = true;
    g.tut.bought = true;
    g.player.stack = std::iter::repeat_n(sim::Item::Log, 30).chain(std::iter::repeat_n(sim::Item::Raw, 18)).collect();
    g
}

#[derive(Clone, Copy)]
struct Settings {
    sound: bool,
    music: bool,
    vibration: bool,
}

fn save_text(g: &Game, st: &Settings) -> String {
    let mut s = g.to_save();
    if !st.sound {
        s.push_str("mute 1\n");
    }
    if !st.music {
        s.push_str("nomusic 1\n");
    }
    if !st.vibration {
        s.push_str("novibe 1\n");
    }
    s.push_str(&format!("saved_at {}\n", platform::now_secs() as u64));
    s
}

fn fmt_duration(secs: f64) -> String {
    let m = (secs / 60.0) as u64;
    if m >= 60 { format!("{}h {:02}m", m / 60, m % 60) } else { format!("{m}m") }
}

#[macroquad::main(conf)]
async fn main() {
    simulate_mouse_with_touch(false);
    gfx::init();
    let font = load_ttf_font_from_bytes(include_bytes!("../assets/LilitaOne-Regular.ttf")).expect("font");
    let mut renderer = Renderer::new(font);
    // Web audio can only be decoded after a user gesture, so sounds load on the first tap.
    let mut sfx: Option<sfx::Sfx> = None;
    let sfx_loader = macroquad::experimental::coroutines::start_coroutine(async { sfx::Sfx::load().await });
    let mut sfx_pending = true;
    let saved = platform::load();
    let mut has_save = false;
    let flag = |k: &str| saved.as_deref().is_some_and(|s| s.lines().any(|l| l.trim() == k));
    let mut settings = Settings { sound: !flag("mute 1"), music: !flag("nomusic 1"), vibration: !flag("novibe 1") };
    platform::set_vibration(settings.vibration);
    // offline earnings
    let mut welcome: Option<(f64, u64)> = None;
    let mut game = match saved.as_deref().and_then(|s| Game::load(s, WORLD_SEED)) {
        Some(g) => {
            has_save = g.time > 5.0;
            let saved_at = saved.as_deref().and_then(|s| s.lines().find_map(|l| l.strip_prefix("saved_at ").and_then(|v| v.trim().parse::<f64>().ok())));
            if let Some(at) = saved_at {
                let away = (platform::now_secs() - at).clamp(0.0, 3.0 * 3600.0);
                let earned = (g.offline_rate() * away) as u64;
                if away > 90.0 && earned > 0 {
                    welcome = Some((away, earned));
                }
            }
            g
        }
        None => Game::new_camp(WORLD_SEED, 0).with_intro(),
    };

    let mut demo = demo_game();
    let mut bot = Bot::default();
    let mut screen = Screen::Title;
    let mut stick = Stick::new();
    let mut seen_touches: Vec<u64> = Vec::new();
    // show the "drag to move" hand until the player first moves in a young game
    let mut moved_once = game.time > 30.0;
    let mut menu = false;
    let mut panel: Option<Panel> = None;
    let mut fortg: Option<fort::Fort> = None;
    let mut fort_menu = false;
    let mut enter_fort = false;
    let mut confirm_reset = 0.0f32;
    let mut save_t = 0.0;
    let mut title_t = 0.0f32;
    // hidden dev keys: B = autopilot (the balance bot plays), F = fast-forward
    let mut autopilot = false;
    let mut fast = false;
    let mut pilot = Bot::default();

    loop {
        let dt = get_frame_time().min(1.0 / 20.0);
        if sfx_pending && sfx_loader.is_done() {
            sfx_pending = false;
            sfx = sfx_loader.retrieve();
            if let Some(s) = sfx.as_mut() {
                s.muted = !settings.sound;
                s.music = settings.music;
            }
        }
        let ptr = read_pointer(&mut seen_touches);
        let now = get_time();
        // ambient mix: day/night music crossfade, wind, hearth crackle by distance
        if let Some(s) = sfx.as_mut() {
            let g = if screen == Screen::Title { &demo } else { &game };
            let night = renderer.night();
            let quiet = if menu { 0.45 } else { 1.0 };
            let bl = if g.blizzard.active > 0.0 { 1.0 } else { 0.0 };
            let near = (1.0 - g.player.pos.distance(sim::HEARTH) / 650.0).clamp(0.0, 1.0);
            let fire = if g.hearth.fuel > 0.0 { 0.10 + 0.45 * near * near } else { 0.0 };
            s.mix(0.30 * (1.0 - night) * quiet, 0.34 * night * quiet, (0.10 + 0.08 * night + 0.35 * bl) * quiet, fire * quiet);
        }

        match screen {
            Screen::Title => {
                title_t += dt;
                let inp = bot.input(&demo, dt);
                demo.update(&inp, dt);
                demo.sounds.clear();
                let fx = demo.drain_fx().into_iter().filter(|f| !matches!(f, sim::Fx::Toast(..) | sim::Fx::Vibrate(_))).collect();
                renderer.consume(fx);
                renderer.update(&demo, dt);
                renderer.render(&demo);
                renderer.draw_weather(&demo);

                let (sw, sh, u) = (screen_width(), screen_height(), renderer.u);
                gfx::rect_v(0.0, 0.0, sw, sh, Color::new(0.04, 0.07, 0.18, 0.62), Color::new(0.04, 0.07, 0.18, 0.25));
                let ty = sh * 0.24;
                let bounce = (title_t * 2.0).sin() * 4.0 * u;
                let big = (58.0 * u).min(sw / 6.2);
                // logo plate
                let lw = renderer.text_width("HEARTHPILE", big) + 60.0 * u;
                gfx::glow(vec2(sw / 2.0, ty), lw * 0.7, Color::new(1.0, 0.55, 0.15, 0.35 + 0.08 * (title_t * 3.0).sin()));
                gfx::flush_glows();
                art::flame_icon(vec2(sw / 2.0, ty - big * 1.1 + bounce * 0.5), 30.0 * u, title_t, true);
                gfx::flush_glows();
                renderer.text("HEARTHPILE", sw / 2.0, ty + bounce, big, Color::new(1.0, 0.86, 0.35, 1.0), 0.5, true);
                // ribbon
                let rw = renderer.text_width("Stack it. Burn it. Survive.", 18.0 * u) + 50.0 * u;
                let ry = ty + big * 0.95;
                gfx::rrect(sw / 2.0 - rw / 2.0, ry - 15.0 * u, rw, 30.0 * u, 15.0 * u, Color::new(0.85, 0.22, 0.18, 0.95), Color::new(0.55, 0.10, 0.10, 0.95));
                renderer.text("Stack it. Burn it. Survive.", sw / 2.0, ry, 18.0 * u, WHITE, 0.5, true);
                // embers drifting up the title screen
                for i in 0..18 {
                    let fi = i as f32;
                    let x = ((fi * 0.618 + title_t * 0.01).fract()) * sw + (title_t * 0.8 + fi).sin() * 12.0 * u;
                    let y = sh - ((title_t * (0.05 + (fi * 0.37).fract() * 0.05) + fi * 0.13).fract()) * sh * 1.1;
                    let a = 0.5 + 0.5 * (title_t * 4.0 + fi).sin();
                    gfx::disc(vec2(x, y), 1.8 * u, 1.8 * u, Color::new(1.0, 0.75, 0.3, a));
                    gfx::glow(vec2(x, y), 7.0 * u, Color::new(1.0, 0.5, 0.15, 0.4 * a));
                }
                gfx::flush_glows();

                let bw = (250.0 * u).min(sw - 40.0);
                let bh = 60.0 * u;
                let r = Rect::new(sw / 2.0 - bw / 2.0, sh * 0.70, bw, bh);
                let label = if has_save { "CONTINUE" } else { "TAP TO PLAY" };
                let pulse = 1.0 + (title_t * 4.0).sin() * 0.03;
                let rr = Rect::new(sw / 2.0 - bw * pulse / 2.0, r.y - bh * (pulse - 1.0) / 2.0, bw * pulse, bh * pulse);
                let hit = button(&renderer, rr, label, Color::new(0.98, 0.50, 0.14, 1.0), ptr.pressed, ptr.down);
                renderer.text("Drag anywhere to move  -  walk into things to collect", sw / 2.0, sh * 0.70 + bh + 30.0 * u, 13.0 * u, Color::new(0.9, 0.93, 1.0, 1.0), 0.5, true);
                renderer.text("Rust + macroquad  -  all art & sound made in code", sw / 2.0, sh - 22.0 * u, 11.0 * u, Color::new(0.8, 0.85, 1.0, 0.8), 0.5, false);
                let key = is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space);
                if hit || key || (ptr.pressed.is_some() && title_t > 0.5) {
                    screen = Screen::Play;
                    renderer.reset_for(&game);
                    if welcome.is_some() {
                        menu = false;
                    }
                    if let Some(s) = sfx.as_mut() {
                        s.play(sim::Snd::Unlock, now);
                    }
                }
            }
            Screen::Play => {
                let (sw, u) = (screen_width(), renderer.u);
                let gear = Rect::new(sw - 46.0 * u - 10.0 * u, 10.0 * u, 46.0 * u, 36.0 * u);
                let mut ui_press = false;

                // input
                let mut dir = keyboard_dir();
                let mut stick_press = ptr.pressed;
                let sh = screen_height();
                let hub_heroes = vec2(10.0 * u + 30.0 * u, sh - 250.0 * u);
                let hub_gifts = vec2(10.0 * u + 30.0 * u, sh - 185.0 * u);
                let hub_fort = vec2(10.0 * u + 30.0 * u, sh - 315.0 * u);
                let fort_open = game.hearth.level >= 2;
                let on_hub = |p: Vec2| p.distance(hub_heroes) < 32.0 * u || p.distance(hub_gifts) < 32.0 * u || (fort_open && p.distance(hub_fort) < 32.0 * u);
                if panel.is_some() {
                    stick_press = None;
                } else if !menu {
                    if let Some(p) = ptr.pressed {
                        if gear.contains(p) {
                            menu = true;
                            ui_press = true;
                            stick_press = None;
                        } else if on_hub(p) && welcome.is_none() {
                            stick_press = None;
                        }
                    }
                }
                let modal = welcome.is_some();
                if stick.active || dir != Vec2::ZERO {
                    moved_once = true;
                }
                let sv = stick.update(if modal { None } else { stick_press }, ptr.down, !menu && !modal && panel.is_none(), dt, u);
                if sv != Vec2::ZERO {
                    dir = sv;
                }

                if is_key_pressed(KeyCode::B) {
                    autopilot = !autopilot;
                }
                if is_key_pressed(KeyCode::F) {
                    fast = !fast;
                }
                if is_key_pressed(KeyCode::G) {
                    game.coins += 20000;
                    game.hearth.level = (game.hearth.level + 1).min(sim::MAX_LEVEL);
                }
                if is_key_pressed(KeyCode::H) && game.hunt.active <= 0.0 {
                    // dev: start a Bear Hunt now
                    game.start_hunt();
                }
                if is_key_pressed(KeyCode::J) {
                    // dev: jump to the Thaw with enough coins for the Journey North
                    game.hearth.level = sim::MAX_LEVEL;
                    game.thaw = true;
                    game.coins += 1_000_000;
                }
                if renderer.hitstop > 0.0 {
                    renderer.hitstop -= dt;
                } else if !menu && welcome.is_none() && panel.is_none() {
                    let steps = if fast { 40 } else { 1 };
                    for _ in 0..steps {
                        let step_dt = if fast { 1.0 / 30.0 } else { dt };
                        let inp = if autopilot { pilot.input(&game, step_dt) } else { Input { dir } };
                        game.update(&inp, step_dt);
                    }
                }
                if game.journey {
                    let mut next = Game::new_camp(WORLD_SEED, game.camp + 1).with_intro();
                    next.stats = std::mem::take(&mut game.stats);
                    next.time = 0.0;
                    game = next;
                    renderer.reset_for(&game);
                    platform::save(&save_text(&game, &settings));
                }
                for s in game.drain_sounds() {
                    if let Some(sfx) = sfx.as_mut() {
                        sfx.play(s, now);
                    }
                }
                renderer.consume(game.drain_fx());
                renderer.update(&game, dt);
                renderer.render(&game);
                renderer.draw_overlay(&game);
                renderer.draw_weather(&game);
                renderer.draw_hud(&game, !menu && welcome.is_none() && panel.is_none());
                // hub buttons (left edge): heroes + daily gifts
                if !menu && welcome.is_none() && game.tut.bought {
                    let affordable = (0..sim::HEROES.len()).any(|i| game.hero_cost(i).is_some_and(|c| game.stars >= c));
                    let press = if panel.is_some() { None } else { ptr.pressed };
                    if hub_button(&renderer, hub_heroes, "HEROES", affordable, press, |c, r| art::star_icon(c, r, art::GOLD)) {
                        panel = Some(Panel::Heroes);
                    }
                    let claim = game.daily_claimable(today());
                    if hub_button(&renderer, hub_gifts, "GIFTS", claim, press, |c, r| {
                        gfx::rrect(c.x - r * 0.8, c.y - r * 0.35, r * 1.6, r * 1.1, r * 0.2, Color::new(0.9, 0.25, 0.3, 1.0), Color::new(0.65, 0.12, 0.18, 1.0));
                        gfx::rect(c.x - r * 0.15, c.y - r * 0.35, r * 0.3, r * 1.1, art::GOLD);
                        gfx::rect(c.x - r * 0.9, c.y - r * 0.6, r * 1.8, r * 0.3, Color::new(1.0, 0.35, 0.4, 1.0));
                        gfx::ball(c + vec2(-r * 0.25, -r * 0.7), r * 0.28, r * 0.2, art::GOLD);
                        gfx::ball(c + vec2(r * 0.25, -r * 0.7), r * 0.28, r * 0.2, art::GOLD);
                    }) {
                        panel = Some(Panel::Gifts);
                    }
                    if fort_open {
                        let fresh = game.fort_best == 0;
                        if hub_button(&renderer, hub_fort, "FORT", fresh, press, |c, r| {
                            gfx::rect(c.x - r * 0.8, c.y - r * 0.3, r * 1.6, r * 0.95, Color::new(0.62, 0.66, 0.74, 1.0));
                            for k in 0..4 {
                                let x = c.x - r * 0.8 + k as f32 * r * 0.47;
                                gfx::rect(x, c.y - r * 0.55, r * 0.28, r * 0.3, Color::new(0.62, 0.66, 0.74, 1.0));
                            }
                            gfx::rect(c.x - r * 0.2, c.y + r * 0.15, r * 0.4, r * 0.5, Color::new(0.3, 0.2, 0.12, 1.0));
                            gfx::tri(c + vec2(r * 0.1, -r * 0.55), c + vec2(r * 0.1, -r * 1.1), c + vec2(r * 0.6, -r * 0.85), Color::new(0.9, 0.25, 0.2, 1.0));
                        }) {
                            enter_fort = true;
                        }
                    }
                }
                renderer.draw_joystick(stick.vis_origin, stick.vis_knob, stick.alpha, stick.active);
                if !moved_once && !menu && welcome.is_none() {
                    renderer.draw_move_hint(Stick::rest(screen_width(), screen_height(), u));
                }

                // gear button
                pill(gear.x, gear.y, gear.w, gear.h);
                gfx::rrect(gear.x + gear.w / 2.0 - 7.0 * u, gear.y + gear.h / 2.0 - 8.0 * u, 5.0 * u, 16.0 * u, 2.0 * u, WHITE, Color::new(0.8, 0.85, 0.95, 1.0));
                gfx::rrect(gear.x + gear.w / 2.0 + 2.0 * u, gear.y + gear.h / 2.0 - 8.0 * u, 5.0 * u, 16.0 * u, 2.0 * u, WHITE, Color::new(0.8, 0.85, 0.95, 1.0));

                if let Some(pn) = panel {
                    let opened_now = ptr.pressed.is_some_and(|p| on_hub(p));
                    let press = if opened_now { None } else { ptr.pressed };
                    let close = match pn {
                        Panel::Heroes => heroes_panel(&renderer, &mut game, press, ptr.down),
                        Panel::Gifts => gifts_panel(&renderer, &mut game, press, ptr.down),
                    };
                    for s in game.drain_sounds() {
                        if let Some(sfx) = sfx.as_mut() {
                            sfx.play(s, now);
                        }
                    }
                    if close || is_key_pressed(KeyCode::Escape) {
                        panel = None;
                        platform::save(&save_text(&game, &settings));
                    }
                }
                if menu {
                    let (sw, sh) = (screen_width(), screen_height());
                    gfx::rect_v(0.0, 0.0, sw, sh, Color::new(0.03, 0.05, 0.14, 0.78), Color::new(0.03, 0.05, 0.14, 0.6));
                    let panel_h = 470.0 * u;
                    gfx::rrect(sw / 2.0 - (340.0 * u).min(sw - 12.0) / 2.0, sh * 0.18 - 40.0 * u, (340.0 * u).min(sw - 12.0), panel_h, 22.0 * u, Color::new(0.16, 0.23, 0.45, 0.95), Color::new(0.06, 0.09, 0.22, 0.95));
                    let pw = (320.0 * u).min(sw - 24.0);
                    let px = sw / 2.0 - pw / 2.0;
                    let mut y = sh * 0.18;
                    renderer.text("PAUSED", sw / 2.0, y, 34.0 * u, Color::new(1.0, 0.86, 0.35, 1.0), 0.5, true);
                    y += 44.0 * u;
                    let st = &game.stats;
                    let mins = (game.time / 60.0) as u32;
                    let done = game.pad_done.iter().filter(|d| **d).count();
                    for line in [
                        format!("Hearth level {}{}", game.hearth.level, if game.thaw { "  -  THAWED!" } else { "" }),
                        format!("Unlocks {}/{}   Residents {}", done, PADS.len(), game.residents),
                        format!("Survivors fed {}   Logs burned {}", render::fmt_num(st.served), render::fmt_num(st.logs)),
                        format!("Beasts hunted {}   Frostjaw x{}", render::fmt_num(st.kills), st.boss_kills),
                        format!("Coins earned {}   Played {}h {:02}m", render::fmt_num(st.coins_earned), mins / 60, mins % 60),
                    ] {
                        renderer.text(&line, sw / 2.0, y, 15.0 * u, WHITE, 0.5, false);
                        y += 24.0 * u;
                    }
                    y += 16.0 * u;
                    let bh = 50.0 * u;
                    let press = if ui_press { None } else { ptr.pressed };
                    if button(&renderer, Rect::new(px, y, pw, bh), "RESUME", Color::new(0.2, 0.62, 0.35, 1.0), press, ptr.down) {
                        menu = false;
                    }
                    y += bh + 14.0 * u;
                    // three toggles in a row
                    let gap = 8.0 * u;
                    let tw = (pw - gap * 2.0) / 3.0;
                    let on = Color::new(0.25, 0.42, 0.75, 1.0);
                    let off = Color::new(0.35, 0.37, 0.45, 1.0);
                    let mut changed = false;
                    if button(&renderer, Rect::new(px, y, tw, bh), if settings.music { "MUSIC" } else { "music off" }, if settings.music { on } else { off }, press, ptr.down) {
                        settings.music = !settings.music;
                        changed = true;
                    }
                    if button(&renderer, Rect::new(px + tw + gap, y, tw, bh), if settings.sound { "SOUND" } else { "sound off" }, if settings.sound { on } else { off }, press, ptr.down) {
                        settings.sound = !settings.sound;
                        changed = true;
                    }
                    if button(&renderer, Rect::new(px + 2.0 * (tw + gap), y, tw, bh), if settings.vibration { "BUZZ" } else { "buzz off" }, if settings.vibration { on } else { off }, press, ptr.down) {
                        settings.vibration = !settings.vibration;
                        changed = true;
                        platform::set_vibration(settings.vibration);
                        platform::vibrate(80);
                    }
                    if changed {
                        if let Some(s) = sfx.as_mut() {
                            s.muted = !settings.sound;
                            s.music = settings.music;
                        }
                        platform::save(&save_text(&game, &settings));
                    }
                    y += bh + 14.0 * u;
                    confirm_reset = (confirm_reset - dt).max(0.0);
                    let reset_label = if confirm_reset > 0.0 { "TAP AGAIN TO RESET" } else { "RESET PROGRESS" };
                    if button(&renderer, Rect::new(px, y, pw, bh), reset_label, Color::new(0.70, 0.22, 0.2, 1.0), press, ptr.down) {
                        if confirm_reset > 0.0 {
                            game = Game::new_camp(WORLD_SEED, 0).with_intro();
                            platform::save(&save_text(&game, &settings));
                            confirm_reset = 0.0;
                            menu = false;
                            renderer.reset_for(&game);
                        } else {
                            confirm_reset = 3.0;
                        }
                    }
                    if is_key_pressed(KeyCode::Escape) {
                        menu = false;
                    }
                } else if is_key_pressed(KeyCode::Escape) {
                    menu = true;
                }

                save_t += dt;
                if save_t > 3.0 {
                    save_t = 0.0;
                    platform::save(&save_text(&game, &settings));
                }

                // welcome back: offline earnings
                if let Some((away, earned)) = welcome {
                    let (sw, sh) = (screen_width(), screen_height());
                    gfx::rect(0.0, 0.0, sw, sh, Color::new(0.03, 0.05, 0.14, 0.72));
                    let w = (330.0 * u).min(sw - 24.0);
                    let h = 300.0 * u;
                    let x = sw / 2.0 - w / 2.0;
                    let y0 = sh * 0.26;
                    let t = renderer.t;
                    for i in 0..14 {
                        let ang = i as f32 / 14.0 * std::f32::consts::TAU + t * 0.3;
                        let rr = 230.0 * u;
                        let c = vec2(sw / 2.0, y0 + 110.0 * u);
                        gfx::tri3(c, c + vec2((ang - 0.1).cos(), (ang - 0.1).sin()) * rr, c + vec2((ang + 0.1).cos(), (ang + 0.1).sin()) * rr, Color::new(1.0, 0.85, 0.4, 0.28), Color::new(1.0, 0.85, 0.4, 0.0), Color::new(1.0, 0.85, 0.4, 0.0));
                    }
                    gfx::rrect(x - 3.0 * u, y0 - 3.0 * u, w + 6.0 * u, h + 6.0 * u, 24.0 * u, Color::new(1.0, 0.85, 0.4, 1.0), Color::new(0.85, 0.5, 0.12, 1.0));
                    gfx::rrect(x, y0, w, h, 22.0 * u, Color::new(0.18, 0.26, 0.52, 1.0), Color::new(0.07, 0.10, 0.25, 1.0));
                    renderer.text("WELCOME BACK!", sw / 2.0, y0 + 36.0 * u, 30.0 * u, Color::new(1.0, 0.88, 0.35, 1.0), 0.5, true);
                    renderer.text(&format!("You were away {}", fmt_duration(away)), sw / 2.0, y0 + 72.0 * u, 15.0 * u, WHITE, 0.5, false);
                    renderer.text("Your camp kept working:", sw / 2.0, y0 + 96.0 * u, 15.0 * u, Color::new(0.8, 0.88, 1.0, 1.0), 0.5, false);
                    let amt = format!("+{}", render::fmt_num(earned));
                    let aw = renderer.text_width(&amt, 40.0 * u);
                    let bob = (t * 3.0).sin() * 3.0 * u;
                    art::coin_icon(vec2(sw / 2.0 - aw / 2.0 - 26.0 * u, y0 + 150.0 * u + bob), 20.0 * u);
                    renderer.text(&amt, sw / 2.0 + 14.0 * u, y0 + 150.0 * u + bob, 40.0 * u, art::GOLD_LIGHT, 0.5, true);
                    let br = Rect::new(sw / 2.0 - 110.0 * u, y0 + h - 82.0 * u, 220.0 * u, 58.0 * u);
                    let collect = button(&renderer, br, "COLLECT", Color::new(0.98, 0.5, 0.14, 1.0), ptr.pressed, ptr.down);
                    if collect || is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space) {
                        game.coins += earned;
                        renderer.coin_burst(vec2(sw / 2.0, y0 + 150.0 * u), 30);
                        if let Some(s) = sfx.as_mut() {
                            s.play(sim::Snd::Unlock, now);
                        }
                        platform::vibrate(120);
                        welcome = None;
                        platform::save(&save_text(&game, &settings));
                    }
                }
                if enter_fort {
                    enter_fort = false;
                    platform::save(&save_text(&game, &settings));
                    let seed = (get_time() * 1000.0) as u64 ^ game.stats.kills;
                    let f = fort::Fort::new(seed, game.cap().min(60), game.speed(), game.axe_lv);
                    renderer.cam = f.player.pos;
                    renderer.fade = 1.0;
                    fortg = Some(f);
                    fort_menu = false;
                    stick = Stick::new();
                    screen = Screen::Fort;
                }
            }
            Screen::Fort => {
                let (sw, sh, u) = (screen_width(), screen_height(), renderer.u);
                let Some(f) = fortg.as_mut() else {
                    screen = Screen::Play;
                    next_frame().await;
                    continue;
                };
                let gear = Rect::new(sw - 46.0 * u - 10.0 * u, 10.0 * u, 46.0 * u, 36.0 * u);
                let playing = f.state == fort::FortState::Playing;
                // "start the wave now" button during breaks
                let early = Rect::new(sw - 150.0 * u, sh - 210.0 * u, 140.0 * u, 44.0 * u);
                let can_early = playing && !f.wave_active() && f.break_t > 3.0;
                let mut stick_press = ptr.pressed;
                if let Some(p) = ptr.pressed {
                    if gear.contains(p) && playing {
                        fort_menu = !fort_menu;
                        stick_press = None;
                    }
                    if can_early && !fort_menu && early.contains(p) {
                        f.start_wave();
                        stick_press = None;
                    }
                }
                let mut dir = keyboard_dir();
                let active = playing && !fort_menu;
                let sv = stick.update(if active { stick_press } else { None }, ptr.down, active, dt, u);
                if sv != Vec2::ZERO {
                    dir = sv;
                }
                // dev keys in the fort: G = supplies, F = fast-forward
                if is_key_pressed(KeyCode::G) {
                    for _ in 0..40 {
                        f.player.stack.push(sim::Item::Log);
                    }
                    for _ in 0..15 {
                        f.player.stack.push(sim::Item::Raw);
                    }
                }
                if is_key_pressed(KeyCode::F) {
                    fast = !fast;
                }
                if active {
                    let steps = if fast { 12 } else { 1 };
                    for _ in 0..steps {
                        f.update(dir, if fast { 1.0 / 30.0 } else { dt });
                    }
                }
                for s in f.sounds.drain(..) {
                    if let Some(sfx) = sfx.as_mut() {
                        sfx.play(s, now);
                    }
                }
                renderer.consume(std::mem::take(&mut f.fx));
                renderer.update_fort(f, dt);
                renderer.render_fort(f);
                renderer.draw_fort_overlay(f);
                renderer.draw_fort_weather();
                renderer.draw_fort_hud(f);
                renderer.draw_joystick(stick.vis_origin, stick.vis_knob, stick.alpha, stick.active);
                if can_early && !fort_menu {
                    button(&renderer, early, "START WAVE", Color::new(0.85, 0.3, 0.25, 1.0), None, ptr.down);
                }
                pill(gear.x, gear.y, gear.w, gear.h);
                gfx::rrect(gear.x + gear.w / 2.0 - 7.0 * u, gear.y + gear.h / 2.0 - 8.0 * u, 5.0 * u, 16.0 * u, 2.0 * u, WHITE, Color::new(0.8, 0.85, 0.95, 1.0));
                gfx::rrect(gear.x + gear.w / 2.0 + 2.0 * u, gear.y + gear.h / 2.0 - 8.0 * u, 5.0 * u, 16.0 * u, 2.0 * u, WHITE, Color::new(0.8, 0.85, 0.95, 1.0));
                let mut leave = false;
                if fort_menu && playing {
                    gfx::rect_v(0.0, 0.0, sw, sh, Color::new(0.03, 0.05, 0.14, 0.75), Color::new(0.03, 0.05, 0.14, 0.6));
                    let pw = (300.0 * u).min(sw - 24.0);
                    let px = sw / 2.0 - pw / 2.0;
                    let y = sh * 0.32;
                    renderer.text("FORT PAUSED", sw / 2.0, y, 30.0 * u, Color::new(1.0, 0.86, 0.35, 1.0), 0.5, true);
                    renderer.text(&format!("Retreating keeps rewards for {} waves", f.cleared()), sw / 2.0, y + 34.0 * u, 13.0 * u, WHITE, 0.5, false);
                    let press = ptr.pressed.filter(|p| !gear.contains(*p));
                    if button(&renderer, Rect::new(px, y + 60.0 * u, pw, 50.0 * u), "RESUME", Color::new(0.2, 0.62, 0.35, 1.0), press, ptr.down) {
                        fort_menu = false;
                    }
                    if button(&renderer, Rect::new(px, y + 124.0 * u, pw, 50.0 * u), "RETREAT", Color::new(0.70, 0.22, 0.2, 1.0), press, ptr.down) {
                        f.state = fort::FortState::Lost;
                        fort_menu = false;
                    }
                }
                if !playing {
                    // results
                    gfx::rect_v(0.0, 0.0, sw, sh, Color::new(0.03, 0.05, 0.14, 0.72), Color::new(0.03, 0.05, 0.14, 0.55));
                    let won = f.state == fort::FortState::Won;
                    let cleared = f.cleared();
                    let first_win = won && game.fort_wins == 0;
                    let stars = f.reward_stars() + if first_win { 15 } else { 0 };
                    let coins = game.price() * 25 * cleared as u64;
                    let w = (330.0 * u).min(sw - 24.0);
                    let h = 330.0 * u;
                    let x = sw / 2.0 - w / 2.0;
                    let y0 = sh * 0.22;
                    gfx::rrect(x - 3.0 * u, y0 - 3.0 * u, w + 6.0 * u, h + 6.0 * u, 24.0 * u, Color::new(1.0, 0.85, 0.4, 1.0), Color::new(0.85, 0.5, 0.12, 1.0));
                    gfx::rrect(x, y0, w, h, 22.0 * u, Color::new(0.18, 0.26, 0.52, 1.0), Color::new(0.07, 0.10, 0.25, 1.0));
                    let title = if won { "FORT DEFENDED!" } else { "FORT FALLEN" };
                    renderer.text(title, sw / 2.0, y0 + 36.0 * u, 28.0 * u, if won { Color::new(1.0, 0.88, 0.35, 1.0) } else { Color::new(1.0, 0.55, 0.45, 1.0) }, 0.5, true);
                    renderer.text(&format!("Waves survived: {cleared}/{}   Bears: {}", fort::WAVES, f.kills), sw / 2.0, y0 + 74.0 * u, 14.0 * u, WHITE, 0.5, false);
                    let best = game.fort_best.max(cleared);
                    renderer.text(&format!("Best: wave {best}"), sw / 2.0, y0 + 96.0 * u, 13.0 * u, Color::new(0.8, 0.88, 1.0, 1.0), 0.5, false);
                    art::star_icon(vec2(sw / 2.0 - 70.0 * u, y0 + 146.0 * u), 18.0 * u, art::GOLD);
                    renderer.text(&format!("+{stars}"), sw / 2.0 - 45.0 * u, y0 + 146.0 * u, 26.0 * u, art::GOLD_LIGHT, 0.0, true);
                    art::coin_icon(vec2(sw / 2.0 - 70.0 * u, y0 + 190.0 * u), 15.0 * u);
                    renderer.text(&format!("+{}", render::fmt_num(coins)), sw / 2.0 - 45.0 * u, y0 + 190.0 * u, 24.0 * u, art::GOLD_LIGHT, 0.0, true);
                    if first_win {
                        renderer.text("First victory bonus included!", sw / 2.0, y0 + 222.0 * u, 12.0 * u, Color::new(0.6, 1.0, 0.6, 1.0), 0.5, false);
                    }
                    let br = Rect::new(sw / 2.0 - 120.0 * u, y0 + h - 76.0 * u, 240.0 * u, 56.0 * u);
                    if button(&renderer, br, "RETURN TO CAMP", Color::new(0.98, 0.5, 0.14, 1.0), ptr.pressed, ptr.down) || is_key_pressed(KeyCode::Enter) {
                        game.stars += stars;
                        game.coins += coins;
                        game.fort_best = best;
                        if won {
                            game.fort_wins += 1;
                        }
                        leave = true;
                    }
                }
                if leave {
                    fortg = None;
                    screen = Screen::Play;
                    renderer.reset_for(&game);
                    renderer.coin_burst(vec2(screen_width() / 2.0, screen_height() / 2.0), 24);
                    stick = Stick::new();
                    platform::save(&save_text(&game, &settings));
                }
            }
        }
        next_frame().await;
    }
}
