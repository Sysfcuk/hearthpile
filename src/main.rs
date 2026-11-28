//! Hearthpile — stack it, burn it, survive.

mod art;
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

#[derive(PartialEq)]
enum Screen {
    Title,
    Play,
}

struct Pointer {
    pressed: Option<Vec2>,
    down: Option<Vec2>,
}

fn read_pointer() -> Pointer {
    let ts = touches();
    if let Some(t) = ts.first() {
        return match t.phase {
            TouchPhase::Started => Pointer { pressed: Some(t.position), down: Some(t.position) },
            TouchPhase::Moved | TouchPhase::Stationary => Pointer { pressed: None, down: Some(t.position) },
            _ => Pointer { pressed: None, down: None },
        };
    }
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

fn save_text(g: &Game, muted: bool) -> String {
    let mut s = g.to_save();
    if muted {
        s.push_str("mute 1\n");
    }
    s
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
    let mut muted = false;

    let saved = platform::load();
    let mut has_save = false;
    let mut game = match saved.as_deref().and_then(|s| Game::load(s, WORLD_SEED)) {
        Some(g) => {
            has_save = g.time > 5.0;
            g
        }
        None => Game::new(WORLD_SEED),
    };
    muted = saved.as_deref().is_some_and(|s| s.lines().any(|l| l.trim() == "mute 1")) || muted;

    let mut demo = demo_game();
    let mut bot = Bot::default();
    let mut screen = Screen::Title;
    let mut stick = Stick::new();
    let mut menu = false;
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
                s.muted = muted;
            }
        }
        let ptr = read_pointer();
        let now = get_time();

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
                if !menu {
                    if let Some(p) = ptr.pressed {
                        if gear.contains(p) {
                            menu = true;
                            ui_press = true;
                            stick_press = None;
                        }
                    }
                }
                let sv = stick.update(stick_press, ptr.down, !menu, dt, u);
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
                if renderer.hitstop > 0.0 {
                    renderer.hitstop -= dt;
                } else if !menu {
                    let steps = if fast { 40 } else { 1 };
                    for _ in 0..steps {
                        let step_dt = if fast { 1.0 / 30.0 } else { dt };
                        let inp = if autopilot { pilot.input(&game, step_dt) } else { Input { dir } };
                        game.update(&inp, step_dt);
                    }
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
                renderer.draw_hud(&game, !menu);
                renderer.draw_joystick(stick.vis_origin, stick.vis_knob, stick.alpha, stick.active);

                // gear button
                pill(gear.x, gear.y, gear.w, gear.h);
                gfx::rrect(gear.x + gear.w / 2.0 - 7.0 * u, gear.y + gear.h / 2.0 - 8.0 * u, 5.0 * u, 16.0 * u, 2.0 * u, WHITE, Color::new(0.8, 0.85, 0.95, 1.0));
                gfx::rrect(gear.x + gear.w / 2.0 + 2.0 * u, gear.y + gear.h / 2.0 - 8.0 * u, 5.0 * u, 16.0 * u, 2.0 * u, WHITE, Color::new(0.8, 0.85, 0.95, 1.0));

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
                    let snd_label = if muted { "SOUND: OFF" } else { "SOUND: ON" };
                    if button(&renderer, Rect::new(px, y, pw, bh), snd_label, Color::new(0.25, 0.42, 0.75, 1.0), press, ptr.down) {
                        muted = !muted;
                        if let Some(s) = sfx.as_mut() {
                            s.muted = muted;
                        }
                        platform::save(&save_text(&game, muted));
                    }
                    y += bh + 14.0 * u;
                    confirm_reset = (confirm_reset - dt).max(0.0);
                    let reset_label = if confirm_reset > 0.0 { "TAP AGAIN TO RESET" } else { "RESET PROGRESS" };
                    if button(&renderer, Rect::new(px, y, pw, bh), reset_label, Color::new(0.70, 0.22, 0.2, 1.0), press, ptr.down) {
                        if confirm_reset > 0.0 {
                            game = Game::new(WORLD_SEED);
                            platform::save(&save_text(&game, muted));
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
                    platform::save(&save_text(&game, muted));
                }
            }
        }
        next_frame().await;
    }
}
