# GameSelector (main menu)

The main menu: the mermaid, the speech bubble and the mode buttons. It is shown after the title screen, after leaving a level, and after GAME OVER.

Status: per section. The button rects and labels are `static` (ctor). The look of each state is `confirmed` by screenshots of the original (`traces/frames/menus_01/`, 2026-10-28; local and gitignored), not by a frame diff yet.

## Entry and ownership

`App::ShowGameSelector` @ `0x00552100`: removes any current GameSelector, kills the hatch screen if one is up (`app+0x8b8` check, `0x00514b00`), builds a `GameSelectorOverlay` (`0x0052e070`, RTTI `GameSelector` inlined) the size of the window, adds it to the widget manager and gives it focus. With no profile (`app+0x8b8 == 0`) it then opens the **new-user dialog** (`0x0054b6a0`; see [No profile](#no-profile)). `static`.

**A beaten game starts again at 1-1.** The selector's constructor (`0x0052e873`) and the user dialogs' OK (`0x0054ce30`, after switching the current profile) both call `0x005013f0`: if the profile is on tank 5 and its level is above 1 (5-2, the game just beaten), `0x005013d0` puts it back at 1-1 and clears `+0x54` and has-progress. Pets, shells and the completed flag stay. So after the ending, Adventure starts a new game at 1-1, with no Instructions (the game is completed). `static`; built in `Game::show_menu`/`set_profile`, tested by `beaten_game_restarts_at_1_1_from_the_menu` (sim unit test, not against a capture).

Callers seen: GAME OVER's button (dialog `0x11`, `WinFishApp` button handler `0x005527c0` → `0x0054bc30` destroy board → `0x00552100`), Leave (`0x00552230`: save, `0x0054ba40`, destroy board, `0x00552100`), the hatch and pet screens' Menu buttons. `static`. Back to Main Menu then Leave is `confirmed` (screenshot `20_menu_after_leave.png`).

## Widgets

Button ids, images and rects (x, y, w, h), set in the ctor. `static`.

| id | Label | Kind | Images (up / over / down) | Rect |
|---|---|---|---|---|
| 1 | Adventure (see [labels](#labels)) | `ButtonWidget` | `IMAGE_BLANK` / `IMAGE_BATTLETANKBUTTON` / `IMAGE_BATTLETANKBUTTOND` | (357, 48, 217, 66) |
| 8 | Time Trial | `ButtonWidget` | blank / `IMAGE_MIDDLEBUTTON` / `IMAGE_MIDDLEBUTTOND` | (359, 142, 213, 48) |
| 9 | Challenge | `ButtonWidget` | blank / `MIDDLEBUTTON` / `MIDDLEBUTTOND` | (359, 212, 213, 48) |
| 2 | Virtual Tank | `ButtonWidget` | blank / `BATTLETANKBUTTON` / `BATTLETANKBUTTOND` | (357, 287, 217, 66) |
| 6 | Hall of Fame | `DialogButton` | `IMAGE_MAINBUTTON` (3 cels) | (401, 380, 127, h) |
| 3 | Options | `DialogButton` | `IMAGE_LEFTBUTTON` | (325, 412, 92, h) |
| 7 | Help | `DialogButton` | `IMAGE_CENTERBUTTON` | (419, 412, 93, h) |
| 4 | Quit | `DialogButton` | `IMAGE_RIGHTBUTTON` | (514, 412, 89, h) |

`h` is the image height (29 for all four images).

- The four big buttons use font `FONT_JUNGLEFEVER15OUTLINE` with label colours (255, 240, 0) normal and (200, 200, 255) when hovered (the ctor's two colours). Their "up" image is blank: the purple pill is part of `IMAGE_SELECTORSCREEN`. Hover draws the over image (a yellow pill) on top; pressing draws the down image. `confirmed`: `h_adv.png` (hover: yellow pill, lavender label), `h_down.png` (pressed: darker-rimmed pill), `h_none.png` (no hover: purple pill from the backdrop, yellow label).
- The small buttons are standard game `DialogButton`s (`0x00506820` → `0x005034e0`): three cels up / over / down, label in `FONT_JUNGLEFEVER10OUTLINE`, colours (255, 240, 0) and (255, 255, 255), text offset (−2, 0) (`framework/dialog.md#buttons`). Hover turns the button blue. `confirmed`: `h_quit.png`.
- Adventure has a second line under its label: `Tank T-L` (or `Bonus Level T` at level 6, or a story line at 5-1), in `FONT_JUNGLEFEVER10OUTLINE`, centred at x = button centre + 0x1d1 offset arithmetic (`0x0051e810`), and only once the profile isn't at 1-1. Virtual Tank shows `N Shells` when the profile has any. `static` for the formula; `confirmed` that both lines show (`02_menu.png`: "804 SHELLS"; `h_none.png`: "TANK 2-1").

## Labels

`0x0051eb70`: with a profile, Adventure reads **"Bonus Adventure"** after the game is beaten (`profile+0x59`), **"Start Adventure"** at 1-1, else **"Adventure"**. With no profile it reads "Adventure". `static`; "Start Adventure" (profile at 1-1) and "Adventure" (no profile; 2-1) are `confirmed` by screenshots.

## Drawing

`GameSelector::Draw` (slot 26 @ `0x0051e690`), in order. `static`, and the result is `confirmed` by the screenshots:

1. `IMAGE_SELECTORSCREEN` at (0, 0). It holds the mermaid, the brass panel and the purple pills.
2. Trophy (`profile+0xb0 > 5`): `IMAGE_BONUSAWARD` / `BONUSAWARD2` at (170, 310) and sparkles. Not shown on a fresh profile.
3. The mermaid's blink `IMAGE_MERYLBLINK` at (139, 196) and tail flop `IMAGE_MERYLTAIL` at (39, 301), each at its animation's current cel (both are `anim="once"` in `resources.xml`).
4. The speech bubble (`0x0051e280`): `IMAGE_SELECTORSPEECHBUBBLE` at (45, 20). Inside, either the welcome (`IMAGE_WELCOMEBACK` or `IMAGE_WELCOMETO` centred at y 33, the profile name in `FONT_BLAMBOTPRO15` at y 77 in (0, 0, 100), and "If this is not you, click here." under it), or the hovered button's hint in `FONT_BLAMBOTPRO8`, word-wrapped in the rect (64, 40, 214, 60), vertically centred. When the hover changes, the old text fades out over 5 updates while the new one fades in (`0x00517610`; the change only takes after the hover has differed for 5 updates).

Hint texts (`0x0051e280`), by hovered button: Adventure "New to Insaniquarium?\nClick here to start your aquatic adventure!" at 1-1 with the game not beaten, else "Feed fish and fight aliens!\nClick here to continue\nyour adventure..."; Time Trial "How much money can you earn before time runs out?"; Challenge "Can you fend off the increasingly difficult aliens?"; Virtual Tank "Buy and raise your own\ncustom fish, then use them\nas a screensaver!"; the trophy "Wow!  Nice trophy!" (or the long champion text). `static`; Adventure, Time Trial and Virtual Tank hints are `confirmed` (`h_adv`, `h_tt`, `h_vt`).

The blink and tail timers draw from the **app MTRand stream** (`app+0x7b0`): at construction `r % 150 + 100` (blink) then `r % 500 + 200` (tail); in Update, when the blink timer runs out, `r % 7 == 0` picks a quick re-blink `r % 15 + 15`, else `r % 150 + 100`; the tail timer reloads `r % 500 + 200`. `static`. This stream is the one the levels use, so menu time changes a level's RNG (see Deviations).

## Buttons

`GameSelector::ButtonDepress` (`0x0051f160`). `static`:

- **1 Adventure:** game mode 0 (`app+0x87c`), `0x0054b360`, then `0x00552380(1, 1)` = start Adventure at the profile's level. Tank 1 levels 1–3 open the **Instructions** help screen first (`0x0054c220(1)`); its Continue starts the level. `confirmed`: the Instructions screen came up on 1-1 (`04_instructions.png`, `12_after_adv.png`), on 1-2 and 1-3 (HelpScreen pointer `app+0x834` set before the board in `tank1-2_demo_01`, `tank1-3_eat_01`), and not on 1-4 (`tank1-4_full_01`/`_02`).
- **2 Virtual Tank, 8 Time Trial, 9 Challenge:** other modes. Time Trial needs a tank completed (`profile+0x1c ≥ 2` or beaten) and Challenge needs the game beaten; otherwise a "Not Yet!" dialog (id `0x0e`, button "OK").
- **3 Options:** the Options dialog (`0x0054c620(1)`, `screens/options-dialog.md`).
- **4 Quit:** dialog `0x0b` "Quit" / "Stop the insanity?" with two buttons, QUIT and CANCEL. `confirmed` (`21_quit_confirm.png`). QUIT closes the game.
- **6 Hall of Fame, 7 Help:** their screens.

## Music

Construction: unless music is already on track 2 order 0, stop all music and play `(2, 0)` (`0x0054b1a0(2, 0, 0)`). By `music.md`'s remap that is track 4 (`Insaniq2.mo3`) order `0x2d`. `static`.

## Profiles

The profile dialogs, read from Ghidra and then checked against screenshots of the original taken on 2026-12-11 (`traces/frames/profiles_01/`, local and gitignored). Behaviour is `static` except where tagged. The geometry below is `traced`: `profile_dialogs_match_original` (`crates/insaniquarium-app/tests/render.rs`) draws WHO ARE YOU? (two lists), NEW USER (empty and with a name typed) and the Name Conflict notice, and compares every pixel with those screenshots.

- **The welcome** (`0x0051e280`), shown in the bubble when no button is hovered and there's a profile: `IMAGE_WELCOMEBACK` once the profile has started a level (`levels_started > 0`), else `IMAGE_WELCOMETO`, centred in the bubble ((250 − w) / 2 + 45) at y 0x21; the name followed by "!" in `FONT_BLAMBOTPRO15`, centred the same way, baseline y 0x4d, colour (0, 0, 100); under it a `HyperlinkWidget` "If this is not you, click here." at (0x61, 0x5a) in `FONT_TINY`, colour (0, 0, 0x78), (100, 100, 0xdc) when hovered. The link is not underlined without hover (00_menu); the hovered look is `static`. Clicking it opens WHO ARE YOU?. The bubble without hover is `traced` (`profile_dialogs_match_original`, 00_menu: "WELCOME BACK, JOEY!").
- **Names** compare ignoring case (`_stricmp` @ `0x005118f0`); runs of spaces collapse and the ends are trimmed (`0x005333c0`).
- **NEW USER** (`0x00534740`, opened by `0x0054b6a0`): a 400-wide dialog centred on the screen, header "NEW USER", body "\nPlease enter your name.", an edit box on `IMAGE_EDITBOX` that takes at most 12 characters, OK / CANCEL. A name already used (ignoring case) shows "Name Conflict" ("The name you entered is already being used.  Please enter a unique player name."). An empty or spaces-only name shows "Enter Your Name", the same notice CANCEL shows with no profile yet; with a profile, CANCEL just closes. The OK handler `0x0054f4a0` shows only those two notices. "Invalid Name" ("Names must be one or more letters in length") comes from a different function, `0x0054eec0`, and is not shown here. Each notice is a one-button OK dialog. Clicking the create row in WHO ARE YOU? opens NEW USER at once, over it. `confirmed` (screenshots 04_invalid, 06_spaces, 08_conflict, 03_newuser; `24_cancel_user.png`).
  - Geometry: 400×209 at (120, 135). The edit widget is at (48, h − 110, w − 96, 24) (`0x00530c60`); `IMAGE_EDITBOX` is drawn 8 px and 4 px outside it (`0x00503470`), so on screen at (160, 230, 320, 32). The typed text is `FONT_LIDDIE12` in (240, 240, 255), ink from x 174 with its baseline at y 252. The caret blinks. OK / CANCEL have white labels. `traced` (`profile_dialogs_match_original`).
  - The notices are 348 wide at (143, 142). With a 3-line body (Name Conflict) the dialog is 183 high, 13 px taller than the one-button formula in `framework/dialog.md`, the same +13 as a two-button dialog. Where the 13 comes from in `Dialog::GetPreferredHeight` (`0x00476570`) is not resolved. `traced` (`profile_dialogs_match_original`, 08_conflict).
- **WHO ARE YOU?** (`0x00536450`, opened by `0x0054b5f0`): at (0, 17), not centred, 400×316. A list in `FONT_LIDDIE12`: "(Create a New User)", the current player, then the others. The list box (`0x00531f50`) is at screen (46, 86), 308×130 including its 1 px black border, filled (53, 43, 29). Rows are 15 px from 4 px inside it, text centred. The highlighted row has a (188, 22, 22) bar. The row under the mouse is drawn in white and the others in (255, 225, 73). Rename and Delete (white labels) sit one button row above OK / CANCEL (yellow labels): Rename/Delete at screen y 237–257 and OK/CANCEL at y 270–290, left buttons x 48–180, right x 216–348. `traced` (`profile_dialogs_match_original`, 01_who and 12_who2_sel). Picking the first row opens NEW USER; OK switches to the highlighted player. Switching writes no file (`assets/save-format.md#when-the-profile-is-saved`). `confirmed`.
- **Rename and Delete** (`UserDialog`'s button listener at `0x00536c37`: button 0 Rename, 1 Delete). Both act only on a highlighted player row; with the create row or nothing highlighted they do nothing (`0x00536990` returns an empty name). `static`.
  - **Rename** (`0x0054b770`) opens dialog 0x1b, NEW USER's class built with its rename flag (`0x00534740(app, 1)`): header "RENAME USER", the same body and layout, the edit box filled with the player's name (`0x00532820`). Its OK (`0x0054fad0(1)`) cleans the name as NEW USER does. If the result is empty it does nothing; otherwise `0x00512630` renames the entry: a name that differs only in case from the old one is allowed, a name another player has (ignoring case) shows "Name Conflict" (dialog 0x1d). On success it writes `users.dat` (`0x00514d50`), sets the row's text in WHO ARE YOU?'s list, and closes RENAME USER. Before renaming it also gives the renamed player the next last-used stamp (`0x00514eb0`), so after a restart the renamed player would be the current one. CANCEL just closes. `static`.
  - **Delete** (`0x0054f790`) opens dialog 0x1a with button mode 1, the same YES / NO pair as the pet screen's "Select More Pets?": header "Are You Sure?", body "This will permanently remove '%s' from the player roster!". NO closes it. YES (`0x0054f8b0(1)`): if the player is the current one, the current player is cleared; `0x00511340` deletes the player's files (`Profile::DeleteFiles` `0x005059d0`: `user<N>.dat`, `scr<N>.dat`, the board saves) and the list entry; `0x00532150` removes the row and highlights the one above it (row 1 at least). With no current player left it takes the highlighted player (`0x00514eb0`, which stamps them), else the first in the list (`0x00514bc0`); `users.dat` is written; if there is still nobody, NEW USER opens (`0x0054b6a0`). WHO ARE YOU? stays open. `static`.

## No profile

With no `userdata/users.dat` profile, the GameSelector opens a **NEW USER** dialog ("Please enter your name.", a text box, OK / CANCEL). CANCEL brings up "Enter Your Name" ("Please enter your name to create a new user profile for storing high score data and game progress.", OK only), so you can't play without a profile. With no profile the bubble shows no welcome, and the buttons have no second lines. `confirmed` (`23_noprofile.png`, `24_cancel_user.png`).

## Deviations

- **Instructions** (`help-screen.md`): Adventure opens it before tank 1 levels 1–3 when the profile hasn't completed the game, as `0x00552380` does (`static`). Continue starts the level. v0.1.0 went straight into the level; this was added after it.
- **A reduced menu:** the background, the four big buttons with their hover/press art and the four small buttons, with Adventure, Help and Quit active. Time Trial, Challenge, Virtual Tank, Hall of Fame and Options are drawn but inactive (the original's "Not Yet!" dialog fits Time Trial and Challenge, but not the rest). No trophy, no mermaid blink/tail animation, no hint cross-fade (the hint switches at once), and Adventure has no tank line under its label. Hover/press art and labels follow the spec; not frame-checked yet.
- **Profiles:** the welcome, the link, NEW USER, its notices and WHO ARE YOU? are built with the original's layout (see Profiles), with these differences: the list doesn't scroll (at most 8 rows show); the edit box's caret doesn't blink. One edge pixel of a typed J blends differently from the original's.
- **Rename and Delete** (`static`, not yet watched in the original): RENAME USER is NEW USER's layout with the other header, and "Are You Sure?" is a standard two-button dialog at (143, 142); neither is frame-checked. Our list re-sorts at once after a rename, and the highlight follows the renamed player (the original changes the row's text in place). A rename doesn't make the renamed player the current one (the original's stamp side effect, `0x00514eb0`, looks unintended: it's a lookup that also marks). After a delete, if the deleted player was playing, the highlighted player takes over and is moved to row 1 of our list. Both write our `users.txt` at once; Delete removes our `user<N>.txt`. Tested by `save_profiles_rename_and_delete`.
- **No level resume:** the original saves the board on LEAVE (`adv<N>.dat`) and resumes it from the menu. We save the profile only, so the level restarts (`assets/save-format.md#board-saves-advndat-etc`).
- **Menu RNG:** the original's menu draws from the app stream while it is up, so the next level's RNG depends on how long the menu stayed open. Our level seeds come from the app at start, which already differs from a real session; nothing is lost by not running the menu's draws.
