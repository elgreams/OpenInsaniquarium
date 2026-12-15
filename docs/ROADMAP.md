# Roadmap

Guiding principle: **get one tank provably 1:1 end-to-end before going wide.** The hard, risky parts (timing, RNG, update order, trace capture) are proven on a small slice; everything after that is mostly content.

Two tracks run in parallel throughout: **RE** (specs in `docs/re/`) stays roughly one milestone ahead of **implementation**.

Each milestone has an exit criterion. Don't start the next one until it's met.

---

## M0 — Foundations & recon

Answer the questions that shape everything else.

- [x] Commit CLAUDE.md, .gitignore; scaffold the Cargo workspace (empty crates, CI with fmt/clippy/test).
- [x] Ghidra: import `Insaniquarium.exe`, apply RTTI class names, recover vtables for `GameObject` and its subclasses. *(The exe is a DRM stub; the inner PE was extracted, see `framework/drm-wrapper.md`.)*
- [x] **Timing:** find the main loop / `SexyAppBase::UpdateApp`; confirm tick rate and how many updates run per frame. → `docs/re/framework/timing.md` *(28 ms, confirmed live)*
- [x] **RNG:** identify the algorithm (MSVC `rand()` vs. `MTRand`), seeding, number of streams, where the state lives. → `docs/re/framework/rng.md`
- [x] **Demo recording:** `-record` works and the format is parsed (`harness::demo`). Original `-play` is broken in this build (`framework/demo-recording.md`); capture uses CE polling instead.
- [x] **Object model:** map `Board` and its object lists (fish, coins, food, aliens, pets, shots); find `Board::Update` and record the update order. → `docs/re/sim/board.md`
- [x] Survey of the asset formats in `resources.xml`, the fonts in `data/*.txt`, `fishsongs/*.txt`, the save/profile files, and `.mo3`. → `docs/re/assets/`

**Exit:** we know the tick rate and the RNG algorithm, and we've chosen a trace capture strategy (CE polling, demo files, or both).

## M1 — Asset pipeline & viewer

Load the user's install and show things on screen. Mostly framework, no gameplay.

- [x] `sexy-core`: game-data path resolution (`--data` / env), install validation, case-insensitive lookup. *(Config file deferred until we have config.)*
- [x] `resources.xml` parser: groups, `SetDefaults`, ids, and load-time attributes.
- [x] Image loading with alpha-mask compositing (`foo.gif` + `_foo.gif`), sprite-sheet cel layout (rows/cols). Cel animation (`AnimInfo`).
- [x] ImageFont descriptor parser + text rendering (kerning, line spacing, outline variants). *(Single-layer layout; multi-layer draw order TODO when needed.)*
- [x] Audio: `.ogg`, `.au`, `.mo3` (libopenmpt loaded at runtime; optional).
- [x] Asset browser (`cargo run --bin asset-browser -- --data <install>`; `--shot ID out.png` for headless screenshots).

**Exit:** every resource in `resources.xml` loads and displays correctly in the browser, matching the original by eye.

## M2 — Differential harness

Build the proof machinery before the gameplay it will prove.

- [x] Versioned trace format (initial state, input events, per-tick snapshots). *(`crates/harness/README.md`; inputs are inferred from captured state.)*
- [x] Capture tool: CE-driven field polling per tick (`tools/ce_capture.lua`, raw object bytes + RNG state).
- [x] Replay runner and field-by-field diff that reports the first divergent tick and field.
- [x] RNG unit tests: our RNG reproduces sequences captured from the original.

**Exit:** a capture of the original's RNG/state can be replayed and diffed by our sim, even if all that's in the sim so far is the RNG and the clock.

## M3 — Vertical slice: Tank 1-1

The smallest real game, provably 1:1.

