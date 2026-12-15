# Plan: tank 4 (levels 4-1 to 4-5 + boss)

Status: plan only. Facts cited below are `static` unless a spec says otherwise. Per-item confidence is in the linked specs.

## What tank 4 adds

From `SetupShop` (`0x00541200`, `sim/shop-bar.md#shop-setup`):

- **Shop:** **breeder** (slot 1, $200 — replaces the guppy), food quality, food quantity, **carnivore** (slot 4, $1000), **ultravore** (slot 9, $10 000), weapon ($5000), egg piece. No guppy buy, no star potion, no Starcatcher, no Guppycruncher/Beetlemuncher. On 4-1 the ultravore and weapon slots are unmapped.
- **Egg prices:** 3000, 25 000, 50 000, 75 000, 99 999.
- **Wave kinds `+0x2bc`:** 4-1 → 3 (Balrog), 4-2 → **kind 8 (Bilaterus)**, 4-3 → 4 (Gus), 4-4 → kind 8, 4-5 → kind 8. No RNG draws in `SetupShop` for tank 4.
- **Post-spawn re-rolls** (`0x548d35`): 4-1 and 4-2 keep their kind every wave; 4-3 re-rolls between kind 4 (Gus, 50 %) and **pair kind 10** (kind 7 + Balrog, 50 %); 4-4 re-rolls between kind 8 (Bilaterus, 50 %) and **pair kind 11** (Destructor + kind 6, 50 %); 4-5 re-rolls `r % 5` → pair kind 10 (40 %), pair kind 11 (40 %), kind 8 (20 %). Kind 12 (Balrog + Bilaterus) only in mode 4. Full detail in `objects/alien-pairs.md` and `shop-bar.md`.
- **Initial countdown `+0x2c0`:** 3000 (InitLevel default; SetupShop does not override for tank 4). `static`.
- **Stage-up reveals** (`0x004f1840` at `0x4f1b48`): when a guppy reaches stage 2, reveals slots **2** (food quality), **3** (food quantity), **4** (carnivore). No messages. Then the purchase chains: buy carnivore on 4-1 → reveal 9 (ultravore), reveal 11 (egg; skips weapon); buy carnivore on 4-2+ → reveal 9, 10 (weapon), 11. Buy ultravore → reveal 10, 11.
- **Economy chain:** breeder → food → guppy → (guppy grows) → carnivore eats small guppy → ultravore eats carnivore → kind-7 coin ($2000). The player buys breeders ($200) to generate guppies, then scales up through carnivores ($1000) to ultravores ($10 000). This is the highest-value chain in the game.
- **New objects:**
  - **Breeder** (`Sexy::Breeder`, type `0x0a`, list `+0xc0`, not a `Fish`): $200, slot 1. Eats food pellets and spawns baby guppies periodically. 80×80 widget, shadow type 0. Hunger at `+0x9c`, stages at `+0x1a0` (dead fish kinds 10/11/12). Zorf feeds hungry breeders. Level start places one breeder (2 position draws + ctor draws). Ghidra-analysed spec: `objects/breeder.md`.
  - **Ultravore** (`Sexy::Ultra`, type `0x06`, list `+0xd4`, is a `Fish`): $10 000, slot 9. Eats carnivores from `board+0xa4` (+900, cap 1300, gore `r%3+2` × 2 draws) and drops kind-7 coins ($2000) every 200–449 ticks. 160×160 widget, shadow type 2, divisor ∈ {2.0, 1.8, 1.6}. 8 ctor draws (Fish::Init 6 + hunger `r%200+600` + coin-interval `r%250+200`). Buy = 13 app draws, `SOUND_SPLASHBIG` (no `PlaySplash`). 3-bubble splash-in branch. Ghidra-analysed spec: `objects/ultravore.md`.
  - **Bilaterus** (`Sexy::Bilaterus`, type `0x17`, list `+0xf4`, not an `Alien`): the tank-4 alien, kind 8. One `+0xf4` entry per worm: 2 heads (100 HP each) and 6 bones. The lead head chases or wanders and eats fish it touches, as do the bones. Clicks deal 2·laser + 2 with knockback; pets and Stanley also damage it. No BoxingGlove (that is Walter's). 11 app draws at construction, warp-in, no shadow. Wave countdown freezes while `+0xf4` is non-empty. Warning: "ALIEN SIGNATURE TYPE-II DETECTED". Ghidra-analysed spec: `objects/alien-kind8.md` (all `static` except the `traced` wave freeze).
  - **Pair wave kinds** (10, 11): a single wave spawning two aliens at positions A and B via recursive `AddAlien`. 10 → kind 7 + Balrog (first on 4-3), 11 → Destructor + kind 6 (first on 4-4). 6 app draws per pair spawn. Warning: "MULTIPLE ALIEN SIGNATURES DETECTED". Full spec: `objects/alien-pairs.md`.
- **Backdrop:** index **5** (`FUN_00538a10(5)` in `SetupShop` tank-4 branch; `+0x3e8`). Full mapping: tank 1 → 1, tank 2 → 2, tank 3 → 4, tank 4 → 5, tank 5 → 6 (backdrop 3 is skipped in Adventure). `static` (cached Ghidra decompilation of `SetupShop` at `0x00541200`). Tank-4 music: module 2, order 45 (`assets/music.md`).
- **Pets hatched** (from `hatch-screen.md#pet-award-table`): 4-1 Nimbus (15), 4-2 Amp (16), 4-3 Gash (17), 4-4 Angie (18), 4-5 **no pet** (id 999, "Evil Alien Mastermind").

`static` for the list itself; each item's confidence is in its own spec. The pair dispatch table and re-roll formulas are `confirmed` from binary analysis (`alien-pairs.md`, `shop-bar.md`). Breeder and Ultravore specs are `static` (Ghidra-analysed, no recordings). Bilaterus spec (`alien-kind8.md`, rewritten 2026-12-07) is `static` apart from the `traced` wave freeze.

## Prerequisites

- **Tank 3 complete** (all 7 steps done). The sim already handles: Guppycruncher/Beetlemuncher/Larva economy, alien kinds 6 and 7 (including kind-1 missiles, submerge/surface, panic dive), and the 3-5 re-roll.
- **Bonus screen** after tank 3: same code path as after tanks 1 and 2. `traced`.

`static` (prerequisites are met).

## Steps

`static` — same workflow as tanks 2 and 3: spec from the binary → build → record the original playing the level → replay and fix until exact.

### 1. Ghidra: SetupShop, egg prices, wave kinds, re-roll formulas

**Done** (`static`/`confirmed`).

SetupShop tank-4 branch: shop slots, egg prices, wave kinds, re-roll formulas all recorded in `shop-bar.md`. The pair-kind table and per-level re-roll formulas are `confirmed` from binary analysis at `0x548d35`–`0x548df4` and `AddAlien` at `0x00545620`. Breeder and Ultravore specs (`objects/breeder.md`, `objects/ultravore.md`) are complete at `static` confidence from Ghidra analysis. Bilaterus spec (`objects/alien-kind8.md`, rewritten 2026-12-07) covers spawn, constructor RNG, movement, chain following, eating, damage and death, all `static`.

### 2. Breeder and 4-1 baseline

`static` (a plan). Recording done: `tank4-1_full_01` (2026-11-17).

4-1 uses only the Balrog (kind 3, already built) and the new shop layout. The Breeder is the core new fish type.

**Spec status:** `objects/breeder.md` has the full Ghidra-analysed field table, construction (5-param ctor, 2-param ctor), Die path, death sounds, interactions (aliens, Rhubarb, Zorf, Shrapnel, Angie, missiles), and the starvation check. Open at the time: the Update function address, food chase mechanics, the guppy spawn mechanism (interval, timer fields, freeze-during-waves, RNG draws) and drawing. All four have been worked out since. The spawn is now `breeder.md#guppy-spawning`, `traced` (`tank4_1_guppy_spawn`, `tank4_1_clean_header`).

**Build:** Breeder type (spawn, food chase, hunger, death, guppy birth timer), the tank-4 shop layout (slot 1 replaces guppy), the reveal chain (buy carnivore → reveal ultravore → reveal weapon/egg; 4-1 skips weapon), and the level-start path (`0x005471e0`: one breeder with `+0x1a4 = 2`).

**Record:** ~~a 4-1 session (Stinky + 2 others) that buys a breeder and exercises the full reveal chain, plus a Balrog wave.~~ **Done.** `tank4-1_full_01` (Stinky, Itchy, Zorf; CD=5000, 8000 ticks). Exercises: breeder spawning 4 guppies, guppy growth to stage 2, reveal chain (food quality/quantity/carnivore → carnivore buy at tick 4778 → egg reveal), Balrog wave at tick 5268 (killed by Itchy). Breeder eaten by Balrog. Egg counter confirmed: InitLevel sets `+0x43c = 1`, completes at 4 (3 purchases at $3000 each on 4-1).

**Test:** `tank_4_1` replays the recording. The sim diverges at tick 2299 (`growth_needed=7` vs expected 8) because the breeder ctor consumes **10 app-RNG draws**, not the 5 previously guessed by Grubber analogy. This 5-draw deficit from level start shifts the app-RNG stream. Fix: the ctor's draws (6, read in Ghidra) are implemented. Full accounting in `sim/tank4-rng-trace.md`. Since 2026-12-15 `tank4_1_matches_original` runs with no app-stream resync and no masks (every modelled field compared, ticks 1363..=9110), and so do `tank4_1_clean_header` and `tank4_1_guppy_spawn` on `tank4-1_full_02`.

**Breeder fidelity (2026-12-04).** `tank4_1_clean_header` now replays `tank4-1_full_02` with no food or breeder resync. The drift that the resync hid came from the Breeder model, not from guppies. The fixes, all from Ghidra:
- steering centre `y + 45` with the guppy's 6/6/0/0 Y bands;
- bite box bottom `wy + 40`;
- wall deceleration in Update (`x > 535` / `x < 15` before integration, no floor step);
- stage advance at `growth >= growth_needed`, with the redraw after the slurp: `r % 5 + 5` and spawn counter 900 to stage 1, spawn interval `r % 200 + 500` to stage 2;
- the Breeder's own mouse-down (`0x004e4870`), which drops food like a click on a guppy.

`traced` (`tank4_1_clean_header`, which since 2026-12-15 compares `breeders`, `fish` and `sounds` for the whole run with no breeder or fish mask). The breeder's guppy spawn (`0x004f4030` → `0x00546ef0`, 7 app draws, sound `0x136`) is `traced` by `tank4_1_guppy_spawn` (to tick 15129, the first guppy) and by `tank4_1_clean_header` (all five spawns of the run, board clocks 1021, 2079, 3137, 4195 and 4844, and the guppies' deaths after them; the `breeders[0].mode` divergence at tick 16365 was a consequence of the late first spawn and went away with the counter fix); the old one-tick-late spawn came from setting the counter to 900 after the tick's increment (`objects/breeder.md#spawn-rng-order`).

