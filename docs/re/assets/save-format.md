# Save files (`userdata/`)

Target: Insaniquarium Deluxe 1.1 (hashes in CLAUDE.md). Scope: enough to write an **importer** for the original's saves. Our own save format is separate and versioned (project decision 2026-10-22), so nothing here has to be written back byte for byte.

Function names below are the ones given in the Ghidra project (renamed in this pass). Confidence is tagged per section: mostly `static` (Ghidra), with the parts checked against real save files marked `confirmed`.

## Location and files

All saves sit in a `userdata/` directory under the game's data directory: the working directory the game is started with. For the Steam build under Proton, that is `ProgramData/Steam/Insaniquarium/userdata/` in the prefix. The DRM wrapper picks this directory, so an importer should take a path and not guess it. The code creates the directory before every write.

| File | Contents | Load / save |
|---|---|---|
| `users.dat` | Profile list: name, last-used stamp, file number | `ProfileMgr::LoadUsers` `0x00514c00` / `SaveUsers` `0x00514d50` |
| `user<N>.dat` | One profile's progress (`N` = profile number, `profile+0x44`) | `ProfileMgr::LoadProfile` `0x005145a0` / `SaveProfile` `0x00514730` |
| `highscores.dat` | Global high-score tables (all profiles) | `HighScores::Load` `0x00514030` / `Save` `0x00514190` |
| `scr<N>.dat` | Shells earned in the screensaver, waiting to be credited to profile `N` | `ScrFile::Read` `0x005148c0` / `Add` `0x00515910` |
| `adv<N>.dat`, `tim<N>.dat`, `snd<N>.dat`, `sur<N>.dat`, `sim<N>.dat` | A level in progress (resume on return): Adventure (modes 0, 2), Time Trial (1), mode 3, Challenge (4), Virtual Tank (5) | path from `GetBoardSavePath` `0x00505880` |
| `screensaver.dat` | Written by the screensaver build | not covered here |

Deleting a profile (`Profile::DeleteFiles` `0x005059d0`) removes `user<N>.dat`, `scr<N>.dat` and the per-mode board saves.

File names and the table: `static`. The directory and the presence of `users.dat`, `user1.dat`, `highscores.dat`, `adv1.dat` and `sim1.dat`: `confirmed` (the Proton prefix, and the 34 `userdata` snapshots in `re/backup/`).

## Encoding

Every file is a flat little-endian byte stream, written with a single `fwrite` (mode `w+b`, `0x0047f310`). There's **no compression, no checksum and no encryption**. Readers and writers share a single `DataSync` routine per structure, so the read order and the write order are identical by construction.

Primitives (`DataSync`, `DataReader`, `DataWriter` from RTTI):

| Primitive | Bytes | Notes |
|---|---|---|
| `i32` | 4 | `DataSync::SyncInt` `0x00503010` |
| `bool` | 1 | `DataSync::SyncBool` `0x00503070`; any non-zero byte reads as true |
| `u16` | 2 | list counts |
| `string` | `u16` length + that many bytes | no terminator; bytes are the profile name as typed (single-byte charset) |

A short file makes the reader throw (`DataReaderException`). The loaders catch it and treat the file as absent. `static`.

The 232-byte size of every `user1.dat` (34 snapshots) matches the layout below: `confirmed`.

## `user<N>.dat`: the profile

`Profile::Sync` `0x00503730` serialises the profile. Offsets in the "Profile" column are the in-memory profile (the one the other specs cite as `profile+0x…`). Offsets in the "File" column are for the current format (version marker present). `static` overall; see the per-section tags.

### Field order

