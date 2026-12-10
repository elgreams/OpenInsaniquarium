# HelpScreen (Instructions and Help)

One class does two screens:

- **Instructions**: a single page shown before tank 1 levels 1–3 of Adventure. Its "Click Here To Continue" starts the level.
- **Help**: eight pages ("Insaniquarium Help", Page N of 8), opened from the main menu, or from the in-game menu.

Status: per section. The logic was read from code (`static`). The Instructions page is `confirmed` by screenshots of the original (`traces/frames/menus_01/04_instructions.png`, `12_after_adv.png`; 2026-10-28, local and gitignored). Help pages have no screenshot yet. There is no frame diff.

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
- Adventure on tank 1 levels 1–3 opens it with `instructions = true` (`game-selector.md#buttons`). `confirmed`: Instructions came up on 1-1 (`04_instructions.png`), and not on tank 2+ (`dynamic-analysis.md`).
- The main menu's Help button (id 7) and the in-game menu's Help open it with `instructions = false` (`static`).

## Widgets

`static`. Rects are (x, y, w, h). `h` is the button image height.

| Field | id | Label | Maker | Rect | Shown |
|---|---|---|---|---|---|
| `+0x94` | 0 | "Click Here To Continue" | `0x00506760` (colour 255, 240, 0) | (210, 415, 220, h) | Instructions only |
| `+0x98` | 1 | "Menu", or "Back to Game" when a board exists (`app+0x730`) | `0x00506820`, `IMAGE_MAINBUTTON` | (525, 4, 80, h); "Back to Game": (480, 4, 125, h) | always |
| `+0xa0` | 3 | "Previous" | | (190, 430, 120, h) | Help only |
| `+0x9c` | 2 | "Next" | | placed right of Previous via `0x0046e880(0x8403, prev, 0x14, …)` (a 20 px gap: `guess`) | Help only |

`confirmed` for Instructions: Menu at the top right and "Click Here To Continue" at the bottom centre (`04_instructions.png`).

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

`static`.

Draw `0x00521660`. Two intro lines, `FONT_JUNGLEFEVER10OUTLINE`, colour `0xffffaa`, in rect (10, 110, 620); the second line 15 px lower:
- "Drop food for your fish to make them grow, then defend them from evil aliens!"
- "Collect coins to buy upgrades and Egg pieces.  Complete an Egg to level up!"

Then four numbered rows (`0x0051bd10`):
- Row i (0-based) is in rect (10, 160 + 65·i, 620, 50) (`0x0051ae40`), filled with `0x60000000` and outlined in `0x316584`.
- The number "%d" is in `0xffff88`, `FONT_CONTINUUMBOLD14`.
- The icon is in rect (22, y, 75, h) (`0x0051ae70`). The two text lines are at x 120, y + 20 and y + 35.

| Row | Icon | Text |
|---|---|---|
| 1 | `HUNGRYSWIM`, cel `(c / 3) % 10` | "Fish turn green when hungry!  Click on the tank to drop food." / "Well fed fish grow larger, but unfed fish may starve!" |
| 2 | `MONEY`, cel `(c / 2) % 10` | "Fish will drop coins for you.  Click on the coins to earn" / "money!  Bigger fish will drop more valuable coins." |
| 3 | `HELPALIEN`, bobbing on sin/cos of the counter | "Aliens will attack your fish!  Click on them to shoot.  Clicking" / "on the right side of the alien will make it move left, and so on." |
| 4 | `EGGPIECES` | "Click buttons at the top to buy new upgrades.  Buy 3 Egg" / "Pieces to finish the level and earn a new pet!" |

## Pages 2–8

`static`, from the strings only (`0x005a37be..0x005a43d8`). The draw functions were not read.

| Page | Title | Draw | Topics in the strings |
|---|---|---|---|
| 2 | UPGRADES | `0x00521ad0` | weapon, food quantity, food quality, new fish |
| 3 | PETS | `0x005220a0` | 3-pet limit, Stinky, Itchy, hatching a new pet, egg pieces |
| 4 | GAME MODES | `0x00522460` | the four modes: Adventure, Time Trial, Challenge, Virtual Tank |
| 5 | VIRTUAL TANK | `0x005228e0` | the store changes daily, shells, store access |
| 6 | VIRTUAL TANK FISH | `0x00522e40` | fish can't die, the Feed button, growing takes about a week, eating 3×/day |
| 7 | CONFIGURING VIRTUAL TANK | `0x00523600` | the screensaver button, the Tank button |
| 8 | CREDITS | `0x005239d0` | credits; no black box behind; different bubble params |

Most pages are likely the same numbered-row layout as page 1 (`guess`).

## Resources

`static`. Images: `SCREENBACK`, `SCREENTITLE`, `SCREENTITLEHOLE`, `MAINBUTTON`, `FISHBOX`, `HORZCREASE`, `VERTCREASE`, `BOLT`, `FOOD`, `SMALLSWIM`, `SMALLTURN`, `SMALLEAT`, `SYLV`, `EGGPIECES`, `HUNGRYSWIM`, `MONEY`, `HELPALIEN`, `CURSOR_POINTER`. Fonts: `CONTINUUMBOLD14` (`0x5e8b04`), `CONTINUUMBOLD14OUTLINE` (`0x5e8d1c`), `JUNGLEFEVER10OUTLINE`, `JUNGLEFEVER17OUTLINE`.

## Deviations

What our build (`insaniquarium-sim/src/screens.rs`, `insaniquarium-app/src/screens.rs`) does differently, and what it fills in without a source:

- **No BubbleMgr.** The bubbles and their global-RNG draws (the 500-update pre-warm, then one per tick) are not modelled. The Instructions screen keeps the level's two streams as they were when Adventure was pressed, and the level starts from them. A trace that spans the menu → Instructions → 1-1 would see the original's global stream shifted. Our level traces are seeded at the level start, so they aren't affected.
- **The text is read from the user's exe** at the addresses this spec cites, which works on the reference build. With a different exe we draw our own shorter wording. None of the game's text is in our repo.
- **Pages 2–8 are drawn in our own layout** (`guess`): the intro pair, then the strings grouped as page 1's numbered rows, with no icons. Page 8 lists the credit roles with their names; the pairing is ours. The page draw functions weren't read.
- **Page 1, row 4's icon:** we draw the whole egg, cel 2 of the 3-cel `EGGPIECES` strip (`guess`).
- **The alien's bob on page 1:** the amplitude (3 px) and speed are ours (`guess`).
- **Next's rect** is (330, 430, 120, h), 20 px right of Previous (`guess`).
- Our app opens Help from the main menu's Help button and from the in-game Options' Help, and opens Instructions before tank 1 levels 1–3 (`game-selector.md#buttons`).

## Open questions

- Read the draw functions of pages 2–8, and take a screenshot of each Help page.
- Next's exact rect (the `0x0046e880` layout flags `0x8403`).
- Where the menu Help and in-game Help callers are (to cite them).
- Whether the Instructions screen's 500-update pre-warm shows up in a 1-1 trace (it should shift the RNG before the level starts).
