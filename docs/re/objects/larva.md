# Larva (`Sexy::Larva`, type `0x1d`)

Class `Sexy::Larva`, vtable `0x00596ad4`, board list `+0xc8`, object size `0x178`. A Larva is **not a `Fish`**: it derives from `GameObject` directly (like `Sexy::Penta`, `board.md#class-hierarchy`). It has its own Update (slot 22 @ `0x004f2930`) and Draw (slot 26 @ `0x004d7ea0`).

The Larva is the intermediate currency in the tank-3 economy chain. The **Guppycruncher** drops Larvae on a timer (`guppycruncher.md#larva-drop-timer`). The **Beetlemuncher** eats them and drops $500 coins (`beetlemuncher.md#eat`). Players can also **click** a Larva directly for a smaller reward ($150).

**Slot numbering** is 0-based (Ghidra's `vfunctionN` = slot `N - 1`).

**Offsets** are raw `this`-relative.

RNG: `r` = app stream `MTRand::NextNoAssert` @ `0x0040aeb0`.

`static`.

## Slot overrides

Compared with `GameObject` (vtable `0x00596844`, 81 slots):

| Slot | Larva | Role |
|---|---|---|
| 0 | `0x004f0180` | destructor |
| 22 | `0x004f2930` | **Update** |
| 26 | `0x004d7ea0` | **Draw** |
| 54 | `0x004d7ed0` | **mouse-down** (click to catch) |
| 70 | `0x0051a440` (no-op) | census counter: none |
| 72 | `0x004d68d0` | get position |
| 75 | `0x004ec5f0` | **remove** (jmp `0x004d9570`) |
| 76 | `0x00519120` | no-op |
| 77 | `0x0051a440` (no-op) | eat: none (passive object) |
| 80 | `0x004d7df0` | **sync** (serialise fields) |

`static` (all slot addresses verified against the vtable at `0x00596ad4` in the binary).

## Fields

| Offset | Type | Meaning | Initial value |
|---|---|---|---|
| `+0x30`, `+0x34` | int | widget x / y | `trunc(x)`, `trunc(y)` |
| `+0x38`, `+0x3c` | int | width, height | 72, 72 |
| `+0x55` | byte | widget mouse-visible | 0 (invisible at spawn) |
| `+0x7c` | byte | mouse-interaction flag | 0 |
| `+0x88` | ptr | app pointer (`[+0x88]+0x730` = Board, `+0x87c` = game mode) | set by `GameObject::GameObject` |
| `+0x8c` | int | type | **`0x1d`** (29) |
| `+0x158` | double | **x** | spawn x |
| `+0x160` | double | **y** | spawn y |
| `+0x168` | double | **rise speed** | **1.0** |
| `+0x170` | int | **animation counter** (cel = counter % 10) | 0 |
| `+0x174` | byte | **caught flag** (0 = rising, 1 = caught/flying off) | 0 |
| `+0x175` | byte | **suppress auto-reveal** | 0 |

`static` (field layout and initial values verified from the ctor bytecode at `0x004ead40` and the sync function at `0x004d7df0`).

## Construction (`Larva::Larva(x, y)` @ `0x004ead40`)

1. `GameObject::GameObject` (`0x004e9cb0`). No RNG.
2. `+0x158` (x) = `(double)arg_x`; `+0x160` (y) = `(double)arg_y`.
3. vtable = `0x00596ad4`.
4. type `+0x8c` = `0x1d` (29).
5. Widget x = `trunc(x)`, widget y = `trunc(y)`.
6. Size 72 x 72 (0x48).
7. `+0x55` = 0 (mouse-invisible); `+0x7c` = 0.
8. **1 phantom app RNG draw** (`MTRand::NextNoAssert`): the result is discarded.
9. `+0x168` = **1.0** (rise speed, loaded via `fld1`).
10. `+0x170` = 0 (animation counter).
11. `+0x174` = 0 (caught flag, byte).
12. `+0x175` = 0 (suppress auto-reveal, byte).

**1 app draw** (phantom). The ctor does not set up a shadow or splash.

`static` (ctor bytecode at `0x004ead40` decoded directly from the PE; `GameObject::GameObject` at `0x004e9cb0`, `MTRand::NextNoAssert` at `0x0040aeb0`, `fld1` for the 1.0 constant all verified).

## Spawn (`Board::AddBeetle` @ `0x005445a0`)

Called from the Guppycruncher's Larva drop timer (`guppycruncher.md#larva-drop-timer`) with `(widget_x + 4, widget_y - 10)`.

1. Allocate **`0x178`** bytes.
2. `new Larva(x, y)`: 1 phantom draw (above).
3. `AddGameObject(larva, 0)` (`0x00542ee0`): appends to `board+0xc8`.
4. Widget manager add (board `+0x10`, slot 3).
5. `RebuildZOrder`.

**No shadow. No splash.** Total: **1 app draw** (the phantom draw from the ctor).

`static` (AddBeetle bytecode at `0x005445a0` decoded; alloc 0x178, Larva ctor call, AddGameObject arg 0, WM add, RebuildZOrder all verified).

## Per-tick update (slot 22 @ `0x004f2930`)

0. Return if the board's app pointer (`[board+0x730]`) is null or paused (`+0x94 != 0`).
1. **PreUpdate** `0x004f22c0` (generic timers).
2. **Auto-reveal**: if `+0x55 == 0` (mouse-invisible) and y < **320.0** (constant at `0x00598f88`) and `+0x175 == 0`: set `+0x55 = 1` (mouse-visible), `+0x7c = 1`.
`traced` by `tank_3_larva_click` (`+0x55` compared every tick: a Larva clicked at y 342 stayed rising and only became clickable at y < 320).

3. Branch on **caught flag** `+0x174`:

### Rising state (`+0x174 == 0`)

4. `y -= rise_speed` (+0x168 = **1.0** px/tick).
5. If `y < 64.0` (constant at `0x005c3d50`): **remove** via `0x004d9570` (WM remove, board remove, list remove) and return.
6. If `x > 530.0` (constant at `0x00598f80`): clamp `x = 530.0`.
7. Fall through to **post-update**.

`traced` by `tank_3_larva_click` (rise of 1 px a tick; three Larvae escaped at the top).

### Caught state (`+0x174 != 0`)

Entered when the player clicks the Larva (see **Mouse-down** below). The Larva drifts toward the upper-right corner and off-screen.

4. **x eases toward 550.0** (`0x00598f78`, divisor 7.0 at `0x00596750`): if `x < 550`, `x = x + (550 − x) / 7`; if `x > 550`, `x = x − (x − 550) / 7`; equal, no change. Both branches are `x += (550 − x) / 7`.
5. **y eases toward 30.0** (`0x005966b0`) the same way: `y = y + (30 − y) / 7` below 30, `y = y − (y − 30) / 7` above.
6. If **`widget_y`** `+0x34` `< 40` (0x28): **remove** via `0x004d9570`, then:
   - Increment `[+0x88]+0x730]+0x4a8` by 1 (Larva-caught counter on the board).
   - Add money: **$150** normally, **$7** in the Virtual Tank. The amount is returned by `0x004d7e60`: `([+0x88]+0x87c != 5) ? 150 : 7`, i.e. the game mode `app+0x87c` (`+0x88` is the app). Money goes through `0x0053c1e0` (`coin.md#collecting`: `+0x3f0` capped at 9,999,999, plus the earnings total `+0x460`).
   - Return (no widget sync, no animation step).
7. Otherwise fall through to **post-update**.

The widget test reads `+0x34`, which the previous tick's post-update set, not this tick's new y. So the Larva banks on the update after its synced widget y first drops below 40.

`traced` by `tank_3_larva_click` (two caught Larvae eased to (550, 30) and banked: $150 each, `board+0x4a8` 0 → 1 → 2, both compared). An earlier version of this section had `y = y + 7 / (30 − y)` and "x accelerates past 550". The disassembly (`0x004f2a38..0x004f2a84`: `(y − 30) / 7` subtracted, and the mirrored form below 30) says both axes ease by a seventh; the decompiler's `dVar5` there is the 7.0 loaded before the branch.

### Post-update (both states)

8. **Widget position**: truncate x and y to ints, call slot 41 (widget SetPosition).
9. **Animation**: `+0x170 = (+0x170 + 1) % 10` (via `0x004d7e80`).

**Implementation status:** the sim implements every step (`Larva::update`, returning keep / escaped / banked; the board removes the Larva and, when banked, bumps `Board::larvae_caught` and adds $150). It runs after the carnivores and before the Beetlemunchers; the app draws `Larva::cel()`. A Larva dropped this tick by a Guppycruncher updates in the same tick (the original also updates objects on their creation tick, `board.md#update-order`), so its first drawn cel is 1. The sim has no Virtual Tank yet, so it always banks $150.

`traced` by `tank_3_larva_click` (`tank3-1_larva_01`: x, y, widget, `+0x55`, `+0x174`, the counter `+0x170` and the board's `+0x4a8` and money compared each tick over five Larvae). The x clamp at 530 and the $7 Virtual Tank amount are `static` (no Larva went past x 530; no Virtual Tank).

## Mouse-down (slot 54 @ `0x004d7ed0`)

The Larva starts mouse-invisible (`+0x55 = 0`). Once it rises above y 320 (the auto-reveal check in Update), it becomes clickable.

On click (arg3 >= 0, a left click):
1. Set `+0x174 = 1` (caught flag): triggers the caught-state branch in the next Update.
2. Play the coin "points" sound through `0x005383d0`, the same helper a silver or gold coin uses (`coin.md#collecting`): if sample **`0x12c`** (300) is off its 3-tick cooldown (`0x005381f0(300, 3)`), **1 app draw** `r & 3` picks the variant.

A right click (negative count) forwards `(wx + mx, wy + my)` to the board's right-click `0x0053bfb0`.

Nothing clears `+0x55` after the catch, so a caught Larva still takes clicks: another click sets the flag again and replays the sound (one more draw if off cooldown). The alien-wave helper `0x00539ad0` sets `+0x55` on guppies, breeders and some pets only, not on Larvae, so Larvae stay clickable during an attack, and a click on one is not a shot (only coins re-dispatch to the board).

Our sim (`Board::click_larva`) checks Larvae after shop, pets, pearls and coins (all in front), skips the point if a Breeder covers it (Breeders are in front), and checks them before potions and guppies (behind). With aliens present it checks them after the coins and before the shot.

`traced` by `tank_3_larva_click`: a click on a Larva still below y 320 did nothing to it (the click went through to the tank behind); a single click and a double click (90 ms apart) each caught one, with the points-sound draw in the app stream compared every tick. The z-order against Breeders, pets and potions, and clicks during an alien attack are `static` (not in the recording).

## Remove (slot 75 @ `0x004ec5f0`)

A direct jump to `0x004d9570`:
1. Remove from widget manager (`[board->+0x730]+0x10`, slot 4).
2. Remove from board registry (board vtable slot 34).
3. Remove from the Larva list.

Called by Update (rising past the top, or caught and off-screen) and by the Beetlemuncher's bite check (when a Beetlemuncher eats the Larva).

`traced` for the Beetlemuncher bite (`tank_3_gekko_larva`: Larvae removed on the original's tick, no resync) and for escapes and banking (`tank_3_larva_click`). Slot 75 is `jmp 0x004d9570`.

## Drawing (slot 26 @ `0x004d7ea0`)

1. Pre-draw call `0x004d6ae0`.
2. Cel = `+0x170` (animation counter, 0..9).
3. Image from global pointer `[0x005e8e60]`, which the loader (`0x0050a4b4`) fills from `"IMAGE_MONEY"` (`0x0059cbdc`), not a beetle sheet.
4. `DrawCel(g, image, 0, 0, col = cel, row = 5)`: column = the counter (0..9), row 5 of the 10 × 6 money sheet, the beetle row.

The widget is 72 x 72.

**Never mirrored.** Direction is not shown (the Larva rises vertically).

`confirmed` by the frame diff `tank34_economy_02` (frames 0–5: the Larva matches pixel for pixel). The image global's resource name was read with CE. An earlier reading called it `IMAGE_BEETLE`, 5 × 2, which doesn't exist in `resources.xml` and drew nothing.

## Sync (slot 80 @ `0x004d7df0`)

Serialises, in order:
1. Base `GameObject` fields (call `0x004d6330`).
2. `+0x158` (x, double).
3. `+0x160` (y, double).
4. `+0x168` (rise speed, double).
5. `+0x170` (animation counter, int).
6. `+0x174` (caught flag).
7. `+0x175` (suppress auto-reveal).

`static` (sync bytecode decoded; field offsets and types verified).

## Interactions

- **Beetlemuncher**: chases and eats Larvae. The Beetlemuncher's FindPrey (slot 85, `beetlemuncher.md#find-prey`) iterates `board+0xc8` and only targets Larvae with `+0x174 == 0` (not caught). On a bite, the Larva is removed (slot 75). No money is awarded for a Beetlemuncher eating a Larva; the reward comes from the Beetlemuncher's coin drop.
- **Player clicks**: set `+0x174 = 1` (caught), worth $150 on removal. A caught Larva is no longer prey (the bite check `0x004ea590` also skips `+0x174 != 0`).
- **Shrapnel**: bombs iterate `board+0xc8` but the Larva has no die function, so Shrapnel likely does not affect Larvae. `static`.
- **Aliens**: Larvae are not prey (type `0x1d` is not in the 5-10 range for `NearestPrey`).

`traced` for the Beetlemuncher (`tank_3_gekko_larva`) and player clicks (`tank_3_larva_click`). The Shrapnel and alien lines are `static`.

## RNG summary

| When | Stream | Draws |
|---|---|---|
| Spawn (AddBeetle) | app | 1 phantom draw (ctor), result discarded |
| Click (mouse-down) | app | 1 draw `r & 3` if sample `0x12c` is off cooldown (coin sound) |
| Rising, caught flight, remove | - | none |

The Larva itself consumes **1 app draw** on its creation tick and **none** in its updates. Each click on it can cost one more draw through the coin sound.

`static`.

## Lifecycle summary

1. **Spawn**: Guppycruncher's timer fires → `AddBeetle(wx+4, wy-10)` → Larva at the Guppycruncher's y (near floor ~359), rising.
2. **Rise**: y decreases by 1.0/tick. Invisible for the first ~40 ticks (until y < 320).
3. **Visible**: mouse-clickable. Beetlemuncher can chase and eat it.
4. **If eaten by Beetlemuncher**: removed instantly (slot 75). The Beetlemuncher drops a $500 coin on its own timer.
5. **If clicked by player**: `+0x174 = 1`, sound plays, Larva drifts to upper-right, removed when widget_y < 40, player gets $150.
6. **If neither**: continues rising until y < 64 (~295 ticks from a floor spawn), then removed with no reward.

Total visible window: ~256 ticks (y 320 to y 64) at 1.0/tick.
