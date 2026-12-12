# Visual check: tanks 2 and 3 drawing against the original

Status: per object below. The method is the frame diff (`framework/frame-capture.md`): paired
state + screenshot frames from the original (`tools/frame_capture.lua`, sets in
`traces/frames/<name>/`, gitignored), our CPU render of the same captured state, a
per-pixel compare (`crates/insaniquarium-app/tests/frames.rs`). A row is `confirmed` when a frame set with the
object in it matches (all compared 32×32 regions under 5 % mismatch). Each set is under test in
`frames.rs` (`tank_2_4_star_…`, `tank_2_4_destructor_…`, `tank_3_4_economy_frames_match_original`, `tank_3_5_kind6_frames_match_original`, `tank_3_3_gekko_frames_match_original`, `tank_3_3_kind7_frames_match_original`, `tank_2_5_star_…`, `tank_2_5_gus_…`, `tank_2_5_dead_starcatcher_…`, `tank_2_5_destructor_frames_match_original`, `tank_3_5_redirect_frames_match_original`, `tank_3_5_kind7_frames_match_original`). It's `static` when no captured
frame showed the object yet.

## How the sets were made

`confirmed` (tooling). `tools/record.sh launch T-L`, then `record.sh go PID "pets" <autoplay flags>`
with a `/proc` publisher for autoplay (`sudo python3 tools/orig_mem.py PID capture=N out=/dev/null`
writes `/tmp/gpos` without CE, so CE stays free for frame bursts). Then `orig_mem.py` pushes
(`money=`, `cd=`, `kind=`, `alien_hp=`, `grubber_hunger=`) and a CE `frame_capture.lua` burst.
Autoplay's `--redirect` clicks a launched kind-1 missile's centre (one, then 4 s of rest). For a
state that is rare in a periodic burst (kind 7 turning while submerged) a CE loop polls the state
once per tick and pauses only when it holds; mid-turn values (`|turn|` 3..6) avoid the
previous-tick hazard below, and in `tank35_kind7_01` even turn 9 matched.

The frame test now also rebuilds the Guppycruncher (`+0xc4`), Larva (`+0xc8`), Beetlemuncher
(`+0xcc`) and missile (`+0xdc`) lists from the capture (`harness::replay::load_drawn_lists`).
`board_from_capture` still leaves them out, so the replays are unchanged. `ce_capture.lua` dumps
0x178 bytes per Larva now, to include its animation counter at `+0x170`.

## Tank 2

| Object | Set | Result |
|---|---|---|
| Tank-2 backdrop, light bands, "Tank 2-4" label | `tank24_star_01`, `tank24_destructor_02` | `confirmed` |
| Shop: star potion icon (`IMAGE_FOOD` col 0 row 3 at (10, 1)) | `tank24_star_01` | `confirmed` after fix 1 |
| Shop: Starcatcher icon, egg piece, weapon, food buttons on tank 2 | `tank24_star_01` | `confirmed` |
| Floor shadows in the tank-2 colour | `tank24_destructor_02` | `confirmed` after fix 2 |
| Dead guppies (kind 0 `DeadFish`) on tank 2 | both | `confirmed` |
| Destructor (alien kind 5) on the floor, its shadow | `tank24_destructor_02` frame 0 | `confirmed` |
| Laser shots on a kind-5 alien | `tank24_destructor_02` frame 0 | `confirmed` |
| GAME OVER dialog over tank 2 | `tank24_destructor_02` frames 1–11 | `confirmed` |
| Starcatcher swimming, its dead kind 8 | `tank25_star_01` (alive), `tank25_dead8_01` (corpse) | `confirmed` after fix 15 |
| Stars (coin kind 3), star guppies | `tank25_star_01` | `confirmed` after fix 14 |
| Gus (alien kind 4) | `tank25_gus_01` | `confirmed` |
| Destructor missiles (kind 0), crosshair, kind-8 missile smoke | `tank25_destructor_01` frames 0–6 | `confirmed` after fix 16 |
| Shop: a maxed (MAX) button | `tank25_destructor_01` | `confirmed` after fix 13 |
| GAME OVER button hovered (over cel, white label) | `tank25_destructor_01` frame 9 | `confirmed` after fix 17 |

## Tank 3

