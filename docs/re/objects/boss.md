# Final boss: Cyrax (`Sexy::Alien`, kind `0x15`), level 5-1

Status: mixed, per section. Read from the binary in Ghidra, then checked against a 5-1 recording (`tank5-1_boss_01`: the boss fight from the level start to the egg reveal, profile with no lost fights). `tank_5_1_boss` replays it tick by tick, so the parts it exercises are `traced`; the rest stays `static`. The hatch screen after the fight and the boss reveal after 4-5 are covered (and partly traced) in `screens/hatch-screen.md`. Addresses are inner-PE VAs; offsets are raw `this`-relative.

Notation follows `objects/alien-sylvester.md`: `rand(n)` = app `MTRand::NextNoAssert() % n`, "tick" = one logic tick, `ix, iy` = widget position (ints), `x, y` = the double position.

## 1. Class and kind

`static`. There is no boss class in the RTTI. The game text calls the boss **Cyrax** ("CYRAX the Evil Alien Mastermind", `0x0059dc48`; "Cyrax" `0x005a4a30` is used by a Virtual Tank screen). In the simulation the boss is a plain **`Sexy::Alien` with kind `+0x1ec == 0x15`**:

- `Alien::DrawSprite` (`0x004dae20`) case `0x15` draws `IMAGE_BOSS` (global `0x005e8cb8`, loaded at `0x00508285`) with a 160 px cel.
- The boss is **not** the 4-x Bilaterus (kind 8) and has no class of its own.

Its minions are **kind `0x14`** aliens, the "MiniSylvesters" (VT story text `0x0059e090` says Cyrax made them). They use the image at global `0x005e8c0c` with an 80 px cel. `Board::AddGameObject` puts an Alien of kind `0x14` in list **`+0xbc`**; every other kind goes to `+0xb8` (`sim/board.md`).

## 2. Level setup (tank 5)

