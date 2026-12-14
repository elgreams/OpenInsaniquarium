# Alien kind 8: Bilaterus (`Sexy::Bilaterus`, type `0x17`, board list `+0xf4`)

Status: per section. Ghidra reads of the target build (rewritten 2026-12-07), then replayed against `tank4-2_bilaterus_03` (2026-12-08). What that recording covers is `traced` (`tank_4_bilaterus`): the worm and debris lists are compared on every tick and never re-synced. Wandering, pet and Stanley damage, and pair kind 12 are still `static`. Addresses are inner-PE VAs. Offsets are raw `this`-relative. Notation is as in `alien-sylvester.md`:
- `r` is one app `MTRand` draw (`0x0040aeb0`), so `r % n` means `rand(n)`.
- `grand()` is the global `Sexy::Rand` (`0x0040f9e0`).
- A "tick" is one logic update.

This rewrite replaces an earlier draft. That draft wrongly gave the Bilaterus a `BoxingGlove` attack (it is Walter's, §14), said clicks don't damage it (they do, §10), and treated the `+0xf4` entries as segments (they are whole worms, §1).

## Summary

The Bilaterus is a worm made of 8 widgets: two heads (each 80×80, each with its own 100 HP) and 6 bones between them.
- **Movement:** only the **lead** head steers. It chases the nearest fish, or wanders when there are no fish. The bones and the other (**tail**) head follow in a chain.
- **Flip:** every 1000 ticks the two heads swap roles.
- **Attack:** the lead head and the bones **eat** fish they touch, the way an alien does. There is no punching.
- **Damage:** clicks, Stanley's balls and pets all damage the current lead head.
- **First head dies:** it bursts into a debris piece, and the worm flips so the other head leads.
- **Second head dies:** the whole worm bursts (7 debris pieces, gore) and drops a diamond.

`static`.

## 1. Objects and fields

`traced` (`tank_4_bilaterus`) for the offsets the capture decodes: worm `+0x15c`/`+0x164`/`+0x16c`/`+0x170` and every head and bone field the harness reads. The rest is `static` (RTTI, ctors `0x004fe000` / `0x004ee210` / `0x004edd30`, `Board::AddGameObject` `0x00542ee0`).

Bilaterus inherits `Widget → GameObject → Bilaterus`, not `Alien`. Three classes are involved:

| Class | Vtable | Size | On a board list? | Own `Update` (slot 22) |
|---|---|---|---|---|
| `Bilaterus` | `0x00598b94` | `0x178` | yes: `+0xf4` (type `0x17`) and the master set `+0x104` | `0x004fe250` (§4) |
| `BilaterusHead` | `0x005976cc` | `0x208` | **no**: a widget-manager child only | no-op `0x0046e310` |
| `BilaterusBone` | `0x0059757c` | — | **no**: a widget-manager child only | no-op `0x0046e310` |

So **one `+0xf4` entry is one whole worm.** Its heads and bones are moved, and their bites run, only from inside the Bilaterus's own update. Every pet and missile routine that walks `+0xf4` reaches the lead head through `entry+0x158` (§11).

The lead head moves the Bilaterus widget to its own truncated position every tick (§5). So a pet that aims at "`b.wx + 40`" is aiming at the lead head's centre. The Bilaterus ctor does not set the worm widget's size.

**Bilaterus fields:**

| Offset | Meaning | Initial |
|---|---|---|
| `+0x8c` | type `0x17` | |
| `+0x55` | mouse-visible byte | 0 |
| `+0x158` | lead head | head A |
| `+0x15c` | tail head (0 once a head is lost) | head B |
| `+0x160` | `std::vector` of the 6 bones; index 0 sits next to the lead head | |
| `+0x164` | byte: one head already lost | 0 |
| `+0x168` | 8 (`guess`: the alien kind) | 8 |
| `+0x16c` | warp-in counter | 15 |
| `+0x170` | flip clock | 0 |

**Head fields** (doubles unless noted):

| Offset | Meaning | Initial |
|---|---|---|
| `+0x158` | owner | |
| `+0x15c` | byte: "left of bone 5", written by the flip | 0 |
| `+0x15d` | byte: "just flipped" (blocks a turn for one tick) | 0 |
| `+0x15e` | byte: **lead** | A 1, B 0 |
| `+0x160` | int: which head (0 = A, 1 = B; picks the debris kind) | A 0, B 1 |
| `+0x168`, `+0x170` | x, y (top-left of the 80×80 box) | spawn (x, y) |
| `+0x178`, `+0x180` | vx, vy | 0 / −0.1 (ctor draw), −0.5 |
| `+0x188`, `+0x190` | wander target vx, vy | 0, 0 |
| `+0x198` | speed divisor | 0.8 |
| `+0x1a0` | facing: the last non-zero vx (§7) | ±1.0 |
| `+0x1a8` / `+0x1b0` | y max / y min | 370 / 95 |
| `+0x1ac` / `+0x1b4` | x min / x max | 10 / 540 |
| `+0x1b8` | int: wander mode, 0..9 | `r % 10` |
| `+0x1bc` | int: wander tick count (no reader found) | 40 |
| `+0x1c0` | int: wander re-roll clock | 0 |
| `+0x1c4`, `+0x1c8` | int: animation counter, cel | 0 |
| `+0x1cc` | int: turn timer, ±20 → 0 | 0 |
| `+0x1d0` | int: hit flash / click cooldown | 0 |
| `+0x1d4` | int: bite delay | 100 |
| `+0x1d8` | health | 100.0 |
| `+0x1e0`, `+0x1e8` | follow: leader x, y | 0 |
| `+0x1f0`, `+0x1f8` | follow: target vx, vy | 0 |
| `+0x200` | int: follow resample clock | 12 |

**Bone fields:**

| Offset | Meaning | Initial |
|---|---|---|
| `+0x158` | owner | |
| `+0x15c` | int: index 0..5 | |
| `+0x160`, `+0x168` | x, y | spawn (x, y) |
| `+0x170`, `+0x178` | vx, vy | 0 / −0.1, −0.5 |
| `+0x190` | divisor | 0.8 |
| `+0x198` | facing | ±1.0 |
| `+0x1a0` / `+0x1a8` | y max / y min | 370 / 95 |
| `+0x1a4` / `+0x1ac` | x min / x max | 10 / 540 |
| `+0x1b8` | int, negated by the flip (`guess`: animation phase) | 0 |
| `+0x1bc` | int: hit-flash timer, counts down; drawn as white alpha `· 25` (§16.4; writer not found) | 0 |
| `+0x1c0` | int: bite delay | 100 |
| `+0x1c8`, `+0x1d0` | leader x, y | 0 |
| `+0x1d8`, `+0x1e0` | target vx, vy | 0 |
| `+0x1e8` | int: resample clock | 12 |

## 2. Spawn (`Board::AddAlien` @ `0x00545620`, kind 8)

`traced` (`tank_4_bilaterus`) for the spawn and warp-in (4-2 waves 1 and 2). The warning text and the re-rolls are `static`.

1. Global `0x005e8f18 = app+0x484 − 216`. This is the same as for every kind; only the Virtual Tank uses it.
2. `new Bilaterus(x, y)` (§3), with 11 app draws. The ctor also adds the two heads and six bones to the widget manager as it creates them.
3. Warp-in `0x004edc70`: `new Warp(lead.wx − 10, lead.wy − 70)`. It goes on list `+0xf0` and is brought to front. No RNG (`alien-sylvester.md` §7.2).
4. Add the Bilaterus to the widget manager, then `AddGameObject` → `+0xf4` and the master set.
5. **No shadow** is made (unlike aliens).
6. `0x00539ad0(0)` and `Board::RebuildZOrder`, as for aliens.
7. **No arrival sample** from `AddAlien` for kind 8. The ctor plays `0x131` itself.

**Spawn cost: 11 app draws, no global draws.**

**Warning message** (`static`, corrected 2026-12-07 from the string xrefs): at countdown 275, kind 8 shows **"ALIEN SIGNATURE TYPE-II DETECTED"** (`0x5a8810`, pushed at `0x005487d4`). The earlier claim that kind 8 shows "FOURTEEN ALIEN SIGNATURES DETECTED" was wrong. That string (`0x5a88b4`, pushed at `0x548734`) is for 4-4's pair kinds 9–12 while byte `board+0x4de` is clear, and "JUST KIDDING. ONLY TWO!" (`0x5a87a8`, `0x548a09`) follows at countdown 100 on 4-4, setting `+0x4de`. Other pair waves show "MULTIPLE ALIEN SIGNATURES DETECTED" (`0x5a87c0`).

**Re-rolls after the spawn** (`static`, `Board::Update`; `alien-pairs.md` §5): 4-1 and 4-2 keep their kind. 4-3: odd → 4, even → 10. 4-4: odd → 8, even → 11. 4-5: `r % 5` < 2 → 10, 2–3 → 11, 4 → 8. Mode 4 with more than 4 waves turns kind 8 into 12.

## 3. Construction and its RNG

`traced` (`tank_4_bilaterus`): the head modes (4 and 5 in both waves), the parities and the start flip all match. Read from `0x004fe000`, head `0x004ee210`, bone `0x004edd30`).

