# HelpScreen (Instructions and Help)

One class does two screens:

- **Instructions**: a single page shown before tank 1 levels 1–3 of Adventure. Its "Click Here To Continue" starts the level.
- **Help**: eight pages ("Insaniquarium Help", Page N of 8), opened from the main menu, or from the in-game menu.

Status: per section. The logic was read from code (`static`). The Instructions page is `confirmed` by screenshots of the original (`traces/frames/menus_01/04_instructions.png`, `12_after_adv.png`; 2026-10-28, local and gitignored). Help pages 1–8 are `confirmed` by screenshots of the original (`traces/frames/help_01/p1.png`–`p8.png`, 2026-12-11, local and gitignored), measured by pixel; see each section. There is no frame diff test.

Class `Sexy::HelpScreen`. Ctor `0x00520950`, vtable `0x005a0a44`. Update `0x00518240`, Draw `0x00523c80`, ButtonDepress `0x005182a0`, AddedToManager `0x00517dd0`.

Notation: `app` = WinFishApp. One tick is one widget `Update` (`framework/timing.md`).

## Opening and closing

`static`.

`0x0054c220(app, instructions: bool)` opens it:

1. Calls `0x0054b360`, and closes any help screen already up (`0x0054af10`).
2. Builds `HelpScreen(app, instructions)` and stores it at `app+0x834`.
3. Sizes it to the window and adds it to the widget manager.

`0x0054af10` closes it: it removes the widget and clears `app+0x834`.

Callers:
- Adventure on tank 1 levels 1–3 opens it with `instructions = true` (`game-selector.md#buttons`). `confirmed`: Instructions came up on 1-1 (`04_instructions.png`). The captures' HelpScreen pointer (`app+0x834`, `pres.screens` "help") is set before the board on 1-2 (`tank1-2_demo_01`, 422 ticks) and 1-3 (`tank1-3_eat_01`), and never on 1-4 (`tank1-4_full_01`/`_02`: selector, then the board) or tank 2+ (`dynamic-analysis.md`). The extra "hasn't completed the game" condition is `static`.
- The main menu's Help button (id 7) and the in-game menu's Help open it with `instructions = false` (`static`).

## Widgets

`static`. Rects are (x, y, w, h). `h` is the button image height.

| Field | id | Label | Maker | Rect | Shown |
|---|---|---|---|---|---|
| `+0x94` | 0 | "Click Here To Continue" | `0x00506760` (colour 255, 240, 0) | (210, 415, 220, h) | Instructions only |
| `+0x98` | 1 | "Menu", or "Back to Game" when a board exists (`app+0x730`) | `0x00506820`, `IMAGE_MAINBUTTON` | (525, 4, 80, h); "Back to Game": (480, 4, 125, h) | always |
| `+0xa0` | 3 | "Previous" | | (190, 430, 120, h) | Help only |
| `+0x9c` | 2 | "Next" | | placed right of Previous via `0x0046e880(0x8403, prev, 0x14, …)`: (330, 430, 120, h), a 20 px gap | Help only |

`confirmed` for Instructions: Menu at the top right and "Click Here To Continue" at the bottom centre (`04_instructions.png`). `confirmed` for Help (`help_01`, all 8 pages): Previous covers x 190–309 and Next x 330–449, both y 430–458, so Next is (330, 430, 120, h).

Other fields: `+0x8c` app, `+0x90` BubbleMgr, `+0xa4` page, `+0xa8` last page drawn (starts at −1).

Starting page: **0** for Instructions, **1** for Help.

## Bubbles and RNG

`static`.

The screen owns a BubbleMgr (`+0x90`, see `hatch-screen.md` for the class):

- emit rect: Instructions (0, 60, 640, 420); Help (0, 80, 640, 400), second rect (0, 80, 640, 350);
- `0x00500180(20, 3)` (max 20 bubbles);
- **pre-warmed with 500 updates** in the ctor (`0x00512080`).

Each BubbleMgr update draws from the **global** `Sexy::Rand` stream. So opening this screen consumes RNG: 500 updates' worth at once, then one update per tick while it is open. This happens before the level starts, so it matters for any trace that starts at the menu. It is the same pattern as the hatch screen.

Page 0 draws a solid background, so its bubbles are never seen, but they are still updated.

## Update

`static`.

Each tick:

