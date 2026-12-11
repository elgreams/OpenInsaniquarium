# StoryScreen and InterludeScreen (story pages and the ending)

Two screens tell the game's story:

- **StoryScreen**: "The Story Of …", one of 33 character pages. A new page unlocks after each Challenge level ("Click for Story Time"). The Virtual Tank lets you browse the unlocked ones.
- **InterludeScreen**: the ending after the boss (5-1). It scrolls "Congratulations!", a comment on how many pets died, the cast list and the credits.

Status: per section. Everything here was read from code (`static`), except where noted. The ending coming up after the 5-1 hatch screen is `confirmed` (`dynamic-analysis.md`, recording notes for 5-1). Screenshots of the original (2026-12-11, local and gitignored): story pages 1–3 in `traces/frames/story_01/` (s1, s2, s3, s2b) and the ending in `traces/frames/ending_01/` (`a_hatch` = the Presto hatch screen, `b_tNN` = NN seconds after its Continue). Layout claims marked `confirmed` below were measured on them by pixel.

Notation: `app` = WinFishApp. `profile` = `[app+0x8b8]`. `mode` = `app+0x87c` (0 Adventure, 1 Time Trial, 4 Challenge, 5 Virtual Tank). One tick is one widget `Update` (`framework/timing.md`).

## Story: unlocking a page

`static`. Also summarised in `assets/save-format.md` (story bits `+0x7c`/`+0x80`).

`Profile::UnlockStoryPage(tier)` @ `0x00552e50` picks a page, unlocks it and opens the StoryScreen on it.