Since 2026-12-07 `tank4_1_clean_header` is no longer skipped in the full replay suite (`cargo test -q -p harness --test tank4_1 -- --test-threads=1`), so a regression in it fails the suite.

### 3. Ultravore and the full feeding chain

**Done** (build: `t4-ultra-build`; record: `t4-ultra-record`).

**Spec status:** `objects/ultravore.md` is fully Ghidra-analysed: vtable (19 slot overrides), `Ultra::Init` fields (type 6, stage 6, 160×160, floor 310, ceiling 75, `+0x229 = 0`), `BuyUltravore` at `0x00544e60` (13 draws), prey list (`board+0xa4`, carnivores), bite check (slot 86, inner 160×80 / outer 220×120 boxes), eat (+900 cap 1300, gore), coin drop (kind 7, $2000, at wx+40/wy+90, vy −1.0), hunger (shared `0x004d6ef0`, −1/tick), 3-bubble splash-in, death (kind-6 DeadFish, floor 310). Coin drop, eat, spawn, and starvation `confirmed` from `tank4-2_ultravore_01`. Open: animation slot 89, census slot 70, drawing details.

**Build:** Ultravore type (spawn with splash-in, prey chase of carnivores, bite/eat, coin drop, hunger/death), and the feeding chain: breeder → guppy → carnivore → ultravore → kind-7 coin. Done in `t4-ultra-build` (15 sim unit tests).