- [x] Sim: `Board`, guppy (hunger, growth stages, coin drops, death), food (drop, sink), coins (types, fall, collect), money, shop (guppy, egg pieces), mercy guppy. *(Food-quality/quantity upgrades and DeadFish visuals deferred: not on 1-1.)*
- [x] Sim: the first alien (Sylvester): spawn timing, targeting, health, click damage. *(Tank 1-2, with Stinky and the food-quality upgrade. `full_tank_1_2_replays`: `tank1-2_full_02`, level start to the third egg piece, ~6200 ticks, two waves, bit-exact apart from the documented effect-shot deviation.)*
- [x] App: tank render, click-to-feed/collect, shop bar, money counter, help arrows, sounds, music, win condition (egg pieces). *(`cargo run --bin openinsaniquarium`. Hatch screen is M4.)*
- [x] Trace-based tests for all of the above. *(`crates/harness/tests/tank1_1.rs`: 6 captures, ~16k ticks, incl. a full level.)*

**Exit:** a recorded play of Tank 1-1 on the original replays in our sim with zero divergence for its full length. ✅ *`tank1-1_full_01`: 5222 ticks from level start (after the mercy guppy) to the third egg piece, 48 inferred inputs, bit-exact (app RNG, all guppy/food/coin fields, money, shop). Played by `tools/autoplay_tank11.py`.*

## M4 — Adventure mode complete

Mostly content now; the hard problems are solved.

Status 2026-12-15. The app (`openinsaniquarium`) plays Adventure from the title screen through 1-1 … 5-1 and the ending, with saved progress. Replays: `crates/harness/tests/tank1_1.rs` (every level except 4-3, all pets, the boss) and `tank4_1.rs`; drawing: `crates/insaniquarium-app/tests/frames.rs` (38 frame sets) and `screens.rs`. Per-claim confidence is in each spec; `docs/re/INDEX.md` sums it up. "Traced" below means a named test compares it with a recording of the original; "static" means read from the code only, not observed.

**Fish**
- [x] Guppy, food, coins (`objects/fish-guppy.md`, `food.md`, `coin.md`): traced. A guppy eating level-2 food is static.
- [x] Carnivore (`carnivore.md`): traced, eating included (`tank_1_3_carnivore_eats`).
- [x] Starcatcher (`starcatcher.md`): traced (`tank_2_2_starcatcher`, `tank_2_3_nopets`). Virtual Tank and the 2-2 death messages static.
- [x] Guppycruncher and Larva (`guppycruncher.md`, `larva.md`): update, chase, bite, eat, death, Larva drop and click traced (`tank_3_larva_click`, `tank_3_shrapnel_grubbers`, `tank_3_angie_revivals`, `tank_3_grubber_missiles`).
- [x] Beetlemuncher (`beetlemuncher.md`): chase, find-prey, bite, eat, coin, starvation traced with no RNG resync (`tank_3_gekko_larva`).
- [x] Ultravore (`ultravore.md`): spawn, bite boxes, prey chase, pets on it traced (`tank_4_2_ultravore`, `tank_4_pets`, `tank_4_shrapnel_breeder`, `tank_4_walter_ultra`, `tank_4_gumbo_lure`). Some sections static; eat, turn and fade drawing static.
- [ ] Breeder (`breeder.md`): purchase, swim, eat, stage advance traced (`tank4_1_clean_header`, `tank_4_pairs`). Its first guppy spawn (`0x004f4030` → `0x00546ef0`, tick 15129 of `tank4-1_full_02`) is traced by `tank4_1_guppy_spawn` (`fish` and `sounds` compared up to that tick). `tank4_1_clean_header` compares `fish`, `sounds` and `breeders` for the whole run (five spawns), with no breeder or fish mask. `tank4_1_matches_original` replays `tank4-1_full_01` with no app-stream resync and no masks.

