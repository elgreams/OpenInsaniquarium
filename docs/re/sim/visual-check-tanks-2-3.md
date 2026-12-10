# Visual check: tanks 2 and 3 drawing against the original

Status: per object below. The method is the frame diff (`framework/frame-capture.md`): paired
state + screenshot frames from the original (`tools/frame_capture.lua`, sets in
`traces/frames/<name>/`, gitignored), our CPU render of the same captured state, a
per-pixel compare (`crates/insaniquarium-app/tests/frames.rs`). A row is `confirmed` when a frame set with the
object in it matches (all compared 32×32 regions under 5 % mismatch). It's `static` when no captured
frame showed the object yet.

## How the sets were made

`confirmed` (tooling). `tools/record.sh launch T-L`, then `record.sh go PID "pets" <autoplay flags>`
with a `/proc` publisher for autoplay (`sudo python3 tools/orig_mem.py PID capture=N out=/dev/null`
writes `/tmp/gpos` without CE, so CE stays free for frame bursts). Then `orig_mem.py` pushes
(`money=`, `cd=`, `kind=`, `alien_hp=`) and a CE `frame_capture.lua` burst.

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
| Starcatcher swimming, its dead kind 8 | – | `static` (not on screen in any frame) |
| Stars (coin kind 3), star guppies | – | `static` |
| Gus (alien kind 4) | – | `static` |
| Destructor missiles (kind 0), crosshair | – | `static` |

## Tank 3

| Object | Set | Result |
|---|---|---|
| Guppycruncher, its shadow and dead kind 9 | – | `static` |
| Larva (`IMAGE_BEETLE` 5×2 at counter cel) | – | `static` |
| Beetlemuncher (`IMAGE_GEKKO`, rows 0/1) | – | `static` |
| Alien kind 6, kind-1 missiles with glow | – | `static` |
| Alien kind 7 rows 0–4 | – | `static` |
| Coins kind 6/13 (chest), 7/14 (beetle king) | – | `static` |
| Tank-3 shadow colour (15, 73, 58) | – | `static` (read from `0x00537d30`) |

## Fixes the diff found

`confirmed` by the sets named.

1. **Star potion shop icon missing.** The slot-5 button drew an empty bubble. The original draws
   `IMAGE_FOOD` col 0 row 3 at (10, 1), as `shop-bar.md#button-art` says (`tank24_star_01`).
2. **Shadow colour was tank 1's on every tank.** `0x00537d30` picks it by the backdrop index
   `+0x3e8` − 1: (66, 48, 41), (154, 77, 111), (47, 39, 124), (15, 73, 58), (110, 83, 72),
   (50, 0, 59) for backdrops 1–6 (pushed as b, g, r; read with CE on the running game). Tanks map
   to backdrops 1, 2, 4, 5, 6 (`board.rs`, Niko). On the Destructor frames the shadow under it
   was wrong in 4 regions (62 % at worst); with the tank-2 colour they match. Backdrop 3, colour
   (47, 39, 124), belongs to no Adventure tank.

## Masks

`confirmed`. In `tank24_star_01` two regions are masked: Niko's pearl bubbles and a bubble pair
over a guppy (frame 4). Both come from the global-stream bubbles, which we don't model. The egg
button in the same set shows the hover art: autoplay's last click left the pointer there, so the
test renders with the cursor at (465, 33).