1. If the page differs from the last page seen (`+0xa8`), record it. On page 8 (Credits), set bubble params `0x005001a0(3, 3)`; on others `(0, 0)` and `0x00504a20`.
2. One BubbleMgr update (global RNG).
3. Mark dirty.

## Buttons

`static`.

- **id 1, Menu / Back to Game:** close help. If there is no board, show the main menu (`ShowGameSelector`). With a board, the game behind is uncovered.
- **id 0, Continue** (Instructions): `0x0054cbf0` starts the level (clears `app+0x883`; runs the normal board-start path), then close help. `confirmed`: clicking (318, 431) starts 1-1 (`dynamic-analysis.md`).
- **id 2, Next:** page + 1; after 8 comes 1.
- **id 3, Previous:** page − 1; before 1 comes 8.

## Draw: frame

`static`; Instructions frame `confirmed` (`04_instructions.png`).

1. Background:
   - page 0: `IMAGE_SCREENBACK` drawn over (−5, −5, 650, 490) (the riveted brass panel);
   - pages 1–8: a vertical gradient in 4-px rows, colour from `0x00489530(0x97, 0x8a, v)` with v going from 0x6b down to a floor of 0x32; then the bubbles; then `0x00500d40` (a decoration drawn from the widget counter). On pages other than 8, a translucent black box (alpha 30) with a `0x88aaaa` outline.
2. Page content (see below).
3. Pages 1–8: the page title in `FONT_CONTINUUMBOLD14` plus its outline font, white, centred at (320, 60). Then "Page %d of 8" centred at y 80.
4. Always: `IMAGE_SCREENTITLE` across the top (20, 0, 600, h). `IMAGE_SCREENTITLEHOLE` behind the Menu button (button rect grown by 1 px).
5. Heading: "Instructions" (page 0) or "Insaniquarium Help", `FONT_JUNGLEFEVER17OUTLINE`, colour (255, 200, 0), centred at y 25.

Page titles, pages 1–8: THE BASICS, UPGRADES, PETS, GAME MODES, VIRTUAL TANK, VIRTUAL TANK FISH, CONFIGURING VIRTUAL TANK, CREDITS.

## Page 0: Instructions

`static`; the layout and all text `confirmed` by `04_instructions.png`.

Draw `0x00521480`. Three panels, `IMAGE_FISHBOX`, at x 30, 227, 424 (y 70, 320×185 each; the panel image is taller than that rect). Brass trim: `IMAGE_HORZCREASE` at y 230 for x 13, 209, 406, 603. `IMAGE_VERTCREASE` at x 120 and 515, at y 33 (h 40) and y 386 (h 83). `IMAGE_BOLT` at x 105, 135, 500, 530, at y 53 and y 406.

Each panel has a caption (`0x00520cf0`): a heading in `FONT_CONTINUUMBOLD14`, yellow `0xffff00`, centred 5 px left of the panel centre, 100 px above the panel bottom. Under it, lines in `FONT_JUNGLEFEVER10OUTLINE`, white, 15 px apart, starting 25 px below the heading.

| Panel | Heading | Lines | Animation |
|---|---|---|---|
| 1 (`0x00520ee0`) | FEED ME | "Click on the tank" / "to drop food" / "for your fish." | a feeding demo |
| 2 (`0x00521170`) | FEAR ME | "Use the mouse to" / "zap Aliens!" | Sylvester being shot |
| 3 (`0x005213a0`) | FIND ME | "Collect all 3 pieces" / "of the egg to" / "advance a level and" / "gain a new pet!" | none: `IMAGE_EGGPIECES` centred 80 px below the panel top |

**Feeding demo** (panel 1). It loops every **115 ticks** on `t = counter % 115`. The guppy's facing flips every loop (`(counter / 115)` parity).
- A cursor moves between points with a clamped linear blend, `lerp(a, b, t, n) = ((n − t)·a + b·t) / n` (`0x005036e0`).
- At t 40..59 the click flashes: a starburst of 8 white lines (`0x00517f70`). Then `CURSOR_POINTER` is drawn.
- A food pellet (`IMAGE_FOOD`) falls during t 40..84.
- The guppy uses `SMALLSWIM`; `SMALLTURN` for t 45..64 (cel `(t − 45) / 2`); `SMALLEAT` for t 75..94.

