# StoryScreen and InterludeScreen (story pages and the ending)

Two screens tell the game's story:

- **StoryScreen**: "The Story Of …", one of 33 character pages. A new page unlocks after each Challenge level ("Click for Story Time"). The Virtual Tank lets you browse the unlocked ones.
- **InterludeScreen**: the ending after the boss (5-1). It scrolls "Congratulations!", a comment on how many pets died, the cast list and the credits.

Status: per section. Everything here was read from code (`static`), except where noted. The ending coming up after the 5-1 hatch screen is `confirmed` (`dynamic-analysis.md`, recording notes for 5-1). Screenshots of the original (2026-12-11, local and gitignored): story pages 1–3 in `traces/frames/story_01/` (s1, s2, s3, s2b) and the ending in `traces/frames/ending_01/` (`a_hatch` = the Presto hatch screen, `b_tNN` = NN seconds after its Continue). A second ending (2026-12-15), shot with nothing over the window, is in `traces/frames/ending_02/` (f000–f180, counters 1008–7645) and `ending_02a/` (f000–f040, counters 6–1434); each `counters.txt` gives the counter and fade read from memory while the shot was taken (`tools/ending_frames.py`, `orig_mem.py ending_log=`). Layout claims marked `confirmed` below were measured on them by pixel.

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

Mixed; each part is tagged. The scroll, the line drawer, the intro, the dead-pet rows and "Thanks"/"We'll see you" are `traced` by `ending_matches_original` (`crates/insaniquarium-app/tests/screens.rs`, frames `ending_01` b_t05..b_t40). The cast, the bonus pets (named and "?" eggs), the credits, the 2–3 loss comment and the short-list shift are `traced` by `ending_cast_matches_original` (frames `ending_02`/`ending_02a`, 222 shots over the whole scroll, lost Rufus and Nimbus, Nostradamus and Stanley not owned).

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
2. If the app is **inactive** (`app+0x4d2`), the rest of Update is skipped, the counter included: the screen freezes. Otherwise update both BubbleMgrs (global RNG, 2 updates) and mark dirty. `confirmed`: `ending_01` b_t40..b_t75 are one frozen frame, taken while the CE Lua window had focus.
3. At tick **3000**: fade out the music (`0x5a1a00`) and play track 3, the Lullaby (`0x5a19f8`).
4. The fade `+0xb4` (f32) grows by `0x5a19f0` (0.01) per tick; once it reaches 1.0 it is set to the f32 at `0x5c3d88`, **−1.0**. Its users take the absolute value, so it is a triangle wave 0→1→0 with a 200-tick period (`static`; the halo alpha it drives is `traced` at the fitted counters).
5. While the counter < 7645: bubble emit rect (0, 200, 640, 240), `0x00504b00(1.0)`, counter + 1. After that: rect (0, 30, 640, 420), `0x00504b00(0)`, and the counter stops.
6. On the tick listed for each cast portrait (table `0x5e9040`, 15 entries), play `SOUND_HEAL` (`0x5e8bf8`). This only happens after the first Draw has filled the table.
7. Once `0x5e9084` is set and the counter reaches it, bubble params `(3, 3)`, else `(0, 0)`.

**Seen on the original, second capture** (`ending_02`, 2026-12-15, `traced` by `ending_cast_matches_original`): with the window kept focused, the counter rose by 1 every 28 ms with no freeze and stopped at 7645; the fade logged from memory is the triangle wave of Update step 4 (`confirmed`). Once the credits start, the bubbles include small fish swimming across (the `(3, 3)` bubble params, Update step 7; `confirmed` by eye, not modelled, see Deviations). We draw no bubbles, so up to 2.6 % of pixels differ there; the text matches.

**Seen on the original** (`traced`, `ending_01`, by `ending_matches_original`): all 24 pets owned, autoplay win. The fill is (25, 105, 195), with black bars y 0–39 and 440–479 above the text, and bubbles. "Back To Main Menu" is grey at x 474–618, y 455–463, as on the story screen. Fitting the counter to each frame gives b_t05 = 224, b_t10 = 412, b_t15 = 601, b_t20 = 790, b_t30 = 1158 and b_t40 = 1285. That is about 37.7 ticks/s, and the text moves 1 px per tick at the game's 28 ms tick. At these counters our frame differs from the original only in the bubbles (< 0.6 % of pixels). b_t40 = b_t50 = b_t60 = b_t75 is not the scroll stopping: the app lost focus (see Update). The lost pets were Niko, Itchy, Prego, Zorf, Clyde, Vert, Meryl, Wadsworth, Seymour, Shrapnel and Gumbo, 11 in all, so there is no comment. This was read off the three portrait rows and fits every pixel. What an earlier reading took for "cast rows" in b_t30 are these dead-pet rows.

