# Beetlemuncher (`Sexy::Gekko`, type `0x07`)

Class `Sexy::Gekko`, vtable `0x005982c4`, board list `+0xcc`, object size `0x230` (same as `Fish`). A Gekko **is a `Fish`**: it uses `Fish::Update` (slot 22 @ `0x004f6970`, `fish-guppy.md#fishupdate-order-per-tick`) and `Fish::Draw` (slot 26 @ `0x004e4a90`) unchanged, and replaces a few virtual slots. It eats **Larvae** (Beetles, type `0x1d`, list `+0xc8`, dropped by the Guppycruncher) instead of food, and drops **kind 6 coins** ($500).

The second half of the tank-3 economy chain: Guppycruncher eats small guppy → drops Larva → **Beetlemuncher eats Larva → drops kind 6 coin**.

**Slot numbering** is 0-based (Ghidra's `vfunctionN` = slot `N − 1`). `Fish::UpdateHunger` is slot **82** (shared with Oscar).

**Offsets** are raw `this`-relative. Widget x/y are `+0x30`/`+0x34`.

RNG: `r` = app stream `MTRand::NextNoAssert` @ `0x0040aeb0`; `grand` = global `Sexy::Rand` @ `0x0040f9e0`.

`static`.

## Slot overrides

Compared with `Fish` (vtable `0x00597d54`, 91 slots):

| Slot | Gekko | Fish | Role |
|---|---|---|---|
| 0 | `0x004f0d10` | `0x004f0cb0` | destructor |
| 70 | `0x004ef990` | `0x0051a440` (no-op) | census counter |
| 77 | `0x004e1950` | `0x004f1ba0` | **eat** (victim = a Larva or food) |
| 79 | `0x004e1850` | `0x004dee90` | icon draw for UI |
| 81 | `0x004fbe80` | `0x004f1400` | **coin drop** (kind 6) |
| 82 | `0x004e1550` | `0x004f15c0` | **hunger** (shared with Oscar) |
| 83 | `0x004e17f0` | `0x004dea00` | draw body |
| 84 | `0x004d73a0` | `0x004d5b20` | **prey chase** |
| 85 | `0x004ea3f0` | `0x004ef050` | **find prey** |
| 86 | `0x004ea590` | `0x004ef1b0` | **bite check** |
| 87 | `0x004d9e60` | `0x004df0b0` | **remove** (no death messages) |

Shared and unchanged: 22 Update, 26 Draw, 55 mouse-down, 75 "eaten" (calls slot 87 with `true`), 88 Die `0x004d5f90`, 89 animation, 90 colour setup.

`static` (all slot addresses verified against the vtable at `0x005982c4` in the binary).

## Fields that differ from a guppy

| Offset | Guppy | Gekko | Notes |
|---|---|---|---|
| `+0x8c` type | 0 | **7** | |
| `+0x1a0` stage | 0..4 | **7** (constant) | No growth. Controls the `DeadFish` kind and the draw row |
| `+0x9c` hunger | `r % 200 + 400` | same (from `Fish::Init`) | Not overwritten by `Gekko::Init` |
| `+0x190` floor (clamp y ≤) | 370 | **360** | `> 320`, so no slow sinking |
| `+0x198` ceiling (clamp y ≥) | 95 | **105** | |
| `+0x229` | 1 | **0** | Disables follow-cursor, guppy click-to-feed and the alien "hide" branch |
| `+0x55` (widget mouse-visible) | 1 (0 with aliens) | **byte `0x005e8f14`** (0) | Clicks pass through |
| `+0x224` coin interval | `r % 200 + 150` | **`r % 250 + 200`** | Overwritten by `Gekko::Init` |

Everything else comes from `Fish::Init` (`fish-guppy.md#construction`): x bounds [10, 540], divisor ∈ {2.0, 1.8, 1.6}, `+0x1a8` (growth needed), initial swim mode, hunger-warning threshold `+0xa4` = 300.

`traced` (`tank_3_gekko_larva`: the bought Gekko's fields are compared from its first tick; values from `Gekko::Init` at `0x004d72b0`).

## Construction (`Gekko::Gekko(x, y)` @ `0x004ef9a0`)

1. `Fish::Fish(x, y)` (`0x004eef00`): `GameObject` ctor, then `Fish::Init(x, y)` (`0x004de370`, **6 app draws** R1–R6, `fish-guppy.md#construction`), then stage = 0.
2. vtable = Gekko (`0x005982c4`).
3. `Gekko::Init` (`0x004d72b0`), in order:
   1. type `+0x8c` = 7; `+0x229` = 0; stage `+0x1a0` = 7; ceiling `+0x198` = 105; floor `+0x190` = 360.
   2. `+0x55` = byte `0x005e8f14` (0).
   3. **R7:** coin interval `+0x224` = `r % 250 + 200` (200..449) via `0x004d71d0` (in VT: `grand() % 200 + 4320`).

So the constructor costs **7 app draws** (Fish::Init R1–R6, then the interval draw R7).

Note: unlike Oscar, the Gekko does **not** overwrite hunger. It keeps `Fish::Init`'s R3 hunger value (`r % 200 + 400`, 400..599).

`traced` (`tank_3_gekko_larva` compares the new Gekko from its first tick, with no resync; type 7, stage 7, coin interval `r%250+200`, floor 360, ceiling 105 from the Init bytecode at `0x004d72b0`).

## Spawn (`Board::BuyBeetlemuncher` @ `0x00545080`)

Called from the shop (slot 8, `sim/shop-bar.md`).

1. **RNG** `x = r % 520 + 20`; **RNG** `y = r % 265 + 105`.
2. `new Gekko(x, y)`: 7 draws (above).
3. **RNG** `vy (+0x170) = (double)(r % 5 + 23)` (23..27).
4. **RNG** next draw `t`. Before using it, set y (`+0x160`) = **40.0** (constant at `0x005965d8`) and widget y (`+0x34`) = **40**. Then vy-damp timer `+0x208 = t % 10 + 45` (45..54).
5. `AddGameObject(obj, 1)` → appended to `+0xcc`, WM add.
6. Shadow (`0x00544800`: type 7 → shadow kind **0**): `Shadow::Shadow` draws **once** (`shadow y = 410 + r % 5`).
7. `RebuildZOrder`.

**12 app draws** in total: x, y, R1–R6, interval, vy, damp, shadow.

**Shop purchase** (`0x00549380` case 8): `++(+0x4a4)` → `TrySpend(price)` → BuyBeetlemuncher → reveal 10, 11 → `SOUND_GROW` → **PlaySplash** (1 draw `r % 3`). **A purchase costs 13 app draws on its tick.**

**Splash-in.** Falls from y = 40.0 at vy 23..27, with vy × 0.9 per tick while `+0x208 > 0`. Bubbles while `+0x208 ≥ 31` and vy > 0: stage 7 is not 0 and type 7 is not 6, so the two-bubble branch: gate `r % n`, then 4 draws (`%60`, `%60`, `%40`, `%40`).

`traced` (`tank_3_gekko_larva`: the purchase at tick 3616 matches the original's 12 app draws and the new Gekko's position, vy and damp). Bytecode at `0x00545080`: alloc 0x230, x `r%520+20`, y `r%265+105`, Gekko ctor (7 draws), vy `r%5+23`, y=40.0 from `0x005965d8`, damp `r%10+45`, AddGameObject(1) to `+0xcc`, shadow, RebuildZOrder.

## Per-tick update (`Fish::Update` with these overrides)

`fish-guppy.md#fishupdate-order-per-tick` with these differences:

- **Step 2 behaviour branch.** Follow-cursor needs `+0x229`, so it never runs. Slot 82 (**Gekko hunger**, below) runs every tick. When it returns false, the swim-mode state machine runs (step 3) exactly as for guppies. The alien "hide" branch is never taken because `+0x229` is 0.
- **Step 5 coin** (slot 81 = **Coin drop**) still runs only when there are no aliens.
- **Step 8:** floor 360 > 320, so no `y −= 0.25`.
- **Step 9/10 clamps:** y ≤ 360, and y ≥ 105 when not splashing.
- **Step 10 bubbles:** the two-bubble branch (stage ≠ 0 and type ≠ 6; same as Carnivore).
- Steps 12–14 (animation, integrate, widget) are unchanged.

Gekkos are in `+0xcc`, which `RebuildZOrder` places after Larvæ and before Ultravores. They update after guppies, carnivores and Larvæ, and before Ultravores and Breeders.

`traced` (`tank_3_gekko_larva`, every Gekko field compared each tick for ~1950 ticks with no resync).

### Gekko hunger (slot 82 @ `0x004e1550`, shared with Oscar)

Identical to `carnivore.md#carnivore-hunger`:

1. Colour-fade step `0x004d6c50`.
2. If there are **no aliens** (`+0xb8` and `+0xf4` empty): hunger −= 1. If hunger == 304 (`+0xa4 + 4`): start fade. Clamp at −1000.
3. **Starving** (`0x004d69d0`): `+0xac < 0` and hunger ≤ 0 → **die** (slot 88, `true`), return false.
4. If hunger < 500: return the **prey chase** (slot 84).
5. Otherwise return false.

A Gekko dies on the tick its hunger reaches 0. An unfed Gekko lives for its starting hunger (400–599 ticks from `Fish::Init`), and starts hunting at hunger 499 (1–100 ticks after purchase). With aliens present, hunger is frozen but hunting continues.

`traced` (`tank_3_gekko_larva`: hunting from hunger 499, starvation at hunger 0 at tick 5566). The alien-present branch (hunger frozen) is `static`: no alien came while the Gekko lived.

### Find prey (slot 85 @ `0x004ea3f0`)

If `+0xf0 ≠ 0`: runs the food-finder `0x004ea010` instead. That's never the case for a normal Gekko.

Otherwise, with `best = 100 000 000`, `prey = none` and the Gekko's **widget centre** `(cx, cy) = (wx + w/2, wy + h/2)` (ints; 80×80, so `wx + 40`, `wy + 40`), the distance helper `0x004d7370` scores an object at widget `(ox, oy)` as `d = (ox − cx + 20)² + (oy − cy + 20)²` (int) and takes it when `d < best`:

1. The **Larva list `board+0xc8`** in list order, skipping caught Larvae (byte `+0x174`).
2. Then the **coin list `board+0xa8`**, only coins of kind `+0x194 == 0x12` that aren't collected (`+0x198 == 0`). No level in Adventure makes such a coin (`coin.md`), so in practice only Larvae are prey.

Ties keep the earlier object. After both loops, if `best < 10 000` (within 100 px): `0x004d6b00(150)` (does nothing: byte `+0x104` is 0, as for the Carnivore) and `+0xf8 = 100`. **No RNG.**

`traced` for the Larva loop and the `+0xf8` write (`tank_3_gekko_larva`, which compares the Gekko's `timers` every tick). The kind-0x12 coin loop is `static` (no capture has such a coin). The old reading (float `x + 40`/`y + 40` against Larva `+40`) was wrong; it was a guess from the decompiler output.

### Prey chase (slot 84 @ `0x004d73a0`)

1. `prey = FindPrey()` (slot 85). Runs every tick the chase runs.
2. `fx = trunc(x + 40.0)`, `fy = trunc(y + 45.0 + k)` (ints), with `k = 0x004d7090()`: 20 when `+0xf0` is set and isn't 6, else 0 (always 0 for Gekkos).
3. If `mode_timer (+0x1b0) < 3`: skip to step 6.
4. Else if there is no prey: return false.
5. Else steer: `mode_timer = 0`. With `(lx, ly)` the prey's **widget** position, the constants depend on **hunger > 300** ("peckish") or **≤ 300** ("hungry"). A step only applies while the velocity is strictly inside the cap on that side (`vx > −cap` to decrease, `vx < cap` to increase; same for vy):

   **x** (first matching row):

   | Condition | peckish | hungry |
   |---|---|---|
   | `fx > lx + 40` | `vx −= 1.0` | `vx −= 1.3` |
   | `fx < lx + 32` | `vx += 1.0` | `vx += 1.3` |
   | `fx > lx + 38` | `vx −= 0.1` | `vx −= 0.2` |
   | `fx < lx + 34` | `vx += 0.1` | `vx += 0.2` |
   | `fx > lx + 36` | `vx −= 0.05` | `vx −= 0.05` |
   | `fx < lx + 36` | `vx += 0.05` | `vx += 0.05` |
   | cap | 3.0 | 4.0 |

   **y**, peckish (cap 3.0): `fy > ly + 39` → `vy −= 1.0`; `fy < ly + 33` → `vy += 1.0`; `fy > ly + 36` → `vy −= 0.5`; `fy < ly + 36` → `vy += 0.5`.

   **y**, hungry (cap 4.0): `fy > ly + 36` → `vy −= 1.3`; `fy < ly + 36` → `vy += 1.3`.

   Then speed bucket `+0x1bc` += 1 if < 5.
6. If there is prey: run the **bite check** (slot 86).
7. Return "chasing" iff there is prey.

Steering happens every 3rd tick and aims `(x + 40, y + 45)` at the Larva's widget + 36. **No RNG.** Constants: `0x005965a0` = 3.0, `0x005965b0` = −3.0, `0x00596588` = 4.0, `0x00596598` = −4.0, `0x00596590` = 1.3, `0x00596580` = 0.2, `0x005c3cd0` = 0.1, `0x005c3c90` = 0.05, `0x005c3c20` = 0.5, `0x00596690` = 45.0.

`traced` (`tank_3_gekko_larva`: both the peckish and the hungry branch run, with no resync). Read from the disassembly on 2026-12-14; the previous table (thresholds around a Larva centre `+40`, peckish 1.3 steps, cap 4 everywhere) was a misreading and made the Gekko drift from tick 4087 of `tank3-2_gekko_larva_01`.

### Bite check (slot 86 @ `0x004ea590`)

The `+0xf0 ≠ 0` branch runs the food bite check; never for normal Gekkos.

Otherwise, iterate the **Larva list** in order, skipping caught ones (byte `+0x174`), and call `0x004d7740(l)` on each. With `mx = x + 40.0` and `my = y + 40.0` (both +40 here, unlike the chase's y + 45) and `(lx, ly)` the Larva's widget position:
- **Eat box** `lx + 18 < mx < lx + 54` and `ly + 18 < my < ly + 54`: **eat** (slot 77 with `l`), then remove the Larva (its slot 75 with `true`). If `eat_timer (+0x1c8) == 0`: `0x004d6cc0` (cosmetic), `eat_timer = 8`. Returns true and **stops iterating**.
- Otherwise, if `eat_timer == 0` and the **mouth box** `lx − 4 < mx < lx + 76`, `ly + 6 < my < ly + 66` holds: `0x004d6cc0`, `eat_timer = 20` (the mouth opens). Keep iterating.

So **at most one Larva is eaten per Gekko per tick**, first in list order. **No RNG** here; the eat (slot 77) may draw.

`traced` (`tank_3_gekko_larva`: the Gekko eats Larvae at ticks 4156 and 4653 of `tank3-2_gekko_larva_01` on the same tick as the original, with no resync; the mouth timer `+0x1c8` is compared as `anim[4]`). Read from the disassembly of `0x004ea590` and `0x004d7740` (2026-12-14); `0x005965d8` = 40.0. The old guessed boxes ate a Larva in tank3-2_rhubarb_gekko_01 at tick 4921 that the original kept.

## Eat (slot 77 @ `0x004e1950`)

Called with the eaten object as argument.

1. `was_hungry = 0x004d6f30()` (same as Carnivore).
2. `0x004d6a30(0)`: reset feeding state (`+0xf8 = 0`, `board+0x4ee = 1`).
3. VT: extra call (`0x004d6f90`).
4. If the eaten object's type is `0x1c` (Food): **SLURP** sound (`0x005384c0`, 1 app draw `r % 5`).
5. If the eaten object is not Food (i.e. a Larva): **CHOMP** sound (`0x00538560`, 1 app draw `r % 3` if off cooldown).
6. **hunger += 700; if hunger > 1000, hunger = 1000.**
7. `0x004e13d0(was_hungry)`: if the fish looked hungry before and doesn't now, start the fed fade.

**No gore burst.** Unlike the Carnivore, the Gekko eats cleanly.

Draws per eat: 1 (chomp or slurp).

`traced` (`tank_3_gekko_larva`: hunger +700 at ticks 4156 and 4653, and the CHOMP draw keeps the app stream in step). Bytecode at `0x004e1950`; the Food (SLURP) branch is `static`.

## Coin drop (slot 81 @ `0x004fbe80`)

Runs from `Fish::Update` step 5, only with no aliens.

1. `coin_timer (+0x220) += 1`.
2. For a normal Gekko (`+0x124 != 2`): `0x004d7100(&coin_timer, interval +0x224)`, returning `coin_timer >= interval`.
3. On a drop: `coin_timer = 0`. If `0x004d6bd0` allows it (always outside VT): `Board::AddCoin(wx + 5, wy + 10, kind 6, 0, vy −1.0, owner 0)`.

Kind 6 = **$500** (`coin.md`, `Coin::GetValue` @ `0x004d53a0`). The coin falls normally. **No RNG** in the drop.

The interval is `Gekko::Init` R7: `r % 250 + 200`. So **one $500 coin every 200–449 ticks** (5.6–12.6 s) of alien-free time, fixed per Gekko.

`traced` (`tank_3_gekko_larva`: kind-6 coins from tick 3816, compared in the coin list). Bytecode: kind 6, vy -1.0 at `0x005c3d80`.

## Death

### Starvation (slot 88 `Fish::Die` @ `0x004d5f90`, shared)

1. **Die sound** `0x00538610(type)`: sample `DIE` `0x117`, 3-tick throttle. Type 7 → pitch adjustment (same mechanism as other fish types). No RNG.
2. Slot 87 with `false` → **Gekko remove** (below). Shadow is kept and passed on.
3. `Board::AddDeadFish(trunc x, trunc y, vx, vy, divisor, stage = 7, facing right = vx > 0, shadow)`: a `DeadFish` of **kind 7**. Kind 7 isn't 6/8/9, so it behaves like a guppy's: y clamped at 380, life counts down while y > 370, standard cel rules.

**No RNG.**

`traced` (`tank_3_gekko_larva`: the Gekko starves at tick 5566 and its kind-7 corpse matches in `dead_fish`).

### Killed by a missile

PickTarget takes Beetlemunchers (type 7) like any fish (`alien-kind5.md` §6.1), scored by the widget centre (half size 40). A hit calls `Fish::Die` (slot 88) with argument 1: DIE, the kind-7 corpse, then the remove below (missile detached first). A redirected kind-1 ball tests Beetlemunchers after Guppycrunchers (`alien-kind6.md` §6.5). The sim does all of this; its crosshair counter `+0x90` steps in the shared Fish update, as a guppy's does (where the original steps it for a Gekko is not checked). The Gekko body draw `0x004e15e0` calls the missile overlay `0x004d7040` when `+0x98` is set (at `0x004e164d` and `0x004e17af`), and the app draws the crosshair after the body; `static`.

`static`: no capture has a missile on a Beetlemuncher.

### Gekko remove (slot 87 @ `0x004d9e60`)

Used by both starvation (argument `false`) and being eaten (argument `true`, via slot 75).

1. Detach a missile at `+0x98` if any.
2. Remove from the widget manager, the app registry, and `board+0xcc`.
3. Delete the shadow if the argument is `true`.

**No death messages** (unlike Oscar's 1-3 hint chain).

`traced` for the starvation path (argument `false`, `tank_3_gekko_larva`); the `true` path is `static`.

### Eaten by an alien

Types 5–10 are always prey (`alien-sylvester.md#31-nearest-prey`). The alien calls slot 75 → slot 87 (`true`): the Gekko is removed with no `DeadFish`, shadow deleted.

`static`.

### Killed by Shrapnel

A Shrapnel bomb walks `board+0xcc` (Gekkos) after the guppies, Oscars and Ultravores and calls slot 88 (Die, argument 1) on the first one whose 70-px widget box holds the bomb centre (`pet-shrapnel.md#contact`). Die sound, then a `DeadFish` corpse of kind 7. In the sim since 2026-12-14 (the same death as starving).

`traced` (`tank_3_shrapnel_gekko`: in `tank3-2_shrapnel_gekko_01` a bomb centred at (263, 231) kills the Gekko at widget (253, 197) at capture tick 4323; the Gekko list, the corpse and the rest of the level match with no RNG resync).

## Food and clicks

- **Food:** Gekkos never look at the food list (unless `+0xf0` is set, which it isn't for normal ones). FindPrey reads the Larvae `board+0xc8` and kind-0x12 coins, never food.
- **Clicks:** `+0x55` is 0, so the widget manager doesn't deliver mouse events. Clicks pass through.

`static`.

## Drawing (slot 83 @ `0x004e17f0`)

The body draw `0x004e17f0` calls `0x004e15e0`, which draws **`IMAGE_GEKKO`** (global `0x005e8da8`): 80×80 cels on a 10-column, 7-row sheet. The column is the animation frame `+0x1c0`. The row comes from the shared fish row picker `0x004d7320(hungry)`:

| State | Row | Hungry row |
|---|---|---|
| turning (`+0x1c4 ≠ 0`) | 1 | 4 |
| eating (`+0x1c8 > 0` or `+0x108 > 100`) | 2 | 6 |
| otherwise (swimming) | 0 | 3 |

Hungry is `0x004d6f30`: hunger ≤ 300 and fade == 0.

**Mirroring:** `Fish::Draw` (`0x004e4a90`) passes its mirror flag on to the body draw, the same rule as for guppies. The Beetlemuncher faces its swim direction. (An earlier version of this spec said "never mirrored", which was wrong.)

**Its coin:** the kind-6 coin it drops is drawn as a pearl (`IMAGE_PEARL`, `coin.md#drawing`).

**Shop icon**: `IMAGE_SCL_GEKKO`, animated.

**Dead fish**: `IMAGE_SMALLDIE` row corresponding to kind 7 (`DeadFish` draw path).

`confirmed` for the sheet, the swim, turn and eat rows, the mirroring and the pearl: CE disassembly, and the frame set `tank33_gekko_01` (test `tank_3_3_gekko_frames_match_original`, 6 frames at 0 %). The hungry rows 3/4/6 are `static`: the Beetlemuncher wasn't hungry in the set. The dead-fish row is `static`.

## Interactions

- **Pets**: Shrapnel bombs kill Gekkos (`+0xcc`, slot 88). Rhubarb flings Gekkos (`pet-rhubarb.md`: `board+0xcc`, vy −20/−30). Angie revives Gekkos (`0x005451c0(wx, wy, facing)`). Walter can punch Gekkos. Gumbo's lure interaction with Gekkos is unknown.
- **Larvæ**: Gekkos eat them; the Larva is removed (slot 75) when eaten.
- **Aliens**: Gekkos are always valid prey (types 5–10). Hunger frozen with aliens present.

`static`.

## RNG summary

| When | Stream | Draws, in order |
|---|---|---|
| Purchase tick | app | x `%520`, y `%265`, `Fish::Init` R1–R6, interval `%250`, vy `%5`, damp `%10`, shadow `%5`, splash `%3` (13) |
| Splash-in (`+0x208` ≥ 31, vy > 0) | app | gate `% n`; if 0: `%60`, `%60`, `%40`, `%40` (+ bubbles on global) |
| Swim modes (not chasing) | app/global | as guppy |
| Every 21st tick | app | as guppy: `%10`, w.p. 1/10 `%9` |
| Eat | app | chomp `%3` (if off cooldown) — or slurp `%5` for food |
| Find prey, chase, bite, coin drop, hunger, death, remove | – | none |

`static`.

## Open questions

- The exact steering thresholds in the chase function (the x thresholds 40/32/38/30 are reconstructed from the comparison patterns and need verification).
- The bite boxes (`0x004d7740`) are read from the disassembly but not yet under a test that compares Larvae with a Gekko up.
- The pitch adjustment for the DIE sound with type 7.
- Angie revival draw count (`0x005451c0`).
- The `+0x124 == 2` path in the coin drop function (pet-linked Gekkos; not relevant for shop-bought ones).
