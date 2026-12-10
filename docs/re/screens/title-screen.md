# TitleScreen (title / loading screen)

The first screen. It shows the title art while the game's resources load, with a loader bar that fills and Stinky crawling along it. When loading is done the bar turns into "Click Here To Play!", which opens the main menu ([GameSelector](game-selector.md)).

Status: per section. The logic was read from code (`static`). The layout of the finished screen (title art, bar and play link, "Version 1.1" at the upper right) is `confirmed` by screenshot `traces/frames/menus_01/01_title.png` (2026-10-28; local and gitignored). There is no frame diff yet.

Class `Sexy::TitleScreen`. Ctor `0x0052eb50`, vtable `0x005a2104`. Update `0x0051a7f0`, Draw `0x0052d490`, Resize `0x0051a7a0`, ButtonDepress `0x0051aa50`.

Notation: `app` = WinFishApp. One tick is one widget `Update` (`framework/timing.md`).

## Creation

`static`.

`WinFishApp::Init` ends by building the title screen (call at `0x00550e01`). Before that, Init loads the **Init** resource group, the user list (`ProfileMgr::LoadUsers`) and the high scores, and sets the four cursors (pointer, hand, dragging, text). The screen is sized to the window and added to the widget manager. The app keeps the pointer at `app+0x8`.

Not in screensaver mode (`app+0x358`, tested via `0x0054abe0`), Init also registers the music: `Lullaby.mo3` becomes track 3 and `Insaniq2.mo3` becomes track 4. It then plays `(2, 45)` (`0x0054b1a0(2, 0x2d, 0)`), which the remap in [`assets/music.md`](../assets/music.md) turns into track 4, order 37. So the title plays the same section as tank 4. The remap row is `static`.