**Scroll** (`traced`, `ending_matches_original`). After the fill and the back bubbles, Draw translates the graphics by **(0, −counter)**: 1 px per tick, stopping when the counter stops at 7645. Every Draw resets the line cursor: y `+0xac` = 540, x `+0xa8` = 0.

**Line drawer** `0x0051bf60(g, str, adv, font, just)` (`traced` for justify 0 and both fonts; justify 1/2 are `static`): first y += 35·adv, then draws `str` at the cursor. Font 0 = `FONT_LIDDIE18` in (215, 255, 255); font 1 = `FONT_LIDDIE15` in (150, 250, 250) . Justify 0: x = (650 − w)/2; 1: x = (395 − w)/2 (left column, centre ≈ 197); 2: x = (885 − w)/2 (right column, centre ≈ 442); anything else keeps the last x.

**Layout** ((adv, font, just) per line; `traced` to the end: up to "We'll see you next game!" by `ending_matches_original`, the rest by `ending_cast_matches_original`):
- "Congratulations!" (0, 0, 0); the nine intro lines font 1, just 0, adv 2, 2, 1, 2, 1, 3, 1, 2, 1. Then y += 150; call this Y.
- Dead-pet rows, one each when lost > 0, > 5 and > 10. Each row has Angie swimming across it (`0x0051af10`), 3 px per tick, drawn with the swim cel and her halo.
  - Row 1: y Y − 50, x = 640 − 3·(counter − (Y − 535)), facing left.
  - Row 2: y Y + 100, x = 3·(counter − (Y − 280)) − 80, mirrored.
  - Row 3: y Y + 250, x = 640 − 3·(counter − (Y − 25)), facing left.
  - The halo is `IMAGE_HALO`, the same cel at the same place, drawn additive and colourised white with alpha trunc(|fade|·255).