All eight parts start at the spawn point (x, y), with widget = (trunc x, trunc y) and size 80×80. They spread out from there through the follow rules (§6). App draws, in this order:

1. **Head A** (`lead = 1`):
   - `r`: even → vx = −0.1 and facing = −1.0. Odd → vx = 0 and facing = +1.0.
   - `r % 10` → wander mode.
2. **Head B** (`lead = 0`): the same two draws.
3. **Bones 0..5**, in order, one draw each: even → vx = −0.1 and facing = −1.0.
4. **Final draw** `r`:
   - even → **flip** (§9). That swaps A and B, so B leads, and plays `0x131`.
   - odd → just `PlaySample(0x131, 3, 1.0)`.

**Total: 11 app draws** (2 + 2 + 6 + 1; the earlier "10" was a counting slip, re-checked in the three ctors 2026-12-07). Both heads start with vy = −0.5, and so do the bones.

## 4. `Bilaterus::Update` (slot 22 @ `0x004fe250`)

`traced` (`tank_4_bilaterus`) outside the Virtual Tank. Step 2 is `static`.

The worm's own widget stays at (0, 0) from the ctor until the lead head moves it, on the first tick after the warp-in (`traced`, `tank_4_bilaterus`).

Each tick:
1. Return if there is no board or it is paused.
2. Virtual Tank only (mode 5, after 4320 updates): the worm leaves.
   1. Click shots go at the heads, through `AddClickShot` (`0x00543640`) at each head's centre − 40, then at the midpoint of the two.
   2. Sample `0x136`.
   3. Removal `0x004d6830(1)`.
3. `PreUpdate` (`0x004f22c0`), the shared GameObject timers.
4. **Warp-in:** if `+0x16c ≠ 0`, decrement it and return. Nothing moves for the first 15 ticks.
5. **Flip clock:** `+0x170 += 1`. If no head has been lost (`+0x164 == 0`) and `+0x170 ≥ 1000`: flip (§9) and reset it to 0.
6. **Lead head** update (`0x004f0ea0`, §5), if it exists.
7. **Bones 0..5** in vector order (`0x004edea0`, §6).
8. **Tail head** update (`0x004f0ea0`, the follow branch, §6), if it exists.
9. If the lead head's health ≤ 0: death (`0x004fb4c0`, §12). This catches damage paths that don't call the death themselves, such as Rufus (§11).

Each part reads its leader's position after the leader has already moved this tick.

