# Plan: tank 3 (levels 3-1 to 3-5)

Status: plan with `static` values read from the binary (SetupShop @ `0x00541200`, OnStageUp @ `0x004f1840`, InitLevel @ `0x00541a20`). Recording/tracing still needed.

## What tank 3 adds

From `SetupShop` (`0x00541200`, `sim/shop-bar.md#shop-setup`):

- **Shop:** guppy, food quality, food quantity, **Guppycruncher** (slot 7, $750), **Beetlemuncher** (slot 8, $2000), weapon ($2000), egg piece. No carnivore, no star potion, no Starcatcher. On 3-1 the Beetlemuncher and weapon slots are unmapped (buying a Guppycruncher on 3-1 reveals slot 11 egg; on 3-2+ it reveals slot 8 Beetlemuncher; buying a Beetlemuncher reveals slots 10 weapon and 11 egg; `shop-bar.md#per-slot-behaviour`).
- **Egg prices:** `static` (read from SetupShop @ `0x00541200`). 1000 / 5000 / 7500 / 10000 / 15000 by level.
- **Wave kinds `+0x2bc`:** `static` (read from SetupShop). 3-2 and 3-5 each make **one app-`MTRand` draw**; the others set it directly. **Kinds 6 and 7 are new.** Per the alien ctor table (`alien-sylvester.md`): kind 6 divisor 3.5, 220 HP, y forced to 280; kind 7 divisor 0.5, 260 HP. Kind 6 fires **kind-1 missiles** (`alien-kind5.md#shared-with-kind-1-tank-3-alien-kind-6`).

  | Level | Egg price | Wave kind `+0x2bc` | Slots unmapped | RNG |
  |---|---|---|---|---|
  | 3-1 | 1000 | 3 (Balrog) | 8, 10 | – |
  | 3-2 | 5000 | `(r & 1) \| 4`: 4 or 5 | – | 1 app draw |
  | 3-3 | 7500 | 7 | – | – |
  | 3-4 | 10000 | 6 | – | – |
  | 3-5 | 15000 | `(r & 1) \| 6`: 6 or 7 | – | 1 app draw |

- **Initial countdown `+0x2c0`:** 3000 (InitLevel default @ `0x00541a20`; SetupShop does not override it for any tank-3 level). `static`.
- **Stage-up reveals:** `static` (read from OnStageUp @ `0x004f1840` assembly). When a guppy reaches stage 2 (large), reveals slots **2** (food quality), **3** (food quantity), **7** (guppycruncher) with pop animation. No messages. Then the purchase chains above (buy guppycruncher → reveal 8 on 3-2+, or 11 on 3-1; buy beetlemuncher → reveal 10, 11).
- **New objects:**
  - **Guppycruncher** (`Sexy::Grubber`, type `0x09`, list `+0xc4`): bought fish. Eats small guppies like the Carnivore, but instead of dropping diamonds it drops **Beetles** (Larvae). Spec needed: `objects/guppycruncher.md`.
  - **Beetlemuncher** (`Sexy::Gekko`, type `0x07`, list `+0xcc`): bought fish. Eats the Beetles dropped by the Guppycruncher and drops coins. Shares slot 82 (`0x004e1550`) with Oscar (`carnivore.md`). Spec needed: `objects/beetlemuncher.md`.
  - **Beetle / Larva** (`Sexy::Larva`, type `0x1d`, list `+0xc8`): the intermediate currency dropped by the Guppycruncher and eaten by the Beetlemuncher. Not a Fish (inherits directly from GameObject; see `board.md#class-hierarchy`). Spec needed: `objects/larva.md`.
  - **Alien kind 6**: floor walker like the Destructor (y = 280), fires kind-1 missiles. The missiles are **redirectable by clicks** (click changes their heading instead of destroying them), have an additive glow draw, play `0x11f` on removal, get removed when out of bounds, lose the clamp once redirected, and their hit path checks Wadsworth's shelter (`alien-kind5.md#8`). Firing uses `PickTarget(0)`/`(1)`, sample `0x143`, launch points from offsets `+0x46`/`+0x0a` (`pet-stanley.md#open-questions`). Arrival sound: `0x134` ROAR2 (`alien-kind5.md#2`). Spec needed: `objects/alien-kind6.md`.
  - **Alien kind 7**: divisor 0.5 (very fast), 260 HP. Has a state byte at `+0x204` that Itchy, Gash and Stanley skip (`pet-itchy.md#target`, `pet-gash.md#alien-chase`, `pet-stanley.md#target`). Presumably this is a "submerging" or "hiding" state. Almost nothing else is known. Spec needed: `objects/alien-kind7.md`.
  - **Kind-1 missiles** (`Missle` kind 1): fired by alien kind 6. Spec needed in `objects/alien-kind6.md` or a shared missile spec.
