# Guppycruncher (`Sexy::Grubber`, type `0x09`)

Class `Sexy::Grubber`, vtable `0x0059698c`, board list `+0xc4`, census slot 0 (same function as Oscar, `0x004ea730`). It is **not a `Fish`**: it derives from `GameObject` directly (like `Sexy::Penta`, `board.md#class-hierarchy`) and has its own Update (slot 22 @ `0x004f8fe0`) and Draw (slot 26 @ `0x004e1bf0`).

In short: the Guppycruncher is a tank-3 bought fish that **eats small guppies** (like the Carnivore) and **drops Larvae** (Beetles, type `0x1d`, list `+0xc8`) on a timer (not per eat). It is the first half of the tank-3 economy chain: guppy → food → growth → Guppycruncher eats small guppy; Guppycruncher drops Larva on timer → Beetlemuncher eats Larva → drops coin.

**Slot numbering** is 0-based (Ghidra's `vfunctionN` = slot `N − 1`).

**Offsets** are raw `this`-relative, following the same convention as `starcatcher.md`.

RNG: `r` = app stream `MTRand::NextNoAssert` @ `0x0040aeb0`; `grand` = global `Sexy::Rand` @ `0x0040f9e0`.

`static`.

## Slot overrides

Compared with `GameObject` (vtable `0x00596844`, 81 slots):

| Slot | Grubber | Role |
|---|---|---|
| 0 | `0x004efaa0` | destructor |
| 22 | `0x004f8fe0` | **Update** |
| 26 | `0x004e1bf0` | **Draw** |
| 54 | `0x004d7dc0` (shared with Penta) | mouse-down |
| 58 | `0x004d8c10` (shared with Penta) | trivial |
| 70 | `0x004ea730` (same as Oscar) | census counter: increments `arg + 0` (slot 0) |
| 75 | `0x004f3ef0` | "eaten": **remove** with `true` |
| 76 | `0x004d8e40` (shared with Penta) | set position: widget x/y and the double x/y |
| 77 | `0x004d7ca0` | **eat** (argument = the guppy) |
| 78 | `0x004d9000` (shared with Penta) | icon animation: `+0x130 = (+0x12c / 2) % 10` |
| 79 | `0x004e1c20` | icon draw for the UI |
| 80 | `0x004d7880` | sync / serialise fields |

`static` (all slot addresses verified against the vtable in the binary).

## Fields

Based on the Starcatcher's field layout (both are direct `GameObject` subclasses) and the Grubber's own Init at `0x004d7970`. Field offsets for positions, hunger, mode, timers and widget are confirmed from the Init bytecode.

| Offset | Type | Meaning | Initial value |
|---|---|---|---|
| `+0x30`, `+0x34` | int | widget x / y | `trunc(x)`, `trunc(y)` |
| `+0x38`, `+0x3c` | int | width, height | 80, 80 |
| `+0x41` | byte | unknown (zeroed in Init) | 0 |
| `+0x55` | byte | widget mouse-visible | byte `0x005e8f14` (0) |
| `+0x88` | ptr | board pointer | set by `GameObject::GameObject` |
| `+0x8c` | int | type | **9** |
| `+0x94` | ptr | shadow | set by the shadow ctor |
| `+0x98` | ptr | attached missile | 0 |
| `+0x9c` | int | **hunger** | `r % 200 + 900` (900..1099) |
| `+0xa0` | int | colour fade (hungry look) | 0 |
| `+0xa4` | int | hunger-warning threshold | 300 |
| `+0xac` | int | Virtual Tank state (`< 0` in normal play) | −1 |
| `+0xf0` | int | prey-finding mode | 0 (`static`) |
| `+0xf6`, `+0xf8` | byte, int | divisor-override byte and its timer | 0; `+0xf8` = 100 on eat, on a jump and when prey is within 100 px. No effect: `+0xf6` stays 0 (`confirmed` in `tank3-1_larva_01`) |
| `+0x104` | byte | chomp variant | `static` |
| `+0x11c` | int | hunger-decrement gate | −1 (decrement when −1) |
| `+0x158` | double | **x** | spawn x |
| `+0x160` | double | **y** | set by BuyGuppycruncher to 65.0 |
| `+0x168` | double | **vx** | 0.0 |
| `+0x170` | double | **vy** | 0.0 |
| `+0x178` | double | **speed divisor** | `[2.7, 2.5, 2.6][r % 3]` |
| `+0x180` | int | splash timer | **45** |
| `+0x188` | double | target vx | 0.0 |
| `+0x190` | int | **swim mode** 0..9 | `r % 10` |
| `+0x194` | int | chase-steer timer | 40 |
| `+0x198` | int | mode-reroll timer | 0 |
| `+0x19c`, `+0x1a0` | int | animation counter / cel | 0 |
| `+0x1a4` | int | **mouth-open countdown**: 20 when prey comes near, 12 on a bite; counts down in the animation; blocks the mode reroll while > 0 | 0 |
| `+0x1a8` | int | **Larva drop counter** | 0 |
| `+0x1ac` | int | **Larva drop interval** | `r % 200 + 300` (300..499); VT: `grand() % 200 + 4320` |

`static` (field layout and initial values verified from the Init bytecode at `0x004d7970`; some fields like `+0xf0`, `+0xf8`, `+0x104` are inferred from the Eat and FindPrey functions).

## Construction (`Grubber::Grubber(x)` @ `0x004ea740`)

1. `GameObject::GameObject` (`0x004e9cb0`). No RNG.
2. vtable = Grubber (`0x0059698c`).
3. **Init** `0x004d7970`, in order:
   1. `+0x41 = 0`; type = 9.
   2. Board pointer at `+0x88`, RNG at `[board+0x7b0]`.
   3. **R1:** `y = (double)(r % 5 + 360)` (360..364); widget y = `trunc(y)`. Discarded by BuyGuppycruncher.
   4. vx = vy = target vx = 0.0; size 80×80.
   5. **R2:** divisor = 2.7 if `r % 3 == 0`, 2.5 if 1, 2.6 if 2 (constants at `0x005966a8` / `0x005966a0` / `0x00596698`, same as Starcatcher).
   6. **R3:** hunger = `r % 200 + 900` (900..1099).
   7. **R4:** mode = `r % 10`. Then chase timer `+0x194 = 40`; reroll, anim, cel, `+0x1a4`, `+0x1a8` = 0; mode stored at `+0x190`.
   8. **R5:** Larva drop interval via `0x004d71d0`: in normal play, `r % 200 + 300` stored at `+0x1ac`; in VT (`board+0x87c == 5`), `grand() % 200 + 4320`.
   9. `+0x55` = byte `0x005e8f14` (0 → mouse-invisible); splash timer `+0x180 = 45`.
4. `x = (double)arg`; widget x = `trunc(x)`. The x is set **after** Init.

**5 app draws** (y, divisor, hunger, mode, interval). In VT, draw 5 uses the global stream instead.

`static` (Init bytecode at `0x004d7970` decoded directly from the PE; constants verified via `pe_read.py`).

## Spawn (`Board::BuyGuppycruncher` @ `0x00545430`)

Callers: shop slot 7 (`0x00549380`).

1. Allocate `0x1b0` bytes, then **RNG** `x = r % 520 + 20` (20..539).
2. `new Grubber(x)`: 5 draws (above).
3. y (`+0x160`) = **65.0** (double at `0x00596708`). Widget y (`+0x34`) = **65** (`0x41`). The ctor's y (360..364) is discarded, but its draw is still consumed.
4. `AddGameObject(obj, 1)` (`0x00542ee0`) appends it to `+0xc4`. Then the widget manager adds it (board `+0x10`, slot 3).
5. Shadow `0x00544800`: type 9 → shadow kind **1** (shared with type 8). `Shadow::Shadow` draws once (shadow y = `410 + r % 5`).
6. `RebuildZOrder`.

**7 app draws:** x, R1–R5, shadow.

**Shop purchase** (slot 7, `shop-bar.md#per-slot-behaviour`): `TrySpend(750)` → BuyGuppycruncher → `SOUND_GROW` (gap 3) → **PlaySplash** (1 draw `r % 3`). Then reveal: level 1 → reveal 11 (egg); level ≠ 1 → reveal 8 (Beetlemuncher). **A purchase costs 8 app draws on its tick** (7 from BuyGuppycruncher + 1 splash).

**Splash-in**: starts at y 65 with vy 0. Gravity pulls it down; it lands on the floor at y 359. During the first 45 ticks it emits bubbles (same pattern as Starcatcher splash).

`static` (BuyGuppycruncher bytecode at `0x00545430` decoded and cross-checked against the PE; alloc 0x1b0, RNG x = `r%520+20`, Grubber ctor, y=65.0 from constant at `0x00596708`, widget_y=65, AddGameObject(1), WM add, Shadow, RebuildZOrder all verified).

## Per-tick update (slot 22 @ `0x004f8fe0`)

0. Return if the board is missing or paused.
1. PreUpdate `0x004f22c0` (generic timers).
2. **Behaviour** `0x004f8f60`, which returns "busy":
   1. Colour-fade step (`0x004d6c50`, as for Starcatcher/Carnivore).
   2. If the alien list (`board+0xb8`) and the Bilaterus list (`+0xf4`) are both empty: hunger countdown (`0x004d6ef0`).
   3. **Starving check** (`0x004d69d0`): if true, die (`0x004f2890(1)`), not busy. **The update goes on** with the removed object (steps 3–12).
   4. Hunger ≥ 900: not busy. Below 900: the **guppy chase** (`0x004efad0`), busy while there is prey.
3. **Swim mode**, only when not busy. Target vx (`+0x188`) by mode: 0 → −0.5, 1 → 0.5, 2 → −1.0, 3 → 1.0, 4 and 5 → 0.0, 6 → −2.5, 7 → 2.5; 8 and 9 leave it unchanged. Then vx −= 0.1 if target < vx; vx += 0.1 if vx < target. (This table differs from the Starcatcher's.)
4. **Reroll**: chase timer `+0x194` += 1, reroll timer `+0x198` += 1. If (reroll timer > 20, or x ≤ 10, or x ≥ 540) **and the mouth timer `+0x1a4` is 0**: reroll timer = 0, **RNG** `r % 10`; on 0, **RNG** `mode = r & 7` (so modes 8 and 9 come only from the ctor).
5. **Larva drop timer** `0x004d7ae0`, only while no alien is in (`0x004da780`: `+0xb8` or `+0xf4` non-empty). See below.
6. **Clamps**: x > 560 → 560; x < 10 → 10. If y > **355**: y = 355, vy = 0 (the floor).
7. **Splash timer** `+0x180`: if > 0, n = 8 while > 35, else 5; **RNG** `r % n`; on 0, **RNG** `r % 60` twice and a bubble at (wx + 55 − r1, wy + 55 − r2) (`0x00538ac0`); then timer −= 1. When the timer is 0: y < 95 → y = 95.
8. **Edge steering**: x > 535 and vx > 0.1 → vx −= 0.1; x < 15 and vx < −0.1 → vx += 0.1.
9. **Gravity**: if y < 355: vy += 0.4.
10. **Animation** `0x004d7b40`: if the mouth timer > 0: timer −= 1, cel = 9 − timer / 2. Else as the Starcatcher: vx ≥ 1 → counter (+1) mod 20, cel = counter / 2; vx ≤ −1 → (−1) mod 20, cel / 2; otherwise (+1 if vx > 0, else −1) mod 40, cel = counter / 4. Then `+0x108 > 100` → cel 4 (never for a Guppycruncher); a missile on it steps the crosshair (`0x004d7020`).
11. **Integrate**: div = `+0x178` (with byte `+0xf6` set: 1.5 while `+0xf8` ≠ 0, else 0.3; never set). x += vx / div, y += vy / div.
12. Widget position update.

`traced` by `tank_3_larva_click` (`tank3-1_larva_01`: two Guppycrunchers swimming, chasing, eating guppies and one starving, 5929 ticks with the app RNG compared every tick). The first replay diverged on the reroll while the mouth was open (the old sim had no `+0x1a4`) and on the `r & 7` mode. The swim-mode table, the 560/355 clamps and the jump are `static`: the recording doesn't single them out, but it stays exact with them.

### Hunger countdown (`0x004d6ef0`)

If `+0x11c == −1`: hunger −= 1. If hunger equals `threshold + 4` (= 304 with threshold 300): start colour fade (`0x004d6920`). Clamp at −1000.

`static` (decoded from bytecode; hunger decrements by 1 when `+0x11c == -1`; fade starts at hunger == threshold+4 == 304).

### Starving check (`0x004d69d0`)

- VT mode (`+0xac ≥ 0`): never starves (return false).
- Challenge mode (`board+0x880 ≠ 0`): types 7/8/9 starve at hunger ≤ −4320; other types at ≤ −2160.
- **Normal Adventure: starves at hunger ≤ 0** (at `0x004d6a20`: `cmp [ecx+0x9c], 0 / setle`).

`static` (all three paths — VT, challenge, and normal Adventure — decoded from the bytecode at `0x004d69d0`; normal Adventure threshold hunger ≤ 0 verified at `0x004d6a20`).

### Guppy chase (`0x004efad0`)

1. **FindPrey** `0x004ea840` (with `+0xf0` = 0): over the guppy list (`board+0xa0`), guppies with stage `+0x1a0` == 0, `+0xac` < 0 and `+0x120` ≤ 0 (the respawn grace). d = dx² + dy² with dx = trunc((gx + 40) − (x + 40)), dy likewise; the first with the strictly smallest d wins. If d < 10000: `0x004d6b00(150)` (does nothing: byte `+0x104` is 0) and `+0xf8` = 100. **No RNG.**
2. If chase timer `+0x194` ≥ 5 and there is prey: timer = 0 and **x steering** with fx = x + 40 against the prey's widget x (gx):
   - hunger > 300: fx > gx + 48 → vx −= 0.8 while vx > −2.5; fx < gx + 24 → vx += 0.8 while vx < 2.5; else fx > gx + 36 → vx −= 0.6 while vx > −1.5; fx < gx + 36 → vx += 0.6 while vx < 1.5.
   - hunger ≤ 300: the outer zones step 1.5 up to ±4.0; the inner ones step 0.8 up to ±2.5.
   There is **no y steering**.
3. No prey: not busy, done.
4. **Jump**: if y + 40 < gy + 160 (240 for prey taller than 80), y + 40 > gy − 20, gx < x + 40 < gx + 80, and y ≥ 355 (on the floor): `+0xf8` = 100, `0x004d6cc0` (cosmetic), **vy = −14.0**.
5. **Bite** `0x004ea9f0`. Busy.

`traced` by `tank_3_larva_click` (FindPrey and the non-hungry steering: two Guppycrunchers hunting guppies). The hungry steering (hunger ≤ 300) and the jump are `static`.

### Bite (`0x004ea9f0`)

With `+0xf0` = 0, over the guppy list in order, for guppies with `+0xac` < 0 and `+0x120` ≤ 0. The mouth is (x + 40, y + 40):
- **Eat box** gx < mx < gx + 80, gy + 10 < my < gy + 70, and stage 0: Eat (slot 77) with the guppy, then the guppy's slot 87 (`1`: removed, no corpse). If the mouth timer is 0: `0x004d6cc0`, timer = **12**. Stop.
- Otherwise, if the mouth timer is 0 and the **approach box** gx < mx < gx + 80, gy − 20 < my < gy + 160 holds, stage 0: timer = **20** (the mouth opens), `0x004d6cc0`. Stop.

`traced` by `tank_3_larva_click` (eats and the mouth timer gating the reroll). The hungry steering branch and the jump are `static` (not singled out).

### Larva drop timer (`0x004d7ae0`)

Runs only while no alien is in (step 5 above). Counter `+0x1a8` increments; when it reaches interval `+0x1ac` (`0x004d7100`; in Virtual Tank other rules):
1. Reset counter to 0.
2. Gate (`0x004d6bd0`): in challenge mode, only drop if hunger > 0. In normal Adventure, always pass.
3. Drop a Larva (`0x005445a0`) at `(widget_x + 4, widget_y − 10)`.

The `AddBeetle` function (`0x005445a0`) allocates `0x178` bytes, calls the Beetle ctor (`0x004ead40`) with (x, y), then `AddGameObject(beetle, 0)`, widget add, `RebuildZOrder`. The Beetle ctor's RNG draws are not yet examined.

**The Larva drop is timer-based, not per-eat.** Eating only restores hunger; the Larva appears independently on the timer.

`static` (timer function at `0x004d7ae0` and gate at `0x004d6bd0` decoded from bytecode; AddBeetle at `0x005445a0` verified — alloc 0x178, Larva ctor with 1 phantom draw, AddGameObject(0) to `+0xc8`, no shadow, no splash).

## Eat (slot 77 @ `0x004d7ca0`)

Called with the eaten guppy as argument, from the bite, before the swim and reroll steps.

1. `was_hungry_look = 0x004d6f30()` (hunger < 301, fade 0).
2. `0x004d6a30(0)`: `+0xf8` = 0, `board+0x4ee` = 1 (a fish has eaten). Its hunger floor applies only in Virtual Tank/challenge.
3. `+0xf8` = 100. VT: `0x004d6f90`.
4. **Chomp** `0x00538560(byte +0x104 = 0)`: if `CHOMP` is off its 3-tick gap, **RNG** `r % 3` (0 → `CHOMP2`).
5. **hunger += 1000**, cap **1400**.
6. If gore is on (`app+0x882`) and the victim isn't type `0x1c`: **RNG** n = `r % 3 + 2`, then per piece **RNG** y = `r % 20 + 15 + gy`, **RNG** x = `r % 20 + 15 + gx`, and an effect shot of kind 1 at (x, y) (`0x005436f0`, which draws too), the same burst as the Carnivore's.

`traced` by `tank_3_larva_click` (eats at hunger < 900, the chomp/gore draws in the app stream). The hungry-look recovery is `static`.

## Death

### Starvation

The behaviour step calls `0x004f2890` with arg 1 when the starving check returns true: the `DIE` sample, **Remove** `0x004f2740(0)` (below, shadow kept), then `AddDeadFish` of **kind 9** with the x, y and vx of that moment and vy 0.0, as for the Starcatcher. The corpse is updated in the same tick (life 124 in the first snapshot). It follows the kind-8 rules: life counts down below y **365**, y clamps at **370**. No RNG.

`traced` by `tank_3_larva_click` (one Guppycruncher starves at tick 5325: corpse life, the 365 floor and the 370 clamp).

### Remove (`0x004f2740`)

Used by starving (`false`), being eaten (slot 75, `true`: shadow deleted) and Shrapnel. Detach the missile, remove from the WM, registry and `board+0xc4`, `board+0x47c += 1`. Then, on **3-1** (`0x00537bb0(3, 1)`), whatever the hunger (unlike the Starcatcher's chain), `ShowMessage` in this order:
1. if one-time byte `0x26` is set: "Try luring small guppies down to your guppycrunchers!", id `0x27`;
2. if byte `0x25` is set: "Guppycrunchers and carnivores share the same diet!", id `0x26`;
3. "Warning! Your guppycruncher has died!", id `0x25`.

`traced` by `tank_3_larva_click` for the first death's warning (id `0x25`). The later lines and the counter are `static`.

### Remove (slot 75 @ `0x004f3ef0`)

Called when eaten by an alien. Detach missile at `+0x98`, remove from WM and `board+0xc4`. If the argument is true: delete the shadow.

`static`.

### Eaten by an alien

Types 5–10 are always prey (`alien-sylvester.md#31-nearest-prey-0x004e8b60`). The alien calls slot 75 → remove(true): no corpse, shadow deleted.

`static`.

### Killed by Shrapnel

A Shrapnel bomb walks `board+0xc4` (Grubbers) after the guppies, Oscars, Ultravores, Gekkos and Pentas, and calls `0x004f2890(1)` on the first one whose widget box (70 px) holds the bomb centre (`pet-shrapnel.md#contact`). That is the starvation death with the argument set: **`DIE`** (`0x117`), remove (`0x004f2740(0)`, with the 3-1 chain), then the kind-9 `DeadFish` corpse at the int position, which updates the same tick.

`traced` (`tank_3_shrapnel_grubbers`: the bomb kills the Grubber at capture tick 8171; the Grubber list, its corpse, the 3-1 message and the Larvae are compared).

### Killed by a missile

PickTarget (`alien-kind5.md#61-target-choice-0x004e8df0-and-steering-0x004ff4e0`) takes Grubbers (type 9) like any other fish: farthest from the alien, `+0x98` set to the missile. While a missile is on it, the animation step (`0x004d7b40`) ends with `0x004d7020`: `+0x90 = (+0x90 + 1) % 20`, the crosshair counter. A hit calls `0x004f2890(1)`, the same death as starving or a Shrapnel bomb: `DIE`, remove (missile detached first, the 3-1 chain), kind-9 corpse. A redirected kind-1 ball tests Grubbers after Ultravores (`alien-kind6.md` §6.5).

`traced` (`tank_3_grubber_missiles`: `tank3-5_grubber_missile_01`, kind-6 volleys target and kill both Guppycrunchers; the list, `+0x98`, `+0x90` and the corpses are compared). The redirected-ball hit is `static`.

### Revived by Angie

`0x005454f0(wx)` builds `new Grubber(wx)` through the same ctor (`0x004ea740`, 5 draws, see Construction: its y is a fresh `r % 5 + 360` and isn't set to 65 as in a purchase), adds it to `+0xc4` and the widget list, gives it a shadow (`0x00544800`, 1 draw) and rebuilds the z-order. 6 app draws in total, no facing.

`traced` (`tank_3_angie_revivals`).

## Clicks

`+0x55` = byte `0x005e8f14` (0), so the widget manager doesn't deliver mouse events. Clicks pass through.

`static`.

## Drawing (slot 26 @ `0x004e1bf0`)

The image is **`IMAGE_GRUBBER`** (80×80 per cel, 10 cols × 5 rows, 800×400 px): row 0 = swim, row 1 = hungry swim, row 3 = the corpse (`confirmed`, see Dead fish), rows 2 and 4 not identified (`static` — the 10×5 grid confirmed by asset browser). Src rect: (cel × 80, row × 80, 80, 80). **Never mirrored** (`sprite-variants.md`: Grubber at `0x004e19f0` always passes mirror flag 0). Direction shows only in the cel order (the animation runs backwards when moving left, as with the Starcatcher).

The hungry fade overlay, missile overlay and hungry marker follow the same pattern as the Starcatcher. A missile on it (`+0x98`) draws `IMAGE_CROSSHAIR` cel `+0x90 / 4` additive over the body (`confirmed`: `tank_3_5_kind6_frames_match_original`, `tank_3_5_redirect_frames_match_original`).

**Shop icon**: `IMAGE_SCL_GRUBBER`, 8 cels × 1 row, animated (`shop-bar.md#button-art`, col offset (8, 1)).

**Dead fish**: `IMAGE_GRUBBER` **row 3** (src y 240; `DeadFish` kind 9 in `0x004de030`), not row 2 as first written. While life ≥ 90 and cel < 5 it is drawn at alpha 255 tinted (250 + c, 215 + 8c, 95 + 32c), c = cel, with no sink (`static` for the tint); after that the normal sinking/fading corpse path. Row 3 `confirmed` by `tank_3_5_redirect_frames_match_original` (frames 16–19, `visual-check-tanks-2-3.md` fix 18).

`static` (sprite grid confirmed by asset browser; mirroring confirmed from `sprite-variants.md`).

## Interactions

- **Pets**: Shrapnel bombs kill Grubbers (`0x004f2890`, traced above). Angie revives them (`0x005454f0`, traced above). Gumbo's lure and Wadsworth's shelter interactions with Grubbers are unknown.
- **Food**: Grubbers never look at the food list.
- **Aliens**: always valid prey (types 5–10, `alien-sylvester.md`). Hunger frozen with aliens present.

`static`.

## RNG summary

| When | Stream | Draws |
|---|---|---|
| Purchase tick | app | x, y, divisor, hunger, mode, interval, shadow, splash (8) |
| Reroll (every 21st tick, mouth shut) | app | `%10`; on 0, `& 7` |
| Splash timer ≥ 1 | app | `% n`; on 0: `%60` x, `%60` y (+ AddBubble global) |
| Eat | app | chomp `%3` (when off its gap); gore `%3 + 2`, then per piece `%20` y, `%20` x and the effect shot's draw |
| Larva drop | app | 1 phantom draw (Beetle ctor; result discarded) |
| Hunger, chase, bite, death, remove | — | none |

`static` (purchase draws verified from bytecode; Beetle ctor confirmed as 1 phantom draw; gore draws per sprite still `static`).

## Open questions

- ~~Beetle ctor RNG draws~~ → **Resolved**: 1 phantom app draw (result discarded). See `larva.md#construction`.
- ~~The exact starving threshold in normal Adventure mode~~ → **Resolved**: hunger ≤ 0 (at `0x004d6a20`).
- ~~Revival of a Grubber by Angie (`0x005454f0`): the exact draws~~ → **Resolved**: 5 ctor + 1 shadow (see Revived by Angie).
- The field `+0xf0` in FindPrey: what sets it to non-zero. `static`.
