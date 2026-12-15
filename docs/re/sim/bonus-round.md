# Bonus round (Adventure x-6)

Status: mostly `traced` by `tank_1_6_bonus_round` (capture `tank1-6_bonus_01`, 2026-12-15: 1-6 from the board's first tick to the bonus screen; the round starts by itself at level tick 160, autoplay clicks the lowest shell, 33 shells collected, the chain reaches 3, round total 258). The replay compares every shell (spawn order, kind, position, fall speed, cel, floor, glide), the text pop-ups, `board.bonus` (`+0x2a4`, `+0x2a8`, `+0x2ac`, `+0x2b0`, `+0x3b0`, `+0x3b8`, `+0x3bc`, `+0x3f4`, `+0x3f8`) and the app stream tick by tick with no resync, and checks the tick the bonus screen opens. Not exercised, so still `static`: the MAX CHAIN branch (10 in a row), a click before the start, tanks 2/3's limits, the drawing. Built in the sim (`Board::bonus_round`, `Board::update_bonus_round`, `Coin::update_bonus`; unit tests `bonus_round_after_1_5_pays_its_shells`, `bonus_chain_multiplies_and_maxes_at_ten`) and drawn in the app (not frame-checked). Addresses are inner-PE VAs.

After a tank's 5th level, the profile sits on level 6 (`Profile::IsBonusRound`, level == 6 in Adventure). `App::StartLevel` (`0x0054cbf0`) builds a normal Board (ctor, 3 app draws; `InitLevel`; `SetupShop`), then, because `0x0054b2a0` (mode 0 and level 6, or `board+0x2a5`) is set, calls the bonus setup `0x00537e20` instead of `PopulateLevel`, then `0x0054b2d0` (music). The player collects falling shells for a fixed time; the sum becomes the shell reward shown on the bonus screen.

## Setup (`0x00537e20`)

`confirmed` for the values the capture shows on the board's first tick (`tank1-6_bonus_01`: limit 15, start mark 0, chain kind −1, count 0, total 0, end 0, wave kind 0, money 200; music track 0 order 13); the replay starts from that tick, so the setup itself and the ctor draws are `static`. No RNG (`static`). In order, it:
- clears the message timer;
- sets the start mark `+0x2a8` = level ticks `+0x444` (0 on a fresh board);
- sets wave kind `+0x2bc` = 0, so no aliens come;
- unpauses (`+0x94` = 0);
- sets bonus flag `+0x2a5` = 1 and started `+0x2a4` = 0;
- zeroes the food level, song, shelter and potion-armed globals and fields;
- zeroes the four countdowns `+0x450..+0x45c`;
- sets the time limit `+0x3bc` in seconds: a per-tank base (tank 1: 10, 2: 15, 3: 20, 4: 25, otherwise 10) plus clamp(level, 1, 6) − 1. On level 6 that is **15, 20, 25** s for tanks 1–3;
- zeroes the round total `+0x3f4` and the end counter `+0x3f8`;
- sets the chain kind `+0x2ac` = −1 and chain count `+0x2b0` = 0;
- sets both clock marks `+0x3b4`/`+0x3b8` to `now`, where `now` (`0x00537b60`) is 28 × `+0x444` ms.

No fish, pets or start bubbles are added. Money stays at InitLevel's 200 and the shop bar is still set up, but nothing in the round spends money.

`SetupShop`'s per-level tables cover levels 1–5 only. Level 6 takes the default branch, so there are no extra per-level draws.

**Music** (`0x0054b2d0`): stop all music, then play track 0, order `0xd` at once (bonus-round tune).

## Update (`Board::Update` bonus block, `0x00547a8e`)

`traced` (`tank_1_6_bonus_round`) for tank 1: the start at `+0x444` 160 with no click, elapsed, spawning while `limit − elapsed ≥ 0` (15 s → the last spawn), the end counter and the screen opening on the tick after `+0x3f8` reaches 101 (the test steps the capture's last two board ticks). The profile advance is `confirmed`: the main menu afterwards showed tank 2-1 and shells 804 + 258 = 1062. The start path from a level other than 6 is `static`. This runs at the top of `Board::Update`, before the countdown decrements and before `+0x444` is incremented, so the `+0x444` values below are the ones from before this tick's increment. When `+0x2a5` is set:

- **Not started:** once `+0x444 − +0x2a8 ≥ 160` (4.48 s), start (below).
- **Started:**
  1. Elapsed `+0x3b0` = (`now` − `+0x3b8`) / 1000, in whole seconds (truncated).
  2. While `+0x3bc − +0x3b0 ≥ 0` (time left, including the last second): on every tick with `+0x444 % 10 == 0`, spawn shells.
  3. Once time is up, the round waits for the coin list `+0xa8` to be empty. On each tick that it is empty, `old = +0x3f8; +0x3f8 += 1`. When `old > 100`, it advances the profile (`0x00501370`), records the level time (only if the level is ≤ 5, so never here), and opens the bonus screen (`0x0054bf60`). So the screen opens 102 empty-list ticks after the last shell is gone.

**Start** (`0x00537f40`): started = 1, both clock marks = `now`, elapsed = 0, start mark `+0x2a8` = `+0x444`. It also calls `0x0054b2d0` when the level is not 6. That only happens on the in-place conversion path (`screens/hatch-screen.md`), never in Adventure.

**What it skips:** the no-fish / game-over check and the block after it (`0x00548e05`–`0x0054910e`) are gated off by `+0x2a5`, so an empty tank does not end the game. The wave code isn't gated, but wave kind 0 keeps it idle. The rest of `Board::Update` (level ticks, lights, ambient bubbles, objects, coins) runs as usual.

## Shell spawn (`0x005460f0`)

`traced` (`tank_1_6_bonus_round`): n, positions, all five kinds and all ten speeds occur, in the draw order below (app stream compared every tick; the global stream's kinds and speeds match each shell). The `+0x454` countdown write is `static`. Uses both RNG streams:

1. `n = (app & 1) + 1` shells (1 or 2).
2. For each shell:
   - `y = app % 10 + 50`;
   - `x = app % 520 + 20`;
   - `k = global % 100`, which picks the kind: k ≥ 80 → 2 (gold), ≥ 50 → 4 (diamond), ≥ 30 → 6 (pearl/beetle sheet kind 6), ≥ 20 → 7 (treasure), else 1 (silver). This is a cumulative walk down the weights {20, 30, 20, 10} from 100;
   - `speed = (global % 10) / 10 × 3 + 1` (1.0 to 3.7 px/tick, in steps of 0.3);
   - add the coin `(x, y, kind)` with fall speed `+0x188 = speed`.
3. Countdown `+0x454` = 500. Nothing in the bonus block reads it.

Draw order per spawn: one app draw for n, then for each shell app, app, global, global.

## Shells (Coin in bonus mode)

`traced` (`tank_1_6_bonus_round`) for the cel `% 20`, the fall at the shell's own speed, the floor (missed shells vanish 5 ticks after landing), the glide (both the 5- and 15-step cases occur) and the value/bank into `+0x3f4`. On landing the floor counter `+0x19c` also goes to 1 (as in normal play) before `expire = 5`; the sim missed that until this capture. The Seymour branches (`/ 4`, 0.8) and the drawing are `static`. `0x004d5360` is true in bonus mode (mode 5, or `board+0x2a5`). In `Coin::Update` (`0x004f5050`) it changes:
- **Cel:** for kinds 1, 2, 4, 5, 6, 7 (and 8, 9, 11–14) it is `(anim / 2) % 20` (`/ 4` with Seymour, the global flag `[app+0x730]+0x16c`), not `% 10` as in normal play (`0x004f5136`). The coin draw (`0x004dd7a0`) in bonus mode uses `IMAGE_SHELLS` (global `0x5e8d7c`, 640×128, 20 columns × 4 rows) at the coin position + (20, 20): kinds 1/8 row 0, 2/9 row 1, 4/5/11/12 row 2, 6/13 row 3, cel `+0x174`. Kinds 7/14 draw the whole `IMAGE_MONEYBAG` (global `0x5e8d88`, 36×44) at + (18, 18).
- **Fall:** Seymour's 0.8 is checked first. Otherwise the coin falls by its own speed `+0x188` instead of 1.5.
- **Floor:** at y ≥ 370 the coin is clamped and `expire = 5` is set at once. So a missed shell vanishes 5 ticks after landing, unpaid.
- **Collected glide:** shells fly to the round total at (290, 315) (the total's draw point (260, 265) + (30, 50)), not to the bank. `flight` counts up from 1. The step count is 5 if (from − target)² ≤ 22500 (within 150 px), else 15. When `flight ≥ steps` the coin is removed and banked. Otherwise each axis is `((steps − f) × from + f × target) / steps` in integer arithmetic.
- **Value** (`0x004d53a0`): base × the coin's multiplier `+0x1c0`. Bases: 1 → 1, 2 → 2, 3 → 3, 4/5 → 5, 6 → 10, 7 → 20, 0xf → 10.
- **Bank** (`0x0053c1e0`): in bonus mode the value goes to the round total `+0x3f4`, not money.

## Clicks and the chain

`traced` (`tank_1_6_bonus_round`) for the coin click and chain steps 1–4 (kind change resets, count < 10: multiplier, the "+N" pop-up object). The capture's sample table never changes on a collect, which fits the chain sound bypassing the board's throttle. The count ≥ 10 branch (MAX CHAIN) and the board click before the start are `static` (not reached in the recording).

**Board click** (`0x00543920`) with `+0x2a5`: a click in the tank (y ≥ 0) before the start starts the round at once. After the start it does nothing. Food is never dropped.

**Coin click** (`0x004e51f0`): the coin is marked collected. In bonus mode, `0x00545e20` (the chain) runs next. For kinds 1, 2, 4, 6, 7 it returns true, which skips the normal collect sound. For other kinds it returns false, and the normal sound plays; those kinds don't spawn in a bonus round.

The chain:
1. If the kind differs from the chain kind `+0x2ac`: chain kind = kind, chain count = 0.
2. Chain count += 1.
3. Per-kind base, text colour and sound:

   | kind | base | sound |
   |---|---|---|
   | 1 | 1 | `SOUND_POINTS` |
   | 2 | 2 | `SOUND_POINTS` |
   | 4 | 5 | `SOUND_DIAMOND` |
   | 6 | 10 | `SOUND_PEARL` |
   | 7 | 20 | `SOUND_BONUSCOLLECT` |

4. **Count < 10:**
   - the coin's multiplier = count;
   - a floating text "+N" (N = base × count) appears at the coin, coloured by kind;
   - the sound plays at volume 1.0, pitched up by count − 1, straight through the sound manager. It has no board throttle and no RNG.
5. **Count ≥ 10:**
   - multiplier 25;
   - text "+N (MAX CHAIN!!)" with N = base × 25;
   - 5 particles (no RNG found);
   - chain count = 1 and chain kind = −1, so the next shell of any kind starts a fresh chain at 1;
   - no sound.

So ten same-kind shells in a row pay base × (1 + 2 + … + 9 + 25).

## Reward

`confirmed`: after `tank1-6_bonus_01` the profile went from 804 to 1062 shells (+258, the round total). The overlay ctor's order is `static`. The bonus screen overlay ctor (`0x0051c8e0`), Adventure mode, tank ≠ 5: the "Bonus Reward" is the board's round total `+0x3f4`. It is added to the profile's shells (`0x00501200`, clamped to 0..9,999,999) when the overlay is built, after the profile has advanced past level 6.

## Drawing (`0x0053eaf0`)

`static` (not frame-checked). Every frame:
- **Before the start:**
  - "BONUS ROUND" (FONT_JUNGLEFEVER17OUTLINE, yellow, y 235; slides in over the first 8 ticks);
  - "Collect as many shells as you can!" (y 260);
  - a row of the 5 shell icons with their values 1, 2, 5, 10, 20 (y 280, 60 px apart);
  - a 3-2-1 countdown while fewer than 148 ticks have passed (36 ticks per digit).
- **After the start:** the round total "%d" at (260, 265). It is skipped while the end counter `+0x3f8` is < 60 and (`+0x3f8` / 10) is odd (`0x0053ec80`), so it stays steady while shells fall and blinks every 10 ticks during the wait after the last shell, then stays on.
- **Always:** "Time Remaining: %d:%02d" (FONT_CONTINUUMBOLD12) at (465, 470).

The level label reads "Bonus Round".

## Implementation notes

- `Board::bonus_round` builds the board: ctor draws, InitLevel values, setup above. `Board::update` runs the bonus block first, using `level_ticks` from before its increment, and skips the game-over check while `bonus`.
- The chain's text pop-up is modelled as a text coin (the same kind-16 object Presto's "Recharging..." uses). The particles and the per-chain pitch are presentation and not modelled.
- `Game` opens the bonus screen when `Board::bonus_done` is set: profile advance, shells += round total, save.
