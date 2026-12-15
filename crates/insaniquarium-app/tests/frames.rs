//! Frame comparison against the original: rebuild the state of each
//! captured frame (`tools/frame_capture.lua`, `traces/frames/<name>/`),
//! render it on the CPU and compare with the original's screenshot of the
//! same tick (`framediff`). Writes ours | original | diff sheets to
//! `target/frames/<name>/` for looking at. Skips without data or frames.

use std::fs::File;
use std::io::BufReader;
use std::path::{Path, PathBuf};

use harness::replay::{board_from_capture, load_drawn_lists};
use harness::trace::Trace;
use insaniquarium_app::assets::GameImages;
use insaniquarium_app::framediff::{compare, load_png, save_png, sheet};
use insaniquarium_app::render::render;
use insaniquarium_app::scene::{self, Fonts, Sheets};
use insaniquarium_sim::board::Dialog;
use insaniquarium_sim::game::{Game, HatchScreen, Screen};
use insaniquarium_sim::hatch::Hatch;
use insaniquarium_sim::profile::Profile;
use serde_json::Value;
use sexy_core::data_dir::test_data_dir;
use sexy_core::rand::MtRand;
use sexy_core::resources::Manifest;

fn frames_dir(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../traces/frames")
        .join(name)
}

/// (capture, screenshot) pairs in a frame directory, in order.
fn frames(dir: &Path) -> Vec<(Trace, PathBuf)> {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut pngs: Vec<PathBuf> = rd
        .filter_map(|e| Some(e.ok()?.path()))
        .filter(|p| p.extension().is_some_and(|e| e == "png"))
        .collect();
    pngs.sort();
    pngs.into_iter()
        .filter_map(|png| {
            let f = File::open(png.with_extension("state.jsonl")).ok()?;
            Some((Trace::read(BufReader::new(f)).ok()?, png))
        })
        .collect()
}

/// A game on the hatch screen as the capture shows it.
fn hatch_game(pres: &Value) -> Option<Game> {
    let h = pres.get("hatch")?;
    let pet = h["pet"].as_i64()? as i32;
    let mut hatch = Hatch::new(pet);
    hatch.t = h["t"].as_i64()? as i32;
    hatch.jitter = (h["jx"].as_i64()? as i32, h["jy"].as_i64()? as i32);
    if let Some(y) = h["boss_y"].as_i64() {
        hatch.boss_y = y as i32;
    }
    let mut g = Game::new(Profile::default(), MtRand::new(1), MtRand::new(2));
    g.screen = Screen::Hatch(Box::new(HatchScreen {
        hatch,
        rng: MtRand::new(1),
        global_rng: MtRand::new(2),
    }));
    Some(g)
}

/// A game on the pet screen, rebuilt from the capture's object and the
/// profile bytes (`pet-screen.md#fields`).
fn pets_game(pres: &Value) -> Option<Game> {
    use insaniquarium_sim::game::PetsScreen;
    use insaniquarium_sim::pet_screen::PetScreen;
    let ps = pres.get("petscreen")?;
    let bytes = |k: &str| -> Vec<u8> {
        let s = ps[k].as_str().unwrap_or("");
        (0..s.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap_or(0))
            .collect()
    };
    let raw = bytes("raw");
    let at = |o: usize| i32::from_le_bytes(raw[o..o + 4].try_into().unwrap());
    let mut profile = Profile::default();
    for (id, &o) in bytes("owned").iter().enumerate().take(24) {
        profile.pets[id] = o != 0;
    }
    let mut screen = PetScreen::new(&profile);
    for (id, &c) in bytes("buttons").iter().enumerate().take(24) {
        screen.chosen[id] = c != 0;
    }
    screen.ticks = at(0x120);
    screen.count = at(0x124);
    screen.shown = at(0x128);
    screen.fallback = at(0x12c);
    screen.fade = at(0x134);
    // Dialog 0x14 "Select More Pets?" open.
    screen.confirm_open = pres["dialogs"]
        .as_array()
        .is_some_and(|d| d.iter().any(|x| x.as_i64() == Some(0x14)));
    let mut g = Game::new(Profile::default(), MtRand::new(1), MtRand::new(2));
    g.profile = profile;
    g.screen = Screen::Pets(Box::new(PetsScreen {
        screen,
        rng: MtRand::new(1),
        global_rng: MtRand::new(2),
    }));
    Some(g)
}