**Aliens, missiles, boss**
- [x] Kinds 1–3 (`alien-sylvester.md`), Gus (kind 4), Destructor (kind 5) and its missiles, kinds 6 and 7: traced (tank 1–3 replays, `gus_*`, `destructor_missiles`, `tank_3_3`, `tank_3_4`, `kind7_panic_dive`). Stanley's shoot-down traced.
- [x] Missile targets: guppies, Breeders (`tank_4_pairs`), Guppycrunchers (`tank_3_grubber_missiles`). **Static:** Ultravore, Starcatcher and Beetlemuncher targets, and the redirected kind-1 hit on them.
- [x] Bilaterus (kind 8, `alien-kind8.md`): spawn, chase, follow, flips, clicks, deaths, debris and wave restart traced (`tank_4_bilaterus`, `tank_4_gumbo_lure`). **Static:** wander, pet and Stanley damage on it, the warp stretch at counters 1–6.
- [x] Pair waves 10 and 11 (`alien-pairs.md`): traced on 4-4 (`tank_4_pairs`); the 4-3 re-roll traced (`tank_4_3`). **Static:** pair 12 (Challenge only) and the 4-5 re-roll.
- [x] Cyrax, the 5-1 boss (`boss.md`): setup, summons 4–9, minis, pets eaten, missiles on pets, death, egg, loss, completion traced (`tank_5_1_boss`, `tank_5_1_boss_loss`, `tank_5_1_completion`); boss, minis, health bar and hit flash frame-checked. **Static:** step 5 (`+0x59` path), the draw order, the Presto unlock and the +5000 shells themselves (only their result is seen).
- Still not observed: a kind-4 wave on 2-5; the re-roll's 4↔5 swap and its pair branch.

**Pets**
- [x] All 24 pets built and traced (`zoo_*`, the per-pet tests; tank-3/4 interactions in `tank_3_*` and `tank_4_pets`, `tank_4_gumbo_lure`, `tank_4_shrapnel_breeder`, `tank_4_walter_ultra`). **Static:** Shrapnel's bombs on Beetlemunchers and Starcatchers; the drawing of Presto, Brinkley, Stanley and Walter. **Not in the sim:** Angie reviving Beetlemunchers and Starcatchers.
- [x] Unlock flow: hatch screen and pet award (`hatch-screen.md`, traced after 1-1 and 4-5 and on 5-1), pet screen (traced), bonus screen selling pets 20–23 (`bonus_screen`, layout and overlay static).

**Store and levels**
- [x] Tanks 1–3: every level replayed (1-1 … 3-5). Shop traced on 1-1/1-2, 2-1 and the 2-3 slots; other layouts static (`sim/shop-bar.md`).
- [ ] Tank 4 and 5-1: every level replayed. 4-1 (`tank4_1.rs`) and 4-3 (`tank_4_3`, recorded 2026-12-15: Gus → pair 10 → Gus) run with no app-stream resync; the 4-2, 4-4 and 4-5 replays still use it. Level-to-level transitions: 1-1 → 1-2 → 1-3 confirmed, 5-1 → 5-2 traced, the rest static (`hatch-screen.md`).
- [ ] **Bonus rounds** (level 6 of tanks 1–3, `sim/bonus-round.md`): built in the sim and app from Ghidra (2026-12-15); 1-6 traced by `tank_1_6_bonus_round` (`tank1-6_bonus_01`: spawns, shells, chain, round total, end timing, reward). **Open:** the MAX CHAIN branch and a pre-start click (not reached in the recording), tanks 2/3 limits, frame-check the overlay (pop-up colours are a guess), and the chain sound's pitch rise.

**Screens**
- [x] Title/loading (`title-screen.md`): built; logic static, layout confirmed by screenshot.
- [x] Main menu (`game-selector.md`): Adventure, Help and Quit work; the other buttons are drawn and inactive. **Open:** no trophy, no mermaid blink/tail, no hint cross-fade, no tank line under the Adventure label; not frame-checked.
- [x] Instructions and Help pages 1–8 (`help-screen.md`): matched to the original (`help_pages_match_original`). **Open:** the wave line `0x500d40`, the BubbleMgr.
- [x] Hatch and pet screens: traced and frame-checked. 4-5 boss reveal (settled) frame-checked; the boss rising out of the egg is static.
- [x] Bonus screen: traced (`bonus_screen`); layout and overlay static.
- [x] Ending (`story-screens.md`): layout traced (`ending_matches_original`); cast and credits static. Presto's 5000-shell line after 5-1: layout is a guess.
- [ ] Story pages: built but unreachable (the original opens them from Challenge, M5).
- [x] In-tank dialogs: Options with Leave Game?, Game Paused, GAME OVER, the all-pets-died loss (`options-dialog.md`, `framework/dialog.md`). **Open:** the Options sliders and checkboxes are inactive (no settings stored).