**Place in the tick:** the Bilaterus object is in `+0xf4`, so it updates where `RebuildZOrder` puts that list: after the first alien pass (`board.md`, z-order list). The heads and bones are never brought forward, so their own (no-op) widget updates don't matter.

## 5. Lead head: chase or wander (`0x004f0ea0`, lead branch)

Chase, walls and move are `traced` (`tank_4_bilaterus`); the constants were read back as `0x596780` = 1.8, `0x597570` = −1.8 and `0x5c3cd0` = 0.1. Pets as prey while the boss is in are `traced` (`tank_5_1_boss_loss`, `tank5-1_loss_02`: a summoned worm eats pets until the fight is lost). **Wander** is `traced` (`tank_5_1_boss_loss`, `tank5-1_bilat_01`): after the boss dies there is no prey on 5-1, and the worm wanders for about 300 ticks until the egg is bought.

**Chase** (`0x004f0800`) runs when all of these hold:
- the VT gate `0x00503580` is true (always, outside the Virtual Tank);
- the tank has fish (`0x005392a0`) or a boss is present (`board+0x110`);
- the nearest-prey search `0x004e9470` finds something.

**Prey** is the same search as an alien's (`alien-sylvester.md` §3.1):
- **Candidates:** the master set `+0x104` in address order, with filter `+0xac < 0` and `+0x120 < 1`.
- **By type:** guppies unless protected (`0x00500ff0`); types 5–10 always; pets `0x14`/`0x15` only with a boss.
- **Distance:** `d²` between the head's widget centre (`wx + 40, wy + 40`) and the candidate's centre (`wx + w/2, wy + h/2`). Integers, strict `<`, starting best 100,000,000.

**Steering** (`0x004ee3d0`) runs a second, identical search and aims at the point `(t.wx + 40, t.wy + 40)`. On each axis, with `h = x + 40` (doubles):
- `h > tx`: `vx −= 0.1` if `vx > −1.8`;
- `h < tx`: `vx += 0.1` if `vx < 1.8`.

y works the same way with vy. The top chase speed is 1.8 / 0.8 = **2.25 px/tick** per axis. A knockback (§10) that pushes the head toward its prey faster than 1.8 is not reduced until a wall clamp zeroes it, as for aliens.

Then, **if the bite delay `+0x1d4` < 1**, the head tries to bite (§8).

**Wander** (no chase this tick):
1. The mode sets a target velocity:

   | Mode | Target |
   |---|---|
   | 0 | target vx `+0x188` = −1.5 |
   | 1 | target vx = +1.5 |
   | 2 | target vy `+0x190` = −1.5 |
   | 3 | target vy = +1.5 |
   | 4–9 | no change |

2. vx and vy each step **0.1** toward their targets.
3. `+0x1bc += 1`. `+0x1c0 += 1`. If `+0x1c0 > 20`, reset it to 0, then:
   - **draw `r`**;
   - if `r % 5 == 0`, **draw `r` again** and set mode = `r & 3`.

   So a re-roll happens every 21 wander ticks. With a 1-in-5 chance it picks a new mode 0..3. Modes 4–9 come only from the ctor.

The re-roll clock does not advance while chasing.

**Both heads, after chase / wander / follow:**
1. Turn and animation `0x004d4fd0` (§7).
2. **Walls:**
   - x < 10 → x = 10, target vx = +1.5, vx = 0;
   - x > 540 → x = 540, target vx = −1.5, vx = 0;
   - y > 370 → y = 370, vy = 0;
   - y < 95 → y = 95, vy = 0.

   The clamp runs **before** the move, so a head can end a tick up to one step outside the box.
3. **Move:** `x += vx / 0.8`, `y += vy / 0.8`.
4. Decrement the flash `+0x1d0` and the bite delay `+0x1d4` if > 0.
5. Move the head widget to (trunc x, trunc y). The **lead** head also moves the Bilaterus widget there.
6. Clear byte `+0x15d`.

## 6. Following: tail head and bones

`traced` (`tank_4_bilaterus`; `0x004f0ea0` tail branch, `0x004edea0`).

Every follower has a **leader**:

| Follower | Leader |
|---|---|
| bone 0 | the lead head |
| bone *i* (*i* > 0) | bone *i* − 1 |
| tail head | bone 5 |

Each tick, a follower does the following:
1. **Resample:** its clock goes up by 1. When it goes past 11, it resets to 0 and the target velocity becomes the leader's current (vx, vy). The clock starts at 12, so the first resample happens on the first tick.
2. **Leader position:** copy the leader's current (x, y).
3. **Accelerate:** vx and vy each step **0.02** toward the target velocity, in this order: `if v < t: v += 0.02`, then `if t < v: v −= 0.02`. That is the reverse of the heads' step, and with rounding the order matters (`traced`).
4. Bones only: facing follows vx (`0x004d4f90`, the same rule as §7).
5. **Leash:**

   | Follower | x within leader x ± | y within leader y ± |
   |---|---|---|
   | bone 0 | 40 | 20 |
   | bones 1..5 | 30 | 20 |
   | tail head | 40 | 20 |

6. Bones: clamp x to [10, 540] and y to [95, 370]. The velocity is **not** zeroed. The tail head uses the head walls of §5 instead.
7. **Move** by vx / 0.8 and vy / 0.8. Decrement the timers. Move the widget.
8. **Bones only:** once the bone's bite delay `+0x1c0` < 1, bite (§8) **every tick**, whether or not the lead head is chasing.

The tail head never bites.

## 7. Turn and animation (heads, `0x004d4fd0`)

`traced` (`tank_4_bilaterus`). This section is drawing state only, except for the facing rule.

1. **Start a turn**, only if the turn timer `+0x1cc` is 0 and byte `+0x15d` is clear:
   - facing > 0 and vx < 0 → timer = +20;
   - facing < 0 and vx > 0 → timer = −20.