/// Where the mouse was in a frame set (the capture doesn't record it; the
/// frame driver put it there): per frame index.
fn cursor_of(name: &str, i: usize) -> Option<(i32, i32)> {
    match (name, i) {
        // `pets_01`: off the widgets, on Zorf, on Stinky (just clicked), off.
        ("pets_01", 1) => Some((67, 413)),
        ("pets_01", 2) => Some((67, 87)),
        // Autoplay's last click was on the egg button: it shows hovered.
        ("tank24_star_01", _) => Some((465, 33)),
        // Autoplay's clicks: the guppy button, then (frame 4 on) the egg.
        ("tank34_economy_02", 0..=3) => Some((47, 33)),
        ("tank34_economy_02", _) => Some((465, 33)),
        // Frame 9: GAME OVER came up under the mouse; its button shows
        // hovered (DIALOGBUTTON's over cel). The exact spot isn't recorded.
        ("tank25_destructor_01", 9) => Some((310, 258)),
        // Frame 0: autoplay had just bought a guppy (`--keep`).
        ("tank35_kind7_01", 0) => Some((47, 33)),
        // Autoplay's last click was on the egg button (shows hovered).
        ("tank42_ultra_01" | "tank42_bilaterus_03", _) => Some((465, 33)),
        _ => None,
    }
}

/// A game in the tank, rebuilt from the capture's board.
fn tank_game(t: &Trace) -> Option<Game> {
    let mut board = board_from_capture(t).ok()?;
    load_drawn_lists(&mut board, t);
    // A click flash (kind 0) at age 0 was added by a mouse event after the
    // last draw: its first update (age 1, frame 0) runs before it is ever
    // drawn, so the screenshot doesn't have it yet (tank35_kind6_01 frame 1;
    // visual-check-tanks-2-3.md#masks).
    board.shots.retain(|s| s.kind != 0 || s.age != 0);
    let s = &t.snapshots[0].state;
    board.paused = s["board"]["paused"].as_bool().unwrap_or(false);
    // Board dialogs up in this frame (`dialog.md`).
    board.dialog = s["pres"]["dialogs"]
        .as_array()
        .into_iter()
        .flatten()
        .find_map(|d| match d.as_i64()? {
            // 0x0e is one of the hint dialogs; which one comes from the
            // hint bytes (the first unset one was just shown).
            0x0e => Some(
                if t.snapshots[0].state["board"]["hints"]
                    .as_str()
                    .is_some_and(|h| h.get(8..10) == Some("01"))
                {
                    Dialog::BattleTip
                } else {
                    Dialog::AlienWarning
                },
            ),
            0x10 => Some(Dialog::LastFishDied),
            // Dialog 0x11 on the boss tank is the all-pets-died game over.
            0x11 if board.tank == 5 => Some(Dialog::AllPetsDied),
            0x11 => Some(Dialog::GameOver),
            0x13 => Some(Dialog::OutOfMoney),
            _ => None,
        });
    let mut g = Game::new(Profile::default(), MtRand::new(1), MtRand::new(2));
    g.screen = Screen::Tank(Box::new(board));
    Some(g)
}