**Record:** `tank4-2_ultravore_01` (Stinky, Itchy, Zorf; CD pushed to 9000 so no Bilaterus wave; carnivore bought at tick ~6266, ultravore at ~6337, carnivore eaten at ~6535, 7 kind-7 coins ($2000) collected, ultravore starved at ~7836). The Bilaterus is deferred to step 4.

**Test:** `tank_4_2_ultravore` passes with per-tick app-stream resync (breeder draws unmodelled). Ultravore-specific raw data is not in the capture (orig_mem.py RAW_LISTS lacks `+0xd4`); the test verifies RNG mti, Stinky, raw oscar, and raw pet_fish match the original.

### 4. Bilaterus (alien kind 8)

**Done** (build: `t4-bilat-build`; record: `t4-bilat-record`). `traced` (`tank_4_bilaterus`) for the parts the recording covers (see Record below); pet and Stanley damage, wandering and pair kind 12 stay `static`.

The Bilaterus (`Sexy::Bilaterus`, type `0x17`) is the tank-4 boss alien — not an `Alien` subclass, with its own multi-segment architecture.

**Spec status:** `objects/alien-kind8.md` was rewritten on 2026-12-07 and is complete enough to build from. All of it is `static` except the wave freeze, which is `traced`. It covers:
- **Objects:** one `+0xf4` entry per worm: 2 heads (100 HP each) and 6 bones.
- **Spawn:** Warp, no shadow, no arrival sound.
- **Constructor RNG:** 11 app draws in a fixed order (2 per head, 1 per bone, 1 for the start flip).
- **Update order.**
- **Lead-head chase/wander:**
  - steering ±0.1, capped at ±1.8;
  - 2.25 px/tick chase;
  - wander re-roll every 21 ticks.
- **Chain following:** resample every 12 ticks, with a leash.
- **Flip:** every 1000 ticks.
- **Eating:** the lead head and the bones eat fish they touch, like an alien. The tail head doesn't.
- **Click damage:** 2·laser + 2, with knockback ±3.5/±4.0. Those are the constants the old draft could not place.
- **Pet and Stanley damage.**
- **Death:** first head → debris and a flip. Second head → 7 debris, gore and a diamond.
- **Debris:** missile kinds 3–5 on `+0xe0`.

Corrections to the earlier draft:
- **BoxingGlove:** the Bilaterus has none. The glove is Walter's (`pet-walter.md`).
- **BiFish:** it is a Virtual Tank fish, not part of the Bilaterus.

Open questions are listed in the spec. Head/bone drawing, the dtor and the coin-click box were read statically on 2026-12-14 (§16, §12, §10); the drawing still needs frames from the original.

**Build:** a Bilaterus worm object (heads and bones as plain data inside it, not separate list entries), Bilaterus debris missiles (kinds 3–5) and the diamond drop. This is the largest new object on tank 4.