2. The timer moves 1 toward 0.
3. **Cel `+0x1c8`:**
   - **No turn running:** the counter `+0x1c4` steps 0..19 and wraps. Head A (`+0x160 = 0`) uses cel = counter / 2, giving 0..9. Head B uses |counter − 9| for counters 0..9 and counter − 10 for 10..19, giving 9..0, 0..9.
   - **Timer t > 0:** cel = 9 − t/2.
   - **Timer t < 0:** cel = 9 + t/2 (C truncation).
4. **Facing:** if vx ≠ facing and both vx and facing are non-zero, facing = vx. Facing therefore holds the last non-zero vx, not a ±1 sign.

## 8. Eating fish (bite `0x004e95f0`, eat hook slot 77 `0x004d5120`)

`confirmed` (`tank4-2_bilaterus_03`): breeders vanish within the ±30 box of the lead head or a bone (41 eats, the nearest part ≤ 30 px on both axes). `traced` for guppies and Breeders in `tank_4_gumbo_lure`, which compares the sim's stepped Breeders and the guppies after each worm tick, with the victim among several in a box picked by the replay (address order, see Deviations). The Ultravore box (±70) and the gore offsets are `static`. This is the Bilaterus's only attack: it **eats** fish. Glove pushes do not happen.

**Bite** (lead head while chasing, and each bone, §5–6):
1. Run only if the VT gate holds.
2. Walk the master set `+0x104` in address order, with the same filter and type rules as the prey search (§5).
3. `dx = (wx + 40) − (o.wx + o.w/2)` and `dy` likewise (widget ints, from the previous moves).
4. The fish is bitten if `|dx| < 30` and `|dy| < 30` (strict). The limit is **70** on both axes when the fish is an Ultravore (type 6).
5. On the first hit, stop:
   1. The part's eat hook runs (slot 77).
   2. Then the fish's "eaten" hook (slot 75; for a guppy this is `0x004df0b0`, `alien-sylvester.md` §3.2: removed, `board+0x488 += 1`, no corpse).

So each part eats at most one fish per call, and the worm at most **7** per tick (lead head plus 6 bones).

**Eat hook** (shared by heads and bones):
1. Global `0x005e8f18 = app+0x484`.
2. Chomp sound `0x00538560(0)`: if it is off its cooldown, **1 app draw** `r % 3` picks `0x113` or `0x114` (as for aliens).
3. If gore is on (`app+0x882`):
   - **draw** `n = r % 3 + 2`;
   - n times: `y = r % 20 + 15 + victim.wy`, then `x = r % 20 + 15 + victim.wx` (+55 instead of +15 **on both axes** for an Ultravore victim), then `EffectShot(x, y, 1)`. Each effect shot costs 1 app draw plus a heap-dependent extra (`alien-sylvester.md` Deviations).

Unlike an alien's eat hook, it changes no health and has no cooldown. Bite timing:
- **Lead head:** bites while chasing once its bite delay is under 1, about 115 ticks after spawn, counting the 15-tick warp.
- **Bones:** have their own 100-tick delay.

## 9. Flip (`0x004fb1c0`)

`traced` (`tank_4_bilaterus`): the start flip, the timer flip at clock 2183 and the death flip at 2466.

**Where `+0x15c` also comes from** (`traced`): the tail head's draw (`0x004e42c0`) sets it every frame while the head is close to bone 5. With `d = tail.x − bone5.x`, if `−30 < d < 36` then `+0x15c = (d < 0)`. The next flip aims the new lead by it (step 4.1). Runs at spawn (on an even final draw), every 1000 ticks while both heads live, and when the first head dies.

1. Swap the lead and tail head pointers (the swap happens before the null check). If one of them is null, stop here. That never happens on the three call paths: the timer flip needs both heads, and the death flip runs before the tail is cleared.
2. New lead: byte `+0x15e` = 1. New tail: 0. Negate both heads' turn timers. Set both heads' vx = 0.
3. **Reverse the bone vector.** The old bone 5 becomes bone 0, and each bone's index is rewritten.
4. **Re-aim the new lead** (`0x004dca80`):
   1. vx = −1.5 if its byte `+0x15c` is set, else +1.5.
   2. Copy **bone 5**'s (x, y) and (vx, vy) into its follow fields.
   3. Byte `+0x15c` = (x < bone5.x).
   4. Byte `+0x15d` = 1.
5. **Bones 0..4** (`0x004dc5d0`):
   1. Copy the leader's position and velocity into their follow fields.
   2. Negate `+0x1b8`.
   3. Set vx = 0.

   Bone 5 is left alone.
6. Re-aim the new tail the same way as step 4.
7. `PlaySample(0x131, 3, 1.0)`.

Step 4 uses bone 5 for the new lead too, which is the far end of the worm. That is what the code does. Whether it is visible is open.

## 10. Click damage (board mouse-down `0x00543920`)

`traced` (`tank_4_bilaterus`) for the damage (34 hits of 6 at laser 2), the flash/cooldown and the knockback (velocities 3.5·0.8 and 4·0.8 both seen). Not every zone row was hit. The coin-over-worm and pair-kind-12 routing are `static`. **This is what the constants ±3.5 and ±4.0 do: they are the click knockback.**

**Routing.** The Bilaterus is checked when the click is a shot. That is the case when there are aliens in `+0xb8`, or when the Bilaterus list is non-empty (or a boss is present).
1. If `+0xf4` is non-empty and click y > 40:
   1. Walk `+0xf4` in list order, calling `0x004ffae0(cx, cy)`. Stop at the first that reports a hit.
   2. Then `AddClickShot(cx − 40, cy − 40)` and the same shot bookkeeping as an alien click (`alien-sylvester.md` §4.1 step 4).