**Alien demo** (panel 2). `IMAGE_SYLV` (160×160 cels), cel `(counter / 3) % 10`. With `t = counter % 40 − 20`, for t 0..9 a white additive flash with alpha `(10 − t) × 10`. While t < 20 a shot effect (`0x00517e90`). Then the cursor.

The demos draw from the widget counter only. No RNG.

## Page 1: The Basics

`static` for the draw calls; the layout below is `confirmed` by `help_01/p1.png` (pixel measurements), which corrects the static read where they differ.

Draw `0x00521660`. Two intro lines, `FONT_JUNGLEFEVER10OUTLINE`, colour `0xffffaa`, in rect (10, 110, 620); the second line 15 px lower:
- "Drop food for your fish to make them grow, then defend them from evil aliens!"
- "Collect coins to buy upgrades and Egg pieces.  Complete an Egg to level up!"

Then four rows (`0x0051bd10`).

**Row geometry and the row helper** (`static`, Ghidra; every rect below matches the `p1.png` measurements that follow):
- Row rect `0x0051ae40(i)` = (10, 160 + 65·i, 620, 50). Icon rect `0x0051ae70(i, inset)` = (22, rowy + inset, 75, 50 − 2·inset); rows use inset 4, giving (22, 164 + 65·i, 75, 42). Icon centre: cx = 22 + 75/2 = 59, cy = 164 + 65·i + 21.
- The frame step (`0x00523c80`, pages 1–7) draws the block: the union of the four row rects grown by half the 14 px gap (7) = (10, 153, 620, 259), black at alpha 30, outlined `0x88aaaa`; separators `FillRect(10, y, 620, 1)` at y 217, 282, 347 (row i's bottom + 7).
- `0x0051bd10(g, i, line1, line2)`: fills the icon rect black at alpha `0x60` and outlines it `0x316584`. It then draws the row number `i + 1` ("%d", `CONTINUUMBOLD14OUTLINE` then `CONTINUUMBOLD14` in `0xffff88`, via `0x00500bf0`) at **x = −100**, y = rowy + 35: off screen. That is why no number shows on any page (answers the old open question). Then the two lines in `FONT_JUNGLEFEVER10OUTLINE` at (120, rowy + 20) and (120, rowy + 35) (baselines).
- Row text colour `0x005184e0(y)`: t = (counter + y) % 200, folded (t > 100 → 200 − t); colour = HSL(0x9f, 0x77, 180 + t·70/100) on the 0..255 scale. A slow lilac shimmer that runs down the page; the measured (214, 221, 240) is one phase of it. `confirmed`: with the counter at 73, 156, 11, 59, 113, 172, 21 and 73 for `help_01/p1`–`p8`, every page's row colours match (test `help_pages_match_original`).
- Intro lines `0x0051be90(g, l1, l2)`: `JUNGLEFEVER10OUTLINE`, `0xffffaa`, word-wrapped in rect (10, 110, 620, 0), the second at y + 15.
- The title (y 60) and "Page %d of 8" (y 80) are both `CONTINUUMBOLD14` white over `CONTINUUMBOLD14OUTLINE` (`0x00500bf0`), centred at x 320.

As measured on `p1.png` (`confirmed`):
- The four rows form one block: a 1 px `0x88aaaa` outline at x 10 and x 630, with horizontal lines at y 153, 217, 282, 347 and 412 (neighbouring rows share a line; the pitch is 65, 64 on the first). Inside, the background is darkened by about 12 % (black at alpha ≈ 30). This is the frame step's "translucent black box with a `0x88aaaa` outline"; there is no box anywhere else on the page.
- Each row has an icon square: a 1 px `0x316584` outline at x 22–97, y 164 + 65·i to 206 + 65·i, filled darker (black at alpha ≈ `0x60` on top of the block). The icon is drawn centred in it.
- The two text lines are light lilac (≈ (214, 221, 240) at the glyph centres; outlined font), starting at x 120; their glyphs span y ≈ 171–195 on row 1.
- **No row number is drawn.** No pixel of `0xffff88` is on any page, and nothing sits left of the icon squares. The helper does draw it, but at x −100 (see above).

| Row | Icon | Text |
|---|---|---|
| 1 | `HUNGRYSWIM`, cel `(c / 3) % 10`, at (cx − 40, cy − 40) | "Fish turn green when hungry!  Click on the tank to drop food." / "Well fed fish grow larger, but unfed fish may starve!" |
| 2 | `MONEY` col `(c / 2) % 10`, **row 1** (the silver coin), at (cx − 36, cy − 36) | "Fish will drop coins for you.  Click on the coins to earn" / "money!  Bigger fish will drop more valuable coins." |
| 3 | `HELPALIEN`, centred, bobbing (`0x00521660`): x + 2.0·cos(2c°), y + 3.0·sin(4c°), f32 then truncated (constants `0x5c3cc8` = 2.0, `0x5965a0` = 3.0; the cos is `0x005667f0`, and the sign of the x term is read off an `FSUBRP`, so `guess`) | "Aliens will attack your fish!  Click on them to shoot.  Clicking" / "on the right side of the alien will make it move left, and so on." |
| 4 | `EGGPIECES` cel `(c / 9) % 3` at (cx − 23, cy − 18) | "Click buttons at the top to buy new upgrades.  Buy 3 Egg" / "Pieces to finish the level and earn a new pet!" |

Icon positions `static` (Ghidra). The icons in `p1.png`: a yellow guppy, a silver coin, the orange alien, the whole egg (`confirmed`); the app's page 1 matches `p1.png` with 2.2 % of pixels differing (test `help_pages_match_original`; the rest is the wave line and bubbles, see Deviations).

## Pages 2–8

Titles `static`, from the strings (`0x005a37be..0x005a43d8`). Draw functions `static`, read in Ghidra (2026-12-11; per-page tables below). Layouts `confirmed` by `help_01/p2.png`–`p8.png`; each icon's image and cel is `static`, but each agrees with what the screenshot shows in that square.

| Page | Title | Draw | Topics in the strings |
|---|---|---|---|
| 2 | UPGRADES | `0x00521ad0` | weapon, food quantity, food quality, new fish |
| 3 | PETS | `0x005220a0` | 3-pet limit, Stinky, Itchy, hatching a new pet, egg pieces |
| 4 | GAME MODES | `0x00522460` | the four modes: Adventure, Time Trial, Challenge, Virtual Tank |
| 5 | VIRTUAL TANK | `0x005228e0` | the store changes daily, shells, store access |
| 6 | VIRTUAL TANK FISH | `0x00522e40` | fish can't die, the Feed button, growing takes about a week, eating 3×/day |
| 7 | CONFIGURING VIRTUAL TANK | `0x00523600` | the screensaver button, the Tank button |
| 8 | CREDITS | `0x005239d0` | credits; no black box behind; different bubble params |

**Pages 2–7** (`confirmed`) use page 1's layout exactly: the block outline and row lines at the same pixels (x 10/630, y 153/217/282/347/412), the same icon squares at x 22–97, two yellow intro lines at y ≈ 112–148, and two text lines per row at x 120. No row numbers. The icons as seen by eye (`confirmed`):

| Page | Row icons, top to bottom |
|---|---|
| 2 | a yellow guppy; three food pellets of different kinds; three pellets of one kind; a red weapon icon with a small "1" |
| 3 | an egg; Itchy; Stinky; a pet medallion |
| 4 | no images: the words "Adventure", "Time Trial", "Challenge", "Virtual Tank" in yellow inside the squares |
| 5 | a store cart; a shell; a yellow fish; a ball |
| 6 | a small guppy; a big guppy; a carnivore eating; a skull fish with "?" |
| 7 | three fish; a heart; the tank button; a monitor |

**Icon draws, pages 2–7** (`static`, Ghidra). `c` is the widget counter (`+0x28`, one per tick), `(cx, cy)` = (59, 185 + 65·i) the icon centre of row i, `iy` = 164 + 65·i its top. Integer divisions truncate toward zero. "Centred" means x = 22 + (75 − w)/2, y = iy + (42 − h)/2 for the cel's w×h, plus the listed y nudge. Every draw is a plain `DrawImageCel(img, x, y, col, row)` (`0x00456980`) or `(img, x, y, cel)` (`0x00456950`) unless noted. No RNG anywhere.

Page 2, UPGRADES (`0x00521ad0`):

| Row | Draw |
|---|---|
| 0 | `SMALLSWIM` (`0x5e8ab8`) col `(c/3)%10`, row 0, at (cx − 40, cy − 40) |
| 1 | three `FOOD` (`0x5e8aa0`) pellets, rows 0, 1, 2 (the three food qualities), cols `(c/3)%10`, `(c/4)%10`, `(c/3)%10`, at x cx − 40, cx − 20, cx; y = cy − 20 + 3·sin(φ), φ = c·5·π/180 plus 0, 30.017 and 60.035 rad (f64 constants `0x5a37b8`, `0x5a37b0`) |
| 2 | three `FOOD` row-0 pellets at the same x, the same bob; ψ = c·5·π/180 + 60.0 (`0x5967f0`); phases ψ, ψ + 0.0873 (`0x5a37a8`, 5°), 2ψ + 0.0873 (as decompiled; the first argument is read off the x87 stack, so treat these phases as `guess`); cols `(c/3)%10`, `(c/4 + 3)%10`, `(c/3 + 6)%10` |
| 3 | `LASERUPGRADES` (`0x5e8a10`) cel `(c/9)%3` at (cx − 23, cy − 18) — the "1" seen on `p2.png` is part of the cel |

Page 3, PETS (`0x005220a0`):

| Row | Draw |
|---|---|
| 0 | `EGGPIECES` cel 2 (the whole egg) at (cx − 23, cy − 18) |
| 1 | `SCL_ITCHY` cel `(c/4)%10` at (cx − 30, cy − 30) |
| 2 | `SCL_STINKY` cel `(c/4)%10` at (cx − 30, cy − 30) |
| 3 | `HELPPETCHOOSE` centred, +2 y |

Page 4, GAME MODES (`0x00522460`): no images. Each square holds a word in `FONT_CONTINUUMBOLD12` (`0x5e8ce4`), centred in x (x = 22 + (75 − w)/2), baseline iy + 30: "Adventure", "Time Trial", "Challenge"; row 3 is "Virtual" at iy + 18 and "Tank" at iy + 37. Colour `0x00518120(y)`: the same fold as the row text but HSL(0x28, 200, 180 + t·70/100), a gold shimmer.

Page 5, VIRTUAL TANK (`0x005228e0`):

| Row | Draw |
|---|---|
| 0 | `TROPHYBUTTONS` cel 2 centred (the store cart) |
| 1 | `HELPSHELL` centred |
| 2 | a three-layer fish at (20, iy − 19), source (`(c/2)%10`·80, 0, 80, 80): `SIMSWIM1` normal, then `SIMSWIM2` additive colourised (50, 100, 200), then `SIMSWIM3` additive colourised (255, 245, 65) |
| 3 | `BALLS` source (`(c/4)%10`·50, 0, 50, 50) at (34, iy − 4) |

Page 6, VIRTUAL TANK FISH (`0x00522e40`). The three-layer fish here use colours (35, 85, 130) for layer 2 and (180, 245, 180) for layer 3, at (20, iy − 19), source (cel·80, 0, 80, 80). Images by id via `0x005016a0` (`0xb5..0xb7` = `SIMEAT1..3`, `0xb8..0xba` = `SIMSWIM1..3`).

| Row | Draw |
|---|---|
| 0 | phase = `(c/2)%27`: phase < 10 → `SIMEAT1..3` cel phase; else `SIMSWIM1..3` cel `(phase + 3)%10` |
| 1 | `SIMSWIM1..3` cel `(c/2)%10` |
| 2 | `TROPHYBUTTONS` cel 1 centred, +2 y |
| 3 | `SMALLDIE` source (720, 0, 80, 80) at (20, iy − 19); then "?" in `CONTINUUMBOLD14` `0xffff00` over `CONTINUUMBOLD14OUTLINE`, centred in x, baseline iy + 25 |

Page 7, CONFIGURING VIRTUAL TANK (`0x00523600`): row 0 `TROPHYBUTTONS` cel 3 centred +3 y; row 1 cel 4 centred; row 2 cel 5 centred; row 3 `HELPSCREENSAVER` (`0x5e8a1c`) centred +2 y.

**Page 8 draw** (`0x005239d0`, `static`): no block and no icon squares. 11 entries from y 150, 25 px apart; an entry with an empty role moves y up by 7 first. The role goes through `0x005181a0` (thiscall; Ghidra shows the arguments shifted, the call is (str, x 20, y) with y also the shimmer input): `CONTINUUMBOLD14` over its outline font (the outline drawn black) at x 20, coloured HSL(0x28, 200, 180 + t·70/100) with t = (c + y) % 200 folded, the gold shimmer of page 4. The names are `JUNGLEFEVER10OUTLINE` in the row-text colour `0x005184e0(y)` at (300, y). When the app flag `0x00489a20` (3D acceleration) is on, each line is drawn through a wobble transform (`0x00436bd0`/`0x00436c70`), a **y** offset of 3·sin(2y° + 3c°). The measured x 24 for the roles is the outline font's left bearing on x 20 (`guess`).

`confirmed` by `help_01/p8.png`: with c = 73, the role tops it predicts (y, the 25 px step, the −7 before the role-less entry and the y wobble) fit the measured tops within ≈ 4 px in total over the ten roles, which a flat 25 px step or an x wobble does not; the role colours match gold(c + y). The app draws page 8 this way (test `help_pages_match_original`, 3.8 % of pixels differ).

**Page 8, Credits** (`confirmed`): no block, no icon squares. Two columns, ten rows: the role in a larger yellow font (≈ (176, 172, 111) at the glyph centre; larger than the row text), left edge x 24; the names in the lilac small-caps row font, left edge x 300. Role glyph tops at y ≈ 137, 160, 183, 209, 237, 264, 289, 313, 335, 359 (≈ 24–28 px apart, not even). Roles: Game Design, Producer, Programming, Technical Assistance, Art, Character Design, Music, PopCap Framework, Biz Dev, QA. The QA names take two lines (second at y ≈ 382). The names themselves are read from the exe, not repeated here.

## Resources

`static`. Images: `SCREENBACK`, `SCREENTITLE`, `SCREENTITLEHOLE`, `MAINBUTTON`, `FISHBOX`, `HORZCREASE`, `VERTCREASE`, `BOLT`, `FOOD`, `SMALLSWIM`, `SMALLTURN`, `SMALLEAT`, `SYLV`, `EGGPIECES`, `HUNGRYSWIM`, `MONEY`, `HELPALIEN`, `CURSOR_POINTER`; pages 2–7 add `LASERUPGRADES`, `SCL_ITCHY`, `SCL_STINKY`, `HELPPETCHOOSE`, `TROPHYBUTTONS`, `HELPSHELL`, `SIMSWIM1..3`, `SIMEAT1..3`, `BALLS`, `SMALLDIE`, `HELPSCREENSAVER`. Fonts: `CONTINUUMBOLD14` (`0x5e8b04`), `CONTINUUMBOLD14OUTLINE` (`0x5e8d1c`), `CONTINUUMBOLD12` (`0x5e8ce4`, page 4), `JUNGLEFEVER10OUTLINE`, `JUNGLEFEVER17OUTLINE`.

## Deviations

What our build (`insaniquarium-sim/src/screens.rs`, `insaniquarium-app/src/screens.rs`) does differently, and what it fills in without a source:

- **No BubbleMgr.** The bubbles and their global-RNG draws (the 500-update pre-warm, then one per tick) are not modelled. The Instructions screen keeps the level's two streams as they were when Adventure was pressed, and the level starts from them. A trace that spans the menu → Instructions → 1-1 would see the original's global stream shifted. Our level traces are seeded at the level start, so they aren't affected.
- **The text is read from the user's exe** at the addresses this spec cites, which works on the reference build. With a different exe we draw our own shorter wording. None of the game's text is in our repo.
- **Pages 1–8 are built from the draws above** and match `help_01` (test `help_pages_match_original`, 0.9–3.8 % of pixels differ per page). What is still missing: the wavy decoration line under the heading (`0x00500d40`, not read) and the bubbles. We always apply page 8's wobble, as if 3D acceleration is on (the screenshots show it).
- **Page 2, row 2's pellet phases** follow the decompiled `guess` (see the table).
- Our app opens Help from the main menu's Help button and from the in-game Options' Help, and opens Instructions before tank 1 levels 1–3 (`game-selector.md#buttons`).

## Open questions

- The wavy decoration line under the heading (`0x00500d40`).
- The sign of the alien's x bob on page 1.
- Where the menu Help and in-game Help callers are (to cite them).
- Whether the Instructions screen's 500-update pre-warm shows up in a 1-1 trace (it should shift the RNG before the level starts).