- **Backdrop** index 4 (`FUN_00538a10(4)` in SetupShop; `+0x3e8`), tank-3 music (module 2, order 32; `assets/music.md`).
- **Pets hatched** (from `hatch-screen.md#pet-award-table`): 3-1 Seymour (10), 3-2 Shrapnel (11), 3-3 Gumbo (12), 3-4 Blip (13), 3-5 Rhubarb (14).
- **Pair wave kinds**: the pair-kind table maps kind 10 → 7+3, kind 11 → 5+6, kind 12 → 3+8. However, **no pair kinds appear on tank 3**: the 3-5 re-roll (`(!r & 1) | 6`) only produces kinds 6 or 7, and there is no pair branch. Pair kinds first appear on **tank 4**: 4-3 (kind 10), 4-4 (kind 11), 4-5 (kinds 10/11/12). `confirmed` from the binary re-roll code at `0x548d35`.

`static` for the list itself (wave kinds, egg prices, reveals all read from the binary). Fish class specs are TODO.

## Prerequisites

- **Tank 2 complete** (all 5 steps done, `traced`). The sim already handles: star guppies, Starcatcher, alien kinds 4 and 5, kind-0 missiles, Stanley's shoot-down, the Sneeze of Power, and the 2-5 re-roll.
- **Bonus screen**: done (`traced`). The 2-5 → bonus → tank 3-1 transition is the same code path as 1-5 → bonus → 2-1. The bonus screen after tank 2 sells pets 20–23 and the two upgrades; the exit flow (Continue → pet screen → 3-1) is the same.

## Steps

`static` — same workflow as tank 2: spec from the binary → build → record the original → replay and fix until exact.

### 1. Ghidra read: tank 3 SetupShop and the new fish classes

**SetupShop and OnStageUp: done** (`static`, read from cached decompilation).

- SetupShop tank-3 branch: wave kinds, egg prices, re-roll formulas, initial countdown all recorded above.
- OnStageUp tank-3 branch: reveals slots 2, 3, 7 with pop animation, no messages.

**Economy chain done** (`confirmed`, `t3-ghidra-b-ecosystem`):

- **Grubber** (`guppycruncher.md`): spawn, ctor (5 draws), Init fields, behaviour (colour fade, hunger countdown, starving check at ≤ 0, chase at < 900), Larva drop timer. All `confirmed`.
- **Gekko** (`beetlemuncher.md`): spawn (12 draws), ctor, Init fields (type 7, stage 7, coin interval), Fish::Update overrides (hunger, prey chase, Larva bite, coin drop kind 6). All `confirmed`.
- **Larva** (`larva.md`): ctor (1 phantom draw), AddBeetle (no shadow/splash), Update (rise at 1.0/tick, removal at y < 64, click sets caught flag → $150 on exit, mouse-visible at y < 320), Draw (10 cels, 5 cols). All `confirmed`.

**Combat aliens done** (`t3-ghidra-c-combat`):