**Profiles and saves** (`assets/save-format.md`)
- [x] Our own text save format, plus an importer for the original's `userdata/*.dat`. The app saves at the original's save points (confirmed by watching the files).
- [x] NEW USER, WHO ARE YOU? and the welcome bubble frame-checked (`profile_dialogs_match_original`).
- [ ] Rename (RENAME USER) and Delete ("Are You Sure?"): built from Ghidra, static, not recorded.
- [ ] The WHO ARE YOU? list doesn't scroll (8 rows at most); the edit box's caret doesn't blink.
- [ ] Board saves (`adv1.dat`, Continue Game?) aren't written or read.

**Exit:** Adventure is playable start to finish; trace tests cover every fish, alien, and pet. *Not met yet:* bonus rounds are built but not traced, and the app-stream resync on the 4-2, 4-4 and 4-5 replays, are the gaps.

## M5 — Other modes

- [ ] Time Trial, Challenge, high scores.
- [ ] Virtual Tank: shells, fish/decoration store, sim-tank behavior (`SimFishScreen`, `SimSetupScreen`), fish songs (`fishsongs/*.txt` player).
- [ ] Hidden extras and secret codes.

**Exit:** feature parity with the original's main menu.

## M6 — Screensaver

- [ ] `--screensaver` mode: Virtual Tank fullscreen, exit on input, multi-monitor behavior per the original.
- [ ] Settings parity with `ScreenSaverDialog`.
- [ ] Windows `.scr` launcher (`/s`, `/c`, `/p`); `/p` preview pane is a stretch goal.
- [ ] Linux: xscreensaver / generic idle-hook integration.

**Exit:** installs and runs as a screensaver on Windows and Linux.

## M7 — Modding platform

Turn the faithful engine into a foundation for other games. Modding works in layers. Forking the engine works from day one (MIT/Apache, clean code); data packs come next. Scripting is optional.

- [ ] **Forking:** keep game rules (`insaniquarium-sim`) separate from engine plumbing (`sexy-core`, app) so a fork can swap rules without touching the rest. Document how to build your own game on the engine.
- [ ] **Data packs (main mod path):** move hardcoded fish/alien/pet/level/shop definitions into data files (TOML/RON). The original becomes the "base" content pack. Content folder with an OpenMW-style load order, so mods override files and stack. User-asset overrides (sprites, sounds).
- [ ] **Scripting (optional, decide later):** only if data packs plus forking leave a real gap (stackable new *behaviours*). Lua is the likely choice if we do it; Rhai is the alternative. Sandboxed, with a stable API.
- [ ] Remove limits as opt-in options: resolution and widescreen, tank size, object caps.
- [ ] Example mod + modding docs.

**Exit:** a non-trivial new fish and level ship as a mod without touching engine code, and the base game still passes all trace tests.

## M8 — Release

- [ ] Packaging for Windows, Linux, and macOS; first-run setup that points the engine at a user install. *(Status 2026-10-29: data folder from `--data` / `INSANIQUARIUM_DATA` / config file `<config>/openinsaniquarium/data-path.txt` / usual Steam paths (remembered); a message (box on Windows) when not found. Release pipeline: `.github/workflows/release.yml`; v0.1.0 (Linux and Windows, x86-64) released 2026-10-29, see `CHANGELOG.md`. macOS not yet.)*
- [x] Decide the license: MIT OR Apache-2.0, like Bevy.
- [ ] User docs, contributor docs, a public spec index.

---

## Open questions

Settled:
- Tick rate and RNG algorithm: 28 ms ticks (~35.7 Hz) with a 200 ms catch-up cap (`framework/timing.md`, confirmed); MT19937 with an app stream, a global stream and a store stream (`framework/rng.md`, traced).
- Demo recording: `-record` works and is parsed, but the original's `-play` is broken in this build (`framework/demo-recording.md`). Capture is CE polling (`tools/ce_capture.lua`, `tools/record.sh`, `dynamic-analysis.md`).
- Save files: import-only. We write our own text format and import the original's `userdata/*.dat` on first start (`assets/save-format.md`).

Open:
- Does the screensaver build's sim differ from `Insaniquarium.exe`? `WinFish_Scr.exe` has the same section layout and `.text` size but ~179 KB of different bytes (`framework/drm-wrapper.md`); not analysed yet (M6).
- Scripting for mods: maybe never needed (see M7). Lua if so.