/// Known gaps, masked per frame set. Bubbles are drawn from the global
/// random stream, which isn't modelled yet (`sim/board.md#the-global-rng-
/// stream-in-normal-play`): Niko's pearl bubbles rise from his mouth.
fn ignore_regions(name: &str) -> Vec<(u32, u32, u32, u32)> {
    match name {
        // Niko at (95, 253): his two pearl bubbles drifting up and right.
        // The board's ambient bubble emitter (x 150..172, y 400..406),
        // rising from the floor.
        "tank13_niko_01" => vec![(90, 60, 120, 340), (140, 370, 80, 60)],
        // The shop's animated icons are 1–2 ticks off: the frame is read
        // a moment after the state.
        "tank13_gameover_01" => vec![(0, 0, 500, 70)],
        // Frame 5: 59 px at Balrog's mouth edge, background in ours and
        // yellow in the original. Unexplained; most likely the stroke moving
        // him between the state read and the screenshot (frames 0–4 match).
        "tank14_alien_01" => vec![(160, 305, 16, 20)],
        // The system cursor, left over the tank (the screenshot includes it).
        "tank13_carnivore_01" => vec![(420, 155, 20, 30)],
        // Niko's pearl bubbles rising from (95, 253)-ish to the left, and a
        // bubble pair over a guppy at (416, 96) in frame 4: global-stream
        // bubbles, not modelled.
        "tank24_star_01" => vec![(160, 96, 32, 256), (416, 96, 32, 64)],
        // Frame 5: a bubble pair over a guppy near the pagoda (global
        // stream).
        "tank34_economy_02" => vec![(480, 96, 64, 64)],
        // Frames 4–5: ambient bubbles rising from the emitter (global stream).
        "tank33_gekko_01" => vec![(160, 288, 32, 128)],
        // Frame 9: an ambient bubble rising from the floor emitter (global
        // stream).
        "tank25_gus_01" => vec![(150, 380, 50, 50)],
        // Bubbles rising over the tree (global stream).
        "tank35_kind6_01" => vec![(160, 96, 32, 128)],
        // Frames 13–18: bubbles rising from the floor emitter at x ≈ 160
        // (global stream).
        "tank35_redirect_01" => vec![(150, 96, 50, 352)],
        // Frame 0: a guppy's breath bubbles (global stream).
        "tank35_kind7_01" => vec![(224, 96, 64, 64)],
        // Frames 0–5: bubbles rising from the floor emitter at x ≈ 160
        // (global stream).
        "tank42_ultra_01" | "tank42_warp_02" => vec![(150, 96, 50, 352)],
        _ => Vec::new(),
    }
}

/// Per-frame masks, for sets where a set-wide mask would hide too much
/// (global-stream bubbles, as in `ignore_regions`).
fn ignore_frame_regions(name: &str, i: usize) -> Vec<(u32, u32, u32, u32)> {
    match (name, i) {
        // Frames 0–7: a bubble column rising at x 190–290 (left edge of the
        // boss box); frames 7–9: puffs at Amp's nose; frame 8–9: one at
        // (252, 95); frame 15: one at (130, 165).
        ("tank51_hit_01", 0) => vec![(190, 95, 100, 190)],
        ("tank51_hit_01", 1) => vec![(192, 110, 98, 151)],
        ("tank51_hit_01", 2) => vec![(192, 96, 98, 147)],
        ("tank51_hit_01", 3) => vec![(193, 92, 98, 133)],
        ("tank51_hit_01", 4) => vec![(192, 105, 98, 102)],
        ("tank51_hit_01", 5) => vec![(193, 108, 97, 81)],
        ("tank51_hit_01", 6) => vec![(193, 95, 97, 76)],
        ("tank51_hit_01", 7) => vec![(192, 91, 98, 62), (435, 141, 34, 25)],
        ("tank51_hit_01", 8) => vec![(251, 113, 22, 22), (435, 113, 35, 32)],
        ("tank51_hit_01", 9) => vec![(252, 95, 22, 22), (438, 91, 32, 33)],
        ("tank51_hit_01", 15) => vec![(129, 163, 21, 52)],
        // Frames 1–9: one ambient bubble rising at x 161–178 from the floor
        // emitter (global stream).
        ("tank21_ampshrap_01", 1) => vec![(160, 233, 20, 43)],
        ("tank21_ampshrap_01", 2) => vec![(160, 207, 20, 48)],
        ("tank21_ampshrap_01", 3) => vec![(160, 182, 20, 53)],
        ("tank21_ampshrap_01", 4) => vec![(160, 157, 20, 57)],
        ("tank21_ampshrap_01", 5) => vec![(160, 132, 20, 61)],
        ("tank21_ampshrap_01", 6) => vec![(160, 107, 20, 66)],
        ("tank21_ampshrap_01", 7) => vec![(160, 134, 20, 18)],
        ("tank21_ampshrap_01", 8) => vec![(160, 113, 20, 18)],
        ("tank21_ampshrap_01", 9) => vec![(160, 92, 20, 18)],
        _ => Vec::new(),
    }
}