Callers:
- **BonusScreen** Continue (`0x0051e0e4`), in **Challenge** mode, with a board: `UnlockStoryPage(tier)`. The tier is the bonus screen's field `+0x2c` (the tank just finished; `guess`). That is the "Click for Story Time" button (`bonus-screen.md`).
- **TankScreen** button id 4 (`0x0051b70e`): `UnlockStoryPage(−1)`. An invalid tier unlocks nothing ([below](#page-choice)), so this just reopens the viewer. TankScreen (ctor `0x0052cb40`, opened by `0x0054c130`) is the **Challenge** tank-select screen, not Virtual Tank: the main menu's id 9 sets mode `app+0x87c = 4` and opens it (`0x0051f38f`), and the ctor hides button 4 unless `profile+0x7c != 0` and mode is 4 (`0x0052ccf1`). `confirmed`: with story bits set, the Challenge screen shows a "Stories" button at about (318, 263) between the tank rows, and clicking it opens page 1 (`story_01/challenge_select.png`, `s1.png`). Virtual Tank (mode 5) shows no such button.

### Page choice

`static`.

1. Close dialogs (`0x0054b4c0`) and `0x0054adb0`.
2. Tier list (8 page ids per tier):

   | Tier | Pages |
   |---|---|
   | 1 | 0, 1, 2, 3, 4, 20, 24, 25 |
   | 2 | 5, 6, 7, 8, 9, 21, 26, 27 |
   | 3 | 10, 11, 12, 13, 14, 22, 28, 29 |
   | 4 | 15, 16, 17, 18, 19, 23, 30, 31 |

3. **All 32 bits of `profile+0x7c` set:**
   - if page 32 is still locked (`profile+0x80 == 0`) and `profile+0xb0 > 5`: unlock page 32 (`+0x80 = 1`) and save (`0x0054afd0`);
   - else page = `Rand() % 33` if page 32 is unlocked, `Rand() % 32` otherwise. **Global RNG stream.**
4. **Otherwise, tier 1..4:** walk the tier's list and take the first locked page. Pages 20..23 (the bonus pets) are only eligible if that pet is owned (`0x00501410(id)`). Set its bit and save.
   - If none is eligible: pick a random already-unlocked page from the list: `Rand() % count` (global stream), or the first entry if count is 0.
5. **Other tier (e.g. −1):** page = −2, which the ctor replaces with the last page viewed (global `0x5e9088`, written by the StoryScreen destructor).
6. Build `StoryScreen(app, page)` at `app+0x820`; size it to the window; add it to the widget manager; give it focus.

The bonus-pet pages 20..23 can only unlock once the pet is bought, and the tiers have only 8 pages. So a player who skips bonus pets gets a random repeat instead.

### Pages

`static` (strings read from the binary with `tools/pe_read.py`).

The page titles (pointer table `0x005e1698`) are the cast, in pet order and then the aliens:

| Page | Title | Page | Title |
|---|---|---|---|
| 0 | STINKY the Snail | 17 | GASH the Shark |
| 1 | NIKO the Oyster | 18 | ANGIE the Angelfish |
| 2 | ITCHY the Swordfish | 19 | PRESTO the Tadpole |
| 3 | PREGO the Momma Fish | 20 | BRINKLEY the Scuba Diving Elephant |
| 4 | ZORF the Sea Horse | 21 | NOSTRADAMUS the Nose |
| 5 | CLYDE the Jellyfish | 22 | STANLEY the Startlingly Small Sea Serpent |
| 6 | VERT the Skeleton | 23 | WALTER the Penguin |
| 7 | RUFUS the Fiddler Crab | 24 | SYLVESTER the Alien |
| 8 | MERYL the Mermaid | 25 | BALROG the Alien |
| 9 | WADSWORTH the Whale | 26 | GUS the Baby-Faced Man-Child |
| 10 | SEYMOUR the Turtle | 27 | DESTRUCTOR the Alien |
| 11 | SHRAPNEL the Robot Fish | 28 | ULYSSES the Alien |
| 12 | GUMBO the Angler | 29 | PSYCHOSQUID |
| 13 | BLIP the Porpoise | 30 | BILATERUS the Alien |
| 14 | RHUBARB the Hermit Crab | 31 | MINISYLVESTER the Alien |
| 15 | NIMBUS the Manta Ray | 32 | CYRAX the Evil Alien Mastermind |
| 16 | AMP the Electric Eel | | |

Each page also has a body text (pointer table `0x005e1610`, starting "STINKY knew from an early age…"). Its strings are game content and are read from the binary, not copied here.

So the tier lists give each tier its five pets, its bonus pet, and two aliens.

## Story: screen

`static`, except the layout and labels noted `confirmed` under Draw (`story_01`).

Class `Sexy::StoryScreen`. Ctor `0x0052ee80`, vtable `0x005a1794`. Update `0x0051a400`, Draw `0x0052c530`, ButtonDepress `0x0052eaf0`. Size `0xa8`.

**Construction:**
- Music `0x0054b1a0(2, 5, 0)`, remapped to track 4 order 50 (`assets/music.md`).
- BubbleMgr `+0x9c`: rect (0, −20, 640, 520), `(10, 3)`, **pre-warmed 500 updates** (global RNG).
- Buttons (`0x0052c360`):
  - id 0 at (630 − w, 460 − h/2), bottom right (back to the menu);
  - id 1 "Previous" at (220 − w, 15);
  - id 2 "Next" at (420, 15).
  - Previous/Next are hidden unless at least 2 story bits are set in `profile+0x7c`.
- A page outside 0..32 becomes the last page viewed (`0x5e9088`).
- `0x0052e9d0(0)` makes sure the page is unlocked (else it steps forward to one). `0x0052c490` loads `images/talkshow` into `+0xa0` when the page is 32.

**Stepping** (`0x0052e9d0(dir)`): move by `dir` mod 33 until the page is unlocked: its bit in `+0x7c`, or page 32 when `+0x80 == 1`.

**Update** (`0x0051a400`): when the app is active (`app+0x4d2`), one BubbleMgr update (global RNG) and mark dirty.

**Buttons:**
- id 0: stop all music, close (`0x0054adb0`), show the main menu.
- id 1/2: step −1/+1.

**Draw** (`0x0052c530`). `static`, with the non-talkshow layout `confirmed` by `story_01/s1.png`–`s3.png`: the fill (25, 105, 195); black bars y 0–39 and 440–479; "The Story Of" in (215, 255, 255), glyphs y 56–84; the title in (150, 250, 250), glyphs y 96–114; the portrait centred near (320, 186) (Stinky's glyphs x 289–348, y 165–207); the body in white starting x 55, lines 27 px apart, glyph tops 285, 312, 339, 366 on page 1; bubbles drawn behind. The top bar holds "Back" (x 175–208, grey (117, 117, 117) when inactive or not hovered), "N of 33" (white, x 295–348), "Next" (x 430–464); "Back To Main Menu" is at x 474–618, y 455–463 (grey). So "%d of 33" is in the **top** bar between Back and Next, not the bottom bar, and the id-0 button is labelled "Back To Main Menu". Previous/Next are labelled "Back"/"Next".
1. Background:
   - page 32 with the talkshow image loaded: the talkshow image at (0, 0). Then "The Story Of" in `FONT_JUNGLEFEVER17OUTLINE` (`0x5e8e40`), white, at y 80. Then the title, white, at y 110.
   - otherwise: fill with colour (25, 105, 195), draw the bubbles. Then "The Story Of", colour (215, 255, 255), at y 80. Then the title, colour (150, 250, 250), at y 110.
2. The portrait is image id `page + 202` for pages < 24, else `page + 165`, centred at (320, 190). Its cel comes from the widget counter (`0x004578a0`). Row 1 is used on page 7 (Rufus), row 0 otherwise.
   - Bilaterus (the image is `IMAGE_BILATERUS`): a hand-placed body of 7 cels instead of one portrait.
   - Cyrax (`IMAGE_BOSS`) with the talkshow image: no portrait, and the text box moves down to y 330.
3. The body text is word-wrapped in `FONT_CONTINUUMBOLD14`, white, in the box (50, 280, 540) (vslot 65).
4. Black bars, 40 px tall, at the top and the bottom.
5. "%d of 33" (page + 1), white, centred at x 320 (`static` said the bottom bar; the screenshots put it in the **top** bar, y 16–27: `confirmed`).

## Interlude: the ending

`static`, except the entry after 5-1 and the "Seen on the original" paragraph, which are `confirmed`.

Class `Sexy::InterludeScreen`. Ghidra labels its ctor `0x005256e0` as `InterludeScreenOverlay`. Vtable `0x005a0de4`. Update `0x0051afd0`, Draw `0x00525a60`, ButtonDepress `0x005187d0`. An `InterludeScreenOverlay` child (vtable `0x005a0ca4`, draw `0x00518910`) covers the whole screen and takes no mouse input.

**Entry** `0x0054bd80`:
1. Close dialogs (`0x0054b4c0`) and `0x0054ad70`.
2. Build the screen at `app+0x81c`, size it to the window and add it.
3. Give it focus. If a board exists, it goes above the board (widget manager slot `+0x38`).

It is called when the profile is at **tank 5, level 2**, i.e. right after beating 5-1. The callers are:
- the HatchScreen Continue (id 99, unless mode is Time Trial or Challenge) and Menu (id 100) buttons (`0x00517ce5`);
- the BonusScreen Continue in Adventure (`0x0051e10e`).

`confirmed`: after 5-1, the Presto hatch screen comes up, then the ending (`dynamic-analysis.md`).

**Lost pets.** `Board::BuyEggPiece` (`0x00545960`) records, on tank 5, the ids of the pets *not* on the board (the ones that died in the boss fight) in `0x005e8fe0[]`, and their count in `0x005e9080` (`hatch-screen.md`). The ctor's helper `0x00518650` fills the rest of the list with −1. When fewer than 4 pets died it shifts the list down by one slot, with −1 at the front.

**Construction:**
- `+0xa4` tick counter = 0; `+0xa0` the ctor's second argument (0 here).
- Two BubbleMgrs, both rect (0, −20, 640, 520) and `(10, 3)`. The second is set to `0x00504b00(1.0)` and `+0x3c = 0`. **Each is pre-warmed 500 updates** (global RNG).
- `+0xb4` float fade = 0. `+0xac` = 540 (text start y). `+0xa8` = 0. `+0xb0` = 35 (line spacing).
- "Back To Main Menu" link (HyperlinkWidget id 0): `FONT_JUNGLEFEVER10OUTLINE`, grey `0x808080` / white on hover, at (630 − (text width + 20), 460 − h/2). `confirmed`: the button is at about (546, 459) (`dynamic-analysis.md`).
- Globals: `0x5e9084` (the tick when the credits start) = 0. The end tick `0x5e907c` = 35 × 12 + 7225 = **7645**.

**Update** (`0x0051afd0`). Each tick:
1. On tick 1: stop all music and play `(2, 5)`, the same as the story screen.
2. If the app is active: update both BubbleMgrs (global RNG, 2 updates) and mark dirty.
3. At tick **3000**: fade out the music (`0x5a1a00`) and play track 3, the Lullaby (`0x5a19f8`).
4. The fade `+0xb4` grows by `0x5a19f0` per tick, capped at 1.0.
5. While the counter < 7645: bubble emit rect (0, 200, 640, 240), `0x00504b00(1.0)`, counter + 1. After that: rect (0, 30, 640, 420), `0x00504b00(0)`, and the counter stops.
6. On the tick listed for each cast portrait (table `0x5e9040`, 15 entries), play `SOUND_HEAL` (`0x5e8bf8`). This only happens after the first Draw has filled the table.
7. Once `0x5e9084` is set and the counter reaches it, bubble params `(3, 3)`, else `(0, 0)`.

**Seen on the original** (`confirmed`, `ending_01`; all 24 pets owned, autoplay win, number of pets lost not read): the screen is the story screen's fill (25, 105, 195) with black bars y 0–39 and 440–479 and bubbles; "Back To Main Menu" grey at x 474–618, y 455–463, as on the story screen. At t ≈ 0 s it's empty; "Congratulations!" (215, 255, 255) comes up from the bottom, the other lines are (150, 250, 250), all centred and 35 px apart. Between b_t05 and b_t10 the text moves up 188 px in 5.28 s, i.e. about 35.6 px/s. At the game's real 28 ms tick (`framework/timing.md`) that is **1 px per tick**, as the Draw below says (an earlier reading of "0.36 px/tick" assumed 100 Hz). By b_t40 the scroll has stopped and stays: "Thanks for playing!" / "We'll see you next game!" at glyph tops y 346 and 381, with the last cast row partly off the top bar and the Angie/Presto row in the middle (b_t40 = b_t50 = b_t60 = b_t75 apart from bubbles). The cast is shown as rows of sprites about 120 px apart, with no names visible in the frames taken (b_t30); the pets lost comment ("Many a pet gave their lives…", "Angie purposefully sat out…") was on screen at b_t20 with pet sprites below it (a yellow angelfish, a blue fish, an oyster).

**Scroll** (`static`, Ghidra 2026-12-11; the rate `confirmed` by `ending_01`, see above). After the fill and the back bubbles, Draw translates the graphics by **(0, −counter)**: 1 px per tick, stopping when the counter stops at 7645. Every Draw resets the line cursor: y `+0xac` = 540, x `+0xa8` = 0.

**Line drawer** `0x0051bf60(g, str, adv, font, just)` (`static`): first y += 35·adv, then draws `str` at the cursor. Font 0 = `FONT_LIDDIE18` in (215, 255, 255); font 1 = `FONT_LIDDIE15` in (150, 250, 250) (both colours `confirmed` by `ending_01`). Justify 0: x = (650 − w)/2; 1: x = (395 − w)/2 (left column, centre ≈ 197); 2: x = (885 − w)/2 (right column, centre ≈ 442); anything else keeps the last x.

**Layout** (`static`; (adv, font, just) per line):
- "Congratulations!" (0, 0, 0); the nine intro lines font 1, just 0, adv 2, 2, 1, 2, 1, 3, 1, 2, 1. Then y += 150; call this Y.
- Dead-pet rows (lost > 0, > 5, > 10): Angie with her halo (`0x0051af10`) and the heading at y Y − 50 / Y + 100 / Y + 250. Portraits (`0x005187f0`, image id pet + 0xca) at y = Y − table `0x5e19ec`[i] (+150, +300 for rows 2 and 3); x from the tables `0x5e1a28` {480, 360, 240, 120, 0}, `0x5e1a3c` {10, 130, 250, 370, 490} and `0x5e1a50` (= the first). A portrait is drawn while its tick ≤ counter < 1700, alpha (counter − tick)·5 capped at 255.
- The portrait ticks are built once (flag `0x5e1600`) from the x positions with the constants 3.0, 640.0 and 80.0 (`0x00525cec..0x00525e35`); the exact formula is not re-derived. No pet → −100.
- The comment on the number lost, font 1, just 0, adv per line: 0 lost 1, 1, 1, 1, 3, 1, 3; 1 lost 5, 1, 1, 2, 1; 2–3: 5, 1, 2, 1; 4–5: 5, 1, 2; 6–10: 7, 1. Afterwards y is set to Y + 150, so the comment's length doesn't move what follows.
- "Thanks for playing!" (adv 8), "We'll see you next game!" (1), "I N S A N I Q U A R I U M" (4, font 0), "Cast" (4, font 0).
- The cast, two columns, font 1: the left name just 1 adv 4, the right name just 2 adv 0 (same line). Each sprite at x 160 (left) / 400 (right), y = line y − 75..180 depending on the sprite (≈ 90 typical). Bilaterus: 8 cels in row 2 at x 255..45. Amp additive, colourised, alpha from the fade, at (120, y − 75). Angie = `ANGIE` + additive `HALO` at (160, y − 100). Before each bonus pair y += 6·35; a bonus pet shows its name if owned, else "?" and `IMAGE_EGG<name>` at (150 / 390, y − 150).
- `0x5e9084` = y after Walter: the credits start. "Credits" adv 7 font 0; roles adv 3 font 0; names adv 1 font 1; all just 0.

The draw order below gives the content; the steps above give the positions.
1. Fill with colour (25, 105, 195) and draw the bubbles.
2. "Congratulations!" then nine fixed lines: the alien hordes are beaten, the aquarium owners can sleep, many pets died in the final battle, but Angie sat out and "has a few tricks up her sleeves". This sets up Presto, the Angie bonus.
3. On the first draw it builds the portrait-sound tick table from three rows of portrait x positions (`0x5e1a28`, `0x5e1a3c`, `0x5e1a50`). Entries with no pet (−1) get tick −100, so they never play.
4. Up to three rows of 5 **dead pets'** portraits (`0x005187f0`), one row per 5 pets lost (when > 0, > 5, > 10). Each row gets a heading line (`0x0051af10`).
5. A comment on the number lost (`0x005e9080`):

   | Lost | Comment (gist) |
   |---|---|
   | 0 | "Wait a minute! You didn't lose any pets!!" … "Fine, keep it to yourself." |
   | 1 | "My goodness! That's it? You only lost one pet?!" … "You rule this game!!" |
   | 2–3 | "Woah, hold on... only %d pets died?!" … "Good shooting, there!" |
   | 4–5 | "Hmmm... actually it looks like not that many pets died." "Great work!!" |
   | 6–10 | "Also, you saved a fair number of pets yourself." "Good job!" |
   | > 10 | no comment |

6. "Thanks for playing!", "We'll see you next game!", "I N S A N I Q U A R I U M". Then the **cast**, one name and an animated sprite each:
   - the fish: Guppy, Carnivore, Starcatcher, Guppycruncher, Beetlemuncher, Breeder, Ultravore;
   - the aliens: Sylvester, Balrog, Gus, Destructor, Ulysses, Psychosquid, Bilaterus (7 cels), Cyrax;
   - the pets in order: Stinky … Nimbus, then Amp (drawn additive, with a pulsing alpha from the fade float), Gash, Angie, Presto.
   - The bonus pets Brinkley, Nostradamus, Stanley and Walter are named only if owned (`0x00501410`); otherwise a "?" and a placeholder image.
7. The first time the credits position is reached, it is stored in `0x5e9084`. That switches the bubble params in Update.
8. The credits: Game Design, Producer, Programming, Character Design, Music, PopCap Framework, Biz Dev, …, Special Thanks, "brought to you by: Flying Bear Entertainment … PopCap Games".

**Overlay draw** (`0x00518910`, `static`; bars `confirmed` by `ending_01`): it forwards to the parent's vtable `+0xb0` = `0x00518730`, which draws the front BubbleMgr (`+0x98`), then black bars (0, 0, w, 40) and (0, h − 40, w, 40). So the bars and the front bubbles sit above the scrolling text.

**Fade** `+0xb4` (`static`): starts at 0 (ctor `FLDZ`), += 0.01 per tick (`0x5a19f0`), capped at the f64 at `0x5c3d88` (read as 1.0 in the decompile; a raw f32 read of that address gives −1.0, which is the low half of a double, so the cap is 1.0 `guess`).

**Button** (`0x005187d0`), Back To Main Menu: stop all music, close (`0x0054ad70`), show the main menu.

## RNG summary

`static`.

All of these use the **global** `Sexy::Rand` stream:

- StoryScreen: 500 pre-warm BubbleMgr updates, then 1 per active tick. `UnlockStoryPage` draws once when it picks a random page.
- InterludeScreen: 2 × 500 pre-warm updates, then 2 per active tick.

None of this is inside a level. It only matters for a trace that spans the screens: Challenge levels in a row, or 5-1 → 5-2.

## Deviations

- The body texts, credits and cast names are read from the user's binary, or written in our own words. They are not copied into our repo, because they are game content.
- **No BubbleMgrs** on either screen. Their global-RNG draws aren't made: the pre-warm, and one or two updates per tick. `UnlockStoryPage`'s random pick does draw from the global stream.
- **The story screen can't be reached yet.** Its callers are the Challenge bonus screen and the Challenge tank select's Stories button, which we haven't built. `Game::open_story` is ready for them.
- **The ending's layout is ours** (`guess`): 1 px per tick from y 540 (this rate matches the original), stopping when the last line is 200 px from the top (the original stops at counter 7645). The cast rows are 120 px apart, with the name above the sprite and the sprite cel `counter / 2`. The dead-pet rows are 90 px apart, 110 px between portraits. The original's layout is in "Scroll"/"Layout" above (`static`); the app does not follow it yet.
- **The ending's portrait sounds** (`SOUND_HEAL` on the table's ticks) are not played.
- **Story page layout**: the two-line title, the portrait at (320, 190), the body from x 50 / y 280 and the 40 px bars match `story_01` (`confirmed`). Our app differs in the buttons: it labels id 0 "Main Menu" (the original: "Back To Main Menu", grey link style), Previous (the original: "Back") and puts "%d of 33" in the bottom bar (the original: top bar, between Back and Next).
- Our app reaches the ending only if the game goes past `last_level`. The preview build stops at 3-5, so the ending can't be reached in normal play yet.

## Open questions

- Check the static layout against `ending_01` line by line: with 1 px/tick and y 540 at the start, "Thanks for playing!" ends at y ≈ 346 only for one particular lost count; the count in `ending_01` was not read. Frames at 1 s steps between 20 s and 40 s would show the cast names.
- The portrait-tick formula (constants 3.0, 640.0, 80.0) is not re-derived.
- What the BonusScreen's `+0x2c` tier field holds in Challenge mode.
- Why the dead-pet list shifts down by one when fewer than 4 pets died (`0x00518650`). It may centre a short row.