- **Alien kind 6** (`alien-kind6.md`): most sections `traced` via `tank_3_4`. Drawing/sound sections now `confirmed` from Ghidra: `DAT_005e8e58` (= `IMAGE_ULYSSES`; this line first called it `IMAGE_KIND6`), 10×3 layout (row 2 for fire animation, not 10×2), no fire flash (kind 5 only), volley sound confirmed as `0x143`. Second missile position corrected (different from first: `+0x4e/+0x10` vs `+0x46/+0x18`). Wadsworth hit check (§6.2) and click redirect (§6.4) remain `static`.
- **Alien kind 7** (`alien-kind7.md`): new spec, all `static` from Ghidra. Fast alien (div 0.5, 260 HP) that alternates surfaced/submerged every 301–400 ticks. Surfaced: chases and eats fish. Submerged: slow (div 2.0), pets skip it (`+0x204`), laser heals it (+3·laser, "Stop shooting!" message). Panic dive at health < 100 if first submerge hasn't happened. 9-zone knockback, 5-row sprite sheet (surfaced/submerged × normal/turning, plus transition row).

Existing economy specs (`guppycruncher.md`, `beetlemuncher.md`, `larva.md`) are `confirmed`.

### 2. 3-1: Guppycruncher economy

`traced` (`tank_3_1`).

