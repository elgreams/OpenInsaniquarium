# Breeder (`Sexy::Breeder`, type `0x0a`)

Class `Sexy::Breeder`, board list `+0xc0`, object size `0x1e0`. It is **not a `Fish`**: it derives from `GameObject` directly (like `Sexy::Penta` and `Sexy::Grubber`, `board.md#class-hierarchy`) and has its own Update and Draw.

In short: the Breeder is a tank-4 bought fish ($200, slot 1) that **eats food** (like a guppy) and **produces baby guppies** periodically (like Prego). It replaces the guppy buy for the tank 4 economy: buy food → feed breeder → breeder spawns guppies → guppies grow → carnivore eats small guppy → ultravore eats carnivore.

**Slot numbering** is 0-based (Ghidra's `vfunctionN` = slot `N − 1`).

**Offsets** are raw `this`-relative, following the same convention as `guppycruncher.md`.

RNG: `r` = app stream `MTRand::NextNoAssert` @ `0x0040aeb0`; `grand` = global `Sexy::Rand` @ `0x0040f9e0`.

`static` throughout except where noted. Recorded in `tank4-1_full_01` (2026-11-17): breeder spawned 4 guppies, eaten by Balrog. Replay test: `tank4_1_matches_original` (no app-stream resync, nothing masked, since 2026-12-15; `tank4-rng-trace.md`).

**Capture-confirmed fields** (from raw hex at known offsets in `tank4-1_full_01`):
- `+0x1a0` (stage): 0 → 1 at tick 2299 on a stage advance. `confirmed`.
- `+0x1a4` (growth): preset 2 at level start; +2 per level-1 eat; resets to 0 on stage advance. `confirmed`.
- `+0x1a8` (growth_needed): 5 (initial ctor draw); redrawn to 8 on stage advance. `confirmed`.
- `+0x1ac` (pulse_timer): 0 → 9 on stage advance, decrements 1/tick. `confirmed`.
- `+0x1b0` (mode): 2 throughout the observed range. `confirmed`.
- `+0x1b4` (mode_timer): increments 1/tick; the original's reroll_timer (at `+0x1b8`) fires at > 20, same cycle as guppies. `confirmed`.
- `+0x1b8` (reroll_timer): 21-tick cycle, `confirmed`.
- `+0x9c` (hunger): decrements 1/tick (no aliens); +700 on level-1 eat (cap 1000). `confirmed`.

**Replay divergence at tick 2299:** the sim produces `growth_needed=7` (expected 8). Root cause: the breeder ctor has **6** app-RNG draws (5 in `Breeder::Init` + 1 in the 5-param ctor body), not the 5 assumed by Grubber analogy. The earlier claim of 10 ctor draws (`tank4-rng-trace.md`) was derived by subtraction assuming 3 bubbles (`r & 3 = 0`); the actual bubble count is 5 (`r & 3 = 2`, giving 11 bubble draws), and 43 − 11 − 5 − 9 − 9 − 2 − 1 = 6. Fix: implement the correct 6 ctor draws. Full accounting in `sim/tank4-rng-trace.md`.

## Slot overrides

The vtable is at `0x00597814` (slot offset `+N` at `0x597814 + N`). Known function addresses:

| Function | Address | Source |
|---|---|---|
| Update | `0x004f4180` | vtable (Ghidra) |
| Mouse-down (slot `+0xd8`) | `0x004e4870` | vtable (Ghidra) |
| Eat handler (slot `+0x134`) | `0x004e4600` | vtable (Ghidra) |
| Sync/serialise (`vfunction81`) | `0x004dce10` | Ghidra (see [Wall deceleration](#wall-deceleration-in-breederupdate--0x004f4180-0x4f4f60-0x4f4fd1)) |
| Food chase / steering | `0x004f0880` | called from Update |
| Find food | `0x004ee6b0` | called from the chase |
| Eat check | `0x004ee850` | called from the chase |
| Guppy spawn | `0x004f4030` | called from Update |
| Die (with corpse) | `0x004dd5d0` | decomp `004dd5d0.c` |
| Remove | `0x004dd530` | called from Die |
| Re-creation (Angie) | `0x00547270` | `pet-angie.md` |
| BuyBreeder | `0x005470a0` | `shop-bar.md` |
| Level-start spawn | `0x005471e0` | `level-start.md` |
| Hunger update | `0x004f1340` | `alien-kind4.md` |
| Draw (slot 26) | `0x004e4490` | vtable (Ghidra), see [Drawing](#drawing) |
| Body draw | `0x004dd280` | called from Draw |
| Animation | `0x004dd000` | called from Update before the integrate |

The rest of the slot table (destructor, census, icon) is not yet mapped.

`static` (addresses read from the vtable in Ghidra; Update, eat and mouse-down are exercised by `tank4_1_clean_header`).

## Fields

Inferred from the Grubber's field layout (both are direct `GameObject` subclasses with similar structure) and the Die function at `0x004dd5d0`. The Breeder is `0x30` bytes larger than the Grubber (`0x1e0` vs `0x1b0`), with extra fields in the `+0x1b0`..`+0x1dc` range.

| Offset | Type | Meaning | Evidence |
|---|---|---|---|
| `+0x30`, `+0x34` | int | widget x / y | shared with all GameObjects |
| `+0x38`, `+0x3c` | int | width, height | 80, 80 (from Shrapnel bomb box and missile hit box) |
| `+0x88` | ptr | board pointer | `GameObject` field |
| `+0x8c` | int | type | **`0x0a`** (10) (`board.md`) |
| `+0x94` | ptr | shadow | read by Die (`004dd5d0.c`) |
| `+0x9c` | int | **hunger** | Zorf checks `+0x9c < 300` on Breeders (`pet-zorf.md`) |
| `+0xa0` | int | colour fade | by analogy with Grubber |
| `+0xa4` | int | hunger-warning threshold | by analogy with Grubber (300) |
| `+0xac` | int | Virtual Tank state | by analogy with Grubber |
| `+0x168` | double | **vx** (facing direction) | Die decomp reads sign; ctor Draw #1 sets via `r & 1` |
| `+0x170` | double | **vy** | read by Die; set by Rhubarb fling (`pet-rhubarb.md`) |
| `+0x180` | double | **divisor** {2.0, 1.8, 1.6} | Die decomp reads; ctor Draw #2 sets via `r % 3` |
| `+0x1a0` | int | **stage / sub-kind** | dead fish kind = `+0x1a0 + 10`; Angie revival passes `kind − 10` as stage |
| `+0x1a4` | int | **growth counter** | set to 2 at level start (`level-start.md`) |
| `+0x1a8` | int | **growth_needed** | ctor Draw #4: `(r & 1) + 4` (4–5); on the advance to stage 1 redrawn `r % 5 + 5` (5–9); kept on the advance to stage 2 (see [Eating and growth](#eating-and-growth)). `traced` (`tank4_1_clean_header`) |
| `+0x1ac` | int | **pulse_timer** | set to 10 on stage advance (Ghidra), decrements 1/tick; the capture shows 9 after the same tick's decrement, which is what the sim stores. `confirmed` |
| `+0x1b0` | int | **swim mode** | ctor Draw #5: `r % 10` (0–9); rerolled every 21 ticks. `confirmed` |
| `+0x1b4` | int | **mode_timer** | increments 1/tick. `confirmed`. `Breeder::Init` sets it to 40 (`0x4dcd7e`), so a new Breeder's patrol mode steps on its first update: `traced` (`tank_4_3`, a Breeder bought at replay tick 2188) |
| `+0x1b8` | int | **reroll_timer** | 21-tick cycle. `confirmed` |
| `+0x1d0` | int | **spawn counter** | guppy spawn counter (`0x004f4030`); set to 900 on the advance to stage 1 (`0x4e4787`), before that tick's increment (so 901 at the end of the tick). `traced` (`tank4_1_clean_header`, `tank4_1_guppy_spawn`) |
| `+0x1d4` | int | **spawn interval** | ctor Draw #6: `r % 400 + 1000` (1000–1399); redrawn `r % 200 + 500` (500–699) on the advance to stage 2. `traced` (`tank4_1_clean_header`: five spawns in tank4-1_full_02, at board clocks 1021, 2079, 3137, 4195, 4844) |
| `+0x1d8` | int | **vy-damp timer** | Rhubarb sets this to 50 (`pet-rhubarb.md`) |

Fields `+0x1bc`..`+0x1d0` are unidentified; they may include spawn interval and other breeding-related state.

`confirmed` (offsets `+0x9c`, `+0x1a0`–`+0x1b8` verified from capture `tank4-1_full_01`; `+0x168`, `+0x180` from Die decomp and ctor PE analysis; `+0x1d4` from ctor PE analysis, `static`).

## Construction (`Sexy::Breeder::Breeder` via `0x00547270`)

The re-creation function at `0x00547270` (Angie revival, `pet-angie.md`) shows:

1. Allocate `0x1e0` bytes.
2. `Sexy::Breeder::Breeder(this, x, y, stage, facing)` — the 4-argument ctor `0x004ee5c0` (called at `0x005472c2`; an earlier reading named the 5-param `0x004ee530`, which is the shop's).
3. `AddGameObject(obj, 1)` → appended to `+0xc0`.
4. Shadow `0x00544800`: type `0x0a` → shadow kind **0** (`board.md#shadows`). `Shadow::Shadow` draws **once** (`shadow y = 410 + r % 5`).
5. `RebuildZOrder`.

The constructor chain consumes **6 app-RNG draws**: 5 in `Breeder::Init` (`0x004dcbf0`) and 1 in the 5-param ctor body (`0x004ee530`). The earlier estimate of 10 draws (`tank4-rng-trace.md`) was derived by subtraction assuming 3 bubbles at level start; the actual bubble count is 5 (`r & 3 = 2`, giving 11 bubble draws), and 43 − 11 − 5 − 9 − 9 − 2 − 1 = 6.

`confirmed` (re-creation function from decomp `00547270.c`; shadow type from `board.md`; draw count from PE analysis, verified against capture).

### Constructor RNG draws

`Breeder::Init` @ `0x004dcbf0` — 5 app-RNG calls:

| Draw # | Address | Formula | Range | Field | Offset |
|---|---|---|---|---|---|
| Draw #1 | `004dcc65` | `r & 1` | 0 or 1 | facing / vx direction | `+0x168` |
| Draw #2 | `004dccc6` | `r % 3` | 0–2 | divisor → {2.0, 1.8, 1.6} | `+0x180` |
| Draw #3 | `004dcd05` | `r % 200 + 400` | 400–599 | hunger | `+0x9c` |
| Draw #4 | `004dcd52` | `(r & 1) + 4` | 4 or 5 | growth_needed (mLevel ≠ 5 only) | `+0x1a8` |
| Draw #5 | `004dcd6f` | `r % 10` | 0–9 | swim mode | `+0x1b0` |

When `board->mLevel == 5` (tank 5), Draw #4 uses `grand % 5 + 4` (global `Sexy::Rand` at `004dcd34`) instead of the app stream, producing range 4–8.

`Breeder::Breeder` (5-param) @ `0x004ee530` — 1 app-RNG call:

| Draw # | Address | Formula | Range | Field | Offset |
|---|---|---|---|---|---|
| Draw #6 | `004ee590` | `r % 400 + 1000` | 1000–1399 | spawn timer | `+0x1d4` |

Call chain: `Breeder::Breeder` → `GameObject::GameObject` (0 draws) → `Breeder::Init` (5 draws) → 1 draw = **6 total**.

Verification against `tank4-1_full_01` capture: Draw #4 at MTI 49 yields `Next() = 1682580351`, `(r & 1) + 4 = 5`, matching the observed initial `growth_needed = 5`. `confirmed`.

`confirmed` (draw count reconciled with `tank4-1_full_01`: 43 PopulateLevel draws = 11 bubbles + 5 Stinky + 9 Itchy + 9 Zorf + 2 position + 6 ctor + 1 shadow; addresses and formulas from PE analysis of `Breeder::Init` and `Breeder::Breeder`; re-creation function from decomp `00547270.c`; shadow type from `board.md`).

## Spawn

### Shop purchase (`Board::BuyBreeder` @ `0x005470a0`)

Called from shop slot 1 (`shop-bar.md#per-slot-behaviour`). App draws, in order:

1. `x = r % 520 + 20`.
2. `r % 265 + 105`, a y that is drawn but never used (the y is set below).
3. `Breeder::Breeder`: the 6 constructor draws (above).
4. `vy (+0x170) = r % 5 + 18` (it drops in from the top).
5. Damp timer `+0x1d8 = r % 10 + 45`.
6. `y (+0x160) = 30.0`, widget `(x, 30)`, `AddGameObject` (appended to `+0xc0`), then the shadow (`0x00544800`, 1 draw `r % 5 + 410`).

The shop slot then plays `SOUND_GROW` (gap 3) and the splash (`PlaySplash`, 1 draw `r % 3`). That is **12 app draws** for a purchase.

There is no separate splash timer on the Breeder. The drop-in is the damp timer: `vy` decays by ×0.9 per tick while it runs, and the breeder emits bubbles while sinking (see [Per-tick update](#per-tick-update)).

`traced` (`tank_4_pairs`: four breeders bought in tank4-4_pairs_01; the draws were read in Ghidra at `0x5470a0` and match the capture's app stream).

### Level start (`0x005471e0`)

Tank 4 starts with one breeder via `0x005471e0` at a random position (**2 draws**, `level-start.md`), then sets `+0x1a4 = 2` (growth counter preset: 2 steps toward the next stage, like starting guppies).

`static` (from `level-start.md`; the 2 draws are for position, same pattern as AddPet).

## Per-tick update

The Update function address is not identified, but cross-references reveal the structure:

1. **Hunger update** (`0x004f1340`, called from `Breeder::Update`, `alien-kind4.md`): when the first alien is kind 4 (Gus), Breeders stop chasing food (at `0x004f13e5`), same as guppies. This confirms the Breeder has food-chasing behaviour.
2. **Colour fade**: by analogy with Grubber/Starcatcher.
3. **Hunger countdown**: with no aliens present, hunger decrements (same `0x004d6ef0` shared routine).
4. **Starving check** (`0x004d69d0`): if hunger ≤ 0, die.
5. **Food chase**: when hungry (hunger below threshold), chase the nearest food pellet.
6. **Swim modes**: expected 10-mode table (same as Grubber/Starcatcher).
7. **Timers** (`0x4f4c5d`): `+0x1b4 += 1`, `+0x1b8 += 1`; when `+0x1b8 > 20` it resets and draws `r % 10`; on 0 (or with mode −1) the mode is redrawn `r % 9 + 1`. This swim reroll is inside the Breeder's own Update, so it runs in the Breeder list's z-order slot, not after the aliens.
8. **Guppy spawning**: on a timer (see below).
9. **Damp step** (`0x4f4d0e`): while `+0x1d8 > 0`, `vy *= 0.9` and `+0x1d8 −= 1`.
10. **Clamps, sinking bubbles, wall deceleration, animation, integrate** (see [Wall deceleration](#wall-deceleration-in-breederupdate--0x004f4180-0x4f4f60-0x4f4fd1)).

**Sinking bubbles** (`0x4f4e49`): if the damp timer `+0x1d8 > 0` and `vy > 0`, the breeder is sinking in after a purchase. If the timer is above 30, draw `r % n` with `n = 1` above 40 and `n = 2` otherwise; on 0, two more draws `r % 30` place a bubble at `(wx + 40 − r₁, wy + 40 − r₂)` (`0x00538ac0`). While sinking, the y ≥ 95 ceiling clamp is skipped.

`traced` (`tank_4_pairs`) for the reroll's position in the tick and for the sinking bubbles: the reroll ran as a separate pass after the aliens before, and the replay diverged at tick 6162 of tank4-4_pairs_01, where an alien re-roll consumed a breeder draw.

The Breeder eats food pellets, not fish. Zorf checks the breeder list for hungry breeders (`pet-zorf.md`: `board+0xc0`, hunger `+0x9c < 300`), confirming hunger mechanics. Nostradamus's spec notes "Breeders eat food too" (`pet-nostradamus.md`).

`static` (hunger update address from `alien-kind4.md`; food chasing confirmed by multiple cross-references; update structure is `guess` by analogy with Grubber).

### Food chase (`0x004f0880`, find `0x004ee6b0`, eat check `0x004ee850`)

Same structure as the guppy's chase (`fish.md`), with the Breeder's 80×80 body:

- **Find food**: the nearest edible pellet (delay 0, not kind 2) by squared distance between the food's `widget + 20` and the breeder's `(x + 40, y + 40)` (`0x4ee7a8`).
- **Steering** every 3 ticks (mode timer `+0x1b4 ≥ 3`, then reset): the steering centre is `(int)(x + 40), (int)(y + 45)` against the food's `widget + 20`. The X bands (8 / 4 / 0) and the Y bands are the guppy's: far-down `fy > ty + 6`, far-up `fy < ty − 6`, near-down `fy > ty`, near-up `fy < ty`; no dead zone. Hunger-dependent steps: hungry (≤ 300) X 1.3 / 0.2 / 0.05 cap 4, Y down 1.0 / 0.5 cap −3, up 1.3 / 0.7 cap 4; otherwise X 1.0 / 0.1 / 0.05 cap 3, Y down 0.6 / 0.3 cap −2, up 1.0 / 0.5 cap 3 (constants at `0x5965d8`.. `0x5c3c90`, read from the PE).
- **Eat check** every tick: the first edible pellet in list order whose box holds the breeder's float centre `(x + 40, y + 40)`: `wx < cx < wx + 40` and `wy + 5 < cy < wy + 40`, with the food's widget position.

**Correction.** Earlier versions used a steering centre of `y + 40` with an asymmetric 1 / 5 / 11 Y dead zone, and a bite-box bottom of `wy + 42`. Both were fitted to a few capture ticks and were wrong; together with the wall-deceleration and stage-advance errors they made the replay of tank4-1_full_02 drift, which was then hidden by a per-tick food and breeder resync in the harness. With the Ghidra values the resync is gone.

`traced` (`tank4_1_clean_header`): foods and the breeder are compared every tick of tank4-1_full_02 with no state resync.

## Eating and growth (eat handler `0x004e4600`)

On a bite the pellet is removed and the level table applies (same as guppies): level 0 hunger +500 (cap 800), growth +1; level 1 +700 (cap 1000), +2; level 2 +1100 (cap 1400), +3. The slurp sound follows (1 app draw `r % 5` when the sample is ready, `0x005384c0`).

**Stage advance**: if `growth ≥ growth_needed` and stage < 2: stage + 1, growth = 0, pulse timer = 10. Then, **after** the slurp draw:

- to stage 1: the spawn counter `+0x1d0 = 900`, then `growth_needed = r % 5 + 5` (1 app draw; skipped when `board+0x87c` = 5);
- to stage 2: the spawn counter is reset to 0 (unless Virtual Tank `+0xac < 0`) and the spawn interval `+0x1d4 = r % 200 + 500` (1 app draw); `growth_needed` is kept.

An earlier version set the counter to `board clock − 35`, fitted to a single capture value (901 = 936 − 35); the constant is 900, and the spawn routine's first increment the same tick makes it 901.

The earlier claim of a `(r & 7) + 4` redraw on every advance (from two data points) is wrong.

`traced` (`tank4_1_clean_header`) for the advance and its draws (stage 1 at tick 14972 of tank4-1_full_02); the guppy spawns that follow are `traced` too (`tank4_1_guppy_spawn` for the first, `tank4_1_clean_header` for all five in the run, fish and sounds compared; below).

## Guppy spawning

The Breeder produces baby guppies, replacing the guppy buy in tank 4. Spawn routine `0x004f4030` (no arguments; `this` = the Breeder), called from Update.

**Confidence:** the Adventure spawn is `traced` (`tank4_1_guppy_spawn`, which covers the first guppy at tick 15129 of tank4-1_full_02; `tank4_1_clean_header` covers all five spawns of that run). Both replays compare the counter and interval, the 7 app draws, the new guppy's fields and its same-tick update, and sound `0x136`, with no resync and no mask. These stay `static`: the warning hook (step 3), the checker's false branch (step 5, non-Adventure only), the Virtual Tank branch (steps 6 and 8), the 40-shadow cap and the cheat-flag sounds.

Notation in this section: the Breeder's `+0x88` is the **app** (WinFishApp), not the board. `app+0x730` = board, `app+0x7b0` = the app `MTRand` (`r`), `app+0x87c` = game mode (5 = Virtual Tank), `app+0x880` = the flag `shop-bar.md` calls the non-Adventure price table. Read in Ghidra on 2026-12-15 (disassembly of `0x004f4030`, `0x00546ef0`, `0x004eef00`, `0x004de370`, `0x004d6bd0`, `0x005382c0`, `0x00538230`, `0x00544800`). The Adventure path (steps 1, 2, 4, 5, 7, 9, AddGuppyAt, the `Fish::Init` draws, the sound) is `traced` by `tank4_1_guppy_spawn` (first spawn at tick 15129 of tank4-1_full_02; `fish` and `sounds` compared up to that tick only). `tank4_1_clean_header` compares `fish` and `sounds` for its whole run, so all five spawns in tank4-1_full_02 (board clocks 1021, 2079, 3137, 4195, 4844) are traced too. The warning hook, the Virtual Tank branch and the 40-shadow cap stay `static`.

### Where it runs in Update

`Breeder::Update` (`0x004f4180`) calls the routine at `0x4f4d09`, in this order within the Breeder's own update (so in the Breeder list's slot of the tick, not in a later board pass):

1. Food step / eat (`0x004f1340`, which holds the eat check and the eat handler with its slurp and stage-advance draws), or the Gumbo lure, or the swim modes.
2. Timers at `0x4f4c5d`: `+0x1b4 += 1`, `+0x1b8 += 1`; the 21-tick swim re-roll (`r % 10`, then `r % 9 + 1` on 0 or with mode −1).
3. **Alien gate** (`0x4f4ccd`–`0x4f4d05`): only when the board's alien list `+0xb8` **and** its Bilaterus list `+0xf4` are both empty is `0x004f4030` called. With an alien in, the counter does not move at all that tick.
4. Then the rest of Update: damp step (`0x4f4d0e`), drift by vx bucket, the `+0x190 ≤ 320` lift, clamps, sinking bubbles (`r % n`, `r % 30` ×2), the mode −1 ceiling re-roll (`r % 9 + 1`, `0x4f4f49`), wall deceleration, animation `0x004dd000`, integrate.

So the spawn's draws come **after** this Breeder's slurp/stage-advance and swim re-roll draws and **before** its sinking-bubble and ceiling re-roll draws of the same tick. `traced` (`tank4_1_guppy_spawn`: the new guppy's 7 draws and the Breeder's later draws all match at tick 15129).

### Spawn routine `0x004f4030`, step by step

1. **Stage gate** (`0x4f4039`): if stage `+0x1a0` ≤ 0, return. Stage 0 never counts (the counter stays at the 0 the constructor left).
2. **Counter** (`0x4f4047`): `+0x1d0 += 1`. This runs every alien-free tick from stage 1 on, including the stage-advance tick itself (the eat handler set it to 900 earlier in the same Update, so the first value seen at the end of that tick is 901).
3. **Warning hook** (`0x4f404e`–`0x4f4071`): if byte `+0xfc` is set **and** `+0x1d0 == +0x1d4 − 30` **and** stage = 2, call `0x004d6cc0`, which (with `+0xfc` set) sets `+0x100 = 1` if it was 0, else caps it at 10. No RNG, no effect on the spawn. What `+0xfc` / `+0x100` are on a Breeder is not identified (on fish, `+0xfc` gates a backdrop cut-out pass, `carnivore.md`); the Breeder constructor isn't known to set it. `static`.
4. **Interval** (`0x4f4076`): if `+0x1d0 < +0x1d4` (signed), return. Otherwise `+0x1d0 = 0` — reset **before** the checker, so a refused spawn still restarts the count.
5. **Checker** `0x004d6bd0`: returns false only when `app+0x880 ≠ 0` **and** hunger `+0x9c < 1`. In Adventure (`app+0x880 = 0`) it is always true, starving or not. No RNG. On false, return (no guppy, no sound).
6. **Virtual Tank branch** (`app+0x87c == 5`, not tank 4 Adventure):
   - `0x004f3f00` (a population check, not examined); if it returns true, return.
   - interval `+0x1d4 = 2160` (`0x870`); if stage ≠ 2, return (no guppy);
   - compare two counts from the board (`0x0053a3c0`, `0x005397a0`, not examined); if `a − b + 1 ≤ 0`, return.
7. **Spawn** (`0x4f4116`): `Board::AddGuppyAt(wx + 5, wy + 10)` = `0x00546ef0` on the board (`app+0x730`), with the Breeder's **integer widget** position `+0x30`/`+0x34` (not the double x/y).
8. Virtual Tank only: the new guppy's `+0x120 = 150` if the Breeder's `+0xf0` == 1000, else 40 (`0x96`, `0x96 − 0x6e`).
9. **Sound** `0x005382c0(1)` on the board (`0x4f4171`), below.

### `Board::AddGuppyAt` `0x00546ef0` (x, y)

1. Allocate `0x230` bytes; `Fish::Fish(x, y)` = `0x004eef00`: `GameObject::GameObject` (no RNG), three colour structs set to (0, 0, 0, 255) (`0x00433300`, no RNG), then **`Fish::Init(x, y)` `0x004de370`**, then stage `+0x1a0 = 0`.
2. `AddGameObject(fish, 1)` (`0x00542ee0`): appended to the end of the guppy list `+0xa0`.
3. Board slot `+0xc` on the widget manager at board `+0x10` with the fish (adds the widget; no RNG seen in this call, not examined further).
4. Max-guppy statistic: `board+0x48c = max(board+0x48c, guppy count)`.
5. Shadow `0x00544800`: guppy type 0 → `Board::AddShadow(0, fish)` (`0x00544370`). If the board already holds 40 shadows there is no shadow and **no draw** (`board.md#shadows`); otherwise `Shadow::Shadow` draws once (`r % 5 + 410`).
6. `Board::RebuildZOrder` (`0x0053aa40`).

Steps 1, 2 and 5 (below the cap) are `traced` (`tank4_1_guppy_spawn`, `tank4_1_clean_header`: the new guppy is the last entry of `fish`, and its shadow's `r % 5` is one of the 7 draws the app stream checks). The 40-shadow cap, the widget add (3), the max-guppy statistic (4) and the z-order rebuild (6) are `static` (Ghidra `0x00546ef0`, `0x004eef00`, `0x00544800`); the replays don't compare them.

Unlike `Board::AddRandomGuppy` (`0x00546d70`, the shop/mercy path) there is **no** position draw before the ctor, **no** `vy = r % 5 + 18` / damp `r % 10 + 45` after it, y is not forced to 30, and there is no splash. The new guppy keeps `Fish::Init`'s `vx` (0 or −0.1), `vy = −0.5`, damp timer `+0x208 = 0`, and starts at the y passed in.

### `Fish::Init` `0x004de370` as reached from here

Each `r` is `MTRand::NextNoAssert` (`0x0040aeb0`) on `app+0x7b0`; the guppy spec has the same list (`fish-guppy.md#construction`).

| # | Call | Formula | Field |
|---|---|---|---|
| R1 | `0x4de3df` | `r & 1`; on 0: `vx = −0.1`, `+0x188 = −1.0` | facing |
| R2 | `0x4de444` | `r % 3` → divisor {2.0, 1.8, 1.6} | `+0x180` |
| R3 | `0x4de483` | `r % 200 + 400` | hunger `+0x9c` |
| R4 | `0x4de4ca` | `r % 3 + 4` (mode 5: global `Sexy::Rand() % 9 + 12` at `0x4de4b2` instead) | growth_needed `+0x1a8` |
| R5 | `0x4de4ed` | `r % 10` | swim mode `+0x1ac` (mode timer `+0x1b0 = 40`) |
| R6 | `0x4de559` | `r % 200 + 150`, passed through `0x004d71d0` (mode 5: replaced by `Sexy::Rand() % 200 + 4320`; the app draw is still made) | coin interval `+0x224` |

Then `+0x228` = the tutorial predicate `0x00537b80`, and `+0x55 = 0` if the board has any alien (`+0xb8`) or Bilaterus (`+0xf4`), else 1. Growth `+0x1a4 = 0`.

`traced` for this call site (`tank4_1_guppy_spawn`: the new guppy's fields at tick 15129). The same `Fish::Init` draws are `traced` on other paths (`level_start_matches_original`, `fish-guppy.md#construction`).

### Spawn sound `0x005382c0(1)`

Picks a sample from the profile's flags `[app+0x8b8]+0x84` (cheat toggles), then plays it through `Board::PlaySample(id, gap 3, volume 1.0)` (`0x00538230`):

- bit 6 set → `0x121` (FART2);
- else (argument 1) bit 5 clear → **`0x136`**, the default;
- else → `0x120` (FART).

With argument 0 (Prego's birth, `pet-prego.md`) the default is `0x108` BABY instead; the Breeder passes 1. `PlaySample` only plays if the board clock `+0x28` is at least 3 ticks past that sample's last play (`board+0x1a4 + 4·(id − 0x106)`), and **draws no RNG**. So with default flags the Breeder's spawn sound is sample `0x136` (gap 3), the same id the sim plays now; a missing sound in a replay means the throttle or the call's timing, not the id.

`traced` for the default `0x136` (`tank4_1_guppy_spawn` compares sounds); the cheat-flag branches stay `static` (Ghidra `0x005382c0`, `0x00538230`).

### Spawn RNG order

On a spawning tick, in order, within this Breeder's Update (all app stream `app+0x7b0`; nothing from the global `Sexy::Rand` in Adventure):

1. (earlier in the same Update) any slurp `r % 5` and stage-advance draw, then the swim re-roll `r % 10` [+ `r % 9 + 1`];
2. spawn routine: counter, interval, checker — **no draws**;
3. `Fish::Init` R1–R6 (6 draws: `& 1`, `% 3`, `% 200`, `% 3`, `% 10`, `% 200`);
4. the shadow: 1 draw `r % 5` (none when 40 shadows already exist);
5. the sound: **no draw**;
6. (later in the same Update) sinking bubbles and the mode −1 ceiling re-roll, if they fire.

Total for the spawn itself: **7 app draws** (6 with the 40-shadow cap). The new guppy is appended to the guppy list, and it **does** run its own `Fish::Update` later in the same tick: it joins the end of the widget list, so the same update pass reaches it after the Breeders (like Prego's newborns, `pet-prego.md`). `traced` (`tank4_1_guppy_spawn`: with the newborn's same-tick update left out, the replay fails at tick 15129 on `fish[0].anim[0]`, expected 1, got 0; checked 2026-12-15).

**Checked against the capture (2026-12-15, `traced`, `tank4_1_guppy_spawn`).** tank4-1_full_02's raw Breeder fields: stage 0 → 1 at board clock 864 with `+0x1d0` = 901 (the eat handler's 900 plus the same tick's increment), interval `+0x1d4` = 1058; the counter reads 1057 at clock 1020 and 0 at clock 1021, the tick the guppy appears (tick 15129). The new guppy's 7 app draws are `Fish::Init` R1–R6 plus the shadow, in that order, then sound `0x136`. An earlier sim set the counter to 900 *after* the Breeder's whole update, overwriting that tick's +1, so it spawned one tick late; the draw-order guess first written here was wrong. The sim now runs, in the Breeder's slot: behaviour (eat, slurp and stage-advance draws, counter = 900), timers (swim re-roll, spawn counter), `AddGuppyAt` + sound, then motion (bubbles, ceiling re-roll, integrate). The sim's `add_guppy_at` has no 40-shadow cap (not reached in tank 4).

## Death

### Die (`0x004dd5d0`)

Decoded from `004dd5d0.c`:

1. If arg ≠ 0: **die sound** `0x00538610(type)` — sample `0x117` `DIE` with a type-dependent pitch adjust (type `0x0a`).
2. **Remove** `0x004dd530(0)`: removes the Breeder from its board list and widget manager. The shadow is **not** deleted (arg 0 = keep shadow, passed to `AddDeadFish`).
3. **Facing**: `vx (+0x168) > 0.0` → facing right.
4. **Dead fish kind** = `*(int*)(this + 0x1a0) + 10`: stage 0 → kind 10, stage 1 → kind 11, stage 2 → kind 12.
5. `Board::AddDeadFish(trunc x, trunc y, vx, vy, +0x180, kind, facing, shadow)` at `0x005441f0`: allocates `0x1a8` bytes, creates a `DeadFish` corpse, `AddGameObject(0)`, attaches shadow.

**No RNG** in the die path.

`static` (decoded from decomp `004dd5d0.c`; AddDeadFish at `005441f0.c`).

### Starvation

The starving check at `0x004d69d0` (shared with Grubber, `guppycruncher.md#starving-check`): in normal Adventure, starves at hunger ≤ 0. Calls Die with arg 1 (plays sound).

`static`.

### Eaten by an alien

Types 5–10 are always prey (`alien-sylvester.md#31-nearest-prey-0x004e8b60`): the Breeder (type `0x0a` = 10) is in this range. The alien eats the Breeder (removes it, no corpse, no sound).

`static`.

### Killed by Shrapnel

A Shrapnel bomb iterates `board+0xc0` (Breeders) and calls `0x004dd5d0(1)` on each in the bomb's box (`pet-shrapnel.md`, `alien-kind5.md`). This is the die-with-corpse routine above. The bomb box uses `wx + 10` to `wx + 70` and `wy + 10` to `wy + 70` (80×80 widget, `004f5050.c`).

`traced` (`tank_4_shrapnel_breeder`, `tank4-2_shrapnel_01`): a bomb kills a Breeder at tick 5231; the replay compares the Breeder count after each sim step (dropping the Breeder from the bomb's victim lists fails at tick 5230). The corpse appears in the capture in the same tick (`confirmed`; the replay masks corpses on this capture).

### Killed by a missile

Missile volleys of kinds 5 (Destructor) and 6 target Breeders too: `PickTarget` walks guppies, carnivores, ultravores **and** `board+0xc0`, aiming at the breeder's widget centre (`wx + 40`, `wy + 40`). The breeder records the missile at `+0x98`. Missiles (`004fc070.c`) walk `board+0xc0` with the 80×80 hitbox (`wx + 10` to `wx + 70`, `wy + 10` to `wy + 70`). On a hit the Breeder dies through the die path above (DeadFish corpse, DIE sound).

`traced` (`tank_4_pairs`) for the Destructor's volleys at breeders and the kills in tank4-4_pairs_01. Kind 6 uses the same `PickTarget` (`static`).

## Interactions

- **Aliens**: always prey (types 5–10). Alien eat box uses half-extents 45/65 (standard, `alien-sylvester.md`). Hunger frozen with aliens present (from the shared hunger countdown gate).
- **Rhubarb** (`pet-rhubarb.md`): walks `board+0xc0`, centre `wx + 40` / `wy + 40`. Fling sets vy to −20 or −30 (1 app draw) and damp timer `+0x1d8` to 50.
- **Zorf** (`pet-zorf.md`): checks the breeder list for hunger `+0x9c < 300`, same as guppies.
- **Shrapnel** (`pet-shrapnel.md`): bomb kill list includes `+0xc0` Breeders.
- **Angie** (`pet-angie.md`): revives via `0x00547270(wx, wy, kind − 10, facing)` → 4-arg ctor `0x004ee5c0`. Dead fish kinds 10/11/12 → Breeder stages 0/1/2. `confirmed` (`tank4-2_pets_01`: a starved Breeder at capture tick 7580 is back at 7596); not under test, since `tank_4_pets` takes the Breeders from the capture each tick.
- **Gumbo** (`pet-gumbo.md`): Breeders **are lured**, by their own branch in the Breeder update (`0x004f4376`..`0x004f47b6`), not `Fish::Update`'s. After the hunger/food step (`0x004f1340`) returns false (not chasing food), if an alien or Bilaterus is in (`0x004da780`) and `board+0x174 ≠ 0`: take the first pet in `+0xb4` with id 12, and steer with the guppy's lure rule (centre `(x + 40, y + 40)`, same bands, steps and caps), then `vy = 0` if widget y ≤ ceiling `+0x198` and `vy < 0`, speed bucket `+0x1c0 += 1` while below 5, and jump to the timers (`0x004f4c5d`), skipping the swim modes.
- **Alien gates count the Bilaterus.** The hunger countdown, the guppy-spawn counter (`+0xb8`/`+0xf4` at `0x004f4cd9`) and the lure all treat a Bilaterus as an alien. With a Bilaterus in and no `+0xb8` alien, the food step returns without chasing (`0x004f13cb`: an empty alien list counts like Gus first).

  `traced` for the gates (`tank_4_pets`: on the ticks the capture missed during the Bilaterus wave, 9049 and 9056 keyed, the sim's own Breeder update feeds the worm's prey choice; running swim modes or a food chase there diverges the worm by the next tick). The lure's steering steps are `traced` (`tank_4_gumbo_lure`: four Breeders below the caps during a Bilaterus wave; the replay compares the sim's Breeders after each tick's update, before it re-takes the capture's).
- **Seymour** (`pet-seymour.md`): whether his slow-fall rate applies to coins produced by Breeders is `static`.
- **Wadsworth** (`pet-wadsworth.md`): shelter only protects stage 0/1 guppies, not Breeders.
- **Walter** (`pet-walter.md`): Breeders (type `0x0a`) are not in the punch target list.
- **Food**: Breeders eat food pellets (confirmed by `alien-kind4.md` and `pet-nostradamus.md`).
- **Clicks**: the Breeder has its own mouse-down (`0x004e4870`, slot `+0xd8`). A left click on its 80×80 widget drops a food pellet like a click on a guppy: none while missiles exist, only inside `30 < x < 587` and `60 < y < 400`, with a delay of `(70 − ly) / 2` when the local click point is in 10..=70 on both axes. Breeders are hit-tested before guppies (they sit above them; topmost first). Right-clicks pass to `0x0053bfb0` (Presto dialog, `pet-presto.md`).

`traced` (`tank4_1_clean_header`) for the left-click food drop (clicks on the breeder in tank4-1_full_02); the rest of this section is `static`.

## Drawing

Read in Ghidra (2026-12-14), and frame-checked against the original the same day. The app draws it this way (`scene.rs` `breeder_cels`). Per part:
- `traced`: sheets, rows and columns for stages 0–2, the turn and eat rows, the hungry sheet, the mirror rule, kind-10 corpses, the stage-up pulse (k = 8, 3 and 1), and the fade overlay (fade 5). Tests: `tank_4_2_breeder_frames_match_original` (`tank42_breeder_01`: stages 0/1, hungry, eating, turning, corpses), `tank_4_1_breeder_pulse_frames_match_original` (`tank41_pulse_01`), `tank_4_1_breeder_stage2_frames_match_original` (`tank41_stage2_01`) and `tank_4_1_breeder_fade_frames_match_original` (`tank41_fade_01`).
- `traced`: the shadow. A Breeder made while the board already holds 40 shadows gets none, and neither does its corpse (`board.md#shadows`, `Board::AddShadow` 0x00544370).
- `static`: the hide test (step 1), the crosshair on a Breeder, the Blip marker, the `+0xc4` overlay, and the stage-2 and stage-3 corpses (kinds 11 and 12).

**Sheets.** `IMAGE_BREEDER` (`breeder.gif`, 10×9 cels of 80×80) and `IMAGE_HUNGRYBREEDER` (`hungrybreeder.gif`, 800×960, no grid in the manifest: 10×12 cels of 80×80). Three rows per stage `s` (0..2): `3s` swim, `3s + 1` turn, `3s + 2` eat. In the hungry sheet rows `3s` and `3s + 1` are the hungry swim and turn, `3s + 2` the stage's corpse (see Dead fish), and rows 9..11 (`9 + s`) the hungry eat.

**Animation** (`0x004dd000`, run in Update just before the integrate). The guppy's animation helper with the Breeder's fields: turn timer `+0x1c8` (±20 → 0, set on a vx sign change against the facing `+0x188`), eat timer `+0x1cc` (counts down), swim cycle `+0x1bc` (+1 while the speed bucket `+0x1c0` < 2, else +2; wraps after 19), cel `+0x1c4`, and the crosshair counter `+0x90` ((c + 1) % 20 while a missile is on the Breeder). Turn and eat cels follow the guppy's rules (`fish-guppy.md#animation-and-drawing`). The pulse timer `+0x1ac` is decremented here too.

**Eat timer** (eat check `0x004ee850`): a bite sets `+0x1cc = 8` if it is 0. Otherwise, if it is 0 and an edible pellet (delay 0) has `wx − 15 < cx < wx + 55` and `wy < cy < wy + 45` (food widget, Breeder centre), it is set to 20 (the open-mouth approach).

**Draw** (slot 26, `0x004e4490`):

1. Hidden when the global at `0x5e89c0` is set, the Breeder is within ±8 px of the point (`0x5e89c4`, `0x5e89c8`) and stage < 2. (Which pet or effect sets this is not identified; the app doesn't model it.)
2. Mirror: the guppy rule. Turn timer > 0 → mirrored, < 0 → not; else vx > 0 → mirrored, vx < 0 → not; else the facing; facing 0 → nothing is drawn.
3. Body (`0x004dd280`):
   - Sheet: `IMAGE_HUNGRYBREEDER` when it looks hungry (hunger < 301 and fade `+0xa4` = 0), else `IMAGE_BREEDER`.
   - Row (`0x004d52a0(hungry)`): turn timer ≠ 0 → `3s + 1`; eat timer < 1 (and `+0x108` ≤ 100, always true for a Breeder) → `3s`; else hungry → `s + 9`, not hungry → `3s + 2`. Column: the cel `+0x1c4`.
   - **Stage-up pulse** while `+0x1ac > 0` and stage ≠ 3: with `k = +0x1ac`, scale `f = (10 − k)·0.5/7 + 0.7` for k > 3, else `k·0.2/3 + 1` (f32); `d = trunc((f − 1)·80·0.5)`; the cel is stretched into `(x − d, y − d, 80 + 2d, 80 + 2d)`. It starts at 0.7 (k = 10), overshoots to 1.2 (k = 3) and settles back to 1.
   - While fading (`+0xa4` ≠ 0): the hungry sheet's `row(true)` cel over the body at alpha `fade·255/5`.
   - While a missile is on it: `IMAGE_CROSSHAIR` cel `+0x90 / 4` additive at the widget origin (0, 0).
   - `IMAGE_MISCITEMS` cel 2 at (0, 0) when `0x004d6980(500)` holds (with Blip, `pet-blip.md`). Not drawn by the app (no fish has it yet).
4. If `+0xc4` is set: `0x004e1400` (shared overlay, not examined).

**Dead fish** (kinds 10/11/12, `DeadFish` draw `0x004de030`): `IMAGE_HUNGRYBREEDER` row `3·(kind − 10) + 2` (y = `kind·240 − 2240`: rows 2, 5, 8), mirrored by the facing, faded and sunk like the guppy's corpse (`fish-guppy.md`).

**Shop icon**: `IMAGE_SCL_BREEDER` (400×40, 10 cels), at the slot's (x + 8, y + 2) like the guppy icon, animated as the other tank icons.

**Shadow**: type 0 (`board.md#shadows`), z order after the Ultravores (`board.md#z-order`).

### Wall deceleration (in `Breeder::Update` @ `0x004f4180`, `0x4f4f60`–`0x4f4fd1`)

**Correction.** Earlier versions of this spec (and `breeder.rs`) put this in "`Breeder::Draw` @ `0x004dce10`". Ghidra shows that `0x004dce10` is not Draw. It is a field-by-field sync/serialise virtual (`vfunction81`): it calls the GameObject base, then `0x005030a0`/`0x00503010` on each field, with a version check (`> 0x35`) on the last one. The wall deceleration is in **Update**, after the position clamps and before the animation helper (`0x004dd000`) and the integration. The 21-tick swim-mode reroll (`+0x1b8 > 20` → `r % 10`, `r % 9 + 1`) is also in Update, at `0x4f4c5d`, not in a Draw function.

Order at the end of Update, after swim/food steering and the damp/drift steps:

1. Clamp `x` to `[+0x194, +0x19c]` = `[10, 540]`, and `y` to `≤ +0x190` = 370 and (unless sinking: damp timer > 0 and `vy > 0`, which emits bubbles instead) `≥ +0x198` = 95.
2. If `y ≤ +0x198` and mode is −1: re-roll the mode (`r % 9 + 1`).
3. **Right wall:** `x > (int)(+0x19c − 5)` (= 535, compared as a double) **and** `vx > 0.1` → `vx −= 0.1`.
4. **Left wall:** `x < 15.0` (constant at `0x596578`) **and** `vx < −0.1` (`0x596788`) → `vx += 0.1` (`0x5c3cd0`).
5. `0x004dd000` (facing/turn animation; no position or velocity change).
6. Integrate: `x += vx / d`, `y += vy / d` (`d` = `+0x180`, or 0.3/0.8 under the slow-motion flags `+0x6e`/`+0x70`); set the widget position.

The two wall checks are **separate `if`s and symmetric**. Both use the clamped, not yet integrated `x` (with a 5-pixel margin inside the clamp) and the post-steering `vx`. Each fires at most once per tick. The left margin is a literal 15.0 and the right one is derived from the `+0x19c` bound, but with bounds 10/540 the two are mirror images.

The earlier capture-fitted asymmetric form (left: integrated `x < 10`; right: `x_pre + vx > 540`) only approximated this. Offline check against every tick of `tank4-1_full_02` where the breeder's clamped `x` is within 20 px of a wall and the damp timer is 0 (1047 ticks). The observed `vx` change must be one steering step in {0, ±0.05, ±0.2, ±0.5, ±1.0, ±1.3, ±2.0} plus the wall step. The Ghidra form explains all 1047 ticks. The fitted form misses tick 17130, and no wall decel at all misses 284. The right-wall data points the fitted form was built on agree: 14976 (`x = 536.3 > 535`, fires) and 15737 (`x = 534.3 < 535`, does not fire).

`traced` (`tank4_1_clean_header`) for both walls (Ghidra `0x4f4f60`–`0x4f4fd1`; constants 15.0, −0.1 and 0.1 read from the PE; `breeder.rs` implements this form and the replay compares the breeder every tick).

**No Y-floor deceleration.** Update has no `vy` step tied to the floor. The earlier "floor decel" (`y_pre ≥ 370 && vy > 4.5 → vy −= 0.5`) was fitted to tank4-1_full_02 tick 15716, where `vy` goes 4.7 → 4.2 as `y` reaches the clamp. That is a food-chase steering tick (hunger 200 < 500; the mode timer `+0x1b4` wraps 3 → 1), and the food-chase Y steering has a −0.5 step (`0x5c3c20`, near-down band `food_y + 20 < y + 40 ≤ food_y + 25`, guarded by `vy > −3.0`) that would produce it. The floor is handled by the clamp alone. `traced` (`tank4_1_clean_header`): with the floor step removed the breeder matches through tick 15716 and the rest of the capture.

The `+0x190 ≤ 320 → y −= 0.25` step at `0x4f4dd3` can't fire in tank 4 (`+0x190` = 370 in the captures). `static`.

## RNG summary

| When | Stream | Draws |
|---|---|---|
| Shop purchase tick | app | x, unused y, 6 ctor, vy, damp, shadow, splash = 12 (`traced`, `tank_4_pairs`) |
| Sinking after a purchase | app | while damp > 30 and `vy > 0`: 1 (`r % 1` / `r % 2`), +2 (`r % 30`) on 0 |
| Level start | app | 2 (position) + 6 (ctor) + 1 (shadow) = 9 |
| Rhubarb fling | app | 1 per flung Breeder |
| Per-tick (swim reroll) | app | 1 every 21 ticks (`r % 10`), +1 (`r % 9 + 1`) on a reroll |
| Eating | app | 1 slurp draw (`r % 5`) when the sample is ready |
| Stage advance | app | 1 after the slurp: `r % 5 + 5` (to stage 1) or `r % 200 + 500` (to stage 2) |
| Guppy spawn | app | 6 (`Fish::Init`) + 1 (shadow) = 7, inside the Breeder's Update after the swim re-roll (`traced`, `tank4_1_guppy_spawn`; see [Spawn RNG order](#spawn-rng-order)) |
| Die, remove, hunger | — | none |

`confirmed` (ctor draw count from PE analysis, verified against `tank4-1_full_01` capture; purchase and level-start from `shop-bar.md` / `level-start.md`; Rhubarb from `pet-rhubarb.md`; swim, eat and stage-advance draws `traced` (`tank4_1_clean_header`); guppy spawn draws `traced`: `tank4_1_guppy_spawn` to the first spawn at tick 15129, and `tank4_1_clean_header` for all five spawns of tank4-1_full_02, with `fish` and `sounds` compared and nothing masked; the 40-shadow cap (6 draws) stays `static`).

## Deviations

None. An earlier "within-tick food divergence" workaround (the harness replaced the food list and the breeder's eating and position state from the capture every tick) was removed: the drift it hid came from Breeder modelling errors (steering centre and Y bands, bite box, wall deceleration, stage-advance draws, and the missing breeder click handler), not from the guppies. `traced` (`tank4_1_clean_header`).

The guppy spawn needs no artifact choice either: it depends on no heap address, uninitialised field or timing race, and all three tank4_1 replays run it with no resync and no mask (`tank4_1_guppy_spawn`, `tank4_1_clean_header`, `tank4_1_matches_original`). `traced`.

Not a deviation by choice, but not built: the sim's `Board::add_guppy_at` always makes the shadow draw. It has no 40-shadow cap, so with 40 shadows on the board it would draw once more than the original (7 instead of 6). No tank-4 recording comes near 40 shadows. `static`.

## Open questions

- **Update function**: full step order (the address is `0x004f4180`).
- **Guppy spawn**: traced (`tank4_1_guppy_spawn`, `tank4_1_clean_header`). Still open: what `+0xfc`/`+0x100` mean on a Breeder; the Virtual Tank branch.
- **Drawing**: read statically (see [Drawing](#drawing)); needs frames of a Breeder (swim, turn, eat, hungry, stage-up pulse, corpse) to confirm. Which effect sets the hide point `0x5e89c0`, and what `0x004e1400` draws.
- **Full field table**: offsets `+0x1b0`..`+0x1dc` are unidentified.
- **Coin drop**: whether the Breeder drops coins directly (unlikely; guppies from the Breeder drop them).