**Built 2026-12-07** (`t4-bilat-build`, `static`: no recording yet). `crates/insaniquarium-sim/src/bilaterus.rs` plus the board integration (kind-8 spawn, TYPE-II warning, update slot after the aliens, wave freeze, click damage, eating, both deaths, debris on `+0xe0`, diamond, tank-4 re-rolls for 4-3/4-4/4-5). Tests: `bilaterus_*` in `bilaterus.rs` and `board.rs`. Not built yet: pet and Stanley damage against the worm, pair kind 12 and the mode-4 override, the 4-4 FOURTEEN/JUST KIDDING messages, and the global-stream bubble draws at death. The app does not draw the worm yet.

**Record:** a 4-2 (or 4-4) session focused on the Bilaterus:
- spawn (warp-in);
- chase and wander, with a fish present and with the tank empty;
- at least one 1000-tick flip;
- fish being eaten by the head and by bones;
- clicks with knockback;
- pet and Stanley damage;
- the first-head death (debris and flip);
- the final death (debris and the diamond).

**Recorded 2026-12-08:** `tank4-2_bilaterus_03` (Stinky, Zorf, Walter (not clicked); MONEY 20000, CD pushed to 900; autoplay `--breeders 4 --feed-first --no-egg --worm-flips 1`). Warp-in at clock 1169, the worm chases and eats breeders (rebought to keep 4), flip at 2183, 34 click hits (−6 HP each, knockback velocities 3.5·0.8 and 4·0.8 both seen), first head lost at 2466 (1 debris piece), final death at 2721 (7 debris, gore, a kind-4 coin at the worm widget), and a second wave at 5721 to the end of the capture. `_01` and `_02` (game over before the kill: keep breeders with plenty of money) are kept but not tested.

Not covered by the recording: wandering (the tank always had prey, so the 21-tick re-roll never ran), pet and Stanley damage (no Itchy, Rufus, Gash or Stanley), and BoxingGlove hits (Walter's, not the worm's).

**Test:** `tank_4_bilaterus` passes. It replays with app-stream resync (`needs_app_resync` in `tank1_1.rs`), and the worm and debris lists are compared on every tick (4415 worm ticks), never re-synced. Breeders, fish, coins and money are masked, as in the other tank-4 replays. Breeder state and breeder-born guppies' divisor are taken from the capture each clean tick, because the worm steers on their widgets. The resync was added when the Breeder's draws were still guessed. Since 2026-12-15 the Breeder, its guppy spawn included, is `traced` without resync in the `tank4_1` replays (step 2), so that reason no longer applies. Nobody has yet tested whether `tank_4_bilaterus` (or the other tank4-2/4-4/4-5 replays) passes without the resync.

Sim fixes from the recording: the worm widget stays at (0, 0) until the first tick after the warp-in; followers step toward the target with `+0.02` first, then `−0.02`; the tail head's `left_of_tail` is set in its draw (`0x004e42c0`) when `−30 < tail.x − bone5.x < 36`; debris pieces start `bounced`, count launch 15 → 0 and cycle 10 cels; each final-death gore Bubble takes global draws (`rand & 3`, one re-roll on 3, then 3 more).

### 5. Pair wave kinds (10, 11)

**Done** (`traced`, `tank_4_pairs`).

Pair-kind mechanics were analysed in Ghidra first: the recursive `AddAlien` spawn, the pair dispatch table, list insertion and update order, the RNG cost per pair, the warning messages and the wave freeze. Full spec in `objects/alien-pairs.md`.

**Recorded 2026-12-08:** `tank4-4_pairs_01` (Stinky, Itchy, Zorf; MONEY 20000, CD held at 1500 so autoplay could buy 4 breeders, wave kind pushed to 11; autoplay `--breeders 4 --feed-first --no-egg`). FOURTEEN ALIEN SIGNATURES at clock 1493 and JUST KIDDING at 1668. Pair 11 (Destructor + kind 6) spawned at 1768 and was fought to the end at 2503. Then the kind was pushed to 10 with CD 400: MULTIPLE ALIEN SIGNATURES at 4085, pair 10 (kind 7 + Balrog) spawned at 4360, the Balrog died at 4823, and the game was over at 4998 (the breeders were eaten).

**Test:** `tank_4_pairs` passes. Aliens, missiles, waves, warps, dead aliens and the message line are compared every tick (pair [5,6] on 281 ticks, [3,7] on 390), with per-tick app-stream resync. Breeders, fish, coins and money stay masked, as in the other tank-4 replays.

Sim fixes from the recording:
- `PickTarget` volleys (kinds 5 and 6) include Breeders. They aim at the breeder's centre, the breeder holds the missile link at `+0x98`, and a hit kills it into a DeadFish corpse.
- `BuyBreeder` draws were corrected to x, an unused y, the ctor, vy `r%5+18` and damp `r%10+45`, with y = 30.
- Breeders sinking in after a purchase emit bubbles (1–3 draws a tick).
- The breeder swim re-roll runs inside the breeder's Update, not in a later pass.
- 4-4 now has the FOURTEEN / JUST KIDDING joke.

Not covered: pair 12 (Challenge only).