| File | Type | Profile | Meaning |
|---|---|---|---|
| `0x00` | i32 | – | **format marker**, always `0x80000000` on write |
| `0x04` | i32 | `+0x48` | shells (clamped to 0..9 999 999 on change, `0x00501200`) |
| `0x08` | i32 | `+0x1c` | current tank (1..5) |
| `0x0c` | i32 | `+0x20` | current level |
| `0x10` | bool | `+0x59` | game completed (beat 5-1) |
| `0x11` | bool | `+0x58` | has progress (Adventure started) |
| `0x12` | i32 | `+0x90` | Virtual Tank: Bubbulator bought |
| `0x16` | i32 | `+0x94` | Virtual Tank: Alien Attractor bought |
| `0x1a` | i32 | `+0x8c` | Virtual Tank: background in use (0-based; `+1` is passed to the background setter) |
| `0x1e` | i32 | `+0x4c` | levels started |
| `0x22` | i32 | `+0x50` | times the game was beaten |
| `0x26` | i32 | `+0x54` | counter used by alien kind `0x15` (see below) |
| `0x2a` | i32 | `+0xa0` | store-stock key, low dword (the high dword `+0xa4` isn't saved; it is 0 after a load) |
| `0x2e` | i32 | `+0x98` | store seed salt |
| `0x32` | i32 | `+0xb0` | bonus-screen purchases made |
| `0x36` | i32 | `+0xb4` | most pets you may take into a level (3 fresh) |
| `0x3a` | bool[24] | `+0x00` | pet owned, by pet id 0..23 |
| `0x52` | bool[6] | `+0x72` | Virtual Tank backgrounds owned (`[0]` = 1 fresh) |
| `0x58` | bool[8] | `+0xa8` | Virtual Tank store: slot `i` of the current stock bought |
| `0x60` | 4 × {bool, i32, i32} | `+0x78+t`, `+0x11c+4t`, `+0x10c+4t` | per tank `t` = 0..3: Challenge tank cleared; Challenge best (lowest); Time Trial best (highest) |
| `0x84` | i32 | `+0x7c` | 32-bit mask of unlocked story pages (see below) |
| `0x88` | i32 | `+0x80` | 33rd story page unlocked |
| `0x8c` | i32 | `+0x84` | cheat/option bit flags (see below) |
| `0x90` | i32[21] | `+0xb8` | best time per Adventure level, seconds, −1 = none |
| `0xe4` | i32 | `+0x88` | key that ties `scr<N>.dat` to this profile |

Total 232 bytes. Field order and types: `static`. Offsets `0x04`, `0x08`, `0x0c`, `0x11` and `0x3a`: `confirmed` (found by diffing saves, then by editing them; `tools/set_profile.py`). The last dword staying the same across saves of one profile: `confirmed`, which fits a key drawn only at reset and on a screensaver credit.

### Legacy format

`Profile::Sync` reads the first i32 and compares it against `0x7fffffff`. A value **below** it means the file has no marker (an older release). The reader steps back 4 bytes, so the file starts with shells, and reads it in legacy mode:

- the cleared flag in each of the 4 per-tank triples is an **i32** (non-zero = true), not a bool;
- `+0x7c`, `+0x80` and `+0x84` are **absent** (they keep their reset values);
- the trailing `+0x88` is **absent** (it keeps the random reset value).

A legacy file is therefore 224 bytes: no marker (−4), i32 cleared flags (+12), no `+0x7c/+0x80/+0x84` (−12), no `+0x88` (−4). The game always writes the current format. `static`. No legacy file has been seen.

### Load sequence

`ProfileMgr::LoadProfile` (`0x005145a0`), in order:

1. Read `userdata/user<N>.dat`. If it's missing or unreadable, the profile keeps whatever it held: the reset values for a freshly listed profile.
2. `Profile::Reset` (`0x00501530`), then `Profile::Sync` reads the file over it.
3. **Pets granted by progress** (`Profile::GrantPetsForProgress` `0x00501450`): `n = 5·tank − 6 + level`, minus 1 more when `tank > 4`; `n = 20` when the game is completed. Pets `0..n−1` are set owned. The owned flags from the file are kept (OR).
4. The owned count `+0x18` is recomputed from the 24 flags (it isn't saved).
5. Cheat flag bit 6 is cleared (`0x005014d0(6, 0)`).

So the saved owned bytes are not the whole truth. A profile at 3-2 owns pets 0..10 whatever the bytes say. `confirmed` (set to 3-2, the game owned the 11 pets Stinky..Seymour and showed the pet screen; 2026-10-26). The rest of the sequence is `static`.

An importer must apply step 3 itself, or it will lose pets.

### Reset values (new profile)

`Profile::Reset` `0x00501530` (also run by the profile constructor `0x00504e00`):

- tank 1, level 1; shells **200**; owned count 0; started/beaten/`+0x54` 0;
- max pets `+0xb4` = **3**; bonus purchases 0;
- cheat flags `+0x84` = 0, then bit 1 set (so `+0x84` = 2);
- `+0x8c`, `+0x90`, `+0x94` = 0;
- `+0x98` = `Rand()`, then `+0x88` = `Rand()`: two draws of the **global** stream (`framework/rng.md`);
- `+0x78..+0x80` = 0 (the cleared flags and the story mask), owned and chosen pets cleared, backgrounds `+0x72` all 0 except `[0]` = 1;
- store key `+0xa0/+0xa4` = 0, store bought `+0xa8..+0xaf` = 0;
- best times `+0xb8..+0x108` = −1, per-tank bests `+0x10c..+0x128` = −1;
- completed and has-progress = 0.

`static`.

### What the fields mean

These notes cover the fields that no other spec covers. `static` unless stated.

- **Chosen pets** `+0x5a..+0x71` (`screens/pet-screen.md`) and the owned count `+0x18` are **not saved**.
- **Name** and **profile number** live in `users.dat`, not here (`+0x24` string, `+0x44`).
- **Tank/level advance** (`0x00501370`): level += 1. 4-6 becomes 5-1. Reaching 5-2 sets completed and `+0x50 += 1`. A level above 6 (above 5 once completed) moves to the next tank, level 1. Has progress is set. `Profile` `0x005013d0` resets the position to 1-1 and clears `+0x54` and has progress. The main menu calls it when the profile sits past 5-1 (`0x005013f0`).
- **Best time per level** `+0xb8 + 4·idx`, `idx = 5·tank − 6 + level` for tanks 1–4 and 5-1 only (`0x00500dd0`, 21 slots). It keeps the lowest time, except 5-1 keeps the **highest** (`0x00501230`). See `screens/hatch-screen.md`.
- **Per-tank Time Trial / Challenge bests** (`0x005012a0` keeps the max at `+0x10c`; `0x005012d0` keeps the min at `+0x11c`, −1 = none). Both are written alongside the high-score lists below.
- **Challenge tank cleared** `+0x78 + (tank−1)` (written as `+0x77 + tank` in `0x00545960` when mode 4 ends a tank). `screens/bonus-screen.md`.
- **`+0x54`**: `Board::Update` increments it when a mode-5 board has no fish left in two object lists and an elapsed-time check passes. Alien kind `0x15` reads `clamp(+0x54 − 1, 0, 20)` to scale a value as `5000 − n·2500/20`. Its gameplay meaning is a `guess` (a Virtual Tank difficulty counter that rises each time the tank is emptied).
- **Story pages** `+0x7c` (bits 0..31) and `+0x80` (page 32): `Profile::UnlockStoryPage` `0x00552e50` takes a tier 1..4. Each tier has a fixed list of 8 page ids. It unlocks the first locked page in the list; ids 20..23 also need that bonus pet owned. Once all 32 bits are set, page 32 unlocks when bonus purchases exceed 5, and otherwise a page is picked with a **global-stream** `Rand() % (33 or 32)`. Reading this as the Virtual Tank's story/"fish facts" pages is a `guess`.
- **Cheat/option flags** `+0x84`, one bit each (`0x005404a0`, toggled by typed codes): 0 wavy, 1 original Prego sound, 2 void, 3 space, 4 zombie, 5 original Breeder sound, 6 Ultra Prego sound. Bit 1 is set on a new profile; bit 6 is cleared on every load.
- **Virtual Tank store** (`0x0052fea0`, `0x0052bd70`): the store stock is generated from `MTRand` seeded with `+0x98 + key`. The key is a 64-bit sum of an app time field, a global counter and an argument. When the key changes (`0x00501490`), it is stored in `+0xa0/+0xa4` and the 8 bought flags are cleared. Buying sets `+0xa8 + slot`, and by item type `+0x90` (Bubbulator), `+0x72 + bg` (background) or `+0x94` (Alien Attractor). See also `framework/rng.md` (store stream).

## `users.dat`: the profile list

`ProfileMgr::SyncUserList` `0x00513850`:

| Type | Meaning |
|---|---|
| i32 | version, must be **14** (`0x005e042c`); any other value: no entries are read and the list stays empty |
| u16 | entry count |
| per entry: string | profile name |
| per entry: i32 | last-used stamp (`+0x40`) |
| per entry: i32 | profile number `N` (`+0x44`), the `user<N>.dat` suffix |

After loading, the next profile number is `max(N) + 1` and the next stamp is `max(stamp) + 1`. Marking a profile as the current one (`0x00514bc0`, `0x00514eb0`) gives it the next stamp, so the highest stamp is the most recently used profile. Entries are written in the list's iteration order. Lookup is by name (`0x00505290`). Whether that container is sorted by name is a `guess`.

`static` (layout). Every backed-up `users.dat` (one profile) is 20 bytes, which fits 4 + 2 + (2 + a 4-character name) + 4 + 4. That's a plausibility check only, since the contents weren't read in this pass.

## `highscores.dat`

`HighScores::Sync` `0x00513f90`:

1. i32 version, must be **2**. On read, any other value resets the tables to the built-in defaults (`HighScores::SetDefaults` `0x00513170`) and stops. A missing file also gets the defaults.
2. For tank `t` = 1..4: the **Time Trial** list for `t`, then the **Challenge** list for `t`.
3. 21 **per-level** lists, by the same `idx` as the best times.

Each list is a u16 count followed by that many `{string name, i32 value}`.

Insertion (`0x005142f0`) puts the current profile's name into a list. Each list type has an order and a cap:

| List | Writer | Order | Cap |
|---|---|---|---|
| Time Trial, per tank | `Board::Update` when the trial timer runs out, via `0x00514470` | highest first | 5 |
| Challenge, per tank | `0x00545960` via `0x005144c0` | lowest first | 5 |
| Level, per level | `Board::Update` level end via `0x00514510` | lowest first; 5-1 highest first | 1; 5-1 keeps 3 |

The file is reloaded before each insert and saved after it. The defaults are a hardcoded table of placeholder names, with values 1000..600 for the Time Trial lists and 3300..3540 for the Challenge lists. An importer doesn't need them; it can treat a missing file as empty.

`static` (layout and writers). The file sizes in the backups (776–788 bytes) fit 29 lists of short names: `confirmed` as a plausibility check only.

## `scr<N>.dat`: screensaver shells

The screensaver build earns shells and banks them here for profile `N`. The layout is deliberately padded with noise:

| Type | Meaning |
|---|---|
| i32 | key; must equal the profile's `+0x88` |
| i32 × 50 | filler: CRT `rand() % 20000` |
| i32 | **shells banked** |
| i32 × 50 | filler |

- `ScrFile::Add(amount)` (`0x00515910`) reads the current banked value (0 if the key doesn't match or the file is missing), then rewrites the file with `value + amount`.
- `ScrFile::CreditShells` (`0x00514b00`) reads and **deletes** the file. If the key matches, it adds `min(value, 100000)` shells to the profile, draws a new `+0x88` key (global `Rand()`), and saves the profile.

An importer can credit a pending `scr<N>.dat` the same way (key check, cap 100 000), or ignore it. `static`. No `scr*.dat` was present in any snapshot.

## Board saves (`adv<N>.dat` etc.)

A level in progress, saved on quit and resumed on return. The writer (`0x00546990`) writes an i32 version **0x36** (54), then the full board via `Board` sync (`0x00546240`: tank, level, then object lists), then a time value. For Adventure, a board whose tank/level doesn't match the profile's is rejected on load. It also banks pending shells to `scr<N>.dat` (`board+0x400`).

This is a snapshot of the whole sim, not progress. The importer **does not need it**: dropping it restarts the level at the profile's tank/level, which is also what the original does when the file is deleted (`tools/set_profile.py`). A full layout is out of scope here. `static`.

## When the profile is saved

The game writes `user<N>.dat` at these points. The callers of `ProfileMgr::SaveProfile` give the list (`static`). Every point below is `confirmed`: on 2026-12-11 the original's `userdata/` mtimes were watched while each one was played (Steam build, profile 1):

- **Hatch screen** (`ShowHatchScreen`): `user1.dat` and `highscores.dat` are written when the hatch screen appears, after the level is recorded and the profile advanced. This is why the hatch screen says "Your game has been saved." `confirmed`. The hatch screen's Menu button writes nothing. `confirmed`.
- **Bonus screen** (`ShowBonusScreen`): `user1.dat` is written when the bonus round ends and the screen opens. The profile is already advanced past the tank by then. `confirmed`.
- **A bonus-screen purchase** (an extra pet slot or the shells spent): the first Buy click only opens "Confirm Purchase" and writes nothing. `user1.dat` is written on that dialog's BUY click. `confirmed`.
- **The bonus screen's Menu**: writes `user1.dat`. `confirmed`.
- **LEAVE** in Leave Game? (`0x00552230`): `user1.dat` and the board save `adv1.dat` are written within 2 ms of the click. `confirmed`.
- **Back to Main Menu with no level in progress** (nothing fed yet, so no Leave Game?): writes `user1.dat` and no `adv1.dat`. `confirmed`.
- **Quit from the main menu**: writes `user1.dat`. `confirmed`.
- **NEW USER** (creating a profile) writes only `users.dat`; no `user<N>.dat` until a later save point. Switching profile with WHO ARE YOU?'s OK writes nothing. `confirmed`. The new profile's `user<N>.dat` comes from its first save.
- **Rename** (WHO ARE YOU? → Rename → OK) writes `users.dat`; **Delete** (→ YES) deletes the player's files and writes `users.dat` (`screens/game-selector.md#profiles`). `static`.
- **Continue Game? → Continue** (resuming a left level) deletes `adv1.dat` and writes no profile. `confirmed`.

Our engine asks for a save at the same game points (`Game::take_save_request`, `insaniquarium-sim/src/game.rs`): the hatch screen, the bonus screen, a bonus buy, the bonus screen's Menu, LEAVE, and Back to Main Menu with no level in progress. The app writes the file, and also saves on Quit from the menu. The sim side is covered by the unit test `save_requested_at_hatch_bonus_and_leave` (`confirmed` by that test). Our bonus buy has no Confirm Purchase step, so it saves on the one Buy click. Our NEW USER writes `users.txt` and the new profile's file at once, and a switch saves the old profile and `users.txt` (`save_profiles_new_user_and_switch`). The original writes only `users.dat` on NEW USER and nothing on a switch. Both are differences in when, not what: no progress is lost either way.

## Our format

What OpenInsaniquarium writes (`insaniquarium-sim/src/save.rs`; the app's `saves.rs` does the files). This is our own design, not the original's, so it needs no confidence tag beyond the tests; it is described here so the importer and the format sit side by side. Tests: `save_profile_round_trips`, `save_users_round_trip_and_stamps`, `save_highscores_round_trip`, `save_dir_round_trip`, `save_profiles_new_user_and_switch`, `save_profiles_rename_and_delete`. `confirmed` by those tests.

- Directory: `<config dir>/openinsaniquarium/userdata/` (`$XDG_CONFIG_HOME` or `~/.config` on Linux, `%APPDATA%` on Windows): `users.txt`, `user<N>.txt`, `highscores.txt`. Each is written to a `.tmp` file and renamed over the old one, so a crash never leaves half a file.
- Text, UTF-8, one `key value…` per line after a header `openinsaniquarium-profile 1` (or `-users`, `-highscores`). Unknown keys are skipped and missing keys keep their reset value, so saves stay readable across versions; a newer version number is refused rather than misread.
- Every field the original's profile has is kept (store, story pages, cheat flags, best times), even the ones our engine doesn't use yet, so an imported profile loses nothing.
- **Import:** on a start with no `users.txt`, the app looks for the original's `userdata/` (the `--import <dir>` flag first, then `userdata/` in the game data folder), runs the importer checklist below, and writes our files. The original's files are never changed. If none are found, NEW USER opens. Tested by `save_import_from_original_userdata` (synthetic files) and `save_import_original_snapshots` (the real `re/backup/` snapshots; skipped without them).

## Importer checklist

What an importer must do to reproduce the original's state from `userdata/`:

1. Read `users.dat` (version 14): names, numbers, the most recent profile (highest stamp).
2. For each profile, read `user<N>.dat`. Detect the format by the marker, parse by structure, and apply the load fix-ups (pets from progress, owned count, clear cheat bit 6).
3. Optionally credit `scr<N>.dat` (key match, cap 100 000).
4. Read `highscores.dat` (version 2).
5. Ignore board saves.

Fields our engine doesn't model yet (store, story pages, cheat flags) should still be imported and kept, so that nothing is lost when those systems land.

`static`: the checklist follows from the sections above.

## Open questions

- Has a legacy-format `user*.dat` ever shipped (an earlier release, or the screensaver build)? None seen.
- The exact charset of names (Latin-1 is assumed, as for fonts).
- Board-save layout (`0x36`): spec it only if resume-from-original becomes a goal.
- Verify the static parts dynamically: edit a field in `user1.dat` (e.g. `+0xb4`, `+0x84`) and check it in CE after load.