The first tank 3 level. Shop has guppy ($100), food quality ($200), food quantity ($300), Guppycruncher ($750), and egg piece ($1000). Slots 8 (beetlemuncher) and 10 (weapon) are unmapped. Wave kind 3 (Balrog), countdown 3000. No Guppycruncher bought on this recording (no new objects exercised; that's step 3). The recording exercises the tank-3 shop setup, wave table (kind 3, countdown 3000), stage-up reveals (slots 2, 3, 7 on first large guppy), and a Balrog wave.

**Test:** `tank_3_1` replays `tank3-1_full_01` exactly (Stinky, Niko, Itchy; money pushed to 1500, countdown to 400).

### 3. Beetlemuncher (Gekko) and the full economy chain

`static` (a plan).

3-2 introduces the Beetlemuncher. Buying a Guppycruncher now reveals slot 8 (Beetlemuncher). The economy chain is: guppy → food → growth → Guppycruncher eats small guppy → drops Larva → Beetlemuncher eats Larva → drops coin.

**Record:** a full 3-2 (or a focused zoo on 3-2) that exercises: buying both the Guppycruncher and the Beetlemuncher, the Beetlemuncher eating a Larva, its coin drop, the reveal chain (buy Guppycruncher → reveal 8, buy Beetlemuncher → reveal 10/11), and the 3-2 wave (random kind, 1 draw).

**Build:** Gekko, the slot-8 purchase and reveal chain.

**Test:** `tank_3_2` (or `tank_3_2_beetlemuncher`) replays exactly.

**Done for the economy chain:** `traced` (`tank_3_gekko_larva`, 2026-12-14). `tank3-2_gekko_larva_01` (Stinky and Niko, money pushed to 6000, countdown held at 9000, no Larva clicks) buys a Guppycruncher at tick 3597 and a Beetlemuncher at 3616 (the reveal chain and both purchases). The Gekko eats Larvae at ticks 4156 and 4653, drops kind-6 coins from 3816, and starves at 5566. The replay matches every compared list, Gekkos and Larvae included, over 5549 snapshots with no RNG resync. Getting there took three fixes, all read from the disassembly: the Gekko's chase steering (`beetlemuncher.md#prey-chase`), its prey distance (`#find-prey`), and the empty-tank check counting Guppycrunchers, Beetlemunchers and Ultravores (`board.md`, "No fish left"). The sim had raised GAME OVER at tick 4893, when the last guppy died while the Gekko still lived. The 3-2 wave is still only covered by `tank_3_2`, which has no Gekko.

### 4. Alien kind 6 and kind-1 missiles

`traced` (`tank_3_4`).

Kind 6 is a floor walker (y = 280) that fires kind-1 missiles. Kind-1 missiles are **redirectable**: a click changes their heading instead of destroying them, so they can be bounced away from fish. They are removed when they leave the tank bounds. This is the main new combat mechanic on tank 3.

**Test:** `tank_3_4` replays `tank3-4_full_01` exactly. Exercised: kind-6 spawn, firing (volleys of 2), pre-fire animation (interval−15, ping-pong cel), vx manipulation (cel%5), missile update (no smoke trail — corrected from the static claim), death with kind-1 missile retention (`kill_alien` only removes kind-2), and the `focus_paused` fix (Release no longer blindly unpauses).

**Not yet exercised:** click-to-redirect, Wadsworth shelter check, Stanley vs kind-1 missile. These remain `static` in `alien-kind6.md`.

**Missiles on Guppycrunchers** (`traced`, `tank_3_grubber_missiles`, 2026-12-15): `tank3-5_grubber_missile_01` (3-5, no pets, money 30000, wave kind 6 pushed, two Guppycrunchers bought). PickTarget takes Guppycrunchers, Starcatchers and Beetlemunchers (types 7..9) as well as guppies, Oscars, Ultravores and Breeders; the kind-6 volleys at board clocks 3085 and 3589 each put a missile on a Guppycruncher and kill it. The replay compares the Guppycruncher list (every field, `+0x98`, the `+0x90` crosshair counter), the corpses and the missiles with no masks. The firing gate is `has_fish || boss` (`0x004d4580`), and kind 6's pre-fire check is a PickTarget. Starcatcher and Beetlemuncher targets, and redirected-ball hits on them, are built but `static`.

### 5. Alien kind 7

`traced` (`tank_3_3`).

Kind 7 is a fast alien (divisor 0.5, 260 HP) that **alternates between surfaced and submerged** states every 301–400 ticks. When surfaced it chases and eats fish (like Sylvester, but 4× faster). When submerged (`+0x204 ≠ 0`): divisor changes to 2.0 (slow), pets skip it, and **laser hits heal it** (3·laser, "Stop shooting!" message). The submerge timer `+0x194` counts toward threshold `+0x198` (400); it starts at 200 (first submerge at tick 200 after spawn). A panic dive triggers if health drops below 100 before the first natural submerge. The 5-row sprite sheet has surfaced/submerged × normal/turning rows plus a transition animation row.

Full spec: `objects/alien-kind7.md` (all core sections `traced` via `tank_3_3` and `kind7_panic_dive`; 3-5 draw and Rufus targeting `confirmed`; VT health deferred; warning line corrected to TYPE-P, `traced` by `tank_3_3`). The pair-kind table entry is `confirmed` from binary analysis but not yet `traced`: the 3-5 re-roll (`0x00548cb0`) only produces kinds 6/7, never pair kinds. Pair kind 10 (7+3) first appears on **4-3** (`(r & 1) ? 4 : 10`, 50%) and **4-5** (40% via `r % 5`); tracing requires tank 4 sim support and a recording.

**Test:** `tank_3_3` replays `tank3-3_full_01` exactly: spawn, surfaced chase/eat, submerge/surface toggle (div 0.5↔2.0), laser healing while submerged (+6.0 per hit, 32 events), Itchy at full damage (1.0/tick, not 0.25 — corrected from the static claim), and death.

**Correction:** the spec originally claimed kind 7 uses the reduced-damage table (Itchy 0.25, Gash 0.5) from kinds 4/5. The capture disproves this: Itchy deals 1.0/tick (full `STAB`), and the reduced table applies **only** to kinds 4 and 5.

### 6. 3-5 (random wave kind, possibly a pair)

`traced` (`tank_3_5`).

The final tank 3 level. 3-5 makes one app draw to pick the wave kind (`r & 1 | 6`, got 6). The recording exercises the full level with Stinky and Niko as pets, including pearl collection during alien presence (the pearl widget is checked before the shoot path). The fix: the board's click handler now checks `self.pearls` inside the alien-present branch, before regular coins, matching the original's front-most-widget z-order.

**Test:** `tank_3_5` replays `tank3-5_full_01` exactly (5378 snapshots, 95 pearl ticks).

### 7. Open static claims and integration

After steps 2–6, remaining `static` claims from the pet specs that mention tank-3 objects:

- **Rhubarb flings** Gekkos and Ultravores (`pet-rhubarb.md`): the snap box checks `board+0xcc` (Gekkos). Needs a tank 3+ recording with Rhubarb chosen and a Beetlemuncher near the floor.
- ~~**Shrapnel bombs** kill Grubbers and Breeders (`pet-shrapnel.md`): `+0xc4` Grubbers → `0x004f2890(1)`.~~ Done (2026-12-14): the sim's bomb now walks Gekkos, Pentas and Grubbers too (before it skipped them, and `tank_3_shrapnel_grubbers` only passed with the Grubber list and Larvae masked). The replay now compares the Grubber, its corpse, the 3-1 message and the Larvae: the bomb kills the Grubber at capture tick 8171, where the sim's used to live on and drop a Larva at 8443. The recorder holds the Grubber's hunger at 1400 (`orig_mem.py grubber_bomb`); the replay adopts that hunger (gap > 100), which removed the sim Grubber starving first (the tick-5392 Larva difference). Gekko victim traced 2026-12-15 by `tank_3_shrapnel_gekko` (3-2 `tank3-2_shrapnel_gekko_01`, bomb kills the Beetlemuncher at capture tick 4323; no RNG resync). Penta victim still `static` (no Starcatcher on tank 3; needs a tank-2 recording).
- ~~**Blip reticle** (`pet-blip.md`): first capture should be tank 3-5+ with Blip, checking the shop at tick 201 and the alien spawn y (280).~~ Done: `tank_3_blip` replays 3-4 with Blip; shop reveal and spawn y 280 both match.
- ~~**Wadsworth shelter vs. kind-1 missiles**: the hit check on kind-1 missiles tests shelter, unlike kind-0. A recording with Wadsworth on a kind-6 level would confirm.~~ Done: `tank_3_4_wadsworth` replays 3-4 with Wadsworth (Stinky, Niko, Wadsworth); kind-6 alien fires kind-1 missiles, shelter blocks the hit on stage-0/1 guppies, large guppies are killed. `alien-kind6.md` §6.2 now `traced`.
- ~~**Gumbo lure** with Gekkos/Grubbers: whether `board+0x174` affects fish types beyond guppies.~~ Done: `tank_3_gumbo_nonfish` replays 3-2 with Gumbo and two Beetlemunchers; Gekkos (`+0x229 = 0`) and Grubbers (not Fish) are **not** lured. `pet-gumbo.md` updated.
- ~~**Angie revival** of Gekkos, Grubbers, Breeders (`pet-angie.md`): the re-creation functions at `0x005451c0` (Gekko), `0x005454f0` (Grubber) are listed but not traced.~~ Done (Grubber): `tank_3_angie_revivals` replays 3-1 with Shrapnel, Stinky and Angie; a bomb kills a Grubber, Angie revives it (kind 9 corpse → fresh Grubber). Until 2026-12-14 the sim had no kind-9 revival branch (the test passed with Grubbers and Larvae masked; the tick-5312 Larva difference). Now `0x005454f0` is in (Grubber ctor with its own y, shadow; 6 draws), and the Grubber list, Larvae, corpses and messages are compared. Gekko and Penta revival not in the sim (`static`), Breeder revival `confirmed`.
- ~~**Larva clicks** (`larva.md`): reveal at y 320, click, double click, escape.~~ Done: `tank_3_larva_click` replays 3-1 (`tank3-1_larva_01`, autoplay `--larva`) with Larva fields, `board+0x4a8` and money compared. It also corrected the Guppycruncher from the disassembly (mouth timer `+0x1a4` blocking the reroll, `r & 7` modes, its own swim table, x-only steering and the jump, 560/355 clamps, chomp and gore on eat, the 3-1 death messages, kind-9 corpse floor 365/370).

These can be batched into one or two focused recordings on 3-5 (or a zoo) and folded into the step that first records that level.

Report back after each step.

`static` (a plan).