**4-3 recorded 2026-12-15:** `tank4-3_full_01` (Stinky, Itchy, Zorf; MONEY 20000, CD 1500; autoplay `--breeders 4 --feed-first --no-egg`). The setup's Gus wave spawned at board clock 1768 and re-rolled to pair 10; pair 10 (kind 7 + Balrog) spawned at 5104 and re-rolled back to 4. **Test:** `tank_4_3` passes with no app-stream resync and nothing masked beyond the usual dirty ticks and debris-tick resyncs: aliens, breeders, fish, money and sounds are compared on every tick. So the 4-3 re-roll `(r & 1) ? 4 : 10` is `traced` (one outcome of each branch).

Sim fixes from the recording:
- `Breeder::Init` sets the mode timer `+0x1b4` to 40 (`0x4dcd7e`), so a new Breeder's patrol mode steps on its first update (breeder.md).
- Itchy's stab skips a kind-7 alien that is invulnerable (`+0x204`), which it can become earlier in the same tick (`0x004fe740`, pet-itchy.md).
- An alien's ate hook (`0x004d45a0`: chomp, gore, victim removal) runs inside the chase, before the kind-7 state toggle's `rand(100)` (alien-sylvester.md §4).
- Replay only: `artifact_plan` searches both ticks' delay plans for a late click whose next tick has its own gore sparks, and its fit check compares the Breeders and carries the dirty tick's sounds.

### 6. 4-5 (re-roll, all wave kinds possible)

**Done** (`traced`, `tank_4_5`). The re-roll odds themselves stay `static`: one recording shows one re-roll outcome.

**Recorded 2026-12-08:** two chunks with pets Stinky, Zorf and Walter (MONEY 20000, CD 1500; autoplay `--breeders 4 --feed-first --carnivore --carnivore-min 1 --egg 99999`).
- `tank4-5_full_01`: a Bilaterus wave (spawned at clock 1768, dead by ~2220). The re-roll gave kind 8 again, so the kind was pushed to 11 (CD 300). Pair 11 spawned at 4810 and the aliens were gone at 5603.
- `tank4-5_hatch_01`: with money pushed to 320 000, three egg pieces were bought and the hatch screen opened (pet 999). The boss rose from y 480 to 49 and bobbed for ~4000 updates. This chunk has its own RNG header and is replayed separately, mid-level.

**Test:** `tank_4_5` replays both chunks with app and global resync. Aliens, missiles, waves and the message line are compared. Then it checks the hatch screen (counter, jitter, app `mti`, music, boss y, every tick) and that the pet id is `BOSS_REVEAL`.

Sim fixes from the recording:
- Kind-1 missile click (`alien-kind6.md` §6.4): this re-aims the missile away from the click (`(click − centre) / −5`, at least 1 per axis). It doesn't reverse it, and the target link stays. It can be re-clicked, and the click shot is always added.
- The redirected kind-1 hit test (`alien-kind6.md` §6.5, `static` apart from the path itself).
- A redirected missile whose target died explodes (the no-target check runs first).
- The food-lockout distance check runs only in the board's own click handler, after the fish widgets. A Breeder click doesn't end the lockout.
- Guppies born this tick are re-indexed when a missile kills an older guppy during the same tick.
- Boss reveal: Draw zeroes the egg jitter for T > 160 (`hatch-screen.md` §5).
- Replay only: debris drawn on a dirty tick is matched through the artifact plan.

The final non-boss level. 4-5 re-rolls `r % 5` after every wave: 40 % pair kind 10, 40 % pair kind 11, 20 % Bilaterus. Egg price is $99 999 (the cap). The hatch screen for 4-5 awards no pet (id 999, "Evil Alien Mastermind"): `SOUND_EVILLAFF` (0x11c) plays instead of `SOUND_HATCH`, the name "Evil Alien Mastermind" is drawn from T > 170, and a 4-line description replaces the pet text (`hatch-screen.md`).

After the hatch screen, the profile advances to tank 4 level 6, which the advance logic maps to **5-1** (`hatch-screen.md`: "if tank 4 and level == 6: tank = 5, level = 1"). Tank 4 has no bonus round; the player goes straight to the final boss (`confirmed`: after the recording the main menu showed "Adventure: FINAL BOSS").

### 7. Boss (5-1)

`traced` (`tank_5_1_boss`, 2026-12-09). Specced 2026-12-08 in **`objects/boss.md`**, which tags each section.

Level 5-1 is the final boss fight. It is structurally a normal level with special rules. The boss is **`Sexy::Alien` kind `0x15`** (Cyrax, `IMAGE_BOSS`), held in `board+0x110` rather than an object list. It summons MiniSylvesters (kind `0x14`, list `+0xbc`) every 75 ticks, and a random wave of kind 4..9 300 ticks after the last summoned alien dies. Health is 5000 (lower after failed fights), 30 per click (laser forced to 10). There's no diamond. Its death clears minis, aliens and missiles, then reveals the $0 egg. The fight is lost when all pets are dead.

**Level start** (`level-start.md`):
- Wave countdown set to **300** (not 3000), so the first wave comes fast.
- **All 18 pets** (ids 0..0x11) are added, regardless of chosen/owned flags.
- No starting fish (no guppies, no breeder).

