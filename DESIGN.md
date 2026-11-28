# Hearthpile — design doc

*Stack it. Burn it. Survive.*

An original mobile-first "idle arcade" game written in Rust (macroquad → WebAssembly),
inspired by the **style of ad** used to market Whiteout Survival, not by the game itself.
Nothing here (name, characters, art, map, UI) is taken from that game. All art is drawn
procedurally in code and all sound is synthesised at runtime.

---

## 1. Research: what the ads actually are

**The ads are not the game.** Whiteout Survival is a 4X alliance-war / city builder. Its
ads (more than 400k creatives, over 55% of them playable) show something far simpler: a
directly controlled survivor in the snow. App-store reviews keep complaining that the
mini-game in the ad "never appears in the actual game", and that players "thought you can
control the characters". The publisher later added real-time mini-games (e.g. *Snowbusters*,
a snowplough that clears snow and rescues survivors) partly to close that gap. In late
2026 the UK ASA upheld a complaint against ads for Century Games' sister title *Kingshot*,
for presenting "real-time, interactive tower-defence gameplay" that was absent from the game.

The ad gameplay belongs to a hybrid-casual genre that the industry calls **"Idle Arcade"**
(Segwise tagged 100% of WoS's top 2024 ads with the *Idle Arcade* mechanic).
Its building blocks, which we reproduce:

| Ad building block | What the player sees | Why it hooks |
|---|---|---|
| **Direct control** | One-thumb joystick, a little character walking in snow | Instant agency, zero tutorial |
| **Proximity auto-actions** | Walk near a tree or animal and it gets chopped or hit automatically | Feels powerful with no skill needed |
| **The stack** | Every log and every piece of meat flies onto a tower on your back, with a counter and a "MAX" label | The satisfying, *marketable* visual: a silly tower of meat |
| **Converter stations** | Drop raw meat on a grill, pick up cooked meat, serve it | Short delivery loops with clear cause and effect |
| **Characters in distress** | Queue of freezing, shivering people; they turn to ice if you are slow | Emotional stakes ("save them!") |
| **Coins on the floor** | Fed people pay; coins pile up and fly to you | Reward burst, number go up |
| **Floor unlock pads** | Square tiles with a cost; stand on one and coins drain into it | Constant, visible next goal ("progress bar" hook) |
| **Helpers** | Unlock lumberjacks, hunters and runners who do the loops for you | The "idle" half: the camp starts running itself |
| **The heater** | A central furnace that must be kept fuelled; its level gates everything | Survival pressure and long-term goal |
| **Big beast** | Giant bear boss, huge payout | Spectacle and climax |

Design rules taken from genre analyses (Supersonic, Homa, Udonis):
* **"No resource left behind"**: early resources (logs) stay useful forever (fuel and furnace XP).
* Each newly unlocked zone costs more and pays more.
* Stacking must be *excessive*. Capacity goes 12 → 25 → 60 → 150 → 400 → 1000 → 2500.

## 2. Core loop

```
 trees ──chop──► LOGS ───────────────► HEARTH (fuel + XP → levels → unlock zones)
 animals ─hunt─► RAW MEAT ─► GRILL ─► COOKED MEAT ─► COUNTER ─► freezing survivors
                                                                   │ pay
 unlock pads ◄──────────── stand on pad ◄──── COINS on floor ◄─────┘
   (bigger pack, boots, axe, grills, huts → helpers, tents, new zones)
```

* **Hearth**: burns fuel continuously. Logs give 1 fuel and 1 XP; coal gives 4 fuel and 4 XP.
  At zero fuel the camp gets cold and survivors in the queue start freezing; frozen people leave.
  Hearth XP raises the level (1–10). The level grows the warmth radius, raises the arrival rate,
  and gates zone unlocks.
* **Blizzards**: every few minutes a storm triples fuel burn for 30 s. A warning banner shows first.
* **Survivors** walk in from the edge of the map and queue at the counter. Each wants 1–4 cooked
  meat and pays coins per meat. If a tent has room, they become residents, and each resident
  drops coins at the counter on a timer (idle income).
* **Helpers** are visible little characters with their own small stacks:
  lumberjacks (trees → hearth), hunters (animals → grill), runners (grill → counter).
* **Zones**: Camp & Pine Grove → Wolf Woods → Coal Ridge → Bear Valley → Elk Flats → Frostjaw's Den
  (giant polar-bear boss, 300 meat). Reaching hearth level 10 triggers **The Thaw** celebration.
  Play continues afterwards.

## 3. Feel checklist

* Items fly in arcs from source to stack and from stack to station, one every few ms, with a pop sound.
* The stack leans like a spring when you move; tall stacks sway more. It keeps growing upward,
  up to four columns wide.
* Number pop-ups, screen shake on big hits, footprints in snow, falling snow, warm glow of the hearth.
* Frozen survivors turn blue and get ice blocks; thawed ones bounce happily.
* A vibration pulse (navigator.vibrate) on unlocks, on mobile.

## 4. Tech

* **Rust + macroquad 0.4**: a single small wasm file with no wasm-bindgen, so builds are fast
  (good for agentic iteration), and touch works on mobile browsers.
* `sim` (pure game logic, deterministic RNG) is kept separate from `render` and `art`,
  so `cargo test` can run a **bot that plays the whole game headless** to check balance and pacing.
* Save: a custom miniquad JS plugin writes to `localStorage` (a file on desktop).
* Audio: WAV buffers synthesised at start-up (chop, pop, coin, unlock, whoosh).
* Deploy: GitHub Actions builds `wasm32-unknown-unknown` --release and publishes `web/` to Pages.