| Object | Set | Result |
|---|---|---|
| Tank-3 backdrop `IMAGE_AQUARIUM4` (pagoda) and its cut-out | `tank34_economy_02` | `confirmed` after fix 3 |
| "Tank 3-4" label colour (60, 180, 80) | `tank34_economy_02` | `confirmed` after fix 4 |
| Tank-3 shop: Guppycruncher, Beetlemuncher, weapon and egg buttons | `tank34_economy_02` | `confirmed` |
| Tank-3 shadow colour (15, 73, 58) | `tank34_economy_02` | `confirmed` |
| Guppycruncher on the floor, its type-1 shadow | `tank34_economy_02` | `confirmed` |
| Larva (`IMAGE_MONEY` row 5 at the counter column) | `tank34_economy_02` frames 0–5 | `confirmed` after fix 5 |
| Dead guppies' shadows fading with them | `tank34_economy_02` frames 7–8 | `confirmed` after fix 6 |
| Beetlemuncher (`IMAGE_GEKKO`, rows 0 swim / 1 turn / 2 eat, mirrored like a guppy) | `tank33_gekko_01` frames 0–5 | `confirmed` after fixes 10, 11 (the hungry rows 3/4/6 weren't on screen) |
| Guppycruncher dead kind 9 (`IMAGE_GRUBBER` **row 3**) | `tank35_redirect_01` frames 16–19 | `confirmed` after fix 18 |
| Alien kind 6 (`IMAGE_ULYSSES`), swimming row 0 and fire row 2 | `tank35_kind6_01` (fire row in frames 6–7) | `confirmed` after fix 7 |
| Kind-1 missiles: `IMAGE_ENERGYBALL`, additive blue spin cel + core | `tank35_kind6_01` | `confirmed` after fix 8 |
| Crosshair on a guppy with a missile on it (cel `+0x90 / 4`) | `tank35_kind6_01` frames 0–4, 7–9 | `confirmed` after fix 9 |
| Redirected (yellow) kind-1 missile | `tank35_redirect_01` frame 5 | `confirmed` (as drawn: (175, 175, 50) at alpha 255) |
| Crosshair on a targeted Guppycruncher | `tank35_kind6_01` frame 7, `tank35_redirect_01` frames 13–15 | `confirmed` after fix 19 |
| Laser click flashes on the tank-3 alien, Guppycrunchers, dead guppies on tank 3 | `tank35_kind6_01` | `confirmed` (frame 1: see Masks) |
| Alien kind 7 (`IMAGE_PSYCHOSQUID`): rows 0 swim, 1 turn, 2 submerged swim | `tank33_kind7_01` frames 0–6 | `confirmed` |
| Alien kind 7 row 3 (submerged turn) | `tank35_kind7_01` frames 0–3 (turn 9, 9, 6, 6) | `confirmed` |
| Alien kind 7 row 4 (dive / surface) | `tank33_kind7_01` frames 7–8 | `confirmed` by cel match, one tick behind the state (not under test) |
| Coin kind 6/13: the Beetlemuncher's pearl (`IMAGE_PEARL`) | `tank33_gekko_01` frame 4 | `confirmed` after fix 12 |
| Coin kind 7/14: the Ultravore's chest (`IMAGE_MONEY` row 4) | – | `static` (tank 4 only) |

## Fixes the diff found

`confirmed` by the sets named.

1. **Star potion shop icon missing.** The slot-5 button drew an empty bubble. The original draws
   `IMAGE_FOOD` col 0 row 3 at (10, 1), as `shop-bar.md#button-art` says (`tank24_star_01`).
2. **Shadow colour was tank 1's on every tank.** `0x00537d30` picks it by the backdrop index
   `+0x3e8` − 1: (66, 48, 41), (154, 77, 111), (47, 39, 124), (15, 73, 58), (110, 83, 72),
   (50, 0, 59) for backdrops 1–6 (pushed as b, g, r; read with CE on the running game). Tanks map
   to backdrops 1, 2, 4, 5, 6 (`Board::backdrop`). On the Destructor frames the shadow under it
   was wrong in 4 regions (62 % at worst); with the tank-2 colour they match. Backdrop 3, colour
   (47, 39, 124), belongs to no Adventure tank. Tank 3 (backdrop 4) matches in `tank34_economy_02`.
3. **Tank 3 drew tank 1's backdrop.** The sheet was picked by tank number, and there was no
   `AQUARIUM3` case for tank 3 → backdrop 4. `DrawBackdrop` uses `AQUARIUMn`/`TANKMASKn` with
   n = backdrop. Tank 3 shows `AQUARIUM4`, the pagoda (79 % of pixels differed before the fix).
4. **Tank label colour by tank number.** `Board::Draw` (`0x0053faac`) switches on the backdrop:
   tank 3 prints (60, 180, 80), not (125, 200, 215).
5. **Larva not drawn.** The spec named `IMAGE_BEETLE` 5 × 2, which isn't in `resources.xml`. The
   image global `0x005e8e60` is loaded from `"IMAGE_MONEY"` (`0x0050a4b4`), and Draw passes
   (col = counter, row = 5): the beetle row of the coin sheet.
6. **Dead fish had no shadow.** A dead fish inherits its fish's shadow, faded by `+0x168` (=
   the dead fish's alpha). We drew none; on the floor it showed as a 35 % region in frame 8.
7. **Kind 6 and kind 7 drew nothing.** The specs named `IMAGE_KIND6` and `IMAGE_KIND7`; neither
   is in `resources.xml`. The loader stores `IMAGE_ULYSSES` in `0x005e8e58` (kind 6) and
   `IMAGE_PSYCHOSQUID` in `0x005e8c4c` (kind 7), found with CE from the store instruction and
   the name pushed before it. Kind 6 matches in `tank35_kind6_01`; kind 7 isn't frame-checked.
8. **Kind-1 missiles drawn as Destructor missiles.** The draw `0x004e1d00` gives kind 1 its own
   art: `IMAGE_ENERGYBALL` (global `0x005e8a44`), additive and colourised, spin cel `+0x194`
   in (100, 100, 255) at alpha 55 (or (175, 175, 50) at 255 once redirected), then the core
   cel 5 in (100, 100, 255) at 255 (`alien-kind6.md` §7.2).
9. **Crosshair always at cel 0.** The frame test rebuilt fish with crosshair counter 0; the
   capture's `+0x90` is now loaded, and the cel `+0x90 / 4` matches.
10. **Beetlemuncher on the wrong rows.** `0x004e15e0` takes the row from the fish row picker
    `0x004d7320`: swim 0, turn 1, eat 2 (hungry 3, 4, 6), `beetlemuncher.md#drawing`.
11. **Beetlemuncher never mirrored.** `Fish::Draw` passes the mirror flag on to it, as for a
    guppy; the spec's "never mirrored" was wrong (`tank33_gekko_01`).
12. **Kind-6 coin drawn as a chest.** The coin draw `0x004dd7a0` draws kind 6 as the whole
    `IMAGE_PEARL`, and kind 7 (the Ultravore's $2000) as `IMAGE_MONEY` row 4, the chest. Row 5
    is the Larva's, not a coin (`coin.md#drawing`).
13. **MAX shop button drawn as a closed button.** A maxed slot draws no button art and no icon;
    only the reflection, clipped to y ≥ 40 (`shop-bar.md#button-art`, `tank25_destructor_01`).
14. **Star guppy drawn as a plain guppy.** `Fish::DrawBody` (`0x004dea00`) draws a stage-3 guppy's
    swim cel at alpha 155, then (unless hungry-looking with no fade) the same cel additively at
    200, or (5 − fade) · 200 / 5 while fading (`fish-guppy.md#drawing`, `tank25_star_01`).
15. **Dead Starcatcher had no shadow.** A kind-8/9 corpse keeps its owner's type-1 shadow
    (fixed floor y), its alpha from the corpse's y and fade (`board.md#shadows`,
    `tank25_dead8_01`). `DeadFish.shadow_y` holds the y; the frame loader takes it from the
    nearest type-1 shadow in the capture.
16. **Crosshair drawn over every fish.** `0x004d7040` draws it at the end of its own fish's
    DrawBody, so a fish later in the list covers it. Smoke shots (kind 8) draw after missiles and
    cover them (`alien-kind5.md` §7, `tank25_destructor_01` frame 5).
17. **Hovered dialog button drawn up, yellow.** Under the cursor the dialog button uses the over
    cel (down while pressed) and a white label (`framework/dialog.md`, frame 9).
18. **Dead Guppycruncher drawn from row 2.** The `DeadFish` draw (`0x004de030`) takes kind 9 from
    `IMAGE_GRUBBER` src y 240, row 3 (the greying death row); kind 8 uses row 2 of
    `IMAGE_STARCATCHER` (src y 160). While life ≥ 90 and the cel < 5, kind 9 is colourised
    (250 + c, 215 + 8c, 95 + 32c) at alpha 255 with no sink offset (static read; those ticks weren't in
    a frame). `tank35_redirect_01` frames 16–19.
19. **No crosshair on a targeted Guppycruncher.** The frame test now loads its `+0x98` (missile on
    it) and `+0x90` (crosshair counter), and the Guppycruncher draw adds the crosshair after its
    body, as the fish do. The sim's missiles still don't pick Guppycrunchers (PickTarget types
    5..10 include them, `alien-kind5.md` §6.1): that is a sim gap, not a drawing one.

## Masks

`confirmed`. In `tank24_star_01` two regions are masked: Niko's pearl bubbles and a bubble pair
over a guppy (frame 4). Both come from the global-stream bubbles, which we don't model. The egg
button in the same set shows the hover art: autoplay's last click left the pointer there, so the
test renders with the cursor at (465, 33). `tank34_economy_02` likewise: the guppy button is
hovered in frames 0–3 and the egg button from frame 4. One bubble pair over a guppy at (480, 96)
in frame 5 is masked.

`tank35_kind6_01` (3-5, no pets, the kind-6 alien kept alive with `alien_hp`) masks only the
bubbles rising over the tree (global stream). The frame-1 laser-flash mask is gone, explained: the
capture holds a click flash (shot kind 0) with age 0, frame 0, r 255. A shot's age is 0 only
between its creation and its first update, so a mouse click added it after that tick's draw: the
screenshot can't show it yet, and drawing it gave the big bright ring. The frame test drops kind-0
shots with age 0 (no other frame set has one). The frame-7 Guppycruncher crosshair mask is gone
after fix 19.

`tank35_redirect_01` (3-5, no pets, kind 6 with `alien_hp`, two Guppycrunchers, `--redirect`;
20 frames, every 15 ticks) masks the floor emitter's bubbles at x ≈ 160 (frames 13–18, global
stream). Frame 5 has a redirected kind-1 ball (`+0x190 = 1`), frames 13–15 a missile on a
Guppycruncher, frames 16–19 its kind-9 corpse. The missiles killed every guppy soon after (GAME
OVER). `tank35_kind7_01` (the same session, 3-5 restarted with `KIND=7`, `alien_hp`, `--keep 6`)
masks a guppy's breath bubbles in frame 0 and renders that frame with the cursor on the guppy
button (autoplay had just bought one).