**Tank 5 special rules** (from pet specs):
- Slot-81 abilities (Prego birth, Vert coins, Meryl song, Shrapnel bombs, Nostradamus potions, Amp charge) **do not run** (`board+0x3c8 == 5` early return).
- Pet chase gates skip on tank 5: Rufus, Gumbo, Gash, Wadsworth never enter their alien-chase or ability modes.
- Blip's reveal and reticle skip on tank 5.
- Clyde only wanders (no coin chase).
- Rhubarb's x-drift is skipped (but reroll still runs).
- Niko's pearl timer skips.
- Brinkley's food chase skips.

**Wave kind:** `0x15` (the boss), set by SetupShop's tank-5 branch. That branch maps only slot 11 (egg, price 0) and forces the egg counter to 3, so one free purchase completes the level. It makes no RNG draws. The countdown runs 300 → warning at 275 ("FINAL BOSS OF DOOM APPROACHING") → spawn, then freezes. Slot 11 reveals from `Board::Update` once the boss is dead (`shop-bar.md`, `objects/boss.md`).

**Hatch screen** after 5-1: pet id **0x13** (Presto), **+5000 shells** (`hatch-screen.md`). The profile advances to 5-2, which sets `profile+0x59 = 1` (game completed) and increments `profile+0x50` (times beaten). After this, Adventure restarts with the completed-game flag and tutorial hints suppressed.

**Built** (2026-12-08, `static`): the sim plays 5-1 from `objects/boss.md`: the level setup, pet gates, boss spawn/summons/minis (they eat pets), click routing, death cleanup, egg reveal, the all-pets-died loss and the Presto/5000-shell completion. Unit tests `board::tests::boss_*`.

**Recorded** (2026-12-09): `tank5-1_boss_01` (profile set to 5-1 with `set_profile.py`, `tools/record.sh` with `HATCH=1`). It covers the level start, the boss's arrival, six summoned waves (kinds 6, 7, 5, 7, 5, 4), 40 minis, three fish pets lost (two to missiles, one eaten), the boss's death and the egg reveal. The egg click and the hatch screen fall past the board replay.

