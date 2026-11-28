//! Hearthpile — stack it, burn it, survive.

mod art;
mod platform;
mod render;
mod sfx;
mod sim;

use macroquad::prelude::*;
use render::{Renderer, pill};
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

fn button(r: &Renderer, rect: Rect, label: &str, col: Color, pressed: Option<Vec2>) -> bool {
    let u = r.u;
    draw_rectangle(rect.x, rect.y + 4.0 * u, rect.w, rect.h, Color::new(0.0, 0.0, 0.0, 0.3));
    draw_rectangle(rect.x, rect.y, rect.w, rect.h, col);
    draw_rectangle(rect.x, rect.y, rect.w, rect.h * 0.45, Color::new(1.0, 1.0, 1.0, 0.15));
    r.text(label, rect.x + rect.w / 2.0, rect.y + rect.h / 2.0, 18.0 * u, WHITE, 0.5, true);
    pressed.is_some_and(|p| rect.contains(p))
}

#[macroquad::main(conf)]
async fn main() {
    simulate_mouse_with_touch(false);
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
    let mut joy: Option<(Vec2, Vec2)> = None;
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
                renderer.draw_world(&demo);
                renderer.draw_weather(&demo);

                let (sw, sh, u) = (screen_width(), screen_height(), renderer.u);
                draw_rectangle(0.0, 0.0, sw, sh, Color::new(0.05, 0.08, 0.18, 0.45));
                let ty = sh * 0.24;
                let bounce = (title_t * 2.0).sin() * 4.0 * u;
                let big = (56.0 * u).min(sw / 6.5);
                renderer.text("HEARTHPILE", sw / 2.0, ty + bounce, big, Color::new(1.0, 0.86, 0.35, 1.0), 0.5, true);
                renderer.text("Stack it. Burn it. Survive.", sw / 2.0, ty + big * 0.85, 18.0 * u, WHITE, 0.5, true);
                art::flame_icon(vec2(sw / 2.0, ty - big * 1.05), 26.0 * u, title_t, true);

                let bw = (240.0 * u).min(sw - 40.0);
                let bh = 56.0 * u;
                let r = Rect::new(sw / 2.0 - bw / 2.0, sh * 0.70, bw, bh);
                let pulse = 0.85 + 0.15 * (title_t * 4.0).sin();
                let label = if has_save { "CONTINUE" } else { "TAP TO PLAY" };
                let hit = button(&renderer, r, label, Color::new(0.95 * pulse, 0.45 * pulse, 0.15, 1.0), ptr.pressed);
                renderer.text("Drag anywhere to move  -  walk into things to collect", sw / 2.0, sh * 0.70 + bh + 26.0 * u, 13.0 * u, Color::new(0.9, 0.93, 1.0, 1.0), 0.5, true);
                renderer.text("Rust + macroquad  -  all art & sound made in code", sw / 2.0, sh - 22.0 * u, 11.0 * u, Color::new(0.8, 0.85, 1.0, 0.8), 0.5, false);
                let key = is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space);
                if hit || key || (ptr.pressed.is_some() && title_t > 0.5) {
                    screen = Screen::Play;
                    renderer.cam = game.player.pos;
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
                if !menu {
                    if let Some(p) = ptr.pressed {
                        if gear.contains(p) {
                            menu = true;
                            ui_press = true;
                        } else {
                            joy = Some((p, p));
                        }
                    }
                    if let (Some((o, _)), Some(cur)) = (joy, ptr.down) {
                        let r = 58.0 * u;
                        let mut origin = o;
                        let d = cur - origin;
                        if d.length() > r {
                            origin = cur - d.normalize() * r;
                        }
                        joy = Some((origin, cur));
                        let v = (cur - origin) / r;
                        if v.length() > 0.12 {
                            dir = v.clamp_length_max(1.0);
                        }
                    }
                    if ptr.down.is_none() {
                        joy = None;
                    }
                } else {
                    joy = None;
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
                if !menu {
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
                renderer.draw_world(&game);
                renderer.draw_weather(&game);
                renderer.draw_hud(&game, !menu);
                if let Some((o, c)) = joy {
                    renderer.draw_joystick(o, c);
                }

                // gear button
                pill(gear.x, gear.y, gear.w, gear.h);
                renderer.text("II", gear.x + gear.w / 2.0, gear.y + gear.h / 2.0, 18.0 * u, WHITE, 0.5, false);

                if menu {
                    let (sw, sh) = (screen_width(), screen_height());
                    draw_rectangle(0.0, 0.0, sw, sh, Color::new(0.03, 0.05, 0.12, 0.7));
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
                    if button(&renderer, Rect::new(px, y, pw, bh), "RESUME", Color::new(0.2, 0.6, 0.35, 1.0), press) {
                        menu = false;
                    }
                    y += bh + 14.0 * u;
                    let snd_label = if muted { "SOUND: OFF" } else { "SOUND: ON" };
                    if button(&renderer, Rect::new(px, y, pw, bh), snd_label, Color::new(0.25, 0.4, 0.7, 1.0), press) {
                        muted = !muted;
                        if let Some(s) = sfx.as_mut() {
                            s.muted = muted;
                        }
                        platform::save(&save_text(&game, muted));
                    }
                    y += bh + 14.0 * u;
                    confirm_reset = (confirm_reset - dt).max(0.0);
                    let reset_label = if confirm_reset > 0.0 { "TAP AGAIN TO RESET" } else { "RESET PROGRESS" };
                    if button(&renderer, Rect::new(px, y, pw, bh), reset_label, Color::new(0.65, 0.2, 0.2, 1.0), press) {
                        if confirm_reset > 0.0 {
                            game = Game::new(WORLD_SEED);
                            platform::save(&save_text(&game, muted));
                            confirm_reset = 0.0;
                            menu = false;
                            renderer.cam = game.player.pos;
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