2. If aliens are present too (pair kind 12, Balrog + Bilaterus), the normal alien walk and missile walk follow (§4.1 there). It makes a **second** click shot.
3. Either way, the shot sound `0x00538ae0` plays once (**2 app draws**).
4. With **no** alien in `+0xb8`, the missile walk does not run, and a click at y ≤ 40 does nothing at all (no shot, no sound).
5. No food is dropped.
6. A click on a coin over the lead head's 80 × 80 widget collects it and is also a shot (`0x00539d40`, `static`). The coin's mouse-down `0x004e5450` runs this pass-through first when `+0xb8`/`+0xf4` or `+0xdc` is non-empty, then always collects the coin. The pass-through walks missiles `+0xdc`, then aliens `+0xb8`, then each worm's lead head (`+0x158`; the tail head and bones are not tested), with the widget hit test `0x0046e800` (half-open: x ≤ px < x + 80, y ≤ py < y + 80). On the first hit it calls the board mouse-down with the same point, guarded by the re-entry byte `0x005e9631`.

**`0x004ffae0`:** if the worm has a lead head, run the hit test on it. On a hit: `EffectShot(cx − 40, cy − 40, 2)` (1+ app draws). This comes **after** any death caused by the hit.

**Hit test `0x004fe480(cx, cy)`** on the lead head, with (x, y) its doubles:
1. The click needs `x < cx < x + 80`, `y < cy < y + 80` and flash `+0x1d0` < 1.
2. **Knockback** by zone. Here `s` is the divisor 0.8, so each value is `s · k` and the net move is k px/tick.

   | Zone | vx | vy |
   |---|---|---|
   | left, top (`cx < x+30`, `cy < y+30`) | +3.5s | +3.5s |
   | left, middle (`cx < x+30`, `y+30 ≤ cy < y+50`) | +4s | — |
   | left, bottom (`cx < x+30`, `cy ≥ y+50`) | +3.5s | −3.5s |
   | centre column, top (`x+30 ≤ cx < x+50`, `cy < y+30`) | — | +4s |
   | right, bottom (`cx > x+50`, `cy > y+50`) | −3.5s | −3.5s |
   | right, top (`cx > x+50`, `cy < y+30`) | −3.5s | +3.5s |
   | right, middle (`cx > x+50`, `y+30 ≤ cy ≤ y+50`) | −4s | — |
   | centre column, bottom (`x+30 ≤ cx ≤ x+50`, `cy > y+50`) | — | −4s |
   | centre (`x+30 ≤ cx ≤ x+50`, `y+30 ≤ cy ≤ y+50`, and anything else) | — | — |

   "—" means unchanged. Rows are tested top to bottom; the first match wins. `cx == x + 50` with `cy < y + 30` matches no row and falls to "centre".
3. **Health −= 2 · laser + 2**, where laser = `board+0x3e4`. That is 6 at the base laser 2 and 26 at the cap 12.
4. `PlaySample(0x126, 3, 1.0)`. Flash = 10, which is also the click cooldown.
5. If health ≤ 0: death (§12).

**Hits to kill** (each head has 100 HP): 17 + 17 = **34 clicks** at the base laser, 4 + 4 = 8 at the cap.

## 11. Other damage: Stanley, missiles, pets

`static`. The Bilaterus side of each of these is static, even where the pet spec is `traced` for aliens.

Every path below damages the **current lead head**, `[entry+0x158] + 0x1d8`. Since each head has its own 100 HP, a full kill always takes **200 HP**.

| Source | Damage | Notes |
|---|---|---|
| Stanley's ball (kind 2, `0x004fc070`) | **15** (row < 4, always) | Hit box: ball centre in (b.wx + 10, b.wx + 70) and likewise in y. Calls death at ≤ 0. Then the ball bounces (`pet-stanley.md`). |
| A redirected kind-1 missile (`0x004fc070`) | 30, flash 10 | Only if one is flying during a Bilaterus wave. No level found where that happens. |
| Itchy (2) | 1.0 / tick | `pet-itchy.md`, `0x004fe740` |
| Rufus (7) | 2.0 / tick | `pet-rufus.md`. No death call: the Update check (§4 step 9) kills. |
| Gash (17) | 3.0 / contact | `pet-gash.md`. Calls death at ≤ 0. |

Pets that aim at a Bilaterus use centre offset 40 (half of 80). They aim at the lead head, because the worm widget sits on it (§1). The other pet reactions (Wadsworth, Gumbo, Stinky, Blip, Stanley's grow counter) treat a non-empty `+0xf4` like an alien being present (see each pet's spec).

## 12. Death (`0x004fb4c0`, called on a head)

`traced` (`tank_4_bilaterus`) for both deaths, the debris (1 piece, then 7), the gore draws on both streams and the wave restart after the second death. The diamond is `confirmed`: a kind-4 coin appears at the worm widget + 25 on the death tick, but coins are masked in the replay. Step 1 of the second death (a Stanley ball) and the boss gate are `static`.

Each gore Bubble (step 5.1) also takes global draws (`0x004ffdc0`): `rand & 3`, one more draw if that is 3, then 3 more (`traced`).

**First head** (owner byte `+0x164` == 0):
1. `AddMissile(head.wx, head.wy, target 0, kind 4)` for head A (`+0x160 == 0`), or kind 5 for head B. This is a debris piece (§13): 1 `grand()` and 2 app draws.
2. **Flip** (§9). The other head now leads. Sample `0x131`.
3. Remove the dead head from the widget manager and delete it. Set owner `+0x164 = 1` and `+0x15c = 0`. The tail slot is now empty, so the flip clock stops and there is no tail head update.
4. Samples `0x11d`, `0x11e`.

No coin is dropped and the wave goes on.