- The portraits (`0x005187f0`, the pet's story image, row 0).
  - x comes from the tables `0x5e1a28` {480, 360, 240, 120, 0}, `0x5e1a3c` {10, 130, 250, 370, 490} and `0x5e1a50` (the same as the first).
  - y is the row's base (Y, Y + 150, Y + 300) minus `0x5e19ec` {90, 70, 80, 90, 70} for row 1, `0x5e1a00` {70, 90, 80, 70, 90} for row 2, or `0x5e1a14` (the same as row 1).
  - Niko is drawn 20 px higher; Amp 40 px left and 40 px lower.
  - A portrait shows once Angie has passed it: its tick is trunc((640 − x)/3 + (Y − 535)) for row 1, trunc((x + 80)/3 + (Y − 280)) for row 2 and trunc((640 − x)/3 + (Y − 25)) for row 3. The ticks are built once (flag `0x5e1600`); an empty slot gets −100.
  - It is drawn while 0 < tick ≤ counter < 1700, colourised white with alpha min(255, 5·(counter − tick)).
  - Its cel comes from a per-pet table (`0x005188f8`, pets 1–14). The ping-pong cel is used for Niko and Vert; the slow cel for Clyde, Seymour, Shrapnel and Rhubarb; the swim cel for everyone else.
  - The cels, as functions of counter c: swim (c % 20)/2; slow (c % 40)/4; ping-pong c % 20 for c % 20 < 10, else 19 − c % 20.
- The slots: the lost list, then −1 up to 25. With 3 or fewer lost, the list moves one slot right, so the row starts at x 360 (`0x00518650`). `traced` (`ending_cast_matches_original`): with Rufus and Nimbus lost, memory read `0x5e9080` = 2 and the list −1, 7, 15 after the ctor, and the original draws Rufus at x 360 and Nimbus at x 240.
- The comment on the number lost, font 1, just 0, starting from Y + 150. The adv per line: 0 lost 0, 1, 1, 1, 3, 1, 3; 1 lost 5, 1, 1, 2, 1; 2–3: 5, 1, 2, 1; 4–5: 5, 1, 2; 6–10: 7, 1. Afterwards y is set back to Y + 150, so the comment's length doesn't move what follows. The 2–3 bracket (with "%d" = 2) and the reset are `traced` (`ending_cast_matches_original`); the 0, 1, 4–5 and 6–10 brackets are `static`.
- "Thanks for playing!" (adv 8), "We'll see you next game!" (1), "I N S A N I Q U A R I U M" (4, font 0), "Cast" (4, font 0).
- The cast, two columns, font 1 (`traced`, `ending_cast_matches_original`: names, sprites, cels and offsets match at every 1 s shot from Guppy to Presto).
  - Lines: the left name has just 1 and adv 4; the right name has just 2 and adv 0, on the same line. The exceptions are the first pair (Guppy adv 4), Ultravore (alone, just 0, adv 5), Sylvester (adv 8), Gus, Ulysses and Bilaterus (adv 6) and Stinky (adv 7).
  - Sprites are at x 160 on the left and 400 on the right, with their top at line y − 90 for most. Others use their own offset, for example Ultravore (240, −170) and the big aliens (120/360, −180).
  - The full list with cels and rows is in `CAST` in `crates/insaniquarium-app/src/screens.rs`, written from this section's sources.
  - Bilaterus is drawn as 8 cels: seven fixed body cels at x 255..75, then the ping-pong head cel in row 2 at x 45.
  - Amp is drawn at (120, y − 75). On top of it, `IMAGE_AMPCHARGE` is drawn additive, colourised (255, 255, 200), with alpha min(255, trunc(510·|fade|)).
  - Angie uses the dead rows' heading helper at (160, y − 100), facing left.
  - Before each bonus pair, y += 6·35. A bonus pet shows its name and sprite (x 160 / 400, y − 100) if owned (`0x00501410`, ids 20–23). Otherwise it shows "?" in font 0 and `IMAGE_EGG<name>` at (150 / 390, y − 150). `traced` for both cases (Brinkley and Walter named, Nostradamus and Stanley as "?" and eggs).
- `0x5e9084` = y after Walter: the credits start (the bubble switch is `static`). The lines, all just 0 (`traced`, `ending_cast_matches_original`):
  - "Credits": adv 7, font 0.
  - Eleven groups, each a role (adv 3, font 0) followed by 1–4 names (adv 1, font 1).
  - The closing lines: adv 7 font 1, then three lines at adv 1 in fonts 0, 1, 0.
  - Afterwards the translate is undone.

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

**Overlay draw** (`0x00518910`; bars `traced` by `ending_matches_original`): it forwards to the parent's vtable `+0xb0` = `0x00518730`, which draws the front BubbleMgr (`+0x98`), then black bars (0, 0, w, 40) and (0, h − 40, w, 40). So the bars and the front bubbles sit above the scrolling text.

**Fade** `+0xb4` (`static`): see Update step 4. The f64 "cap" read earlier was the f32 −1.0 at `0x5c3d88`: the instructions load it as a float.

**Button** (`0x005187d0`), Back To Main Menu: stop all music, close (`0x0054ad70`), show the main menu.

## RNG summary

`static`.

All of these use the **global** `Sexy::Rand` stream:

- StoryScreen: 500 pre-warm BubbleMgr updates, then 1 per active tick. `UnlockStoryPage` draws once when it picks a random page.
- InterludeScreen: 2 × 500 pre-warm updates, then 2 per active tick.

None of this is inside a level. It only matters for a trace that spans the screens: Challenge levels in a row, or 5-1 → 5-2.

## Deviations

- The body texts, credits and cast names are read from the user's binary, or written in our own words. They are not copied into our repo, because they are game content.
- **No BubbleMgrs** on either screen. Their global-RNG draws aren't made: the pre-warm, and one or two updates per tick. So the ending also lacks the small fish the original's bubbles send across during the credits (`ending_02`). `UnlockStoryPage`'s random pick does draw from the global stream.
- **The story screen can't be reached yet.** Its callers are the Challenge bonus screen and the Challenge tank select's Stories button, which we haven't built. `Game::open_story` is ready for them.
- **The ending's layout follows the original** (the sections above). We don't emulate the focus freeze: the sim has no notion of app focus, so the counter runs while the window is inactive.
- **The ending's portrait sounds** (`SOUND_HEAL` on the table's ticks) are not played.
- **Story page layout**: the two-line title, the portrait at (320, 190), the body from x 50 / y 280 and the 40 px bars match `story_01` (`confirmed`). Our app differs in the buttons: it labels id 0 "Main Menu" (the original: "Back To Main Menu", grey link style), Previous (the original: "Back") and puts "%d of 33" in the bottom bar (the original: top bar, between Back and Next).
- After the ending, the menu puts the profile back at 1-1 (`game-selector.md#entry-and-ownership`), as the original does.

## Open questions

- The comment brackets for 0, 1, 4–5 and 6–10 lost aren't traced (`ending_01` lost 11, `ending_02` lost 2). Dead-pet rows 2 and 3 with Angie mirrored are traced only with 11 lost.
- What the BonusScreen's `+0x2c` tier field holds in Challenge mode.
- Why the dead-pet list shifts down by one when fewer than 4 pets died (`0x00518650`). It may centre a short row (with 2 lost the row sits at x 240–360 of 0–480).