The rest of the game's resources load in the background while this screen is up. The app's load progress drives the bar ([Update](#update)).

## Resources

`static`.

The Init group (`<Resources id="Init">` in `resources.xml`) holds everything the screen draws:

| Resource | File | Size | Use |
|---|---|---|---|
| `IMAGE_TITLEPAGE` | `titlescreen.jpg` | 640×480 | background |
| `IMAGE_TITLEPAGEMASK` | `_titlescreenmask` (alpha only) | — | foreground cut-out drawn over Stinky |
| `IMAGE_LOADERBAR` | `loaderbar.jpg` | 250×31 | bar fill |
| `IMAGE_LOADERBAROVER` | | 250×31 | bar hover |
| `IMAGE_LOADERBARLOADING` | gif | 155×28 | "Loading..." label |
| `IMAGE_LOADERPLAY` | gif | 250×31 | "Click Here To Play!" label |
| `FONT_JUNGLEFEVER10OUTLINE`, `FONT_JUNGLEFEVER17OUTLINE` | | | text |
| `SOUND_BUTTONCLICK` | | | |

Init also composites the title cut-out (`WinFish__CreateMaskedCutout(TITLEPAGE, TITLEPAGEMASK, 0x180)`; see `assets/sprite-variants.md`). In the Init group's order the images are CURSOR_POINTER, CURSOR_HAND, CURSOR_DRAGGING, CURSOR_TEXT, BLANK, TITLEPAGE, TITLEPAGEMASK, LOADERBAR, LOADERBAROVER, LOADERBARLOADING, LOADERPLAY (read from the user's `resources.xml`). `IMAGE_STINKY` and `LOADERBAROVER2` are **not** in the Init group. How Stinky can be drawn before the main groups load is open.

## Fields

`static`.

| Field | Meaning | Initial |
|---|---|---|
| `+0x8c` | play link (HyperlinkWidget id 0) | hidden |
| `+0x90` | register link (HyperlinkWidget id 1) | see [Trial](#trial-and-register-out-of-scope) |
| `+0x94` | bar fill width, px | 0 |
| `+0x98` | bar full width = `LOADERBAR` width | 250 |
| `+0x9c` | fill speed, px/tick | 0 |
| `+0xa1` | loading finished | 0 |
| `+0xc4` | Stinky x | 160 |
| `+0xcc` | Stinky step counter | 0 |
| `+0xd0` | crossfade timer | 0 |
| `+0xd4` | app | |

The play link uses `FONT_JUNGLEFEVER17OUTLINE` with colours `0xffec91` and white. Its rect is the bar: **(180, 415, 250, 31)**. Clicking anywhere on the bar is clicking the link.

## Update

`static`. No RNG.

Each tick:

1. If the crossfade timer is above 0, decrement it.
2. `target = bar_full × progress`. `progress` is the app's load fraction (app vslot 65, `0x0047de00`): loaded / total, capped at 1.0, and 1.0 once loading is done.
3. **Filling:** while `width < target`:
   - `speed = min(speed + 1, 3)`; `width += speed`; step counter + 1;
   - Stinky x = 160 + width (he rides the front of the fill);
   - if `width > bar_full`: `width = bar_full` and `speed −= 1`.
   - Mark dirty.
4. **Waiting for the loader:** otherwise, if not yet finished: when the app's loading-done flag (`app+0x4fa`) is set, set finished. Not in screensaver mode, also set the crossfade timer to **8**, show the play link and mark dirty. In screensaver mode nothing else happens here.
5. **Finished:** while Stinky x < the screen width, `speed = min(speed + 1, 3)`, x += speed, step counter + 1. Stinky keeps crawling right and off the screen. In screensaver mode, once x > **510**, the title ends by itself ([Leaving](#leaving)).
6. Mark dirty every 4th tick (widget update counter `+0x28 % 4 == 0`).

The "while" in steps 3 and 5 runs once per tick in practice: each step moves at most 3 px, and the check is redone next tick (`static`; whether it is a loop or an `if` makes no visible difference at these speeds).

## Draw

`static`. Layout `confirmed` by `01_title.png`.

In order:

1. `IMAGE_TITLEPAGE` at (0, 0).
2. **Bar fill:** clip to (180, 415, width, 31) and draw the bar image at (180, 415). The fill grows left to right. The bar image is `IMAGE_LOADERBAR`. When the play link is hovered (`link+0x54`) it is image id 7 + (pressed `link+0x59`), drawn at (181, 416) when pressed. Which images ids 7/8 are is a `guess`. Counting the Init group's images from 0 gives 7 = LOADERBAR and 8 = LOADERBAROVER, so hover-only would look unchanged. The intent is more likely hover = `LOADERBAROVER` and pressed = `LOADERBAROVER2` (which `0x00552560` unloads but no group here loads).
3. **Label:**
   - play link hidden: `IMAGE_LOADERBARLOADING` at (230, 415);
   - play link shown: crossfade over the 8 ticks of the timer. With `α = timer × 255 / 8`, draw `LOADERBARLOADING` at (230, 415) with alpha α and `LOADERPLAY` at the bar position with alpha 255 − α. Once α is 0, only `LOADERPLAY`.
4. **Stinky:** if x < 510, `IMAGE_STINKY` cel `(counter / 4) % 10` of row 0 (80×80 cels), **mirrored** (facing right), at (x, 415 − 30).
5. `IMAGE_TITLEPAGEMASK` cut-out at (384, 388). This draws the foreground over Stinky, so he passes behind it.
6. Status text:
   - not screensaver: the trial line ([Trial](#trial-and-register-out-of-scope)); `FONT_JUNGLEFEVER10OUTLINE`, white, centred, y 470;
   - screensaver: "Starting Screensaver", `FONT_JUNGLEFEVER17OUTLINE`, `0xffec91`, centred, y 395.
7. Always: `"Version " + app version string` (`app+0x398`), `FONT_JUNGLEFEVER10OUTLINE`, white, right-aligned with its right edge 16 px from the screen edge, baseline y **211**. `confirmed`: "VERSION 1.1" sits at the upper right just above the red fish (`01_title.png`).

## Leaving

`static`.

ButtonDepress: id 0 (play link) calls app vslot 104 = `0x00552560`. Id 1 (register) only sets a flag.

`0x00552560`, the title done:

1. Remove the title widget from the manager and delete it.
2. Unload `TITLEPAGE`, `LOADERBAR`, `LOADERBAROVER`, `LOADERBAROVER2`, `LOADERPLAY`, `TITLEPAGEMASK`.
3. Screensaver mode: set `app+0x150 = 5`, start a level with `0x00552380(1, 1)`, then `0x00479f90(1)`. Otherwise: `ShowGameSelector` (`0x00552100`).

`confirmed`: clicking the play link at (318, 431) opens the main menu (`docs/re/dynamic-analysis.md`, `02_menu.png`).

## Trial and register (out of scope)

`static`.

The second link (`+0x90`, id 1) reads "Click Here To Register!". It is centred at y 350 by Resize, and hidden when the game is registered (`app+0x71c`) or in screensaver mode. Otherwise, unless `app+0x71d` is set, `0x0052d2e0` builds the trial text ("YOU HAVE %d MINUTES LEFT IN THIS TRIAL!" or "...FREE PLAYS REMAINING!"). When the trial has expired it sets `+0xc0`/`+0xc1` and hides both links. Update then opens the trial dialogs (`+0xa0` → `0x0054e8a0`, `+0xc1` → `0x0054ea40`). A registered copy shows "THANKS FOR REGISTERING!".

This is the DRM / trial layer. The Steam build is registered, so the register link is hidden (`confirmed`: not in `01_title.png`). We don't implement it (see Deviations).

## Deviations

- No trial or register UI. The status line under the bar is left empty, or shows our own text. The DRM wrapper is out of scope (CLAUDE.md).
- The load progress is our own loader's progress. The original's fill speed depends on how fast its loader runs, which is not part of the game. The fill animation itself (speed ramps up to 3 px/tick, Stinky rides the front) is kept. Our app loads everything before the window opens, so it passes progress 1.0 and "loaded" from the first tick: the bar fills in about 84 ticks, then the crossfade.
- The app starts at the title (`insaniquarium-app/src/screens.rs`), except with `--level` or `--finish`, which go straight to the tank.

## Open questions

- Ids 7/8 for the hovered bar: take a hover and a pressed screenshot.
- Where `IMAGE_STINKY` comes from while only the Init group is loaded (a null check in Draw, or an earlier load).
- Record the title while it is loading (fill and crossfade) to confirm the timings.
