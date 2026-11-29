# 🔥 Hearthpile

**Stack it. Burn it. Survive.** A mobile-first *idle-arcade* survival game written in Rust.

▶ **Play:** https://sysfcuk.github.io/hearthpile/ (works on phones, so add it to your home screen)

Chop pines and hunt rabbits, wolves, bears and elk, and carry a ridiculous tower of logs and
meat on your back. Keep the hearth burning, grill the meat, and feed the freezing survivors
who queue up at your counter. Spend their coins on floor pads that unlock bigger packs
(12 → 2,500 items), helpers who run the camp for you, and new lands. The finale is the giant
polar bear Frostjaw, whose ground slams you can see coming and dodge. Beyond that are three more
regions: **Whispering Pines** (giant forest and moose), **Crystal Caves** (glowing crystals that
burn as super-fuel) and **Frozen Peak**, lair of the Yeti. After the Thaw at hearth level 15 you
can **Journey North** to found a colder camp with permanent bonuses. Each new
camp starts with a bigger pack and sells meat for more.

Other features:
* **Day/night cycle** with dynamic lighting: the hearth, grills, windows, tents and your lantern
  all cast light.
* **Generative music**: a bell melody by day and a music box by night, plus wind and fire
  ambience. All of it is composed and synthesised in code at start-up.
* **Offline earnings**: your residents and helpers keep working while you're away.
* **Installable**: add it to your home screen and it runs full-screen and offline (a PWA).
* Settings for music, sound and vibration.
* **Rescues:** frozen survivors appear out in the wilds (look for the blue markers at the screen
  edge). Stand by them to thaw them, then lead the conga line home for a reward.
* **Supply drops:** crates parachute in with a beacon. Get there before they disappear.
* **Quests:** three rotating goals with coin rewards.
* **Ice fishing:** stand at the holes on the frozen lakes. Fish count double on the grill.
* **Husky pup:** an unlock that heels beside you and fetches loose items into your stack.
* **Fisher helpers** work the ice holes and bring fish to the grills.
* No caps on the grills or the cooked-meat table: build a meat mountain.
* **Heroes:** recruit and level six camp heroes with Stars. Greta the cook, Pip the trader,
  Sven the stoker, Juno the woodsman, Nadia the tracker and Bram the quartermaster each boost
  one part of the camp and stand at their stations.
* **Stars:** a second currency earned from quests, rescues, crates, bosses, VIP customers,
  hearth levels, Bear Hunts and daily gifts.
* **Bear Hunt:** every ~10 minutes a Raging Bear charges the trap. You (and your hunters)
  have 60 seconds, and the reward tier scales with the damage you deal.
* **Daily gifts:** a 7-day login calendar with coins, Stars and boost bundles.
* **Frost Fort**, a second game inside the game (FORT button, from hearth level 2): a wave-defence
  mode inspired by the fortress version of the survival ads. Chop wood to build **watchtowers**
  that shoot polar bears automatically and **barricades** across the lanes. Hunt bears for meat
  and feed it to the **Keep** to repair it and level it up (more health, a sharper axe and a
  soldier per level). Survive 10 waves (lanes open over time, Big Bears from wave 4, a Giant on
  wave 10) for Stars and coins in your camp.
* **VIP customers** in gold coats pay triple. **Boost orbs** (speed, magnet, double coins)
  appear around camp.
* The camp grows lanterns, banners, barrels and snowmen as the hearth levels up. Shadows follow
  the sun, the aurora comes out at night, and boots and axes change look as you upgrade them.

The game copies the *kind of ad* used to market some survival 4X games, the "idle arcade"
playable you can't actually play in the real game. It is an original game: name, art, map and
characters are all made for this project. See [DESIGN.md](DESIGN.md) for the research and design.

## Controls
* **Touch / mouse:** drag anywhere for a floating joystick.
* **Keyboard:** WASD / arrow keys, Esc to pause.
* Walk into trees, animals, stations and pads. Everything else is automatic.

## How it's built
* **Rust + [macroquad](https://github.com/not-fl3/macroquad) 0.4** compiled to `wasm32-unknown-unknown`
  (about 700 KB of wasm, no wasm-bindgen).
* `src/sim.rs`: deterministic game logic with no rendering, so it runs headless.
* `src/art.rs`: **every sprite is drawn procedurally** from shapes. No image assets.
* `src/sfx.rs`: **every sound is synthesised** into WAV buffers at start-up.
* `src/gfx.rs`: a batched renderer. One procedurally generated atlas (anti-aliased discs, lit
  spheres, soft shadows, glows) and raw geometry keep a frame to a handful of draw calls. It
  also holds the GLSL shaders.
* `src/render.rs`: a deferred-style 2D pipeline. The scene is drawn to a super-sampled render
  target and a low-res light map (ambient day/night cycle plus hearth, grills, windows and
  lanterns). They are composited with a grading shader: highlight roll-off, saturation and
  contrast, split toning, vignette and film grain. Then come the overlays and HUD.
* `web/hearthpile.js`: a tiny miniquad plugin for `localStorage` saves and vibration.

### Balance is tested by a bot
`cargo test --release bot_plays -- --nocapture` runs a greedy autoplayer through the whole
game headless and prints a pacing report (every level-up and unlock with timestamps). CI runs it
on every push. A full play-through to the Thaw currently takes the bot about 2 hours.

### Run locally
```sh
cargo run --release              # desktop window
./scripts/build_web.sh           # build web/ (wasm + JS loader)
python -m http.server -d web     # then open http://localhost:8000
```
Dev keys in-game: `B` autopilot, `F` fast-forward, `G` +20k coins and +1 hearth level,
`J` jump to the Thaw, `H` start a Bear Hunt. In the fort: `G` supplies, `F` fast-forward. `python scripts/make_icons.py` regenerates the app icons.

## Credits & licences
* Code: MIT (see `LICENSE`).
* Font: [Lilita One](https://fonts.google.com/specimen/Lilita+One) by Juan Montoreano, SIL Open Font License 1.1 (`assets/OFL.txt`).
* Art and audio: generated in code for this project.