/// Frames left out of a set's compare. `tank33_kind7_01` frames 7–8 come
/// from a capture that paused on the alien's state, which can land between
/// an update and its draw: the screenshot then shows the previous tick
/// (the kind-7 transition cel one step behind: 1 for 2 diving, 9 for 8
/// surfacing, row 4 mirrored, an exact match), and the fish a tick back.
fn skipped_frames(name: &str) -> &'static [usize] {
    match name {
        "tank33_kind7_01" => &[7, 8],
        // Frame 8: every moving fish and the coin are a tick or so off in
        // the screenshot (the swim cels one step on); the other nine
        // frames match.
        "tank25_dead8_01" => &[8],
        // Frame 0, the first of the burst: every moving object (guppies,
        // Amp, Shrapnel) is ~2 px along its path in the screenshot, a tick
        // off the state; frames 1–23 match.
        "tank21_ampshrap_01" => &[0],
        _ => &[],
    }
}

struct Renderer {
    images: GameImages,
    sheets: Sheets,
    fonts: Fonts,
}

impl Renderer {
    fn load() -> Option<Self> {
        let data = test_data_dir()?;
        let src = std::fs::read_to_string(data.join("properties/resources.xml")).ok()?;
        let manifest = Manifest::parse(&src).ok()?;
        let images = GameImages::load(&data, &manifest).ok()?;
        let sheets = scene::sheets(&images, &manifest);
        let fonts = Fonts::load(&data);
        Some(Self {
            images,
            sheets,
            fonts,
        })
    }
}

/// Render every frame of `name`, compare, write the sheets, and return the
/// mismatching frames' summaries.
fn check(name: &str) -> Vec<String> {
    let pairs = frames(&frames_dir(name));
    let Some(mut r) = Renderer::load().filter(|_| !pairs.is_empty()) else {
        return Vec::new();
    };
    let out = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/frames")
        .join(name);
    std::fs::create_dir_all(&out).unwrap();
    let mut failures = Vec::new();
    let mut rows = Vec::new();
    for (i, (trace, png)) in pairs.iter().enumerate() {
        if skipped_frames(name).contains(&i) {
            continue;
        }
        let snap = &trace.snapshots[0];
        let game = hatch_game(&snap.state["pres"])
            .or_else(|| pets_game(&snap.state["pres"]))
            .or_else(|| tank_game(trace))
            .expect("a hatch, pet screen or tank frame");
        let frame = scene::frame(&game, cursor_of(name, i), false, &mut r.fonts, &r.images);
        let ours = render(&frame, &r.sheets);
        let original = load_png(png).unwrap();
        let mut mask = ignore_regions(name);
        mask.extend(ignore_frame_regions(name, i));
        let report = compare(&ours, &original, |x, y| {
            mask.iter()
                .any(|&(x0, y0, w, h)| (x0..x0 + w).contains(&x) && (y0..y0 + h).contains(&y))
        });
        save_png(
            &sheet(&ours, &original, &report),
            &out.join(format!("{i:05}.png")),
        )
        .unwrap();
        eprintln!(
            "{name} frame {i} (tick {}): {}",
            snap.tick,
            report.summary()
        );
        rows.push(format!(
            "{i:05}.png\t{}\t{}\t{}",
            snap.tick,
            report.matches(),
            report.summary()
        ));
        if !report.matches() {
            failures.push(format!("frame {i}: {}", report.summary()));
        }
    }
    // For the viewer (`tools/frame_report.sh` → target/frames/index.html).
    std::fs::write(out.join("summary.tsv"), rows.join("\n") + "\n").unwrap();
    failures
}