`tank33_kind7_01` (3-3, no pets, wave kind 7 pushed, the alien's hp raised to 100 000 with CE)
masks nothing. Frames 0–6 are a periodic burst (every 30 ticks): submerged swim (row 2) in 0–1,
surfaced turn (row 1) in 2 and 6, surfaced swim (row 0) in 3–5. Frames 7–8 come from a capture
that paused on the alien's state (`+0x1ac > 0`) and are skipped in the compare (`skipped_frames`):
the screenshot shows the tick before the state. Matched cel by cel against the sheet, the
original draws row 4 mirrored at cel 1 when the state says 2 (diving, `+0x204 = 1`,
`+0x1ac = 8`) and cel 9 for 8 (surfacing): the spec's `10 − t` / `t` one tick earlier, an exact
match (0.0 mean difference). Row 3 (submerged turn) wasn't on screen.

The tank-2 sets (2-5: autoplay won 2-4 with pushed money and went on): `tank25_star_01` (8
frames, Starcatcher, stars, star guppies; the guppies were set to stage 2 before the potions so
they didn't explode) masks nothing. `tank25_gus_01` masks one ambient floor-emitter bubble in
frame 9 (global stream). `tank25_dead8_01` skips frame 8: every moving fish and the coin are a
tick off in that screenshot. `tank25_destructor_01` renders frame 9 with the cursor at
(310, 258): GAME OVER came up under the pointer, so its button is hovered.