**Second head** (`+0x164` set): the whole worm is removed with `0x004dbfb0(owner, 1)`.
1. Release the missile attached to the worm (`+0x98`, a Stanley ball aimed at it), if any.
2. If there is no boss and the coin gate `0x004d70b0` passes (always, outside the Virtual Tank): **diamond** `AddCoin(wx + 25, wy + 25, kind 4, 0, −1.0, 0)`, as for a dead alien. (wx, wy) is the worm widget, which is the last lead-head position.
3. Debris: `AddMissile(bone.wx, bone.wy, 0, kind 3)` for bones 0..5, then kind 4/5 at the remaining head. That is 7 pieces, each 1 `grand()` + 2 app draws.
4. Remove the worm from the widget manager and delete it, take it off `+0xf4` and the master set (`0x00541d90`), and delete its shadow if any. Then run the end-of-wave check `0x00539c90` (`alien-sylvester.md` §4.3 step 4). The worm's dtor `0x004f06c0` deletes the remaining parts (`static`, from the disassembly): each bone in the vector `+0x160` (deleting dtor `0x004f0180`), then the vector, then the lead `+0x158` and the tail `+0x15c` when non-null, then the `GameObject` and `Widget` bases.
5. **Gore**, app draws in this order:
   1. `n = (r & 1) + 2`. n times:
      - `y = r % 40 + 10 + wy`, `x = r % 40 + 10 + wx`, `Bubble(x, y)`;
      - `y = r % 20 + 20 + wy`, `x = r % 20 + 20 + wx`, `Bubble(x, y)`.

      Each Bubble costs global draws (`alien-sylvester.md` §6).
   2. `n = r % 3 + 4`. n times:
      - `size = r % 3 + 3`, `y = r % 40 + 10 + wy`, `x = r % 40 + 10 + wx`, `EffectShot(x, y, size)`;
      - `size = r % 3 + 3`, `y = r % 20 + 20 + wy`, `x = r % 20 + 20 + wx`, `EffectShot(x, y, size)`.
   3. Samples `0x11d`, `0x11e`.

   Unlike an alien, this leaves no corpse (`DeadAlien`).

## 13. Debris pieces (missile kinds 3–5)

`traced` (`tank_4_bilaterus`). The ctor also sets `bounced` (`+0x190`) and launch 15, which counts down to 0. The cel cycles through 10 values (`(cel + 1) % 10`). Read from Missle ctor `0x004eae40`, update `0x004ffb30`, steer `0x004ff4e0`, `0x004d80c0`).

`AddMissile(x, y, 0, kind)` with kind 3, 4 or 5 makes an 80×80 `Missle` with no target.
- **List:** these kinds go to **`+0xe0`**, not `+0xdc`, so they do **not** hold the wave countdown.
- **Construction:**
  1. `row = grand() & 3`.
  2. Then **2 app draws:** `vx = T[r % 6]` and `vy = T[r % 6]`, with `T = {−6, −5, −4, +4, +5, +6}`.
  3. Divisor 0.8. "Free-flying" byte `+0x3c = 1`.
- **Each tick:**
  1. No steering, no hit test.
  2. Removed once x > 580, x < −20, y > 380 or y < 45.
  3. Otherwise `x += vx / 0.8` and `y += vy / 0.8`. That is 5 to 7.5 px/tick, so a piece leaves the tank within about a second.
  4. No RNG.

Kind 3 is a bone piece. Kinds 4 and 5 are head A's and head B's pieces. That is a `guess` from who creates them; the images are not read.

## 14. No BoxingGlove

`static`.

The Bilaterus has **no** BoxingGlove. The glove ctor `0x004ef7c0` has exactly one caller: the FishTypePet mouse-down `0x004fb680`. There, the value `0x17` is compared against the **pet id** `+0x234` (23 = Walter), not against a type code. The glove, its hit test and its effect on a fish (a damped sideways push, coin-clock delay, no damage) are all specified in `pet-walter.md`. None of it applies to the Bilaterus, which eats fish instead (§8).

## 15. BiFish (type `0x24`) is not part of the worm

`static`.

`BiFish` (vtable `0x00598a24`, a `Fish` subclass using `Fish::Update`/`Draw`) is a **Virtual Tank fish**:
- **Created by:** the Virtual Tank store factory `0x0051b260` (case `0x24`: 3-arg ctor `0x004f0630(x, y, facing byte)`, then 1 app draw `r & 1` into `+0x158`), called from the VT generators `0x0052fe10` and `0x0052f0d0`. Also by the save loader (factory `0x00537570`, default ctor `0x004f0600`).
- **List:** `+0xf8` with SylvesterFish and BallFish.
- **Relation to the Bilaterus:** none. The name is a coincidence. It belongs in the Virtual Tank specs, not here.

## 16. Drawing and sounds

Read in Ghidra (2026-12-14) and frame-checked against the original. `traced` by `tank_4_2_bilaterus_gameover_frames_match_original` (`tank42_bilaterus_01`: the worm under GAME OVER), `tank_4_2_bilaterus_wave_frames_match_original` (`tank42_bilaterus_03`: the worm swimming and eating, shots, then GAME OVER) and `tank_4_2_bilaterus_warp_frames_match_original` (`tank42_warp_02`: the tick before the spawn, the warp-in at counter 7, then swimming). Per subsection below. Drawing does not touch the RNG or the sim state, except the tail head's byte `+0x15c` (16.2).