**Completion traced** (2026-12-09): `tank_5_1_completion` replays `tank5-1_win_01` (a won fight, no demo file: clicks inferred from the click flashes), clicks the $0 egg on the last board snapshot and compares the profile bookkeeping (5-2, times beaten, completed traced; Presto and +5000 only as results on the hatch screen, since the recording profile already owned Presto and its pre-level shells weren't captured) and the hatch screen with the capture (boss.md#12). Replay fixes: click flashes are inferred while the boss or a mini is in, and the boss+mini double flash of one click counts once; Rufus's hitting animation needs no boss; the eat tie-break hint also covers pet prey.

**Recorded** (2026-12-09, second set): `tank5-1_loss_01` (summon patched to kind 9, pets lost), `tank5-1_loss_02` (summon patched to 8, the Bilaterus eats the pets) and `tank5-1_bilat_01` (`boss_losses` = 21 so the boss has 2500 HP, summon 8, boss killed with the worm in). Recorder additions: `orig_mem.py summon=K losses=N boss_hp=N`, autoplay `--boss-damage D --egg-delay S`.

**Test:** `tank_5_1_boss_loss` replays all three exactly. It traced pair 9's stale position B, the Bilaterus eating pets with the boss in, the Bilaterus outliving the boss cleanup, and the loss (`profile+0x54` +1, `+0x4ee` cleared, dialog 0x11), which the replay now compares on tank 5. Fixes: the Bilaterus takes pets as prey with the boss in; `AddAlien` sets `+0x4ee` for the boss and the loss clears it; replay-only: `summon_kind` hint, a warping worm (clock 0) isn't a torn read, and the spark-delay plan also has to match the tick's sounds (an ambient bubble burst can land on the same RNG position).

**Test:** `tank_5_1_boss` replays the whole board window (ticks 1365–4723) exactly. The replay found: aliens update after the boss while it is in; same-tick updates for summoned warps and new missiles; missiles target pets; a submerged kind 7 neither heals nor warns with the boss in; the prey centre uses half the prey's size; the lockout check runs before the boss click (all in `objects/boss.md#implementation-notes`).

**Frames** (2026-12-14): `tank51_boss_01`, ten frames of 5-1 with the boss at 3000 of 4875 HP, five or six minis, a summoned Gus and Gumbo's lantern, then the all-pets-died dialog. `tank_5_1_boss_frames_match_original` (`crates/insaniquarium-app/tests/frames.rs`) matches all ten with no mask (`boss.md#13-drawing`). Fixes found:
- no "Tank 5-1" label on tank 5;
- Gumbo was drawn with Vert's sheet, and is now IMAGE_GUMBO plus the GUMBOLIGHT glow (`Fish::glow`, `+0x258`). On tank 5 the phase is frozen, so the pulse and the turning row were checked on 1-4 instead (`tank_1_4_gumbo_glow_frames_match_original`, `tank14_gumbo_01`, 2026-12-14);
- stretched draws (the warp-in) sample the source at the destination pixel's centre.

Recorder addition: the `/proc` publisher writes the boss and minis (X/N lines) so autoplay can aim at them, and `orig_mem.py gpos=PATH` picks the output path.

**Hit flash frames** (2026-12-14): `tank51_hit_01` has 16 frames of 5-1, 3 ticks apart, with autoplay clicking the boss (cooldown 4/8/9/8 in frames 0/3/7/14). `tank_5_1_boss_hit_flash` matches them all, with the rising bubbles masked per frame. The boss's white hit flash (alpha 25·cooldown) is now `traced` (boss.md §13). Fixes from this set:
- Seymour, Shrapnel, Blip, Nimbus, Gash and Amp were drawn with Vert's sheet, and Rhubarb with Stinky's. Each now has its own sheet (the pet-*.md drawing sections).
- Amp's charge glow (all three click colours and the just-zapped glow), Shrapnel's pre-drop pulse and his bomb (coin kind 0x11, not drawn by the app before) are frame-traced by `tank21_ampshrap_01` (`tank_2_1_amp_charge_glow_frames_match_original`, `tank_2_1_shrapnel_pulse_frames_match_original`; 2-1, frame 0 a tick off and skipped, one ambient bubble masked in frames 1–9).
- Stretched draws are bilinear (a mini warping in at 56 px only matches that way).

### 8. Open static claims and integration

`static` (a plan).

After steps 2–7, remaining `static` claims from the pet specs that mention tank-4 objects:

**Recorded** (2026-12-09): `tank4-2_pets_01` (4-2 with Seymour, Gumbo, Rhubarb and Angie; Breeders, an Oscar, one Ultravore; a starved Breeder and Ultravore revived by Angie; a Bilaterus wave with Breeders in). **Test:** `tank_4_pets` replays it. The first four claims below were settled there:

- **Rhubarb flings Ultravores** (`pet-rhubarb.md`): `traced` (`tank_4_pets`, tick 6495). The fish list is the Breeders then the Ultravores; the Ultravore uses `wx + 80`, `S − 40` and 160/170 boxes. The Breeder fling stays `static`: the replay takes the Breeders from the capture every tick.
- **Gumbo lure with Breeders/Ultravores** (`pet-gumbo.md`): Ultravores are **not** lured (`Ultra::Init` writes `+0x229 = 0`). Breeders **are** lured, by their own branch. The gate is `traced` (`tank_4_pets`, Bilaterus wave): the Bilaterus counts as an alien for the guppy and Breeder gates, and with only a Bilaterus in there is no food chase. **Recorded** (2026-12-10) `tank4-2_gumbo_01` (Gumbo alone, four Breeders, an Ultravore alive for ~140 ticks of a Bilaterus wave, Breeders below the speed caps). **Test:** `tank_4_gumbo_lure` traces the Ultravore not being lured and the Breeder steering steps (the sim's Breeders are compared after each update, `breeders_stepped`). It also showed Gumbo flees a Bilaterus (the sim's Gumbo only fled aliens; fixed) and needed a replay tie break for the worm's nearest prey (`ArtifactPlan::worm_choice`) and for the victim when a bite's box holds several prey (`ArtifactPlan::worm_bites`, address order; the test no longer skips ticks the worm eats a Breeder).
- **Angie revival of Ultravores and Breeders** (`pet-angie.md`):
  - The Ultravore is `traced` (`tank_4_pets`, tick 8063): `0x00544fe0`, touch box centre `+80`, r 60.
  - The Breeder is `confirmed` (capture: dies 7580, back 7596) via `0x00547270` → 4-arg ctor `0x004ee5c0`. It is not under test, because the Breeders are resynced from the capture.
- **Seymour's slow-fall on Ultravore coins** (`pet-seymour.md`): it applies; kind-7 coins fall 0.8/tick and rest 200. `traced` (`tank_4_pets` compares the kind-7 coins; the other coins stay masked, and torn coin reads are skipped via `replay::torn_coins`).

**Recorded** (2026-12-10): `tank4-2_shrapnel_01` (4-2 with Shrapnel, Blip and Walter; four Breeders and an Ultravore; Shrapnel's bomb clock pushed while he was above a Breeder) and `tank4-2_walter_01` (4-2 with Blip and Walter; Walter moved onto the Ultravore before each click; then a Bilaterus wave). **Tests:** `tank_4_shrapnel_breeder` and `tank_4_walter_ultra` replay them. They settled the next three claims:

- **Blip reticle for kind 8** (`pet-blip.md`): the A.y pin to 280 applies to a Bilaterus wave. `traced` (`tank_4_walter_ultra`: A.y rolled 286, pinned at countdown 225, the worm spawns at y 280; dropping the pin for kind 8 fails at tick 51829). The health bars are drawing only (`static`).
- **Shrapnel bombs vs Breeders** (`pet-shrapnel.md`): the bomb's victim lists end with the Breeders `+0xc0` (`0x004dd5d0(1)`, die with a corpse). `traced` (`tank_4_shrapnel_breeder`, a Breeder killed at tick 5231; the replay compares the Breeder count after each step, and dropping the Breeder from the victim lists fails at tick 5230). The recording also traced the Ultravore's own prey-chase steering and its turn zeroing the eat timer (`ultravore.md`).
- **Walter punches Ultravores** (`pet-walter.md`): the glove hits an Ultravore by its centre, widget + 80; push timer 50, ±15/±10 push, coin clock = interval − 5. `traced` (`tank_4_walter_ultra`, seven hits; centring it at widget + 40 fails at the first punch, tick 48364).

Still open:

- **Bilaterus movement and eating** (`alien-kind8.md` §5–§8): decoded statically on 2026-12-07; there is no BoxingGlove, the worm eats fish. Needs a trace to confirm the chase and wander numbers and the bone bite box.
- **Bilaterus click knockback and per-head HP** (`alien-kind8.md` §10–§12): ±3.5/±4.0 knockback and 2·laser+2 damage per click are `static`. Confirm both against a capture.

These can be batched into focused recordings on 4-2/4-4 (Bilaterus-heavy levels) or a tank-4 zoo, and folded into the step that first records the relevant level.

### 9. The app plays tank 4 and 5-1

**Built** (2026-12-14, drawing `static`). `openinsaniquarium` now plays 1-1 through 5-1 and the ending. (Until 2026-12-15 a `last_level` cap and a preview end card stood after 5-1; both are gone: the menu now puts a beaten profile back at 1-1, `game-selector.md#entry-and-ownership`.) The app draws every tank-4/5 object the sim has:

- Breeders (`breeder.md#drawing`): body by stage/turn/eat, the hungry sheet, the stage-up pulse, the fade overlay, the crosshair, the corpse (dead fish 10–12), the shop icon. The sim now keeps the Breeder's turn, eat timer, facing and crosshair counter (`0x004dd000`, eat check `0x004ee850`); they are cosmetic and not compared by any replay.
- Ultravores (`ultravore.md#drawing`): rows, the gold hungry look and fade overlay, the crosshair, the corpse (dead fish 6), the shop icon.
- The Bilaterus (`alien-kind8.md` §16): the warp-in stretch, the tail pose, the bones, the hit flash, the draw order.
- Pair waves 10–12 spawn aliens of kinds the app already draws.
- The 4-5 hatch: the boss rises out of the egg, `SOUND_EVILLAFF`, the 4-line text (`hatch-screen.md#5`); Presto's shells line after 5-1 (layout `guess`).
- The hatch and pet screens know the tank 2–4 pets' sheets, icons and texts (strings from the binary).

Not drawn: the Blip health bars over aliens and the Bilaterus, and the Blip marker over fish.

**Frame-checked** (2026-12-14, `crates/insaniquarium-app/tests/frames.rs`). Each of these sets matches the original's screenshots:

| Test | Set(s) | Shows |
|---|---|---|
| `tank_4_2_breeder_frames_match_original` | `tank42_breeder_01` (12) | Breeders at stages 0/1, hungry, eating and turning; kind-10 corpses; the 40-shadow cap |
| `tank_4_1_breeder_pulse_frames_match_original` | `tank41_pulse_01` (6) | stage-up pulse at k = 8 and k = 1 |
| `tank_4_1_breeder_stage2_frames_match_original` | `tank41_stage2_01` (6) | a stage-2 Breeder (pulse 3) |
| `tank_4_1_breeder_fade_frames_match_original` | `tank41_fade_01` (6) | the hungry sheet at stage 2; the fade overlay at 5 |
| `tank_4_2_ultravore_hungry_frames_match_original` | `tank42_ultra_01` (8) | the Ultravore's gold hungry look |
| `tank_4_2_ultravore_dead_frames_match_original` | `tank42_ultra_02b` (10) | the kind-6 corpse under GAME OVER |
| `tank_4_2_bilaterus_gameover_frames_match_original` | `tank42_bilaterus_01` (8) | the worm under GAME OVER |
| `tank_4_2_bilaterus_wave_frames_match_original` | `tank42_bilaterus_03` (10) | the worm swimming, eating the last guppies, shots |
| `tank_4_2_bilaterus_warp_frames_match_original` | `tank42_warp_02` (12) | the spawn tick, the warp effect, warp counter 7 → 0 |
| `tank_4_5_reveal_frames_match_original` | `tank45_reveal_01`, `_02` (14) | the boss reveal, settled and bobbing (y 45–49) |

Fixes the frames forced:
- The 40-shadow cap (`board.md#shadows`).
- Bilaterus column and mirror conversions truncate (`_ftol2`).
- The warp stretch is 0.8·s² for the lead head.
- The frame tests load the worms and the hatch's `boss_y`.

Still `static`:
- the warp stretch at counters 1..6 (the counter drops 7 → 0 within 2 ticks, so no frame shows it);
- the boss rising out of the egg;
- Ultravore eat, turn and fade;
- stage-2 and stage-3 Breeder corpses;
- crosshairs on tank-4 fish.

Regression check on 732e719 (2026-12-14): `tank1_1` 73/73 pass, `tank4_1` 2/2 pass, `spec_confidence --check` and clippy (`-D warnings`, sim + app) are clean. The Breeder's new animation fields aren't in the harness's `breeder_json`, so the replays don't compare them yet.

Play test (by eye, against the original): Breeder cels, turn and eat rows and the stage-up pulse on 4-1; the hungry sheet and a Breeder corpse; an Ultravore's gold hungry look and its corpse on 4-2; a Bilaterus warp-in, tail pose and bones; the 4-5 egg cracking into the boss with the laugh; the 5-1 → Presto shells line (layout `guess`) → ending.

Report back after each step.

`static` (a plan).