`traced` (`tank_5_1_boss`): the countdown, the 18 pets and the empty bar (the replay starts on the level's first board tick).

**PopulateLevel** (`sim/level-start.md`) on tank 5:
- sets the wave countdown `+0x2c0` to **300**;
- adds all 18 pets `0..0x11`;
- adds no fish.

**SetupShop** (`0x00541200`), tank-5 branch, Adventure:

| Field | Value | Meaning |
|---|---|---|
| `+0x310` | 6 | slot 11 (egg) at bar position 6. No other slot is mapped |
| `+0x340` | 0 | egg price |
| `+0x43c` | 3 | egg counter: one purchase completes the level |
| `+0x2bc` | `0x15` | wave kind = the boss |
| backdrop | `0x00538a10(6)` | |

SetupShop makes no RNG draws on tank 5. The bar is empty at the start: slot 11 is revealed only after the boss dies (§9). Details are in `sim/shop-bar.md`.

## 3. Warning and arrival

`traced` (`tank_5_1_boss`) for the countdown, the warning text and the spawn draws. The boss arrives through the normal wave countdown in `Board::Update` (`0x00547610`; mechanics in `objects/alien-sylvester.md` §1). Tank-5 differences:

- **Countdown gate** (`0x0054825e`): the countdown only decrements while `+0x2bc != 0`, the boss pointer `+0x110` is null, **and** the boss-defeated byte `+0x4f4` is clear. So it runs from 300 until the boss arrives, then stops for good: it is frozen while the boss lives and stays frozen after it dies.
- **Warning at 275**: the text is "%s OF DOOM APPROACHING" (`0x005a87f8`).
  - `%s` comes from `0x00506a50(profile+0x50 + 1)`: "FINAL BOSS" (`0x0059d658`) when the argument is < 2, otherwise "%d%s FINAL BOSS" with an ordinal suffix from `0x00500e10` (so "2nd FINAL BOSS" on a replay after completing the game).
  - As on other levels, the warning makes the 4 spawn-position draws (A then B).
- The **Sneeze of Power** (countdown 30) is skipped on tank 5.
- **At 0**: `AddAlien(0x15, A, sound)`. There is no tank-5 re-roll of `+0x2bc`. Then `+0x45c` (waves spawned) += 1 and the countdown is set to 3000, which never runs because the boss now exists.

## 4. Spawn: `AddAlien` (`0x00545620`) for kind `0x15`

`traced` (`tank_5_1_boss`). In order:

1. Byte `+0x4ee = 1` (boss fight active).
2. `new Alien(x, y, 0x15)` (ctor `0x004ecfa0`, 0x208 bytes). **2 app draws**, see §5.
3. Warp-in, `0x004ed370`, as for other aliens.
4. `board+0x110 = boss`.
5. Added to the WidgetManager, then the shadow (`0x00544800`, **1 app draw**).
6. Laser `+0x3e4 = 10`: the player's weapon is forced to the top level for the fight.

The boss is **not** passed to `AddGameObject`: it is in neither `+0xb8` nor `+0xbc`, nor the board's master object set. Only `+0x110` holds it. Afterwards `0x00539ad0(0)` and the z-order rebuild run, and the arrival sample `DAT_005e8c9c` plays (no RNG).

Total spawn cost: **3 app draws** (2 ctor + 1 shadow), the same as a Sylvester.

## 5. Constructor (kind `0x15`)

`traced` (`tank_5_1_boss`) for `profile+0x54 = 0` (5000 HP) and (`tank_5_1_boss_loss`, `tank5-1_bilat_01`) for `profile+0x54 = 21` (2500 HP); the formula between those is `static`. Shared Alien ctor (`0x004ecfa0`). The kind-specific values:

| Field | Value |
|---|---|
| draw 1 | `rand() & 1` sets the direction: `vx = ±3.0`, `+0x1c8 = ±1.0` |
| `+0x1b8` speed divisor | **2.0** (`0x005c3cc8`) |
| health `+0x1f0`, max health | `5000 − (clamp(profile+0x54 − 1, 0, 20) · 2500) / 20` (int division): 5000 at most, 2500 at least |
| draw 2 | `rand(10)` sets the wander mode `+0x1d0` |
| size | 160 × 160 |
| eat delay `+0x1a0` | 100 |
| warp counter | 15 |
| wander timer | 40 / 20 |
| `+0x1dc` wave-summon counter | 0 |
| `+0x1e0` mini-summon counter | 0 |
| `+0x1e4` wave-summon period | 300 |
| `+0x1e8` mini-summon period | 75 |

`profile+0x54` goes up by one for each lost boss fight where the boss had taken more than 1000 damage (§10). So each such loss takes 125 HP off the next boss, down to 2500 after 21 of them. The name "failed attempts" is a `guess` from that use.

## 6. Movement

`traced` (`tank_5_1_boss`). The boss uses `Alien::Update` (`0x004fd560`) like other aliens. The only kind-0x15 code is in the chase helper `0x004f03d0`:

- **Kind 0x15 never chases.** The helper returns 0, so Update always runs the **wander** steering (`objects/alien-sylvester.md` §3.3): re-roll `rand(10)`, then `rand() & 3` every 20+ ticks.
- **Clamp**: the general (non-0x14) one, x ∈ [−10, 490], y ∈ [85, 290]. It applies to the boss's top-left corner, and the boss is 160 px wide.
- **Move**: `x += vx / 2.0 + lunge`, `y += vy / 2.0`. The divisor of 2.0 makes it half as fast as a kind-1 alien at the same velocity.

## 7. Summons

`traced` (`tank_5_1_boss`) for kinds 4, 5, 6 and 7 (the recording summoned 6, 7, 5, 7, 5, 4), and (`tank_5_1_boss_loss`) for kinds 9 (`tank5-1_loss_01`) and 8 (`tank5-1_loss_02`, `tank5-1_bilat_01`). Those three recordings patched the rolled kind with `orig_mem.py summon=K`; the replay takes the summoned kind from the capture (`ArtifactPlan::summon_kind`), so the `rand(6) + 4` roll itself is traced only through the draw count. These are also in the chase helper `0x004f03d0` and run every tick the boss updates, in this order:

1. **Wave summon** (only while there are no aliens in `+0xb8` and no Bilaterus in `+0xf4`):
   - `+0x1dc += 1`. When it reaches `+0x1e4` (300): reset to 0, set `board+0x2bc = rand(6) + 4` (kinds **4..9**), then call `0x005475b0(kind, 1)`.
   - `0x005475b0` makes **2 draws**, `x = rand(450) + 20` then `y = rand(195) + 105`, and calls `AddAlien(kind, x, y, sound)`. That spawn makes its own draws (per kind; see the kind's spec).
   - Kinds: 4 Gus, 5 Destructor, 6, 7, 8 Bilaterus, 9 = pair (Sylvester + Balrog).
   - For pair 9 the second alien goes to spawn position B (`+0x2d4/+0x2d8`), which was last rolled at the boss's warning and is never re-rolled (`traced`, `tank_5_1_boss_loss`: Sylvester at A, Balrog at B = (43, 160), the warning's roll).
   - A summoned Bilaterus (kind 8) chases and eats **pets** while the boss is in (`traced`, `tank_5_1_boss_loss`; `alien-kind8.md` §5).
   - So a new wave arrives 300 ticks after the last summoned alien dies, and never while one is alive.
2. **Mini summon** (always):
   - `+0x1e0 += 1`. When it reaches `+0x1e8` (75): reset to 0, then call `0x00545580(ix, iy)`.
   - That builds `new Alien(ix + 40, iy + 40, 0x14)` (a mini at the boss's centre), passes it to `AddGameObject` (so it goes into `+0xbc`), and adds its widget and shadow. Then the z-order is rebuilt.
   - No warp effect object is added for a mini. Its warp counter `+0x158` still starts at 15 and counts down like any alien's, so the draw scales it in while the counter is 1..9 (`confirmed`, frame 1 of `tank51_boss_01`: a mini 14 ticks old, counter 1, drawn at 72 px).

## 8. MiniSylvester (kind `0x14`)

`traced` (`tank_5_1_boss`). These are ordinary Aliens with kind-0x14 values (`objects/alien-sylvester.md` §2 table):

- Ctor draws: direction `rand() & 1`, then `rand(5)` (divisor `0.8 + rand(5)/10`), then `rand(10)` (wander mode). With the shadow, a mini costs **4 app draws**.
- Size 80 × 80, eat delay 40, `+0x200 = 30` (initial click cooldown), health 1.0.
- Clamp x ∈ [10, 540], y ∈ [95, 370] (`0x004fd560`).
- No hit-flash tint when drawn.
- On death, its own smaller debris set and sound `0x11f`, and no DeadAlien.

**Chasing and eating** (`traced` (`tank_5_1_boss`); the recording lost three fish pets: two to Destructor-type missiles, one eaten):
- The nearest-prey scan `0x004e8b60` walks the board's master set. Type codes `0x14` (OtherTypePet) and `0x15` (FishTypePet) count as prey **only while the boss (`+0x110`) exists**. So on 5-1 the minis and the summoned aliens hunt the **pets**.
- The chase helper `0x004f03d0`: while the boss exists, a mini (and any alien that isn't kind 5/6 or an invulnerable kind 7) runs nearest-prey and the steer `0x004ed460`, then returns 1 (no wander). The mini steers from its centre, `x + 40.0` (`0x005965d8`), towards the target's widget + 40.
- Eat test `0x004e8f70`: for a mini the box is ±30/±30 around its centre, versus ±45/±65 for other kinds. On a bite it calls the alien's ate hook (vf `0x134` = `0x004d45a0`: chomp sound, gore `rand(3) + 2` shots when the gore option is on) and the prey's eaten slot (vf `0x12c` = `0x004ef410` for pets: the missile link is released, the widget, object and shadow are removed, and no corpse is left).

**Death** (`0x004f9c70`, kind 0x14): no diamond (the boss is in), then the end-of-wave check `0x00539c90`, then:
- `(rand() & 1) + 2` bubbles at `rand(35), rand(35), rand(25), rand(25)`;
- `rand(3) + 4` rounds of two effect shots (kind `rand(3) + 3`, y `rand(25) + iy`, x `rand(25) + ix`; then kind `rand(3) + 3`, y `rand(15) + 10 + iy`, x `rand(15) + 10 + ix`);
- `(rand() & 1) + 2` rounds of the same two shots with kind `(rand() & 1) + 6`;
- sound `0x11f`.

## 9. Being shot

`traced` (`tank_5_1_boss`).

**Click routing** (`Board::MouseDown` `0x00543920`):
1. If minis exist (`+0xbc` non-empty), the boss exists and the click y > 40: try `Hit` on each mini in list order and stop at the first one killed. Then a shot effect at `(x − 40, y − 40)` (`0x00543640`).
2. Then, if the boss exists: `boss.Hit(x, y)` (no y check) and the shot effect.
3. Then the normal alien (`+0xb8`), Bilaterus (`+0xf4`) and missile paths. The missile path is gated by `0x004e3ea0`, which is true when the missile list `+0xdc` is non-empty.

On tank 5 in Adventure the food-drop path (`0x00543b1c`) is skipped, so **clicks never drop food** on 5-1. (This is an inference from the branch; there is no shop slot for food either.)

**`Alien::Hit`** (`0x004fa6f0`) for the boss (it returns true only on a kill):
- Returns 0 while `+0x200 > 0` (click cooldown).
- The boss takes the generic branch: health −= laser × 3. Laser is forced to 10, so that's **30 per hit**: 167 hits for 5000 HP, 84 for 2500.
- It plays the shot effect (`0x005436f0`) and a sound, and gets the kind-1 style knockback by which third of the 160 px box was clicked. `DAT_005966d8` is 160.0 (`static`, read from the constant). The same 160 px box is used for **every** kind, so an 80 px mini can be hit up to 80 px right of and below its sprite.
- Health ≤ 0 → death (§11); otherwise `+0x200 = 10`.

Pets don't attack the boss or the minis: the attacking pets are gated off on tank 5 (see [Pets on tank 5](#pets-on-tank-5)).

## 10. Losing

`traced` (`tank_5_1_boss_loss`: `tank5-1_loss_01` and `_02` lose, each with the boss over 1000 damage; the replay compares `profile+0x54`, `+0x4ee` and the board dialog on tank 5). Step 1's purpose stays `static`. `Board::Update` (`0x00548fc0`), tank 5. The normal "no fish left" game over (`0x005392a0`) is skipped on tank 5, since there are no fish. Instead, **when both pet lists `+0xb4` (fish-type) and `+0xb0` (other) are empty**:

1. `0x0053db80(1)` (purpose TODO).
2. `+0x4ee = 0`. `AddAlien` sets it to 1 when it spawns the boss (`0x00545796`), so it reads as "boss fight on"; the sim keeps it in `Board::fed` (the same byte).
3. If the boss exists and `maxhp − hp > 1000.0` (`0x005c3d30`): `++profile+0x54`, which makes the next boss weaker (§5).
4. Dialog id `0x11` (`0x0054b5b0`): "Oops! All of your pets have died!" (`0x005a86b8`), title "GAME OVER" (`0x005a86dc`), button "Click to Continue" (`0x005a8360`).

So the fight is lost when every pet is gone. Pets die by being eaten by minis and summoned aliens (§8).

## 11. Death and cleanup

`traced` (`tank_5_1_boss`) (the boss died with a mini in `+0xbc` and no alien or missile left), and (`tank_5_1_boss_loss`, `tank5-1_bilat_01`) with a summoned Bilaterus in. `Alien` death (`0x004f9c70`) for kind 0x15:

- **No diamond**: the diamond drop is gated on `board+0x110 == 0`, and the boss is still in `+0x110` at that point. The same gate means **no alien drops a diamond on 5-1 while the boss lives**.
- Debris: the generic branch. `rand() & 1` blood pairs, `rand(3)` gib pairs, `rand() & 1` pairs, sounds `0x11d` and `0x11e`, then a DeadAlien (`0x005442c0`). The DeadAlien's RNG is heap-dependent as for other aliens (`objects/alien-sylvester.md`).
- `0x00539c90` (last-alien lockout, `+0x2c8 = 36`).
- **Boss cleanup** `0x004f9950` (kind 0x15 only):
  - `board+0x110 = 0` and **`board+0x4f4 = 1`** (boss defeated).
  - Every mini in `+0xbc` is removed (`0x005420e0`).
  - Every alien in `+0xb8` and every missile in `+0xdc` is collected and killed with `0x004d6830(1)`.

Bilaterus (`+0xf4`) is not in the cleanup list, and a summoned Bilaterus **outlives the boss** (`traced`, `tank_5_1_boss_loss`): in `tank5-1_bilat_01` the boss died at clock 1306 and the worm stayed in `+0xf4` until the egg was bought (about clock 1600). With the boss gone the pets stop counting as prey, so with no fish on 5-1 the worm wanders; the egg still reveals with it alive.

## 12. Completion

Confidence per claim. Step 1 (egg reveal) `traced` (`tank_5_1_boss`). Steps 2–4 are checked by `tank_5_1_completion` (capture `tank5-1_win_01`): the board replay runs to the last board tick (2999, boss dead, egg revealed), the test clicks the egg on a board built from that snapshot and runs `Profile::finish_level(5, 1)` on a profile built partly from the capture, partly from stated inputs, and compares the result with the profile the capture read on the hatch screen's first tick (3000). What that makes each claim:

- Step 2, one click on the $0 egg ends the level, money unchanged: `traced` for the outcome (the capture's next tick is the hatch screen; the sim's click gives `level_complete`). The click itself is applied by the test, not replayed from an input on a compared tick.
- Step 3, advance to 5-2: `traced` (hatch-screen profile reads tank 5 level 2). Lost fights unchanged (21): `traced`.
- Step 3, Presto unlocked: only the result is observed. The capture shows `presto = 1` and 24 pets owned after the win, but the recording profile already owned all 24 pets before 5-1, so the original's unlock (`0x00501420`, byte set and `+++0x18`) was never seen changing anything. The unlock is `static`. The test starts its input profile with Presto *not* owned and asserts `finish_level` sets him and the owned count reaches the captured 24; that tests the sim against the spec, not against the original.
- Step 3, +5000 shells: `static`. The capture has no shell count before the hatch screen; the test derives the pre-level shells as hatch shells (5804) minus 5000, so the +5000 check is only consistency. The hatch screen's 5804 itself is `confirmed`.
- Step 4, `profile+0x59` 0 → 1 and times beaten 0 → 1: `traced` (the pre-level values come from the board snapshot's `completed`/`beaten`, the post values from the hatch screen).
- Hatch screen (pet 19, counter, jitter, app RNG): `traced` (`check_hatch_screen`).
- Step 5 stays `static` (not recorded).

1. **Egg reveal** (`Board::Update` `0x0054925c`): on tank 5, when `+0x110 == 0`, `+0x4f4` is set, `+0x2a5` is clear and `+0x3af` is clear → `RevealSlotButton(11, 1)`.
2. The egg costs **$0**, and the counter starts at 3, so **one click** on it completes the level (`Board::BuyEggPiece`, `sim/shop-bar.md#egg-pieces`).
3. Adventure without `profile+0x59`: the level is recorded, the profile advances to 5-2, and pet **0x13 (Presto)** is unlocked with **+5000 shells**. Then the hatch screen opens ("You have been awarded 5000 shells for defeating the Final Boss!").
4. The 5-2 advance sets `profile+0x59 = 1` (game completed) and `++profile+0x50` (times beaten). That counter feeds the "%d%s FINAL BOSS" warning next time.
5. With `profile+0x59` already set, BuyEggPiece takes the `0x0053dc10` path instead (not read).

Also seen in `tank5-1_win_01` but not built or tested: the 5-1 best-time slot (`profile+0x108`, index 20) went from −1 to **16** on the hatch screen. That is the number of pets alive at the end (5 other-type + 11 fish-type), not a time in seconds, so the 5-1 record (`0x00514510`, "5-1 keeps the highest") seems to store pets saved. `confirmed` as a value; the meaning is a `guess` until the record call is read. The sim doesn't write best times yet.

## Pets on tank 5

`traced` (`tank_5_1_boss`): all 18 pets are in the replay (`OtherTypePet::Update` `0x004f2e80`, Niko `0x004e2a20`, the FishTypePet slots 81/82). On tank 5 (`board+0x3c8 == 5`):

- **Stinky** (0), **Clyde** (5), **Rufus** (7), **Rhubarb** (14): the per-pet steering is skipped, so they only wander. Stinky doesn't chase coins, Clyde doesn't chase coins, Rufus doesn't attack aliens, and Rhubarb doesn't snap at or steer to fish.
- **Niko**: the pearl timer doesn't run.
- **Fish-type pets**: the gate (slot 82) isn't called and the abilities (slot 81) return at once. So Prego, Vert, Zorf, Meryl, Shrapnel, Nostradamus, Amp, Gash, Stanley, Wadsworth and Nimbus do nothing special; Gumbo, Gash, Brinkley and Angie see no aliens, fish, food or corpses.
- **Blip**'s wave reticle isn't shown.

## 13. Drawing

`traced` (`tank_5_1_boss_frames_match_original` in `crates/insaniquarium-app/tests/frames.rs`, frame set `tank51_boss_01`) except where a claim says otherwise. The set is ten frames of 5-1 at ticks 14262–14397, 15 ticks apart. The boss's health was pushed to 3000 with `orig_mem.py`. The max was 4875 because one earlier fight was lost (§5), so the bar is part full. Frames 0–3 show the boss, five or six minis (in frame 1 one is still warping in) and a summoned Gus (kind 4). Frames 4–9 show the all-pets-died dialog over the fight. Every frame matches with no masked region.

A second set, `tank51_hit_01` (`tank_5_1_boss_hit_flash`), has 16 frames at ticks 2768–2813, 3 ticks apart, with autoplay clicking the boss. The boss's cooldown `+0x200` is 4, 8, 9 and 8 in frames 0, 3, 7 and 14, and 1 in frames 2, 5, 9, 11 and 13. All 13 fish-type pets and 5 other pets are alive, and a mini warps in at counter 3 in frame 3. Rising bubbles (the global stream, not modelled) are masked per frame. Most of the masks are at x 190–290, and none covers the boss's face.

`Alien::DrawSprite` (`0x004dae20`) picks the sheet with a jump table indexed by kind − 1:

- The boss (kind 0x15): `IMAGE_BOSS` (10×2, 160 px cels), rows and mirroring as kind 1 (`alien-sylvester.md` §7.1), with the white hit flash: the same cel again, additive white at alpha `25 · +0x200`. The flash is `traced` (`tank_5_1_boss_hit_flash`). With the flash left out, frames 0/3/7/14 fail at about 2% each. A per-tick alpha step of 25 fits best: the mean error in the boss's box is about 3 per pixel, against 7–8 for 23 or 27 and 10–15 for 20 or 30. At cooldown 1 (alpha 25) the flash is within the compare tolerance either way.
- The minis (kind 0x14, `0x004daecf`): `IMAGE_MINISYLV` (`smallsylv`, 10×2, 80 px cels), with kind-1 rows. The hit flash is skipped for kind 0x14 (`0x004db00a`, `static`; minis die on the first hit anyway, §8).
- **Warp-in**, for any kind: while `+0x158` is 1..9 the cel is drawn stretched to `size − s` square at `(+s/2, +s/2)`, with `s = trunc(size · counter / 10)` (`DrawImageMirror_Stretch` `0x004561c0`). A mini at counter 1 is drawn at 72 px. The stretch is **bilinear**, sampled from the destination pixel's centre (`fx = (i + 0.5) · 80 / dw − 0.5`). In `tank51_hit_01` frame 3 a mini at counter 3 (56 px) has 1 interior pixel of 816 off with bilinear filtering, against 34 with nearest-neighbour. At 72 px (`tank51_boss_01` frame 1) either one passes, but sampling from the pixel's left edge leaves a 7% region. The app filters bilinearly; every frame set passes with it.
- **Health bar** (`0x004db122`–`0x004db1b6`): drawn when the kind is 0x15, or for any alien when Blip `+0x178` is present and the tank isn't 5.
  - `barW` is `IMAGE_HEALTHBAR`'s width (the image's `+0x24`, read at `0x004db14d`; `+0x28` is its height). That is 127 for the shipped 127×15 image.
  - The fill is `IMAGE_HEALTHBAR` at widget (10, h − 3), where `h` is the widget height `+0x3c` (160 for the boss). It is clipped to the width `_ftol(barW · health(+0x1f0) / max(+0x1f8))`, clamped to 0..barW.
  - `IMAGE_HEALTHBARTUBE` is drawn over the fill at the same point.
  - At 3000 of 4875 the fill is trunc(78.15) = 78 px wide, as in the frames.
- Shadows (`0x00544800`, the alien case at `0x0054485b`): shadow type 2 unless the kind is 0x14, which gets type 0 (the fish shadow). So the boss has a type-2 shadow and each mini has a type-0 shadow. Read statically; the frames match with it. `0x00544370` only adds a shadow while fewer than 40 exist.
- Draw order with the boss in: pets, fish pets, missiles, the boss, the aliens, the minis, the shots. This is the update order from the implementation notes. The frames have no overlap that would show a different order, so the order is `static`.
- No "Tank %d-%d" label on tank 5: `Board::Draw` skips it when `+0x3c8 == 5` (`0x0053fcd8`).
- The loss shows the generic board dialog 0x11 with the pets text (§10), as in frames 4–9. Dismissing it goes to the main menu, like GAME OVER (`framework/dialog.md`). The dismissal is `static`.

The app's `--boss` flag starts 5-1 directly (an unsaved profile with the 19 pets of tanks 1–4), because normal play still stops at the preview end after 3-5. `renders_boss_and_minis` (`crates/insaniquarium-app/tests/render.rs`) is a smoke test that the boss, the bar, a mini and the dialog draw.

## 14. Open questions

`static` (a list). `tank_5_1_boss` settled the pets' tank-5 gates and minis and summoned aliens eating pets; `tank_5_1_boss_loss` settled pair 9's stale B, the Bilaterus outliving the cleanup and the loss bookkeeping. Still open:

- Where the nearest-prey scan's master-set order puts pets relative to fish (the sim puts pets after every fish list; tank 5 has no fish, so this only matters for summoned aliens if fish ever appear).
- What does `0x0053db80(1)` do on the loss path?
- The exact meaning of `profile+0x54` (it counts lost fights with > 1000 damage, traced; whether anything else writes it is not known).
- The boss's music and the arrival sample.
- What `+0x2a5` and `+0x3af` gate in the egg reveal.
- `profile+0x59` replays: the `0x0053dc10` completion path.
- What the 5-1 record (`0x00514510`) stores in `profile+0x108`: 16 = pets alive in `tank5-1_win_01`.

## Implementation notes

`traced` (`tank_5_1_boss`) (built 2026-12-08, traced 2026-12-09).

- **Update order** (z-order rebuild `0x0053aa40`): with no boss, aliens (`+0xb8`) and the Bilaterus (`+0xf4`) update before the pets. With the boss in, they move to **after** it: pets, fish pets, missiles (`+0xdc`), Bilaterus debris (`+0xe0`), then the boss (`+0x110`), aliens, Bilaterus, the minis (`+0xbc`), the shots. The sim mirrors this (`update_aliens`/`update_bilaterus` in one place or the other).
- **Same-tick updates** (found by the replay, mechanism not identified): a summoned alien's warp steps on its spawn tick, and missiles fired by an alien during the boss-branch alien pass step on theirs, though both lists come earlier in z-order. The sim steps the new warps after the summon and the new missiles after the alien pass.
- **Missiles target pets.** `PickTarget` (`0x004e8df0`) takes object types `0x14`/`0x15` (pets) while the boss is in, by the same farthest rule. A missile hit on a pet (`0x004f93a0` → `0x004e0e70`) removes the pet: no corpse, no sound. A pet's `+0x98` links its missile (`Pet::missile`).
- **Prey centre** for nearest-prey and the eat test is the prey's widget + half its size (Amp 160×80, Ultravore 160×160, else 80×80).
- **Lockout check before the boss click.** `Board::MouseDown`'s lockout reset (`0x00543972`) runs before the mini/boss hits.
- **Kind 7 submerged with the boss in**: `Alien::Hit` (`0x004fa7e0`) skips both the heal and "Stop shooting!" when `board+0x110 != 0` (`alien-kind7.md` §4.2, Submerged). The knockback and cooldown still apply.
- **Ties.** The nearest-prey scan walks the master set in object-address order, so an exact distance tie between two pets is an implementation artifact; replays name the winner with `ArtifactPlan::mini_choice` (as `eat_choice` does for aliens). Summoned aliens tie between pets too (`tank5-1_win_01` tick 1717: two fish pets at d² = 901 from a kind 7); with the boss in, the replay's `eat_choice` hint also ranges over the stand-in and pet prey.
- The boss's summon logic runs inside the chase helper, before the wander steering draws. So per tick the order is: wave summon draws (if due), mini summon draws (if due), then wander draws. The sim splits `Alien::Update` into `warp_step`, the board's summons, `boss_steer` and `finish_update`.
- The sim holds the boss in `Board::boss` and the minis in `Board::minis`. The pets join every alien's prey list (as position stand-ins after the fish) while the boss is in.
- The arrival sample `DAT_005e8c9c` isn't identified; the sim plays ROAR.
- The lost-fight count `profile+0x54` is `Profile::vt_emptied` (the save field's old name). The board copies it in at level start and writes it back when the game-over button is pressed.
- `0x0053db80(1)` on the loss path isn't modelled.
- The egg reveal ignores the `+0x2a5`/`+0x3af` gates (both clear in Adventure, `guess`).