The app draws 16.1–16.5 (`scene.rs` `bilaterus_cels`), z-ordered after the aliens (after the boss's aliens on tank 5). Not drawn yet: the Blip health bar (16.1 step 3; the app draws no Blip bars for any alien).

All parts use `IMAGE_BILATERUS` (global `0x005e8f00`; `bilaterus.gif`, 10 columns × 8 rows of 80 × 80 cels). Heads and bones are 80 × 80 widgets (head ctor `0x004ee210`, bone ctor `0x004edd30`). Sheet rows:

| Rows | Used by |
|---|---|
| 0, 1, 2 | head B (`+0x160 = 1`, the tail head at spawn): tail-pose, turn, swim |
| 3, 4, 5 | head A (`+0x160 = 0`): tail-pose, turn, swim |
| 6, 7 | bones, alternating by bone index (`index % 2`) |

### 16.1 Head draw (slot 26 `0x004e50b0`)

`traced` (the frame tests above) for the mirror choice; the health bar (step 3) is `static` (no Blip in those sets).

1. The debug overlay `0x004d6ae0` (only with the debug flag `0x005e89cd`).
2. **Mirror choice**, with vx = `+0x178` and facing = `+0x1a0`:
   - vx < 0, or trunc(vx) == 0 and facing < 0 → mirror off;
   - vx > 0, or trunc(vx) == 0 and facing > 0 → mirror on;
   - otherwise (vx truncates to 0 and facing == 0) the head is **not drawn** this frame.
   The int conversion is `_ftol2` (`0x00564160`), which truncates toward zero; so are the column conversions in 16.2 and 16.4.
   Then the cel picker `0x004e42c0` runs (16.2).
3. **Health bar**, only for the lead head (byte `+0x15e` set), while Blip is in the tank (board `+0x178` non-null) and board `+0x3c8` is not 5 (not on tank 5, as for the alien bars in `pet-blip.md`):
   - w = round(barW · health `+0x1d8` / 100), clamped to 0..barW, where barW is the `IMAGE_HEALTHBAR` width;
   - the code sets w = barW − w when `+0x160 == 4`. `+0x160` is the head index (0 or 1), so this never happens and the bar is never mirrored;
   - draw `IMAGE_HEALTHBAR` source (0, 0, w, image height) at (−20, h − 3), then `IMAGE_HEALTHBARTUBE` at (−20, h − 3), where h is the widget height (80).

### 16.2 Head cel (`0x004e42c0`)

`traced` for the cels by the frame tests above (a tail head at d = 16.5 picks column 3, so the column conversion truncates). The tail head's byte `+0x15c` write is `traced` (`tank_4_bilaterus`, the sim's `left_of_tail`).

- **Lead head:**
  - no turn running (timer `+0x1cc == 0`): column = cel `+0x1c8` (§7), the swim row, with the mirror from 16.1;
  - during a turn: column = cel `+0x1c8`, the turn row, mirrored when the timer > 0 (the 16.1 choice is ignored).
- **Tail head** (nothing is drawn if the worm has no lead head left). Let d = head x `+0x168` − bone 5 x `+0x160`:
  - if −30 < d < 36: column = 5 − trunc(d / 6), the tail-pose row, never mirrored; then byte `+0x15c` = (d < 0);
  - otherwise: column 4 of the swim row, mirrored when byte `+0x15c` is clear. So the tail keeps the side it last had in the close range.

### 16.3 Head blit and warp-in (`0x004dc8f0`)

`traced` for counter 0 and counter 7: no draw at 7 (`tank42_warp_02` frame 1), the plain blit at 0. The shrunk stretch for counters 1..6 is `static`: in the capture the counter went from 7 to 0 within 2 ticks, so no frame shows it. The flash is `static` too.

This depends on the worm's warp counter `+0x16c` (§3):
- **Counter 0** (or no owning worm): mirrored-or-not blit of the 80 × 80 cel at (0, 0). If the flash `+0x1d0 > 0` (§10), the same cel is drawn again additively in white with alpha `flash · 25`.
- **Counter 1..6:** a shrunk stretch. s = counter / 7 (f32). For the lead head s becomes f32(0.8 · s) · s, so 0.8 · s², not 0.8 · s (the x87 sequence at `0x004dc94c` multiplies 0.8 by s, then by s again). dw = trunc(80 · s), dh = trunc(80 · s) (`_ftol2`). The cel is stretched into (dw / 2, dh / 2, 80 − dw, 80 − dh), so the head grows toward full size as the counter falls. Fast stretch is set from the image's own flag (`0x00489a20`). There is no flash in this path.
- **Counter ≥ 7:** not drawn.

### 16.4 Bone draw (slot 26 `0x004e4220`, then `0x004dc4e0`)

`traced` (the frame tests above) for the columns, the rows and the warp gate; the flash (step 6) is `static`.

1. The same mirror choice as 16.1, with vx `+0x170` and facing `+0x198`. A bone with vx truncating to 0 and facing 0 is not drawn. The chosen mirror is **not used**: bones are never mirrored.
2. Nothing is drawn unless the worm's warp counter is 0. Bones do not take part in the warp-in stretch.
3. d = bone x − leader x. The leader is the lead head's x `+0x168` for bone 0 and the previous bone's x `+0x160` otherwise.
4. Column c = 5 − trunc(d / 6) when −30 < d < 36, else 0. Row = 6 + (index `+0x15c` % 2).
5. The cel (c, row) is drawn by offsetting the whole sheet to (−80c, −80·row) inside the 80 × 80 widget clip (`0x004d4f00`).
6. **Flash:** if bone `+0x1bc > 0`, the cel is drawn again additively in white with alpha `+0x1bc · 25`. So bone `+0x1bc` is a hit-flash timer. Its writer was not found (§1).

### 16.5 Draw order

`traced` (the frame tests above) for the parts' order among themselves; `static` for where `RebuildZOrder` puts the worm among the other objects.

The worm's slot 30 override `0x004dbeb0` is the hook `BringToFront` (`0x0046bc50`) calls after moving the worm widget to the end. It brings forward the tail head (if any), then bones 5..0, then the lead head. So each time `RebuildZOrder` (`board.md`) brings the worm forward, the parts follow it at that point in the order. From front to back: lead head, bone 0 .. bone 5, tail head. The worm widget's own draw slot was not read.

Related overrides on the worm: slot 17 `0x004dbe40` passes mark-dirty to every part, and slot 21 `0x004dbf20` removes every part from the widget manager when the worm is removed.

### 16.6 Sounds

