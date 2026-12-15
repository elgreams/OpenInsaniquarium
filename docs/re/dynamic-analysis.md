# Dynamic analysis setup (Linux / Proton)

How to attach Cheat Engine to the running original for confirmation and trace capture.

## Launch

1. Launch the game through Steam (`steam steam://rungameid/3320`). The game requires `steam.dll` and won't start standalone under plain Wine.
2. The DRM wrapper (`Insaniquarium.exe`) writes the inner game PE to
   `<compatdata>/3320/pfx/drive_c/ProgramData/PopCap Games/Insaniquarium/popcapgame1.exe`
   and runs it as a child process. That file is byte-identical to `tools/extract_inner_pe.py` output (plus the trailing signature). **Attach to `popcapgame1.exe`**, not the wrapper.
3. The inner PE loads at its preferred base `0x400000`, so Ghidra addresses match live addresses one-to-one.

### Running with SexyApp flags (`-record`, `-play`, …)

The DRM launcher passes only `-changedir` to the game, so flags given to Steam never arrive. Use `tools/run_inner_proton.sh <flags>`. It copies the extracted inner PE into the Proton prefix and runs it directly. The game still runs in Steam's Proton environment, but without the launcher.

- Windowed mode: set `ScreenMode` to `0` under `[Software\\PopCap\\Insaniquarium]` in `<compatdata>/3320/pfx/user.reg`. Back up `user.reg` first.
- `-record` writes `C:\ProgramData\Steam\Insaniquarium\popcap.dmo` on exit. `-play` reads `C:\ProgramData\PopCap Games\Insaniquarium\popcap.dmo`.
- Recording a session also updates save files (`C:\ProgramData\Steam\Insaniquarium\userdata\`). Back them up first: `re/backup/`.

## Cheat Engine

- Native Linux CE at `~/tools/cheatengine`, with the MCP bridge autorun (`autorun/zz_mcp_bridge.lua`) listening on the abstract unix socket `@CE_MCP_Bridge_v99`.
- `kernel.yama.ptrace_scope = 1`, so CE must run as root to attach:
  `cd ~/tools/cheatengine && sudo -E ./cheatengine-x86_64`
- Root-owned files written from CE Lua (e.g. `/tmp/*.txt`) are readable but owned by root.

## Key live anchors

| What | Where |
|---|---|
| App (`WinFishApp*`) | `[0x005eb680]` |
| `mFrameTime` | `app+0x454` (28) |
| Update counter | `app+0x484` (logic updates; `+0x47c` counts frames that slept) |
| App MTRand | `[app+0x7b0]`; state words `+0x000..+0x9bc`, `mti` `+0x9c0` |
| Global MTRand | `0x005eb928` |

## Known hazards

- **The game crashed (access violation at `0x004068c1`)** ~1–2 minutes after attaching during the first session. The faulting function (`0x00406880`) calls `VirtualQuery` + `GetModuleFileNameA` and then parses a module's PE header. That's PopCap's crash-reporter/anti-tamper module walk, and it probably tripped over memory CE allocated or injected. Mitigations to try:
  - Avoid `allocateMemory`/`autoAssemble`/`executeCode` in the target. Stick to reads, and to hardware breakpoints when needed.
  - Do bulk reads in a single Lua call rather than many small ones.
  - If it recurs with read-only use, find what triggers the walk (likely a periodic check) and note it here.
- **CE dialogs freeze the bridge.** When CE attaches to a Proton process it shows a modal "Proton target" dialog, and the trial build periodically shows a "Patreon or Trial" nag. Either one blocks CE's main thread, and every MCP call then times out (30 s). Dismiss them (for the nag, click the button whose number the dialog names) before relying on the bridge.
- **Focus loss pauses the game.** Anything that takes focus (CE's trial nag, CE's window) puts the board into "Game Paused". Captures record `board.paused` and the replay harness trims to the running segment. Scripted clickers should read the pause flag (published by `ce_capture.lua` via `CAPTURE_GPOS`) and click Resume at (312, 258).
- `ce_capture.lua` returns after the MCP call times out (30 s). That's expected for long captures: the Lua keeps running, and the output file fills to `CAPTURE_TICKS + 1` lines.
- **Catch-up bursts tear captures.** After a stall the game runs several logic updates back to back (up to the 200 ms cap, `framework/timing.md`), faster than the capture's 5 ms poll. Snapshots inside a burst can miss updates or straddle one (objects read before an update, board fields after). Detect it by the board clock `+0x28` advancing differently from the capture tick (`harness::replay::first_burst`) and don't compare across it. Captures key snapshots on `app+0x47c` (frames that slept) and, since 2026-10-26, also record the logic update count `app+0x484` as `u` (`framework/demo-recording.md#tick-basis`). (Earlier notes had the two swapped.) Replays re-key by the board clock, so either works within a level.
- Long-running Lua loops inside one MCP call can drop the bridge connection ("connection reset"). The Lua usually finishes anyway; write results to a file and read them back.

## Recording a pet zoo (any pets, any level)

How `zoo_a_01` and `zoo_b_01` were made (2026-10-26). RE tooling only.

1. Back up `userdata/` to `re/backup/`, then `tools/set_profile.py <user1.dat> --level T-L` and delete `adv1.dat`.
2. `tools/run_inner_proton.sh -record`, attach CE to the `game.exe -changedir…` process.
3. In CE, set the profile `[app+0x8b8]`:
   - owned flags `+0x00..+0x13` = 1, count `+0x18` = 20;
   - chosen `+0x5a + id` = 1 for the 3 pets (the rest 0).
4. Go to the level through Adventure. The help screen (1-2) starts it via StartLevel, which takes `+0x5a` as is. A level started earlier must be restarted (Menu → Restart Level); set the chosen bytes again just before.
5. Run `ce_capture.lua` (`CAPTURE_GPOS=/tmp/gpos`) and `tools/autoplay_tank11.py`. Captures cap at `CAPTURE_TICKS`; start a second one for long sessions and join them.
6. Quit through the menu, so the game writes `popcap.dmo`. Save it as `traces/demos/<name>.dmo` and the capture as `traces/original/<name>.trace.jsonl.zst`. Restore the save.

Replay with `replay_level(name, level, true)` in `tank1_1.rs`, which takes the inputs from the demo.

### Recording with `tools/record.sh` (tank 2+, use this first)

Scripted version of the routine below, as used for `tank2-4_stanley_01`. First full run of the script: `tank2-5_full_01` (2026-10-28), every click landed. Six tool calls, no screenshots unless something looks wrong:

1. `tools/record.sh launch 2-4`: backs up the saves once (`re/backup/userdata-record`), sets the level, launches with `-record`, clicks the title, owns all 24 pets; prints the game PID.
2. CE MCP `open_process <PID>`.
3. Bash: `MONEY=2000 CD=400 tools/record.sh go <PID> "22" --guppies 6 --feed-first --no-egg --max-seconds 90` (pet ids separated by spaces; autoplay flags after). It runs in the background: waits 4 s, Adventure, picks the pets, Continue (and Yes on "Select more pets?" if fewer than 3), autoplay, then the money/countdown push 6 s into the level.
4. **Immediately** CE `evaluate_lua`: `CAPTURE_OUT="/tmp/capture.jsonl"; CAPTURE_TICKS=6000; CAPTURE_GPOS="/tmp/gpos"; dofile("/home/three/fsf/aquarium/tools/ce_capture.lua")`. It times out after 30 s; that's expected. The capture starts on the main menu and runs through the pet screen (~500 ticks) into the level. 6000 ticks ≈ 60 s of game.
5. Wait with `sleep` until `/tmp/capture.jsonl` has `CAPTURE_TICKS + 1` lines (no CE calls meanwhile). Check that the event happened by scanning the capture with a short python script, not with screenshots.
6. `tools/record.sh quit`, then `tools/record.sh save <name>`; add the test (`replay_level_tank`) and run it.

Bombs on a chosen victim: with Shrapnel in the tank, autoplay `--bomb-gekko <PID> N` pushes Shrapnel's bomb counter (only when `interval − counter > 110`, so the replay adopts the jump) while a Gekko is in the tank, up to N times; ce_capture.lua's gpos file has a `K x y hunger` line per Gekko for it to aim with. Used for `tank3-2_shrapnel_gekko_01` (one push was enough).

Don't start the capture on the main menu *before* `go`: it spends its ticks on the menu (the 30 s MCP block is game time too). `tools/orig_mem.py <pid>` (sudo) prints the board's clock, countdown, money, pets and guppies at any time, even while a capture runs.

### The working routine (as used for `gash_snack_01`, `amp_zap_01`)

Keep each recording **short and focused on one ability**: one capture of ~2800 ticks (about 80 s), pushing a slow timer with CE rather than waiting for it.

1. Backup + `set_profile.py --level 1-2` + delete `adv1.dat`; launch with `-record`; `open_process` on the `game.exe -changedir…` pid.
2. One `evaluate_lua`: owned bytes `+0x00..+0x17` = 1, count `+0x18`.
3. Clicks always with a hold time: `tools/orig_click.sh 318 431 150` (title "Click here to play"), `sleep 4`, `tools/orig_click.sh 465 90 150` (Adventure), `sleep 4`, then a screenshot (`tools/orig_shot.sh /tmp/now.png`) to confirm the Instructions screen.
4. **One `evaluate_lua` that sets the chosen bytes and starts the capture** (`for i=0,23 … writeBytes(prof+0x5a+id,1); CAPTURE_OUT=…; CAPTURE_TICKS=2800; CAPTURE_GPOS="/tmp/gpos"; dofile(…ce_capture.lua)`). It times out after 30 s; that's expected. The chosen bytes must be set **on the Instructions screen**: entering Adventure clears them (NextLevel).
5. `sudo rm -f /tmp/gpos; sleep 1; tools/orig_click.sh 318 431 150` (Click Here To Continue starts the level), then autoplay in the background with `--max-seconds` a bit under the capture length.
6. Push timers with CE while it runs (see below), check progress with `grep ^P /tmp/gpos`.
7. Quit: kill autoplay; `orig_click.sh 573 17 150` (Menu), `sleep 1.5`, `314 300` (Back to Main Menu), `sleep 1.5`, `244 285` (Leave), screenshot. From the main menu `556 426` (Quit), `sleep 2`, `244 258` (Quit), `sleep 8`; the game process is gone and `popcap.dmo` has a new timestamp.
8. Save `popcap.dmo` → `traces/demos/<name>.dmo`, the capture → `traces/original/<name>.trace.jsonl.zst` (drop a torn last line first), restore the save, delete `adv1.dat`.

### Common hiccups

- **Guppies starve in the first seconds:** the capture was started *after* the start click. The `dofile` call blocks the MCP for 30 s, and nobody feeds the tank meanwhile (1-2's guppies start at hunger ~450–550 and starve in ~16 s). Always start the capture on the Instructions screen (step 4), then click start and launch autoplay **in the same Bash call** (step 5). Size `CAPTURE_TICKS` for the ~1000 help-screen ticks before the level (1-2's first wave comes ~1750 board ticks in: use ~4200 to include it).

- **CE "not responding" / every MCP call times out:** a capture is running. `ce_capture.lua` holds CE's Lua engine for its whole length, so CE can't answer until it finishes. Keep captures short (≤ 3000 ticks), and wait for the file to reach `CAPTURE_TICKS + 1` lines before the next CE call. To write memory meanwhile, write `/proc/<pid>/mem` as root (`sudo python3`, see `/tmp`-style helper: seek to the address, write a little-endian int): same effect as CE, no Lua needed.
- **A second `dofile(ce_capture.lua)` while one runs** queues behind it: the second capture starts only when the first ends. Don't overlap them.
- **No pets in the tank after starting:** the chosen bytes were written before entering Adventure (cleared) or on a previous level. Write them on the Instructions screen, just before the start click.
- **Game over** (all guppies died: Brinkley eats their food, potions turn them into noses, no feeding): GAME OVER dialog; click Continue at **(312, 258)** → main menu. Quit from there (step 7's second half). Feed the guppies (autoplay's default or `--hunger N`) unless the ability needs them hungry, and keep the recording short.
- **Leaving a level writes `adv1.dat`**: the next Adventure resumes mid-level with the old pets. Delete it before re-entering.
- **"Game Paused" swallows the quit clicks:** the board pauses whenever the game window loses focus (CE, a screenshot tool). If the Menu click does nothing, click Resume (312, 258) first, then Menu → Back to Main Menu → Leave.
- **No Instructions screen after 1-3**: only 1-1, 1-2 and 1-3 show it (the HelpScreen pointer `app+0x834`, the capture's `pres.screens` "help", is set right before the board in `tank1-2_demo_01` and `tank1-3_eat_01`; `tank1-4_full_01`/`_02` go from the selector straight to the board). From 1-4 on, Adventure starts the level at once (or opens the pet screen when more than 3 pets are owned). Start the capture on the **main menu**, then click Adventure and launch autoplay in the same Bash call.
- **Danger dialog** (1-2's first wave, ~1750 ticks in): autoplay clicks its button; if autoplay has stopped, click (315, 271).
- **CE broken pipe / connection reset** in `/tmp/ce.log`: the bridge dropped. Restart CE (`sudo pkill -9 -x cheatengine-x86`, not `-f`, which also matches your own shell), relaunch, `open_process` again.
- **Never poke the shop's revealed flags (board `+0x3a4`).** Writing them by hand leaves the flags and the shop widgets out of sync: the buttons show but the flags read 0, so a frame set taken afterwards can't match. On tank 4, a guppy reaching stage 2 reveals slots 2/3/4, and a carnivore purchase (autoplay `--carnivore --carnivore-min 1`) reveals 9/10/11, including the egg.
- **`record.sh go` always writes autoplay's state to `/tmp/gpos`.** To feed autoplay from the `/proc` publisher, run `sudo python3 tools/orig_mem.py PID capture=300000 out=/dev/null gpos=/tmp/gpos &` right after `go`. This leaves CE free for `frame_capture.lua` bursts. The publisher writes the tank-4 W/B/U lines.
- **Autoplay's clicks and mouse moves swallow hand clicks.** Kill autoplay (`pkill -f '[a]utoplay_tank11'`, as a command of its own) before clicking a hatch screen yourself.
- **Hatch-screen frames:** wait in CE for `app+0x814` ≠ 0 with pet 999, on a wall-time bound. Both tries in run 2 (2026-12-14) arrived after the rise: the third egg is bought while the CE call is blocked. To catch T 140–400, start the wait loop *before* autoplay can buy the last piece (hold its money below $99 999 and push it from CE).
- **A CE Lua loop must time out on wall time.** `os.clock()` is CPU time, so a loop that sleeps while it waits for a game state never reaches an `os.clock()` limit. The loop then holds CE's main thread and every MCP call times out. Use `os.time()`, or bound the number of iterations.
- **Frames captured on a state condition can show the previous tick.** A burst that pauses as soon as a field changes (e.g. the kind-7 transition `+0x1ac > 0`) can catch the game between an update and its draw. The screenshot then shows the tick before the state (`tank33_kind7_01` frames 7–8). For frame tests, use periodic bursts (`frame_capture.lua`), or check each conditional frame against the tick before it.
- **3-3 drops back to the main menu: it is GAME OVER, not a pause.** The `D` id in `CAPTURE_GPOS` and `pres.dialogs` is the dialog id in decimal: 17 = 0x11 = GAME OVER, while Game Paused is 18 = 0x12 (`App::ShowPaused` 0x0054eca0 pushes 0x12; `tank13_gameover_01` shows `pres.dialogs [17]` with GAME OVER on screen). In the visual-check runs (2026-12-10) every `D 17` came with the board paused and no `G` (guppy) line at all: the kind-7 wave (Ultravore) had eaten every guppy 20–40 s after the push (`tank33_kind7_01` frames 0–6: guppies 5 → 1 in 180 ticks). Autoplay then clicked the dialog's bottom button, Click to Continue, which leaves to the main menu (`framework/dialog.md#game-over-button`); with autoplay killed, the next `record.sh go` click at (312, 258) hit the same button. Autoplay now stops at dialog 0x11 and leaves it up (`record.sh quit` clicks it). To keep a kind-7 wave going, restock guppies (`--keep N` with enough `MONEY`) or push the Ultravore's hunger, and take the frame burst early in the wave.
- **CE already running:** `pgrep -x cheatengine-x86` misses it (the process name is truncated to 15 characters, `cheatengine-x86_64` → no match). Check with `pgrep -f cheatengine-x86_64` or the CE MCP `ping` before starting a second one.
- **No demo unless the game quits**: the game writes `popcap.dmo` only on exit, so a session that is killed (or never quit) leaves the previous recording's demo behind. Compare its mtime with the capture before `record.sh save`; if it is older, delete the saved `.dmo` and replay with inferred clicks (`replay_level_full(name, T, L, false, 0)`, as `tank5-1_win_01`).
- **The capture file is root-owned**: copy it before editing; its last line is often torn when the game quits.
- **"Game still running" after quit**: `pgrep -f 'game.exe -changedir'` run from a shell also matches that shell's own command line. Check that `popcap.dmo` was rewritten (its mtime) instead.
- **Bilaterus eats the whole tank → game over** (4-2: two attempts lost all fish before the kill): start with `MONEY=20000` and keep breeders as prey with `--breeders 4 --feed-first --no-egg`. Autoplay rebuys each one the worm eats. `tank4-2_bilaterus_03` used this. With Gumbo in, the lure bunches every guppy and Breeder at his lantern, and the worm ate the whole tank anyway (`tank4-2_gumbo_01`, game over ~450 ticks into the wave; the capture was still usable). To keep an Ultravore alive into a wave, push its hunger (`orig_mem.py PID ultra_hunger=1200`); the replay adopts a push either way.
- **`zstdcat` / `sudo wc` on traces are blocked by baton:** scan `/tmp/capture.jsonl` (plain `wc`, python) before `record.sh save`.
- **Autoplay's `--max-seconds` runs out mid-wave**: the tank is then left to itself (an armed potion stays armed, Gus eats the guppies). Size it for the whole plan (wave included) or restart autoplay at once.
- **Holding a wave off**: push the countdown up (`orig_mem.py PID cd=9000`); the replay adopts a pushed value above 3000 as well as a drop.
- **Forcing a wave kind** (pair waves): `record.sh` `KIND=N` or `orig_mem.py PID kind=N`; the replay adopts a pushed kind. On tank 4, hold the wave first (`CD=1500` or more) so autoplay can buy its breeders: in the first try of `tank4-4_pairs_01` (with KIND=11 and CD=400) the pair's first volley killed the only breeder, and the game was over at once. Push the next kind and a short countdown by hand after the pair dies.
- **5-1 (the boss):** there's no pet screen, so use `record.sh go <PID> - --boss` (all 18 pets join by themselves). After the $0 egg the game shows the Presto hatch screen, then the ending credits. Run `record.sh quit` with `HATCH=1` there (Continue (320, 457), then Back To Main Menu (546, 459)); otherwise `popcap.dmo` is not rewritten. Check the demo's mtime before `save`. CE may not be running at the start of a session: start it (RE-environment notes), then `ping`.
- **Walter vs an Ultravore** (`tank4-2_walter_01`): autoplay `--ultravore 1 --carnivore --walter N --walter-ultra --walter-move <PID>`. Before each click it runs `orig_mem.py PID walter_ultra ultra_hunger=1200 quiet`, which moves Walter onto the Ultravore and keeps it fed. The pushes come about 80 ticks apart, so a push can be a rise of less than 100. For this recording only, the replay also adopts any rise to 1190+ as the write (`RecorderPushes::ultravore_hunger_1200`, set in `tank1_1.rs` for `tank4-2_walter_01`). Every other replay keeps the >100-gap rule, so a sim eat there still shows as a divergence. With the flag off, this replay diverges at tick 48866 (`ultravores[0].hunger` 1199 vs 1117). Without the teleport Walter never comes near it (`tank4-2_shrapnel_01`).
- **A capture can't be stopped under baton:** `sudo kill`/`pkill` and `sudo rm` are blocked, so a capture whose game was quit (or a failed try) holds CE until it gives up after `CAPTURE_TICKS · 40` polls of 5 ms (7000 ticks → about 23 min; `open_process` times out meanwhile). Keep `CAPTURE_TICKS` small, and don't quit the game before the capture has its `CAPTURE_TICKS + 1` lines. A game over mid-capture is fine: the capture keeps polling the main menu.
- **Ghidra's HTTP server down:** CE's Lua `disassemble(addr)` / `getInstructionSize(addr)` (in `evaluate_lua`, game attached) read the code instead; `readDouble(addr)` reads constants.
- **Ending frames (focus!)**: the ending's counter freezes while the game window is inactive, so use no CE call at all from the hatch screen on. Under baton only `sudo python3 tools/orig_mem.py` may run as root, so the counter logger is `orig_mem.py PID ending_log=OUT,SECS` (start it before the hatch Continue), the shots are `python3 tools/ending_frames.py shots DIR SECS` (DIR must exist), and `ending_frames.py match DIR LOG` pairs each shot with the counter and fade. `orig_mem.py PID ending_counter=N` rewinds the scroll to shoot a part again (the fade isn't reset: use the logged fade). `unown=21,22` before Adventure drops bonus pets for the "?" eggs. Another window can still slide over a shot (4 of 222 in `ending_02` had a band at y 100–190); check by diff, not by eye (`ending_02`, 2026-12-15).
- **5-1 summon kinds, losses, boss HP:** the boss's wave roll can't be pushed through `kind=` (the boss overwrites `+0x2bc` with its own roll). Patch the roll with `orig_mem.py PID summon=K` instead; the replay takes the summoned kind from the capture. `losses=N` sets `profile+0x54` before the fight (21 gives the 2500-HP boss), and `boss_hp=N` pushes the boss's health. To lose on purpose, run autoplay with `--boss-damage 1100` (clicks the boss until it has taken that much, then stops) so the loss counts; `--egg-delay S` waits before buying the egg, to watch what outlives the boss (`tank5-1_*`).
- **5-1 with the `/proc` publisher (`orig_mem.py PID capture=N`, no CE capture)**: before 2026-12-14 it wrote no boss or mini lines, so autoplay never saw the boss and the pets died. It now writes `X` (boss x, y, hp, cooldown) and `N` (each mini's x, y, cooldown) like `ce_capture.lua`. A publisher left over from an earlier session can't be killed under baton, and it keeps rewriting `/tmp/gpos`. Start the new one with `gpos=/tmp/gpos2` and point autoplay at that file (`tank51_boss_01`).
- **baton blocks** `bash -c`, `chmod`, `setsid nohup`, `sudo rm`, `zstdcat`, `sed -i`, `timeout … python3`, and `sudo python3 orig_mem.py PID` with no arguments: run helper scripts' steps by hand.
- **Larva clicks** (`tank3-1_larva_01`): autoplay `--larva --grubber 2` on 3-1. `ce_capture.lua` publishes each Larva as `L x y clickable caught` in the gpos file and `larvae_caught` (`board+0x4a8`) in the board line. Autoplay cycles through a plan per new Larva: an early click while it is still below y 320 (no effect), a single click, a double click (`xdotool click --repeat 2 --delay 90`), a skipped one (it escapes). A Larva first seen above y 328 is skipped, so the rule can skip one that was due for a click.
- **A frame burst during a 1-4 wave** (`tank14_gumbo_01`): a kind-3 alien with its hp raised (`orig_mem.py PID alien_hp=100000`) ate all seven guppies about 25 ticks into a 3-tick-spaced burst, despite `--keep 4`. Push the hp as soon as the `A` line shows up in the gpos file, and start the burst at once. A first try with `--no-shoot` lost the tank before the burst began, and in another the alien was shot dead before it (glow frozen in every frame). Check each frame's phase (`raw.pet_fish` hex, `+0x258` double) before keeping a set.
- **Bonus rounds (x-6)**: `record.sh launch 1-6`, then `go PID - --guppies 0 --no-egg --max-seconds 45` (no pet screen at level 6; autoplay's coin branch clicks the lowest shell) and `CAPTURE_TICKS=1800`, which covers the main menu, the 15 s round and the bonus screen. `ce_capture.lua` records `board.bonus` while `+0x2a5` is set. Autoplay ends on the bonus screen: click its Menu (565, 18) before `record.sh quit`'s main-menu clicks (`tank1-6_bonus_01`, 2026-12-15).
- **Don't quit the game while a capture runs:** CE's Lua loop keeps polling for the missing ticks (about 30 min at 12000 ticks), and CE's MCP stays unusable until it ends. Let the capture finish, or size `CAPTURE_TICKS` to the plan.

**Long sessions in several capture chunks:** each `ce_capture.lua` run writes its own header with the full RNG state at its start. When joining chunks into one trace, keep each later chunk's header as a snapshot line carrying `"rng"` (or store the chunks as separate traces). Without it, a chunk after a hole can't be replayed, because the RNG can't be walked across ticks nobody captured. `zoo_e_01` lost its later chunks' headers, so only its first chunk (ticks 2538–11155) is replayable.