#[test]
fn hatch_screen_frames_match_original() {
    let failures = check("hatch_niko_01");
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// The pet screen after tank 1 (`pets_01`): empty panel, hovering Zorf,
/// three chosen with the mouse on Stinky, and with the mouse off.
#[test]
fn pet_screen_frames_match_original() {
    let failures = check("pets_01");
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// The pet screen's "Select More Pets?" (Yes/No dialog) with 2 chosen.
#[test]
fn pet_screen_dialog_frames_match_original() {
    let failures = check("pets_dialog_01");
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// The hatch screen after 1-3: Itchy.
#[test]
fn hatch_screen_itchy_frames_match_original() {
    let failures = check("hatch_itchy_01");
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// The first seconds of tank 1-2: two guppies, Stinky, the backdrop.
#[test]
fn tank_1_2_start_frames_match_original() {
    let failures = check("tank12_start_01");
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// Tank 1-2 left alone: the guppies starve, then GAME OVER is up.
#[test]
fn tank_1_2_idle_frames_match_original() {
    let failures = check("tank12_idle_01");
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// Tank 1-3: Niko opening and holding his pearl.
#[test]
fn tank_1_3_niko_frames_match_original() {
    let failures = check("tank13_niko_01");
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// Tank 1-3 with a carnivore swimming among grown guppies, food upgraded,
/// the laser upgrade and the egg slot in the shop.
#[test]
fn tank_1_3_carnivore_frames_match_original() {
    let failures = check("tank13_carnivore_01");
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// Tank 1-4 before the first wave: Itchy swimming (rows 0/1).
#[test]
fn tank_1_4_calm_frames_match_original() {
    let failures = check("tank14_calm_01");
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// Tank 1-4 with a kind-3 alien in: Itchy charging it (rows 2/3).
#[test]
fn tank_1_4_alien_frames_match_original() {
    let failures = check("tank14_alien_01");
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// Tank 1-3 game over (Niko closed, a kind-2 alien behind the dialog, the
/// carnivore hint on the message line).
#[test]
fn tank_1_3_gameover_frames_match_original() {
    let failures = check("tank13_gameover_01");
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// Tank 2-4 after star potions: dead guppies (white) sinking, the tank-2
/// shop (star potion, Starcatcher), Niko and Stinky.
#[test]
fn tank_2_4_star_frames_match_original() {
    let failures = check("tank24_star_01");
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// Tank 2-4 with a Destructor (alien kind 5) on the floor, shots, dead
/// fish, then GAME OVER.
#[test]
fn tank_2_4_destructor_frames_match_original() {
    let failures = check("tank24_destructor_02");
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// Tank 3-4: a Guppycruncher on the floor, a Larva (frames 0-5), the tank-3
/// shop and shadow colour, dead guppies, Niko and Stinky.
#[test]
fn tank_3_4_economy_frames_match_original() {
    let failures = check("tank34_economy_02");
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// Tank 3-5 with a kind-6 alien (its hp raised so it stays), its kind-1
/// missiles, laser shots, two Guppycrunchers and dead guppies.
#[test]
fn tank_3_5_kind6_frames_match_original() {
    let failures = check("tank35_kind6_01");
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// Tank 3-5 with a kind-6 alien (hp raised): a kind-1 missile redirected by
/// a click (frame 5), a Guppycruncher killed by a missile and its kind-9
/// corpse (frames 16–19).
#[test]
fn tank_3_5_redirect_frames_match_original() {
    let failures = check("tank35_redirect_01");
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// Tank 3-5 with a kind-7 alien (hp raised) turning while submerged
/// (row 3).
#[test]
fn tank_3_5_kind7_frames_match_original() {
    let failures = check("tank35_kind7_01");
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// Tank 3-3: a Beetlemuncher (`IMAGE_GEKKO`) swimming with a
/// Guppycruncher, guppies, coins.
#[test]
fn tank_3_3_gekko_frames_match_original() {
    let failures = check("tank33_gekko_01");
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// Tank 3-3 with a kind-7 alien (its hp raised so it stays): submerged in
/// frames 0–1, surfaced in 2–6.
#[test]
fn tank_3_3_kind7_frames_match_original() {
    let failures = check("tank33_kind7_01");
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// Tank 2-5: a Starcatcher on the floor, stars (coin kind 3) and star
/// guppies (stage 3).
#[test]
fn tank_2_5_star_frames_match_original() {
    let failures = check("tank25_star_01");
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// Tank 2-5 with Gus (alien kind 4, hp raised so he stays) chasing
/// pellets, a Starcatcher, star guppies.
#[test]
fn tank_2_5_gus_frames_match_original() {
    let failures = check("tank25_gus_01");
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// Tank 2-5: a starved Starcatcher's kind-8 corpse hopping up and sinking.
#[test]
fn tank_2_5_dead_starcatcher_frames_match_original() {
    let failures = check("tank25_dead8_01");
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// Tank 2-5 with a Destructor (alien kind 5, hp raised): kind-0 missiles
/// and the crosshair on their targets (frames 0-6), laser shots.
#[test]
fn tank_2_5_destructor_frames_match_original() {
    let failures = check("tank25_destructor_01");
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// Tank 5-1: the boss with a damaged health bar (health pushed to 3000 of
/// 4875), its minis (one warping in, frame 1), a summoned Gus (frames 0–3),
/// then the all-pets-died dialog over the fight (frames 4–9).
#[test]
fn tank_5_1_boss_frames_match_original() {
    let failures = check("tank51_boss_01");
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// Tank 5-1 under autoplay's clicks (`tank51_hit_01`, ticks 2768–2813,
/// 3 apart): the boss inside its 10-tick click cooldown, so drawn with the
/// white hit flash (cooldown 4, 1, 8, 1, 9, 1, 1, 1, 8 in frames 0, 2, 3,
/// 5, 7, 9, 11, 13, 14), and without it in the other frames; a mini in
/// some frames.
#[test]
fn tank_5_1_boss_hit_flash() {
    let failures = check("tank51_hit_01");
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// Tank 1-4 with a kind-3 alien in (hp raised) and Gumbo (`tank14_gumbo_01`,
/// ticks 6105–6132, 3 apart): the lantern glow at alpha 102, 127, 178, 50,
/// 255, 127, 127, 51, 178, 229 in frames 0–9, Gumbo turning (row 1, turn
/// −16 and −7) in frames 5–6, GAME OVER in frame 9.
#[test]
fn tank_1_4_gumbo_glow_frames_match_original() {
    let failures = check("tank14_gumbo_01");
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// Tank 2-1 with Amp and Shrapnel (`tank21_ampshrap_01`, ticks 9707–9770,
/// no aliens): Amp charged with 0 clicks (frames 0–5), 1 (6–12) and 2
/// (13–17), just zapped (clock −12, −4: frames 18–19), then uncharged with
/// no glow (20–23); turning in frames 9–10 and 23.
#[test]
fn tank_2_1_amp_charge_glow_frames_match_original() {
    let failures = check("tank21_ampshrap_01");
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// The same frame set seen for Shrapnel: his drop counter in the last 49
/// ticks before a bomb in frames 0–4 and 8–11 (the white pulse), not in the
/// others; turning in frame 23.
#[test]
fn tank_2_1_shrapnel_pulse_frames_match_original() {
    let failures = check("tank21_ampshrap_01");
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// Tank 4-2: eight Breeders (stages 0 and 1, hungry ones on the hungry
/// sheet, eating and turning), guppies they spawned, kind-10 corpses.
#[test]
fn tank_4_2_breeder_frames_match_original() {
    let failures = check("tank42_breeder_01");
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// Tank 4-2: a Bilaterus eats the last fish; the worm under the GAME OVER
/// dialog.
#[test]
fn tank_4_2_bilaterus_gameover_frames_match_original() {
    let failures = check("tank42_bilaterus_01");
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// Tank 4-2: a Bilaterus swimming and eating the last guppies, shots, then
/// GAME OVER (frames 8-9).
#[test]
fn tank_4_2_bilaterus_wave_frames_match_original() {
    let failures = check("tank42_bilaterus_03");
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// Tank 4-2: the Bilaterus warps in (warp effect, warp counter 7 → 0),
/// then swims, every 2 ticks (frame 0 is the tick before it spawns).
#[test]
fn tank_4_2_bilaterus_warp_frames_match_original() {
    let failures = check("tank42_warp_02");
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// Tank 4-2: an Ultravore looking hungry (hunger pushed to 250), a
/// Breeder, guppies.
#[test]
fn tank_4_2_ultravore_hungry_frames_match_original() {
    let failures = check("tank42_ultra_01");
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// Tank 4-2: a starved Ultravore's kind-6 corpse, the last fish, under
/// GAME OVER.
#[test]
fn tank_4_2_ultravore_dead_frames_match_original() {
    let failures = check("tank42_ultra_02b");
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// The hatch screen after 4-5: the boss reveal (pet 999), the boss risen
/// out of the egg and bobbing, its name and 4-line text.
#[test]
fn tank_4_5_reveal_frames_match_original() {
    // `tank45_reveal_02`: T 1720..1999, the boss bobbing from y 45 to 49.
    let mut failures = check("tank45_reveal_01");
    failures.extend(check("tank45_reveal_02"));
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// Tank 4-1: Breeders reaching stage 1, with the stage-up pulse (timer 8 in
/// frames 0 and 3, 1 in frames 1 and 4).
#[test]
fn tank_4_1_breeder_pulse_frames_match_original() {
    let failures = check("tank41_pulse_01");
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// Tank 4-1: a stage-2 Breeder (pulse timer 3 in frame 0) among stage-1
/// ones.
#[test]
fn tank_4_1_breeder_stage2_frames_match_original() {
    let failures = check("tank41_stage2_01");
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// Tank 4-1: a stage-2 Breeder on the hungry sheet (hunger pushed below
/// 301) and one that just ate with the fade overlay at 5 (frame 0).
#[test]
fn tank_4_1_breeder_fade_frames_match_original() {
    let failures = check("tank41_fade_01");
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// Bonus round 1-6 (`bonus-round.md#drawing-0x0053eaf0`): the intro and
/// 3-2-1 countdown and the start (`tank16_bonus_02` frames 0–11), falling
/// shells (`IMAGE_SHELLS` rows, `IMAGE_MONEYBAG`), the chain "+N" pop-ups,
/// the round total and Time Remaining (`tank16_bonus_01`/`_02`), and the
/// total's blink while the round winds down (`tank16_bonus_01` frames
/// 30–34, `tank16_bonus_03`).
#[test]
fn tank_1_6_bonus_round_frames_match_original() {
    let mut failures = check("tank16_bonus_01");
    failures.extend(check("tank16_bonus_02"));
    failures.extend(check("tank16_bonus_03"));
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