`static`.

  | Event | Sample(s) |
  |---|---|
  | spawn and every flip | `0x131` (`SOUND_RATTLE`, by the manifest's alphabetical order: PUNCH `0x130` < RATTLE < RICOCHET `0x132`) |
  | click hit | `0x126` |
  | chomp | `0x113`/`0x114` (1 draw) |
  | head lost and final death | `0x11d` + `0x11e` |
  | Virtual Tank leave | `0x136` |

## 17. Wave freeze

`traced` (`alien-sylvester.md` §1 step 2; the `+0xb8`/`+0xf4`/`+0xdc` check is compared in the tank-1 replays). The Bilaterus side is `traced` (`tank_4_bilaterus`): the countdown holds at 3000 through the first head's death and restarts the tick after the second.

The wave countdown is frozen while `+0xb8`, `+0xf4` or `+0xdc` is non-empty. Losing the first head does not take the worm off `+0xf4`, so the next countdown only starts after the second head dies. The debris pieces (§13) are on `+0xe0` and don't hold it.

## 18. Levels

`static` (`shop-bar.md`, `alien-pairs.md`, `tank4-plan.md`).

- **4-2:** kind 8 every wave.
- **4-4:** re-rolls between kind 8 (50 %) and pair kind 11 (50 %).
- **4-5:** `r % 5` → pair 10 (40 %), pair 11 (40 %), kind 8 (20 %).
- **Pair kind 12** (Balrog + Bilaterus at the second spawn point): mode 4 only.

## 19. RNG summary

`traced` (`tank_4_bilaterus`), except the wander row and the pair-kind-12 click, which are `static`.

| When | Stream | Draws |
|---|---|---|
| Spawn (§3) | app | 11: per head parity and `% 10`, per bone parity, final parity |
| Lead head wandering, every 21st wander tick | app | `r`; if `r % 5 == 0`, `r` again |
| Each bite that eats (§8) | app | chomp `% 3` (if off cooldown); with gore, `% 3` and then 2 per piece plus each effect shot |
| Click on the worm (§10) | app | on a hit: [death draws if lethal], effect shot. Always: shot sound 2 |
| First head lost (§12) | global + app | debris piece: `grand()`, then 2 app |
| Final death (§12) | global + app | 7 debris pieces (`grand()` + 2 app each), then gore: `& 1`, 4 per Bubble pair (+ Bubble globals), `% 3`, 6 per shot pair (+ effect-shot extras) |
| Chase, follow, flip, turn | — | none |

Within one tick the order is: lead head (wander re-roll or chase bite), bones 0..5 (bites), tail head, then the death check.

## Implementation

`traced` (`tank_4_bilaterus` replays `tank4-2_bilaterus_03`; the `bilaterus_*` unit tests come from the spec). Built 2026-12-07 in `crates/insaniquarium-sim/src/bilaterus.rs` (worm, heads and bones as plain data) and `board.rs` (`bilaterus` = `+0xf4`, `debris` = `+0xe0`, the kind-8 spawn and re-rolls, click routing, deaths). Unit tests: `bilaterus_*`.

Not built yet:
- Pet and Stanley damage against the worm (§11), and the pets' reactions to a non-empty `+0xf4`. The sim's pets still only see `+0xb8`.
- Pair kind 12 and mode 4's 8 → 12 re-roll.
- The final death's release of an attached Stanley ball, and the boss gate on the diamond.

## Deviations

None of our own yet. The master-set address-order tie rule and the heap-dependent effect-shot draws are handled as in `alien-sylvester.md` Deviations. The sim walks prey in list order (guppies, carnivores, Beetlemunchers, Ultravores, Starcatchers, Breeders, Guppycrunchers) where the original walks the master set in address order.

- **Nearest-prey ties** (§5): two prey at the same `d²` are broken by heap address in the original, by list order in the sim. Replays pick the capture's choice with `ArtifactPlan::worm_choice` (`traced`, `tank_4_gumbo_lure`: two guppies tie at capture tick 9033).
- **Bite order** (§8): the first prey in a part's ±30 box is the first by address in the original; the sim walks its lists (guppies before Breeders). When a box holds several prey, the sim may eat a different one. Replays pick the capture's victims with `ArtifactPlan::worm_bites`: for each bite that tick, the rank within the box (sim list order) of the prey to eat. Prey have no identity in the capture, so the replay tries one or two bites' ranks until the surviving fish and Breeders (position and hunger) match. `traced` (`tank_4_gumbo_lure`, guppies and Breeders bunched at Gumbo's lantern: ticks 9205 and 9210–9214 need a non-list-order victim, and on 9210–9214 both the lead head and a bone bite, so one index for the tick is not enough). The test compares the sim's stepped Breeders on every worm tick, including the ones where a Breeder is eaten (the sim kept a Breeder the capture lost at 9212 before this).

## Open questions

- **Still to record:** wandering (an empty tank), pet and Stanley damage (Itchy, Rufus, Gash, Stanley), and eating an Ultravore. A kind-8 wave on 4-5 is recorded and replays (`tank_4_5`, `tank4-5_full_01`). Its debris on a torn (mid-frame) capture tick is matched by the replay's artifact plan, not by a sim change.
- **Drawing (§16):** read statically only. Record a kind-8 wave with frames (warp-in, a turn, a hit flash, the tail pose close to bone 5, the health bar with Blip) and diff them. The worm widget's own draw slot is not read.
- **Bone `+0x1b8`** (negated by the flip) and **head `+0x1bc`** (counted up while wandering): no reader found. Neither draw function reads them.
- **Bone `+0x1bc`** is the hit-flash timer (§16.4), but no writer was found. A pet or Stanley hit (§11) is the likely one (`guess`).
- **Worm `+0x168` = 8**: the meaning is a guess (kind).
- **The Bilaterus (worm) widget size**: the ctor doesn't set it, and the pet hit boxes assume 80. Read the `GameObject` default. (Heads and bones are 80 × 80, §16.)
- **Effect-shot and Bubble RNG** extras (shared with aliens): resolved by the existing re-sync policy.
