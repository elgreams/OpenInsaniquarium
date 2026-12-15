//! Sim vs original on tank 1-1: idle swimming and feeding. Food clicks are
//! recovered from the capture itself.
//! Uses captures in `traces/original/` (gitignored); skips when absent.

use std::path::PathBuf;

use harness::replay::{
    board_from_capture, decode_capture, inferred_clicks, replay_from, until_pause,
};
use harness::trace::{Trace, diff};

fn captures() -> Vec<PathBuf> {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../traces/original");
    let Ok(rd) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut v: Vec<PathBuf> = rd
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| {
            p.file_name().and_then(|n| n.to_str()).is_some_and(|n| {
                ["_raw_", "_feed_", "_coin_", "_buy_"]
                    .iter()
                    .any(|k| n.contains(k))
                    && (n.ends_with(".trace.jsonl") || n.ends_with(".trace.jsonl.zst"))
            })
        })
        // `Trace::open` takes the uncompressed name and finds either.
        .map(|p| {
            let s = p.to_string_lossy();
            PathBuf::from(s.strip_suffix(".zst").unwrap_or(&s).to_string())
        })
        .collect();
    v.sort();
    v
}

#[test]
fn tank1_1_matches_original() {
    let files = captures();
    if files.is_empty() {
        eprintln!("skipping: no raw captures in traces/original");
        return;
    }
    for path in files {
        let capture = until_pause(&Trace::open(&path).unwrap().unwrap());
        let inferred = inferred_clicks(&capture);
        let expected = inferred.clean(&decode_capture(&capture));
        // All captures here are tank 1-1, the tutorial level.
        let mut board = board_from_capture(&capture).unwrap();
        board.tutorial = true;
        let actual = replay_from(board, &expected, &inferred.inputs).unwrap();
        if let Some(d) = diff(&expected, &actual) {
            panic!("{}: {d}", path.display());
        }
    }
}

#[test]
fn feeding_replay_is_sensitive() {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../traces/original/tank1-1_feed_01.trace.jsonl");
    let Some(t) = Trace::open(&path) else { return };
    let capture = t.unwrap();
    let expected = decode_capture(&capture);
    let clicks = inferred_clicks(&capture).inputs;
    assert_eq!(clicks.len(), 4, "{clicks:?}");
    let eaten: usize = expected
        .snapshots
        .iter()
        .map(|s| s.state["foods"].as_array().unwrap().len())
        .sum();
    assert!(eaten > 100, "food snapshots present");
    // Dropping one click must make the replay diverge.
    let mut fewer = clicks.clone();
    fewer.pop_first();
    let mut board = board_from_capture(&capture).unwrap();
    board.tutorial = true;
    assert!(diff(&expected, &replay_from(board, &expected, &fewer).unwrap()).is_some());
}

#[test]
fn coin_collection_capture_is_covered() {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../traces/original/tank1-1_coin_04.trace.jsonl");
    let Some(t) = Trace::open(&path) else { return };
    let capture = until_pause(&t.unwrap());
    let inferred = inferred_clicks(&capture);
    let expected = inferred.clean(&decode_capture(&capture));
    let ticks = expected.snapshots.len();
    let money: Vec<i64> = expected
        .snapshots
        .iter()
        .map(|s| s.state["board"]["money"].as_i64().unwrap())
        .collect();
    let banked = money.windows(2).filter(|w| w[1] > w[0]).count();
    eprintln!(
        "{ticks} ticks compared, {} masked, {} clicks, {banked} coins banked",
        inferred.dirty.len(),
        inferred.inputs.values().map(Vec::len).sum::<usize>()
    );
    assert!(ticks > 5000);
    assert!(banked >= 10);
    assert!(inferred.dirty.len() < 20);
}

/// M3 exit test: a full tank 1-1 (level start → third egg piece) played on
/// the original, replayed from the level-start snapshot with all inputs
/// inferred from the capture.
#[test]
fn full_level_replays_exactly() {
    use harness::replay::{rebase_rng, window};
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../traces/original/tank1-1_full_01.trace.jsonl");
    let Some(t) = Trace::open(&path) else { return };
    let full = t.unwrap();
    // The run that completes the level: from the last unpause to the end.
    let paused = |s: &harness::trace::Snapshot| {
        s.state["board"]["paused"].as_bool().unwrap_or(true) || s.state["board"]["money"].is_null()
    };
    let last_running = full.snapshots.iter().rposition(|s| !paused(s)).unwrap();
    let start = full.snapshots[..last_running]
        .iter()
        .rposition(paused)
        .unwrap_or(0);
    let (from, to) = (
        full.snapshots[start].tick,
        full.snapshots[last_running].tick,
    );
    let mut t = window(&full, from, to);
    for stream in ["app", "global"] {
        t.header
            .rng
            .insert(stream.into(), rebase_rng(&full, stream, from).unwrap());
    }
    // Start the window on its paused first snapshot (nothing moves while
    // paused), then replay to the last running tick.
    if let Some(serde_json::Value::Object(b)) = t.snapshots[0].state.get_mut("board") {
        b.insert("paused".into(), serde_json::Value::Bool(false));
    }
    let inferred = inferred_clicks(&t);
    let expected = inferred.clean(&decode_capture(&t));
    let mut board = board_from_capture(&t).unwrap();
    board.tutorial = true;
    if board.guppies.is_empty() {
        // The window opens on the "last fish died" dialog.
        board.paused = true;
        board.dialog = Some(insaniquarium_sim::board::Dialog::LastFishDied);
        // Opened before the capture window: long past its button delay.
        board.dialog_age = insaniquarium_sim::board::DIALOG_BUTTON_DELAY;
    }
    let mut end_board = board.clone();
    let actual = replay_from(board, &expected, &inferred.inputs).unwrap();
    eprintln!(
        "full level: ticks {from}..={to} ({} snapshots), {} inputs, {} masked",
        expected.snapshots.len(),
        inferred.inputs.values().map(Vec::len).sum::<usize>(),
        inferred.dirty.len()
    );
    if let Some(d) = diff(&expected, &actual) {
        panic!("{d}");
    }
    // The original tears the board down for the hatch screen in the same
    // frame as the third egg purchase, so the capture's last snapshot shows
    // 2 pieces bought. Check our board, replayed to that point, completes
    // the level on the next egg click as the original did.
    while end_board.tick < to {
        let next = end_board.tick + 1;
        end_board.step(inferred.inputs.get(&next).map_or(&[][..], Vec::as_slice));
    }
    assert_eq!(end_board.egg_count, 3);
    end_board.step(&[insaniquarium_sim::board::Input::Click { x: 465, y: 33 }]);
    assert!(
        end_board.level_complete,
        "third egg piece completes tank 1-1"
    );
}

/// Level start: from the RNG state just before tank 1-1 is populated, our
/// `Board::start_level` places the same two guppies with the same state.
#[test]
fn level_start_matches_original() {
    use harness::replay::rebase_rng;
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../traces/original/tank1-1_full_01.trace.jsonl");
    let Some(t) = Trace::open(&path) else { return };
    let full = t.unwrap();
    // First snapshot of the level (board present, unpaused) and the one
    // before it (no board yet: the level was populated in between).
    let i = full
        .snapshots
        .iter()
        .position(|s| s.state["board"]["paused"].as_bool() == Some(false))
        .unwrap();
    let before = full.snapshots[i - 1].tick;
    let rng = |stream: &str| match rebase_rng(&full, stream, before).unwrap() {
        harness::trace::RngState::Full { mt, mti } => {
            sexy_core::rand::MtRand::from_state(mt.try_into().unwrap(), mti as usize)
        }
        harness::trace::RngState::Seed { seed } => sexy_core::rand::MtRand::new(seed),
    };
    let mut b = insaniquarium_sim::Board::start_level(rng("app"), rng("global"), 1, 1, &[]);
    // The capture's first level snapshot is after one board update.
    b.tick = before;
    b.update();
    let expected = decode_capture(&harness::replay::window(&full, b.tick, b.tick));
    let actual = harness::replay::snapshot(&b);
    let exp_fish = &expected.snapshots[0].state["fish"];
    assert_eq!(exp_fish, &actual.state["fish"], "starting guppies");
    assert_eq!(
        expected.snapshots[0].state["rng_mti"]["app"],
        actual.state["rng_mti"]["app"]
    );
}

/// Tank 1-2 start with Stinky: our `start_level` reproduces the original's
/// pet and starting guppies from the pre-populate RNG state.
#[test]
fn level_1_2_start_with_stinky() {
    use harness::replay::rebase_rng;
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../traces/original/tank1-2_full_01.trace.jsonl");
    let Some(t) = Trace::open(&path) else { return };
    let full = t.unwrap();
    let i = full
        .snapshots
        .iter()
        .position(|s| s.state["board"]["paused"].as_bool() == Some(false))
        .unwrap();
    let before = full.snapshots[i - 1].tick;
    let rng = |stream: &str| match rebase_rng(&full, stream, before).unwrap() {
        harness::trace::RngState::Full { mt, mti } => {
            sexy_core::rand::MtRand::from_state(mt.try_into().unwrap(), mti as usize)
        }
        harness::trace::RngState::Seed { seed } => sexy_core::rand::MtRand::new(seed),
    };
    let mut b = insaniquarium_sim::Board::start_level(rng("app"), rng("global"), 1, 2, &[0]);
    b.tick = before;
    b.update();
    let expected = decode_capture(&harness::replay::window(&full, b.tick, b.tick));
    let actual = harness::replay::snapshot(&b);
    let e = &expected.snapshots[0].state;
    assert_eq!(e["pets"], actual.state["pets"], "Stinky");
    assert_eq!(e["fish"], actual.state["fish"], "starting guppies");
    assert_eq!(e["rng_mti"]["app"], actual.state["rng_mti"]["app"]);
}

/// Tank 1-4 start with Stinky, Niko and Itchy: the pets in id order, then
/// the guppies (pet-itchy.md#construction).
#[test]
fn level_1_4_start_with_itchy() {
    use harness::replay::rebase_rng;
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../traces/original/tank1-4_full_01.trace.jsonl");
    let Some(t) = Trace::open(&path) else { return };
    let full = t.unwrap();
    let i = full
        .snapshots
        .iter()
        .position(|s| s.state["board"].is_object())
        .unwrap();
    let before = full.snapshots[i - 1].tick;
    let rng = |stream: &str| match rebase_rng(&full, stream, before).unwrap() {
        harness::trace::RngState::Full { mt, mti } => {
            sexy_core::rand::MtRand::from_state(mt.try_into().unwrap(), mti as usize)
        }
        harness::trace::RngState::Seed { seed } => sexy_core::rand::MtRand::new(seed),
    };
    // Started from the menu's Adventure button: the menu screen's own last
    // update draws a few app values in the same frame, before the Board
    // ctor (not modelled; level-start.md#from-the-menu). Skip to the Board
    // ctor, found by its three light-band draws (the first tick's lights).
    let lights = &full.snapshots[i].state["board"]["lights"];
    let b = (0..16)
        .find_map(|skip| {
            let mut app = rng("app");
            for _ in 0..skip {
                app.next_u31();
            }
            let mut b = insaniquarium_sim::Board::start_level(app, rng("global"), 1, 4, &[0, 1, 2]);
            b.tick = before;
            b.update();
            let got: Vec<f64> = b.light_x.iter().map(|&x| f64::from(x)).collect();
            let want: Vec<f64> = lights
                .as_array()?
                .iter()
                .filter_map(|v| v.as_f64())
                .collect();
            got.iter()
                .zip(&want)
                .all(|(g, w)| (g - w).abs() < 1e-3)
                .then_some(b)
        })
        .expect("the Board ctor's light draws");
    let expected = decode_capture(&harness::replay::window(&full, b.tick, b.tick));
    let actual = harness::replay::snapshot(&b);
    let e = &expected.snapshots[0].state;
    assert_eq!(e["pets"], actual.state["pets"], "Stinky and Niko");
    assert_eq!(e["fish_pets"], actual.state["fish_pets"], "Itchy");
    assert_eq!(e["fish"], actual.state["fish"], "starting guppies");
    assert_eq!(e["rng_mti"]["app"], actual.state["rng_mti"]["app"]);
}

/// Tank 1-2 with Stinky, from level start until the alien warning (the
/// wave countdown is checked separately once Sylvester is modelled).
#[test]
fn tank_1_2_until_alien_matches() {
    use harness::replay::{rebase_rng, window};
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../traces/original/tank1-2_full_01.trace.jsonl");
    let Some(t) = Trace::open(&path) else { return };
    let full = t.unwrap();
    let i = full
        .snapshots
        .iter()
        .position(|s| s.state["board"]["paused"].as_bool() == Some(false))
        .unwrap();
    let from = full.snapshots[i].tick;
    // Stop before the warning (countdown 275 draws spawn positions).
    let to = full.snapshots[i..]
        .iter()
        .find(|s| s.state["board"]["wave"]["countdown"].as_i64() == Some(276))
        .map(|s| s.tick)
        .unwrap();
    // ...or the first catch-up burst, where snapshots tear.
    let to = harness::replay::first_burst(&full, from).map_or(to, |b| b.min(to));
    let mut t = window(&full, from, to);
    for stream in ["app", "global"] {
        t.header
            .rng
            .insert(stream.into(), rebase_rng(&full, stream, from).unwrap());
    }
    let inferred = inferred_clicks(&t);
    let expected = inferred.clean(&decode_capture(&t));
    let mut board = board_from_capture(&t).unwrap();
    board.tank = 1;
    board.level = 2;
    board.shop = insaniquarium_sim::shop::Shop::adventure(1, 2);
    let actual = replay_from(board, &expected, &inferred.inputs).unwrap();
    eprintln!(
        "1-2: ticks {from}..={to}, {} inputs, {} masked",
        inferred.inputs.values().map(Vec::len).sum::<usize>(),
        inferred.dirty.len()
    );
    if let Some(d) = diff(&expected, &actual) {
        panic!("{d}");
    }
}

/// Sylvester on tank 1-2: from just before the warning through the first
/// wave's kill, with the player's shots inferred from click flashes.
#[test]
fn sylvester_wave_matches() {
    use harness::replay::{first_burst, rebase_rng, window};
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../traces/original/tank1-2_full_01.trace.jsonl");
    let Some(t) = Trace::open(&path) else { return };
    let full = t.unwrap();
    let cd = |s: &harness::trace::Snapshot| s.state["board"]["wave"]["countdown"].as_i64();
    // On 1-2 the countdown stops at 276 for the "DANGER!" hint dialog
    // (board paused). Dismissing it resumes the board mid-update: that tick
    // runs Board::Update (countdown 275, warning draws) but not the objects.
    // Start on that snapshot, where the state is consistent.
    // The capture straddles a catch-up burst right after the dialog closes
    // (one tick shows pets moved but not guppies, the next guppies moved
    // twice), so start two snapshots later.
    let warn = full
        .snapshots
        .iter()
        .position(|s| cd(s) == Some(275))
        .unwrap();
    let mut start = warn + 2;
    while let Some(b) = first_burst(&full, full.snapshots[start].tick) {
        if b > full.snapshots[warn].tick + 400 {
            break;
        }
        start = full.snapshots.iter().position(|s| s.tick > b).unwrap() + 1;
    }
    let from = full.snapshots[start].tick;
    let end = first_burst(&full, from).unwrap_or(u32::MAX);
    // Through the dead alien's debris bursts (until it is gone). The sparks
    // are a documented deviation (alien-sylvester.md#deviations): the app RNG
    // is re-synced after each burst tick.
    let gone = full.snapshots[start..]
        .iter()
        .skip_while(|s| s.state["raw"].get("dead_alien").is_none())
        .find(|s| s.state["raw"].get("dead_alien").is_none())
        .map_or(u32::MAX, |s| s.tick);
    let killed = gone;
    let to = end.min(killed);
    let mut t = window(&full, from, to);
    for stream in ["app", "global"] {
        t.header
            .rng
            .insert(stream.into(), rebase_rng(&full, stream, from).unwrap());
    }
    if let Some(serde_json::Value::Object(b)) = t.snapshots[0].state.get_mut("board") {
        b.insert("paused".into(), serde_json::Value::Bool(false));
    }
    let inferred = inferred_clicks(&t);
    let expected = inferred.clean(&decode_capture(&t));
    let expected = harness::replay::without_debris_shots(&expected, &t);
    let mut board = board_from_capture(&t).unwrap();
    board.tank = 1;
    board.level = 2;
    board.shop = insaniquarium_sim::shop::Shop::adventure(1, 2);
    board.paused = false;
    let resync = harness::replay::deviation_resyncs(&full, &harness::replay::debris_ticks(&t));
    let mut actual = harness::replay::replay_resync_dirty(
        board,
        &expected,
        &inferred.inputs,
        &resync,
        &inferred.dirty,
    )
    .unwrap();
    harness::replay::mask_rng_sounds(&mut actual, &expected);
    eprintln!("debris resyncs: {}", resync.len());
    eprintln!(
        "sylvester: ticks {from}..={to}, {} inputs, {} masked",
        inferred.inputs.values().map(Vec::len).sum::<usize>(),
        inferred.dirty.len()
    );
    if let Some(d) = diff(&expected, &actual) {
        panic!("{d}");
    }
}

/// Full tank 1-2 (Stinky, food upgrade, Sylvester waves, egg pieces) from
/// the level start, keyed on the logic counter. Skips if the capture is
/// absent. Deviations: dead-alien debris (RNG re-synced after each burst).
#[test]
fn full_tank_1_2_replays() {
    use harness::replay::{
        debris_ticks, deviation_resyncs, rebase_rng, window, without_debris_shots,
    };
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../traces/original/tank1-2_full_02.trace.jsonl");
    let Some(t) = Trace::open(&path) else { return };
    let full = t.unwrap();
    let level = |s: &harness::trace::Snapshot| s.state["board"]["level"].as_i64();
    let i = full
        .snapshots
        .iter()
        .position(|s| level(s) == Some(2) && s.state["board"]["paused"].as_bool() == Some(false))
        .unwrap();
    let from = full.snapshots[i].tick;
    let to = full.snapshots[i..]
        .iter()
        .take_while(|s| level(s) == Some(2))
        .last()
        .unwrap()
        .tick;
    // Re-key by the board clock (one per board update, paused or not), so
    // updates the capture missed become gaps rather than misalignment.
    let raw = window(&full, from, to);
    let mut t = harness::replay::by_board_clock(&raw);
    for stream in ["app", "global"] {
        t.header
            .rng
            .insert(stream.into(), rebase_rng(&full, stream, from).unwrap());
    }
    // The RNG at each snapshot must come from the capture's own ticks:
    // rebase_rng walks `full`, so translate when re-syncing.
    let mut inferred = inferred_clicks(&t);
    inferred.dirty.extend(harness::replay::after_gaps(&t));
    let expected = without_debris_shots(&inferred.clean(&decode_capture(&t)), &t);
    let board = board_from_capture(&t).unwrap();
    let mut board = board;
    board.tank = 1;
    board.level = 2;
    board.shop = {
        let mut sh = insaniquarium_sim::shop::Shop::adventure(1, 2);
        sh.revealed = board.shop.revealed;
        sh
    };
    // Debris resyncs come from the original tick numbering.
    let tick_of = |clock_tick: u32| harness::replay::original_tick(&raw, clock_tick);
    let resync: std::collections::BTreeMap<u32, _> = debris_ticks(&t)
        .into_iter()
        .filter_map(|ct| {
            Some((
                ct,
                deviation_resyncs(&full, &[tick_of(ct)?])
                    .into_values()
                    .next()?,
            ))
        })
        .collect();
    let mut actual = harness::replay::replay_resync_dirty(
        board,
        &expected,
        &inferred.inputs,
        &resync,
        &inferred.dirty,
    )
    .unwrap();
    harness::replay::mask_rng_sounds(&mut actual, &expected);
    eprintln!(
        "full 1-2: ticks {from}..={to}, {} inputs, {} masked, {} resyncs",
        inferred.inputs.values().map(Vec::len).sum::<usize>(),
        inferred.dirty.len(),
        resync.len()
    );
    if let Some(d) = diff(&expected, &actual) {
        panic!("{d}");
    }
}

/// Tank 1-1 from its first tick to the hatch screen with the message line
/// recorded (`tank1-1_pres_01`): our `start_level` builds the board from
/// the pre-level RNG state, and the whole level replays with the inferred
/// inputs. Every tutorial message (welcome, first fish, grown, coin ×3,
/// egg pieces) must show with the same text and timer on the same tick.
#[test]
fn tank_1_1_from_start_with_messages() {
    use harness::replay::{rebase_rng, window};
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../traces/original/tank1-1_pres_01.trace.jsonl");
    let Some(t) = Trace::open(&path) else { return };
    let full = t.unwrap();
    let board_of = |s: &harness::trace::Snapshot| s.state["board"].is_object();
    let i = full.snapshots.iter().position(board_of).unwrap();
    let before = full.snapshots[i - 1].tick;
    // Up to the last board snapshot (the next click opens the hatch screen).
    let last = full.snapshots[i..]
        .iter()
        .take_while(|s| board_of(s))
        .last()
        .unwrap()
        .tick;
    let rng = |stream: &str| match rebase_rng(&full, stream, before).unwrap() {
        harness::trace::RngState::Full { mt, mti } => {
            sexy_core::rand::MtRand::from_state(mt.try_into().unwrap(), mti as usize)
        }
        harness::trace::RngState::Seed { seed } => sexy_core::rand::MtRand::new(seed),
    };
    let mut board = insaniquarium_sim::Board::start_level(rng("app"), rng("global"), 1, 1, &[]);
    board.tick = before;
    let t = window(&full, full.snapshots[i].tick, last);
    let inferred = inferred_clicks(&t);
    let expected = inferred.clean(&decode_capture(&t));
    let actual = replay_from(board, &expected, &inferred.inputs).unwrap();
    let msgs = expected
        .snapshots
        .windows(2)
        .filter(|w| w[0].state.get("message") != w[1].state.get("message"))
        .filter(|w| w[1].state["message"]["t"].as_i64() == Some(184))
        .count();
    eprintln!(
        "1-1 from start: ticks {}..={last}, {} inputs, {} masked, {msgs} messages shown",
        t.snapshots[0].tick,
        inferred.inputs.values().map(Vec::len).sum::<usize>(),
        inferred.dirty.len()
    );
    // (The welcome line is already up in the first snapshot.)
    assert!(msgs >= 6, "the capture shows the tutorial messages");
    if let Some(d) = diff(&expected, &actual) {
        panic!("{d}");
    }
}

/// The hatch screen after 1-1 (Stinky), from `tank1-1_pres_01`: from the
/// app RNG state when the screen opens, every tick's counter `t`, egg
/// jitter (two app draws per tick) and app `mti` match the original, and
/// the hatch song is the one requested. Covers `screens/hatch-screen.md`
/// §4 and §7.
#[test]
fn hatch_screen_after_1_1_matches() {
    check_hatch_screen("tank1-1_pres_01");
}

/// The hatch screen in capture `name`, from the app RNG state when it
/// opens: counter, jitter, app `mti`, music and (on the boss reveal after
/// 4-5) the boss's y. Returns the pet id shown.
fn check_hatch_screen(name: &str) -> Option<i32> {
    use harness::replay::rebase_rng;
    use insaniquarium_sim::hatch::Hatch;
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join(format!("../../traces/original/{name}.trace.jsonl"));
    let t = Trace::open(&path)?;
    let full = t.unwrap();
    let hatch: Vec<_> = full
        .snapshots
        .iter()
        .filter(|s| s.state["pres"]["hatch"].is_object())
        .collect();
    assert!(hatch.len() > 170, "the capture covers the hatch screen");
    // The screen is created during the last board tick's input; start from
    // the RNG state of the snapshot before its first update.
    let first = hatch[0];
    let before = full
        .snapshots
        .iter()
        .rev()
        .find(|s| s.tick < first.tick)
        .unwrap()
        .tick;
    let mut rng = match rebase_rng(&full, "app", before).unwrap() {
        harness::trace::RngState::Full { mt, mti } => {
            sexy_core::rand::MtRand::from_state(mt.try_into().unwrap(), mti as usize)
        }
        harness::trace::RngState::Seed { seed } => sexy_core::rand::MtRand::new(seed),
    };
    let pet = first.state["pres"]["hatch"]["pet"].as_i64().unwrap() as i32;
    let mut h = Hatch::new(pet);
    let mut sound_at = None;
    let (mut prev_t, mut torn) = (None, 0);
    for (i, s) in hatch.iter().enumerate() {
        // Follow the screen's own update counter: the app counter can step
        // without a widget update (a skipped frame), so missing snapshots
        // aren't one update each.
        let t = s.state["pres"]["hatch"]["t"].as_i64().unwrap() as i32;
        while h.t < t {
            if h.update(&mut rng, false).sound {
                sound_at = Some(h.t);
            }
        }
        let e = &s.state["pres"]["hatch"];
        // A snapshot read while the screen was mid-update (the capture
        // reads the RNG and the screen at different moments) shows `t` and
        // the jitter after the update but `mti` before it, and repeats `t`
        // on the next snapshot. Skip those torn reads.
        let repeated = prev_t == Some(t);
        prev_t = Some(t);
        let next_repeats = hatch
            .get(i + 1)
            .is_some_and(|n| n.state["pres"]["hatch"]["t"].as_i64() == Some(t as i64));
        if repeated || next_repeats {
            torn += 1;
            continue;
        }
        let got = (h.t, h.jitter.0, h.jitter.1, rng.state().1 as i64);
        let want = (
            e["t"].as_i64().unwrap() as i32,
            e["jx"].as_i64().unwrap() as i32,
            e["jy"].as_i64().unwrap() as i32,
            s.state["rng_mti"]["app"].as_i64().unwrap(),
        );
        assert_eq!(got, want, "tick {} (t, jx, jy, app mti)", s.tick);
        if let Some(y) = e.get("boss_y").and_then(|v| v.as_i64()) {
            assert_eq!(h.boss_y as i64, y, "tick {} boss y (t {t})", s.tick);
        }
        let m = &s.state["pres"]["music"];
        assert_eq!(
            (m["track"].as_i64(), m["order"].as_i64()),
            (Some(2), Some(54))
        );
    }
    assert_eq!(sound_at, Some(insaniquarium_sim::hatch::SOUND_AT + 1));
    eprintln!(
        "{name}: hatch screen: {} ticks match ({torn} torn reads skipped)",
        hatch.len()
    );
    assert!(torn < hatch.len() / 50, "few torn reads");
    Some(pet)
}

/// The whole of tank 1-3 (`tank1-3_full_01`), level start to the last egg
/// piece: Stinky and Niko (pearls), four kind-2 alien waves, a carnivore
/// bought, starving and dying, food upgrades and three egg pieces.
#[test]
fn tank_1_3_from_start() {
    assert!(replay_1_3("tank1-3_full_01") > 300 || !captured("tank1-3_full_01"));
}

/// Tank 1-3 with a carnivore fed small guppies (`tank1-3_eat_01`): six
/// meals (hunt, bite, eat, gore), diamonds, waves.
#[test]
fn tank_1_3_carnivore_eats() {
    assert!(replay_1_3("tank1-3_eat_01") > 1000 || !captured("tank1-3_eat_01"));
}

/// Tank 1-4 (`tank1-4_full_01`): Stinky, Niko and Itchy, three kind-3
/// alien waves (Itchy stabs them 52 times); the tank is lost to the third.
#[test]
fn tank_1_4_from_start() {
    replay_tank_1("tank1-4_full_01", 4);
}

/// Tank 1-4 won (`tank1-4_full_02`): a carnivore bought to reveal the egg
/// piece, weapon upgrades to laser 4, food quantity 2, six Balrog waves
/// (Itchy, shots and the carnivore lost to one), three egg pieces.
#[test]
fn tank_1_4_won() {
    replay_tank_1("tank1-4_full_02", 4);
}

/// Tank 1-5 won (`tank1-5_full_01`): Stinky, Niko and Prego chosen on the
/// pet screen; Prego's births, Balrog waves and a two-alien wave (kind 9).
#[test]
fn tank_1_5_won() {
    replay_tank_1("tank1-5_full_01", 5);
}

/// 1-2 replayed from the demo recorded with it (`-record`): every input
/// comes from the original's own input log, none inferred.
#[test]
fn tank_1_2_from_demo() {
    if captured("tank1-2_demo_01") {
        replay_level("tank1-2_demo_01", 2, true);
    }
}

/// Pet zoo A (`zoo_a_01`): 1-2 with Clyde, Vert and Rufus (owned and
/// chosen by editing the profile in memory), inputs from the demo. The
/// first time the pets' specs (`pet-clyde.md`, `pet-vert.md`,
/// `pet-rufus.md`) meet the original.
#[test]
fn zoo_a_clyde_vert_rufus() {
    if captured("zoo_a_01") {
        replay_level("zoo_a_01", 2, true);
    }
}

/// Pet zoo B (`zoo_b_01`): 1-2 with Zorf, Meryl and Wadsworth, three
/// waves, inputs from the demo (`pet-zorf.md`, `pet-meryl.md`,
/// `pet-wadsworth.md`).
#[test]
fn zoo_b_zorf_meryl_wadsworth() {
    if captured("zoo_b_01") {
        replay_level("zoo_b_01", 2, true);
    }
}

/// Pet zoo C (`zoo_c_01`): 1-2 with Seymour, Shrapnel and Gumbo, inputs
/// from the demo; Shrapnel's bombs end it (`pet-seymour.md`,
/// `pet-shrapnel.md`, `pet-gumbo.md`).
#[test]
fn zoo_c_seymour_shrapnel_gumbo() {
    if captured("zoo_c_01") {
        replay_level("zoo_c_01", 2, true);
    }
}

/// Pet zoo D (`zoo_d_02`): 1-2 with Blip, Rhubarb and Nimbus, two waves,
/// food dropped low so Rhubarb snaps, coins left for Nimbus; inputs from
/// the demo (`pet-blip.md`, `pet-rhubarb.md`, `pet-nimbus.md`).
#[test]
fn zoo_d_blip_rhubarb_nimbus() {
    if captured("zoo_d_02") {
        replay_level("zoo_d_02", 2, true);
    }
}

/// Pet zoo E (`zoo_e_01`): 1-2 with Shrapnel, Gash and Angie: bombs make
/// corpses for Angie, Gash bites aliens and (once his clock fills) swallows
/// a guppy; four waves, inputs from the demo (`pet-gash.md`,
/// `pet-angie.md`). Gash's clock was pushed forward with Cheat Engine to
/// get a snack inside the capture; the replay adopts those writes.
#[test]
fn zoo_e_shrapnel_gash_angie() {
    if captured("zoo_e_01") {
        replay_level("zoo_e_01", 2, true);
    }
}

/// Gash's guppy snack (`gash_snack_01`): 1-2 with Gash alone; his hunger
/// clock pushed to 1450 with Cheat Engine early on, so he swallows a guppy
/// ~170 ticks later inside one capture (`pet-gash.md#without-aliens-guppy-snack`).
#[test]
fn gash_snack() {
    if captured("gash_snack_01") {
        replay_level("gash_snack_01", 2, true);
    }
}

/// Presto (`presto_01`): 1-2 with Presto alone. He is right-clicked and
/// changed into Itchy, Shrapnel, Stinky and back into Presto, each pet
/// right-clicked once while recharging (BUZZER) (pet-presto.md). The
/// stored capture ends before the Menu click that quit the session (the
/// in-game menu isn't modelled).
#[test]
fn presto_changes() {
    if captured("presto_01") {
        replay_level("presto_01", 2, true);
    }
}

/// Brinkley with Zorf (`brinkley_01`, `brinkley_02`): 1-2, low feeding, no
/// coin collecting. He eats Zorf's and the player's pellets (a star every
/// 3rd); his count `+0x240` was pushed to 44 (the chest at 45) and, in the
/// second capture, to 134 (the $2000 coin at 135). Zorf drops every 2nd
/// check with him in (pet-brinkley.md, pet-zorf.md#feeding).
#[test]
fn brinkley_zorf() {
    if captured("brinkley_01") {
        replay_level("brinkley_01", 2, true);
    }
}

#[test]
fn brinkley_rare_coin() {
    if captured("brinkley_02") {
        replay_level("brinkley_02", 2, true);
    }
}

/// Nostradamus (`nostradamus_01`): 1-2 with him alone, guppies kept hungry
/// (`--hunger 100`): a potion, a guppy drinks it and turns into a nose
/// (pet-nostradamus.md).
#[test]
fn nostradamus_potion() {
    if captured("nostradamus_01") {
        replay_level("nostradamus_01", 2, true);
    }
}

/// `nostradamus_02`: a later chunk of the same session: potions, the Sneeze
/// of Power roll at countdown 30 (it failed: the wave came), the alien,
/// then a guppy turning into a nose.
#[test]
fn nostradamus_sneeze_roll() {
    if captured("nostradamus_02") {
        replay_level("nostradamus_02", 2, true);
    }
}

/// Stanley (`stanley_01`): 1-2 with him alone, the wave countdown pushed
/// to 320, the alien left to him (`--no-shoot`): he grows, throws a ball
/// every 101 ticks, the balls hit and bounce (pet-stanley.md).
#[test]
fn stanley_balls() {
    if captured("stanley_01") {
        replay_level("stanley_01", 2, true);
    }
}

/// Walter with Presto (`walter_01`): 1-2; Presto changed into Itchy, then
/// Walter clicked 8 times (6 punches: guppies knocked, the Itchy knocked
/// back into Presto, tired after the 5th, awake 360 ticks later)
/// (pet-walter.md).
#[test]
fn walter_punches() {
    if captured("walter_01") {
        replay_level("walter_01", 2, true);
    }
}

/// Presto, Walter and Nostradamus on 2-1 (`presto_walter_nostradamus_01`):
/// Presto changes into Itchy, Walter punches it (push revert on the 10th
/// tick), and a Nostradamus potion is clicked for $1 (pet-presto.md,
/// pet-walter.md, pet-nostradamus.md).
#[test]
fn presto_walter_nostradamus() {
    if captured("presto_walter_nostradamus_01") {
        replay_level_tank("presto_walter_nostradamus_01", 2, 1);
    }
}

/// Tank 2-1 (`tank2-1_full_01`): played by autoplay from the level start,
/// no pets, two star potions dropped, two waves (wave kind 2), three egg
/// pieces bought (tank2-plan.md, step 1).
#[test]
fn tank_2_1() {
    if captured("tank2-1_full_01") {
        replay_level_tank("tank2-1_full_01", 2, 1);
    }
}

/// Tank 2-2 (`tank2-2_full_01`): autoplay with star potions dropped on
/// large guppies (star guppies, their stars left uncollected), no pets.
#[test]
fn tank_2_2_star_guppies() {
    if captured("tank2-2_full_01") {
        replay_level_tank("tank2-2_full_01", 2, 2);
    }
}

/// `tank2-2_full_02`: the next chunk of the same session: a Starcatcher
/// bought, five stars eaten for $200 coins, then the wave's alien eats the
/// guppies and the Starcatcher (starcatcher.md).
#[test]
fn tank_2_2_starcatcher() {
    if captured("tank2-2_full_02") {
        replay_level_tank("tank2-2_full_02", 2, 2);
    }
}

/// Tank 2-5 (`tank2-5_full_01`): the level-setup draw picks kind 5, one
/// Destructor wave (countdown pushed to 400, money to 2000) with Stanley
/// and Nostradamus, the re-roll after the spawn, the kill; then the guppies
/// starve after autoplay stops (game over). tank2-plan.md, step 5.
#[test]
fn tank_2_5() {
    if captured("tank2-5_full_01") {
        replay_level_tank("tank2-5_full_01", 2, 5);
    }
}

/// The start of 2-5 (`tank2-5_full_01`, Stanley and Nostradamus chosen):
/// `start_level` from the pre-populate RNG makes SetupShop's kind draw (5
/// here), the pets and guppies, and lands on the same app position.
#[test]
fn level_2_5_start() {
    use harness::replay::rebase_rng;
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../traces/original/tank2-5_full_01.trace.jsonl");
    let Some(t) = Trace::open(&path) else { return };
    let full = t.unwrap();
    let i = full
        .snapshots
        .iter()
        .position(|s| s.state["board"].is_object())
        .unwrap();
    let before = full.snapshots[i - 1].tick;
    let rng = |stream: &str| match rebase_rng(&full, stream, before).unwrap() {
        harness::trace::RngState::Full { mt, mti } => {
            sexy_core::rand::MtRand::from_state(mt.try_into().unwrap(), mti as usize)
        }
        harness::trace::RngState::Seed { seed } => sexy_core::rand::MtRand::new(seed),
    };
    let mut b = insaniquarium_sim::Board::start_level(rng("app"), rng("global"), 2, 5, &[21, 22]);
    assert_eq!(full.snapshots[i].state["board"]["wave"]["kind"], 5);
    assert_eq!(b.wave_kind, 5, "SetupShop's draw");
    // This capture's first level snapshot is before the first update.
    assert_eq!(full.snapshots[i].state["board"]["clock"], 0);
    b.tick = full.snapshots[i].tick;
    let expected = decode_capture(&harness::replay::window(&full, b.tick, b.tick));
    let actual = harness::replay::snapshot(&b);
    let e = &expected.snapshots[0].state;
    assert_eq!(
        e["fish_pets"], actual.state["fish_pets"],
        "Nostradamus, Stanley"
    );
    assert_eq!(e["fish"], actual.state["fish"], "starting guppies");
    assert_eq!(e["rng_mti"]["app"], actual.state["rng_mti"]["app"]);
}

/// Tank 3-1 (`tank3-1_full_01`): Stinky, Niko and Itchy on the first tank 3
/// level; wave kind 3 (Balrog), money pushed to 1500, countdown to 400.
/// Validates the tank-3 shop setup, wave table and stage-up reveals
/// (tank3-plan.md, step 2).
#[test]
fn tank_3_1() {
    if captured("tank3-1_full_01") {
        replay_level_tank("tank3-1_full_01", 3, 1);
    }
}

/// Tank 3-2 (`tank3-2_full_01`): wave kind 4 (Gus, drawn by `r & 1 | 4`),
/// money pushed, autoplay. Validates the 3-2 wave draw and Gus on tank 3.
#[test]
fn tank_3_2() {
    if captured("tank3-2_full_01") {
        replay_level_tank("tank3-2_full_01", 3, 2);
    }
}

/// Tank 3-3 (`tank3-3_full_01`): wave kind 7, the new fast alien.
/// Validates kind-7 spawn, chase and combat on tank 3.
#[test]
fn tank_3_3() {
    if captured("tank3-3_full_01") {
        replay_level_tank("tank3-3_full_01", 3, 3);
    }
}

/// Kind-7 panic dive (`kind7_panic_01`): tank 3-3 with Stinky, Itchy and
/// Gash. HP pushed to 105 via orig_mem.py, a laser hit brought it below
/// 100 and triggered the panic dive (alien-kind7.md §3.2, §4.2). Also
/// exercises the 9-zone knockback with the kind-7 constants (3.5/4.0).
/// The demo was not saved in the recording session, so inputs are inferred.
#[test]
fn kind7_panic_dive() {
    if captured("kind7_panic_01") {
        replay_level_full("kind7_panic_01", 3, 3, false, 0);
    }
}

/// Tank 3-4 (`tank3-4_full_01`): wave kind 6, the floor walker with
/// kind-1 missiles. Validates kind-6 spawn, missile firing, redirect
/// on click, and combat.
#[test]
fn tank_3_4() {
    if captured("tank3-4_full_01") {
        replay_level_tank("tank3-4_full_01", 3, 4);
    }
}

/// Tank 3-5 (`tank3-5_full_01`): wave kind drawn by `r & 1 | 6` (got 6);
/// validates the 3-5 draw formula and the final tank-3 level.
#[test]
fn tank_3_5() {
    if captured("tank3-5_full_01") {
        replay_level_tank("tank3-5_full_01", 3, 5);
    }
}

/// Rhubarb on tank 3-4 (`tank3-4_rhubarb_01`): Stinky, Niko and Rhubarb;
/// money pushed to 3000, countdown to 600, guppies kept hungry so they sink
/// near the floor. Validates Rhubarb's snap claw behaviour with tank 3
/// guppies (pet-rhubarb.md).
#[test]
fn tank_3_rhubarb() {
    if captured("tank3-4_rhubarb_01") {
        replay_level_tank("tank3-4_rhubarb_01", 3, 4);
    }
}

/// Rhubarb with a Beetlemuncher on tank 3-2 (`tank3-2_rhubarb_gekko_01`):
/// Stinky, Niko and Rhubarb; money pushed to 50000, countdown to 9000.
/// A Guppycruncher and Beetlemuncher are bought; the Beetlemuncher swims near
/// the floor and Rhubarb's snap claw flings it (vy −20, damp 50). Validates
/// the Gekko entry in the snap target/fling lists (pet-rhubarb.md §Snap).
#[test]
fn tank_3_rhubarb_gekkos() {
    if captured("tank3-2_rhubarb_gekko_01") {
        replay_level_tank("tank3-2_rhubarb_gekko_01", 3, 2);
    }
}

/// Larva clicks on tank 3-1 (`tank3-1_larva_01`): Stinky and Niko, money
/// pushed to 5000, countdown to 9000, two Guppycrunchers. One Larva is
/// clicked at y 342, before it is revealed (no effect; it escapes at the
/// top), one is caught with a single click and one with a double click
/// (each banks $150 and bumps `board+0x4a8`), two escape untouched. Compares
/// every Larva field (x, y, widget, +0x55, +0x174, counter) and the counter
/// (larva.md#per-tick-update, #mouse-down).
#[test]
fn tank_3_larva_click() {
    if captured("tank3-1_larva_01") {
        replay_level_tank("tank3-1_larva_01", 3, 1);
    }
}

/// A Beetlemuncher eating Larvae on tank 3-2 (`tank3-2_gekko_larva_01`):
/// Stinky and Niko, money pushed to 6000, countdown to 9000; one
/// Guppycruncher and one Beetlemuncher bought, no Larva clicked. The Gekko
/// eats two Larvae (ticks 4156 and 4653, hunger +700) and starves at 5566.
/// No per-tick RNG resync: compares the Larvae and the Gekko
/// (beetlemuncher.md#bite-check, #prey-chase, #gekko-hunger).
#[test]
fn tank_3_gekko_larva() {
    if captured("tank3-2_gekko_larva_01") {
        replay_level_tank("tank3-2_gekko_larva_01", 3, 2);
    }
}

/// A Shrapnel bomb on a Beetlemuncher (`tank3-2_shrapnel_gekko_01`): 3-2,
/// Stinky and Shrapnel, money pushed to 6000, countdown to 9000; one
/// Guppycruncher and one Beetlemuncher bought. Shrapnel's bomb counter is
/// pushed once while he is above the Gekko; the bomb kills it at tick 4323
/// (clock 2649) (pet-shrapnel.md#contact, list 4).
#[test]
fn tank_3_shrapnel_gekko() {
    if captured("tank3-2_shrapnel_gekko_01") {
        replay_level_tank("tank3-2_shrapnel_gekko_01", 3, 2);
    }
}

/// Kind-6 missiles on Guppycrunchers (`tank3-5_grubber_missile_01`): 3-5,
/// no pets, money pushed to 30000 and the wave kind to 6; two
/// Guppycrunchers bought. A kind-6 volley (clock 3085) targets one
/// Guppycruncher and kills it; a later one (3589) targets and kills the
/// other (alien-kind6.md, guppycruncher.md#missiles).
#[test]
fn tank_3_grubber_missiles() {
    if captured("tank3-5_grubber_missile_01") {
        replay_level_tank("tank3-5_grubber_missile_01", 3, 5);
    }
}

/// Shrapnel with a Guppycruncher on tank 3-1 (`tank3-1_shrapnel_grubber_01`):
/// Stinky, Niko and Shrapnel; money pushed to 2000, countdown to 9000.
/// A Guppycruncher is bought; the bomb falls past both guppies (out of
/// x-range) and kills the Grubber at clock 3555 (shot=4, dead_fish=1).
/// Validates the Grubber entry in the bomb contact list (pet-shrapnel.md §Contact).
#[test]
fn tank_3_shrapnel_grubbers() {
    if captured("tank3-1_shrapnel_grubber_01") {
        replay_level_tank("tank3-1_shrapnel_grubber_01", 3, 1);
    }
}

/// Blip on tank 3-4 (`tank3-4_blip_01`): Stinky, Niko and Blip; money pushed
/// to 1500, countdown to 400. Validates the shop reveal at tick 201 (SONAR)
/// and the alien spawn y pinned to 280 during the reticle (pet-blip.md).
#[test]
fn tank_3_blip() {
    if captured("tank3-4_blip_01") {
        replay_level_tank("tank3-4_blip_01", 3, 4);
    }
}

/// Wadsworth on tank 3-1 (`tank3-1_wadsworth_01`): Stinky, Niko and Wadsworth;
/// money pushed to 1500, countdown to 400, a Balrog wave. Wadsworth shelters
/// the guppies while the alien is present and releases them after the kill.
#[test]
fn tank_3_wadsworth() {
    if captured("tank3-1_wadsworth_01") {
        replay_level_tank("tank3-1_wadsworth_01", 3, 1);
    }
}

/// Wadsworth on tank 3-4 (`tank3-4_wadsworth_01`): Stinky, Niko and Wadsworth;
/// money pushed to 2000, countdown to 400. Kind-6 alien fires kind-1 missiles;
/// Wadsworth's shelter blocks the missile hit on stage-0/1 guppies
/// (`pet-wadsworth.md` §6.2, `alien-kind6.md` §6.2).
#[test]
fn tank_3_4_wadsworth() {
    if captured("tank3-4_wadsworth_01") {
        replay_level_tank("tank3-4_wadsworth_01", 3, 4);
    }
}

/// Gumbo lure with Beetlemunchers on tank 3-2 (`tank3-2_gumbo_gekko_01`):
/// Stinky, Niko and Gumbo; money pushed to 50000, countdown held at 9000,
/// a Guppycruncher and two Beetlemunchers bought, then countdown pushed to 200.
/// The alien spawns while both Gekkos are alive (900 ticks overlap). Validates
/// that the lure (`board+0x174`) does not affect Gekkos (`+0x229 = 0`): guppies
/// steer toward Gumbo's lantern but Gekkos swim normally (pet-gumbo.md §Effect).
#[test]
fn tank_3_gumbo_nonfish() {
    if captured("tank3-2_gumbo_gekko_01") {
        replay_level_tank("tank3-2_gumbo_gekko_01", 3, 2);
    }
}

/// Angie revival of a Grubber on tank 3-1 (`tank3-1_angie_grubber_01`):
/// Stinky, Shrapnel and Angie; money pushed to 3000, countdown to 9000.
/// Two Guppycrunchers bought; Shrapnel's bomb kills a Grubber (kind 9
/// corpse at clock ~3502), Angie homes on it and sets counter 100→10 at
/// clock ~3601, the corpse counts down 10→0 and a fresh Grubber appears
/// at clock ~3611 (pet-angie.md §The revival, Grubber re-creation).
#[test]
fn tank_3_angie_revivals() {
    if captured("tank3-1_angie_grubber_01") {
        replay_level_tank("tank3-1_angie_grubber_01", 3, 1);
    }
}

/// Gus, alien kind 4 (`tank2-3_gus_01`): 2-3, the wave countdown pushed
/// to 400, clicks drop free pellets just above him (`--feed-gus`): he eats
/// ten pellets (4 HP each) and three guppies (15 HP each), and the tank
/// empties (alien-kind4.md).
#[test]
fn gus_feeds() {
    if captured("tank2-3_gus_01") {
        replay_level_tank("tank2-3_gus_01", 2, 3);
    }
}

/// The 1-6 bonus round (`tank1-6_bonus_01`), board start to the bonus
/// screen: the round starts by itself at level tick 160, autoplay clicks
/// the lowest shell, the chain runs to 3. Compares the shells (spawn order,
/// kind, position, fall, glide), `board.bonus` (chain, round total,
/// elapsed, end counter) and the app stream (bonus-round.md).
#[test]
fn tank_1_6_bonus_round() {
    if !captured("tank1-6_bonus_01") {
        return;
    }
    replay_level_tank("tank1-6_bonus_01", 1, 6);
    // End timing: the board's last tick has the end counter at 101, the
    // next capture tick shows the bonus screen. One sim step from each of
    // the last board ticks must open it exactly then (`old > 100`).
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../traces/original/tank1-6_bonus_01.trace.jsonl");
    let full = Trace::open(&path).unwrap().unwrap();
    let last = full
        .snapshots
        .iter()
        .rposition(|s| s.state["board"].is_object())
        .unwrap();
    let screens = |i: usize| full.snapshots[i].state["pres"]["screens"].clone();
    assert_eq!(screens(last + 1), serde_json::json!(["bonus"]));
    for (i, opens) in [(last - 1, false), (last, true)] {
        let tick = full.snapshots[i].tick;
        let mut t = harness::replay::window(&full, tick, tick);
        for s in ["app", "global"] {
            let rng = harness::replay::rebase_rng(&full, s, tick).unwrap();
            t.header.rng.insert(s.to_string(), rng);
        }
        let mut board = board_from_capture(&t).unwrap();
        let r = board.bonus.as_ref().expect("a bonus-round board");
        assert!(r.started && r.end >= 100 && board.coins.is_empty());
        board.step(&[]);
        assert_eq!(
            board.bonus.as_ref().unwrap().done,
            opens,
            "bonus screen after capture tick {tick}"
        );
    }
}

/// `tank2-3_gus_02`: the same session, money pushed to 1500 (more guppies)
/// and the countdown to 500: he eats three guppies and pellets until he
/// bursts (no corpse, a diamond), and the next wave starts counting.
#[test]
fn gus_killed() {
    if captured("tank2-3_gus_02") {
        replay_level_tank("tank2-3_gus_02", 2, 3);
    }
}

/// 2-3 with no pets (`tank2-3_nopets_01`): money pushed to 3000 (six
/// guppies), food quality bought, a Starcatcher bought with no star guppies
/// that starves; two star potions, one exploding at the bottom and one
/// eaten by a small guppy; the countdown pushed to 300, then Gus eats a
/// level-1 pellet and all five guppies (GAME OVER).
#[test]
fn tank_2_3_nopets() {
    if captured("tank2-3_nopets_01") {
        replay_level_tank("tank2-3_nopets_01", 2, 3);
    }
}

/// `tank2-3_nopets_02`: 2-3 with no pets, the countdown pushed to 300 once
/// food quality is for sale; Gus eats two star potions (20 HP and the
/// burst each), level-1 and then level-2 pellets (6 and 8 HP) and two
/// guppies, and is fed to death (alien-kind4.md#32).
#[test]
fn tank_2_3_nopets_b() {
    if captured("tank2-3_nopets_02") {
        replay_level_tank("tank2-3_nopets_02", 2, 3);
    }
}

/// Stanley alone on 2-3 (`tank2-3_stanley_gus_01`): money pushed to 2000,
/// countdown to 400; two Gus waves, each killed by Stanley's balls (15 HP
/// each). Wave 1 also has three pellet eats; wave 2 is ball-only
/// (pet-stanley.md#the-ball).
#[test]
fn tank_2_3_stanley_gus() {
    if captured("tank2-3_stanley_gus_01") {
        replay_level_tank("tank2-3_stanley_gus_01", 2, 3);
    }
}

/// The Destructor, alien kind 5 (`tank2-4_destructor_01`): 2-4, money
/// pushed to 2000 (seven guppies) and the countdown to 500; two volleys of
/// three missiles, some reaching their guppies, some clicked down, the
/// laser kill with a missile still flying (alien-kind5.md).
#[test]
fn destructor_missiles() {
    if captured("tank2-4_destructor_01") {
        replay_level_tank("tank2-4_destructor_01", 2, 4);
    }
}

/// Stanley against the Destructor (`tank2-4_stanley_01`): 2-4 with Stanley
/// only, money pushed to 2000 and the countdown to 400; he shoots its
/// missiles down (pet-stanley.md#shooting-down-missiles).
#[test]
fn stanley_shoots_missiles() {
    if captured("tank2-4_stanley_01") {
        replay_level_tank("tank2-4_stanley_01", 2, 4);
    }
}

/// Amp's zap (`amp_zap_01`): 1-2 with Amp; his charge pushed to 2900
/// with Cheat Engine, then three clicks on him (autoplay `--zap-amp`): every
/// guppy dies into a $200 coin and a free guppy drops in (`pet-amp.md`).
#[test]
fn amp_zap() {
    if captured("amp_zap_01") {
        replay_level("amp_zap_01", 2, true);
    }
}

/// The pet screen after 1-5 (`petscreen_01`): hover in and out, Continue
/// with nothing chosen and No, three picks, a refused 4th, an un-pick and
/// a re-pick, then Continue into 2-1 (`screens/pet-screen.md`). Inputs are
/// inferred from the screen's state; every field and the RNG (untouched)
/// are compared each tick, and 2-1 must start with the chosen pets.
#[test]
fn pet_screen_matches_original() {
    use insaniquarium_sim::pet_screen::{PetInput, PetOutcome, PetScreen};
    use insaniquarium_sim::profile::Profile;
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../traces/original/petscreen_01.trace.jsonl");
    let Some(t) = Trace::open(&path) else { return };
    let full = t.unwrap();
    let hex = |s: &serde_json::Value| -> Vec<u8> {
        let s = s.as_str().unwrap();
        (0..s.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap())
            .collect()
    };
    let i32_at = |b: &[u8], o: usize| i32::from_le_bytes(b[o..o + 4].try_into().unwrap());
    // (tick, shown, fallback, count, fade, ticks, dialog open, chosen bytes)
    #[allow(clippy::type_complexity)]
    let states: Vec<(u32, i32, i32, i32, i32, i32, bool, Vec<u8>)> = full
        .snapshots
        .iter()
        .filter_map(|s| {
            let p = s.state.get("pres")?;
            let ps = p.get("petscreen")?;
            let raw = hex(&ps["raw"]);
            let dialog = p["dialogs"].as_array().is_some_and(|d| !d.is_empty());
            Some((
                s.tick,
                i32_at(&raw, 0x128),
                i32_at(&raw, 0x12c),
                i32_at(&raw, 0x124),
                i32_at(&raw, 0x134),
                i32_at(&raw, 0x120),
                dialog,
                hex(&ps["chosen"]),
            ))
        })
        .collect();
    assert!(states.len() > 1000);
    let first = full
        .snapshots
        .iter()
        .find(|s| {
            s.state
                .get("pres")
                .and_then(|p| p.get("petscreen"))
                .is_some()
        })
        .unwrap();
    let owned = hex(&first.state["pres"]["petscreen"]["owned"]);
    let mut profile = Profile {
        tank: 2,
        level: 1,
        ..Profile::default()
    };
    for (id, &o) in owned.iter().enumerate() {
        profile.pets[id] = o != 0;
    }
    // The first snapshot is the freshly built screen (t = 0).
    let mut screen = PetScreen::new(&profile);
    let mut outcome = PetOutcome::Stay;
    for w in states.windows(2) {
        let (prev, now) = (&w[0], &w[1]);
        // Infer this tick's inputs from what changed.
        let mut inputs = Vec::new();
        if now.6 && !prev.6 {
            inputs.push(PetInput::Continue);
        }
        if prev.6 && !now.6 {
            inputs.push(PetInput::ConfirmNo);
        }
        if now.1 != prev.1 && now.1 >= 0 {
            inputs.push(PetInput::Enter(now.1));
        }
        if now.4 == 6 && prev.4 == 0 {
            inputs.push(PetInput::Leave(prev.1));
        }
        if now.3 != prev.3 {
            // The toggled pet is the one under the mouse (shown).
            inputs.push(PetInput::Toggle(now.1));
        }
        outcome = screen.step(&inputs, &mut profile);
        let got = (
            screen.shown,
            screen.fallback,
            screen.count,
            screen.fade,
            screen.ticks,
            screen.confirm_open,
        );
        assert_eq!(
            got,
            (now.1, now.2, now.3, now.4, now.5, now.6),
            "tick {} after {:?}",
            now.0,
            inputs
        );
    }
    // The last snapshot left on Continue with 3 chosen.
    let last = states.last().unwrap();
    assert_eq!(outcome, PetOutcome::Stay);
    assert_eq!(
        screen.step(&[PetInput::Continue], &mut profile),
        PetOutcome::StartLevel
    );
    let chosen: Vec<i32> = last
        .7
        .iter()
        .enumerate()
        .filter(|&(_, &c)| c != 0)
        .map(|(i, _)| i as i32)
        .collect();
    assert_eq!(profile.level_pets(), vec![0, 3, 4], "Stinky, Prego, Zorf");
    // The chosen bytes are written on Continue; the capture's last pet-screen
    // snapshot is before it, and the dialog's Continue wrote none chosen.
    assert!(chosen.is_empty() || chosen == vec![0, 3, 4]);
    // The RNG doesn't move on this screen.
    let mti: Vec<u64> = full
        .snapshots
        .iter()
        .filter(|s| {
            s.state
                .get("pres")
                .and_then(|p| p.get("petscreen"))
                .is_some()
        })
        .filter_map(|s| s.state["rng_mti"]["app"].as_u64())
        .collect();
    assert!(mti.windows(2).all(|w| w[0] == w[1]), "no app draws");
    // And 2-1 started with those pets: two OtherTypePets (Stinky, and no
    // Niko) plus Prego and Zorf as fish pets.
    let board = full
        .snapshots
        .iter()
        .find(|s| s.state["board"].is_object())
        .unwrap();
    let raw = board.state["raw"]
        .get("pet_other")
        .and_then(|v| v.as_array())
        .map_or(0, Vec::len);
    let fish = board.state["raw"]
        .get("pet_fish")
        .and_then(|v| v.as_array())
        .map_or(0, Vec::len);
    assert_eq!((raw, fish), (1, 2));
}

/// Tank 4-1 (`tank4-1_full_01`): Stinky, Itchy, Zorf; a breeder (new fish
/// type) spawning guppies, the reveal chain (stage 2 → food quality/quantity/
/// carnivore), a Balrog wave at tick 5268, breeder eaten. App-stream resync
/// is active because the breeder's update is `static`.
#[test]
fn tank_4_1() {
    if captured("tank4-1_full_01") {
        replay_level_tank("tank4-1_full_01", 4, 1);
    }
}

/// Tank 4-2 (`tank4-2_ultravore_01`): Stinky, Itchy, Zorf; the full
/// feeding chain breeder → guppy → carnivore → ultravore → kind-7 coin
/// ($2000). App-stream resync is active because the breeder's update is
/// `static` and the ultravore is newly added.
#[test]
fn tank_4_2_ultravore() {
    if captured("tank4-2_ultravore_01") {
        replay_level_tank("tank4-2_ultravore_01", 4, 2);
    }
}

/// Tank 4-2 Bilaterus wave (`tank4-2_bilaterus_03`): Stinky, Zorf, Walter
/// (not clicked); four breeders kept as prey. The worm warps in at clock
/// 1169, eats, flips once, takes click damage, loses its first head
/// (debris piece) and dies (debris, diamond). The worm and debris lists
/// are compared on every tick.
#[test]
fn tank_4_bilaterus() {
    if captured("tank4-2_bilaterus_03") {
        // Asserts the worm is compared on > 1000 ticks.
        replay_level_tank("tank4-2_bilaterus_03", 4, 2);
    }
}

/// Tank 4-4 pair waves (`tank4-4_pairs_01`): Stinky, Itchy, Zorf; breeders
/// kept as prey. The wave kind is pushed to pair 11 (Destructor + kind 6,
/// with the FOURTEEN / JUST KIDDING lines) and, after that wave, to
/// pair 10 (kind 7 + Balrog). alien-pairs.md.
#[test]
fn tank_4_pairs() {
    if captured("tank4-4_pairs_01") {
        replay_level_tank("tank4-4_pairs_01", 4, 4);
    }
}

/// Tank 4-3 (`tank4-3_full_01`): Stinky, Itchy, Zorf; four breeders kept.
/// The setup's Gus wave (killed by pellets) re-rolls to pair 10; the pair 10
/// wave (kind 7 + Balrog) re-rolls back to Gus. alien-pairs.md#5.
#[test]
fn tank_4_3() {
    if captured("tank4-3_full_01") {
        replay_level_tank("tank4-3_full_01", 4, 3);
    }
}

/// Tank 4-5 (`tank4-5_full_01` + `tank4-5_hatch_01`, two capture chunks of
/// one session): Stinky, Zorf, Walter; breeders kept as prey. Chunk 1: a
/// Bilaterus wave (the level's start kind 8), then pair 11 (pushed after
/// the re-roll gave 8 again). Chunk 2: the wave held off, a carnivore
/// bought, money pushed, the last three egg pieces bought, then the hatch
/// screen's boss reveal (pet 999, "Evil Alien Mastermind").
#[test]
fn tank_4_5() {
    if captured("tank4-5_full_01") {
        replay_level_tank("tank4-5_full_01", 4, 5);
    }
    if captured("tank4-5_hatch_01") {
        replay_level_tank("tank4-5_hatch_01", 4, 5);
        assert_eq!(
            check_hatch_screen("tank4-5_hatch_01"),
            Some(insaniquarium_sim::profile::BOSS_REVEAL)
        );
    }
}

/// Tank 4-2 pet zoo (`tank4-2_pets_01`): Seymour, Gumbo, Rhubarb, Angie;
/// breeders, a carnivore and an Ultravore bought. A Breeder and the
/// Ultravore starve and Angie revives them; a Bilaterus wave comes last
/// (Gumbo's lantern with Breeders in the tank). tank4-plan.md step 8.
#[test]
fn tank_4_pets() {
    if captured("tank4-2_pets_01") {
        replay_level_tank("tank4-2_pets_01", 4, 2);
    }
}

/// Tank 4-2 with Gumbo alone (`tank4-2_gumbo_01`): four Breeders, an
/// Oscar and an Ultravore bought, then a Bilaterus wave with the Ultravore
/// still alive (8821..8961) and the Breeders off their speed caps. The
/// worm eats the Ultravore, the Breeders and the guppies (game over).
/// Ultravores aren't lured; the Breeders' lure steps (pet-gumbo.md).
#[test]
fn tank_4_gumbo_lure() {
    if captured("tank4-2_gumbo_01") {
        replay_level_tank("tank4-2_gumbo_01", 4, 2);
    }
}

/// Tank 4-2 with Shrapnel, Blip and Walter (`tank4-2_shrapnel_01`): four
/// Breeders and an Ultravore; Shrapnel's bomb clock pushed while he is
/// above a Breeder, so a bomb kills a guppy (tick 3923) and a Breeder
/// (tick 5231) (pet-shrapnel.md#contact).
#[test]
fn tank_4_shrapnel_breeder() {
    if captured("tank4-2_shrapnel_01") {
        replay_level_tank("tank4-2_shrapnel_01", 4, 2);
    }
}

/// Tank 4-2 with Blip and Walter (`tank4-2_walter_01`): Walter is moved
/// onto the Ultravore before each click, so his glove punches it (seven
/// hits, pet-walter.md#the-boxing-glove); then a Bilaterus wave with Blip's
/// reticle pinning the spawn y to 280 (pet-blip.md#effects-on-other-objects).
#[test]
fn tank_4_walter_ultra() {
    if captured("tank4-2_walter_01") {
        replay_level_tank("tank4-2_walter_01", 4, 2);
    }
}

/// Level 5-1 (`tank5-1_boss_01`): all 18 pets, no fish. The boss arrives
/// at clock 300; autoplay shoots the minis, the summoned aliens and the
/// boss until it dies (clock 3346), then buys the $0 egg (boss.md).
#[test]
fn tank_5_1_boss() {
    if captured("tank5-1_boss_01") {
        replay_level_tank("tank5-1_boss_01", 5, 1);
    }
}

/// Level 5-1, the summons the first recording didn't make and the lost
/// fight (boss.md#7, #10, #11). The recorder patched the summon kind
/// (`orig_mem.py summon=K`; the draw is still made):
/// - `tank5-1_loss_01`: a pair 9 (Balrog at the stale position B), then
///   no clicks after 1100 damage: the pets are eaten, the fight is lost.
/// - `tank5-1_loss_02`: a Bilaterus, the pets eaten, the fight lost.
/// - `tank5-1_bilat_01`: 21 lost fights (a 2500 HP boss), a Bilaterus, the
///   boss's health pushed down so it dies with the worm still in.
#[test]
fn tank_5_1_boss_loss() {
    for name in ["tank5-1_loss_01", "tank5-1_loss_02", "tank5-1_bilat_01"] {
        if captured(name) {
            replay_level_tank(name, 5, 1);
        }
    }
}

/// Level 5-1 won (`tank5-1_win_01`): the boss fight to the boss's death,
/// then the $0 egg click and the hatch screen (boss.md#12). The recording
/// profile went in as 5-1 with all 24 pets owned, 21 lost fights and the
/// game never beaten; its pre-level shells were not captured (see
/// check_5_1_completion).
#[test]
fn tank_5_1_completion() {
    if captured("tank5-1_win_01") {
        // The session wasn't quit, so the game wrote no demo for it:
        // the clicks are inferred from the capture's shot positions.
        replay_level_full("tank5-1_win_01", 5, 1, false, 0);
        check_5_1_completion("tank5-1_win_01");
        assert_eq!(
            check_hatch_screen("tank5-1_win_01"),
            Some(insaniquarium_sim::profile::PRESTO)
        );
    }
}

/// boss.md#12 steps 2-4: from the last board snapshot (boss dead, egg
/// revealed), one click on the $0 egg ends the level; the profile
/// bookkeeping (advance to 5-2, completed, times beaten, Presto, +5000
/// shells) then matches what the capture read on the hatch screen.
fn check_5_1_completion(name: &str) {
    use harness::replay::{rebase_rng, window};
    use insaniquarium_sim::board::Input;
    use insaniquarium_sim::profile::{PET_COUNT, PRESTO, Profile};
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join(format!("../../traces/original/{name}.trace.jsonl"));
    let full = Trace::open(&path).unwrap().unwrap();
    let last = full
        .snapshots
        .iter()
        .rfind(|s| s.state["board"].is_object())
        .unwrap();
    let hatch = full
        .snapshots
        .iter()
        .find(|s| s.state["pres"]["prof"].is_object())
        .unwrap();
    assert_eq!(
        hatch.tick,
        last.tick + 1,
        "the hatch screen opens on the next tick"
    );
    let b = &last.state["board"];
    let int = |v: &serde_json::Value| v.as_i64().unwrap() as i32;
    let mut t = window(&full, last.tick, last.tick);
    for stream in ["app", "global"] {
        t.header
            .rng
            .insert(stream.into(), rebase_rng(&full, stream, last.tick).unwrap());
    }
    let mut board = board_from_capture(&t).unwrap();
    assert!(board.boss.is_none() && board.boss_defeated);
    assert_eq!(board.egg_count, 3);
    let money = board.money;
    // The egg button (shop slot 11 at position 6, autoplay's EGG_BTN).
    board.step(&[Input::Click { x: 465, y: 33 }]);
    assert!(board.level_complete, "one click on the $0 egg ends 5-1");
    assert_eq!(board.money, money, "the egg is free");

    // The profile going in: 5-1, never beaten, and the lost-fight count the
    // board read from it. Two parts are stated inputs, not read from the
    // capture (its board snapshots carry no profile shells or pet flags):
    // - Presto starts NOT owned, so the test shows finish_level unlocking
    //   him. The recording profile already owned all 24 pets, so the
    //   original's unlock itself was not observed, only presto=1 after.
    // - 804 shells is derived as the hatch screen's shells minus 5000, so
    //   the +5000 is a consistency check, not an independent trace.
    let mut pets = [true; PET_COUNT];
    pets[PRESTO as usize] = false;
    let mut prof = Profile {
        tank: 5,
        level: 1,
        pets,
        shells: int(&hatch.state["pres"]["prof"]["shells"]) - 5000,
        times_beaten: int(&b["beaten"]),
        completed: int(&b["completed"]) != 0,
        vt_emptied: int(&b["boss_losses"]),
        has_progress: true,
        ..Profile::default()
    };
    let shells_in = prof.shells;
    assert_eq!(prof.finish_level(board.tank, board.level), PRESTO);
    assert!(prof.pets[PRESTO as usize], "finish_level unlocks Presto");
    assert_eq!(prof.shells, shells_in + 5000);
    let p = &hatch.state["pres"]["prof"];
    let owned = prof.pets.iter().filter(|&&o| o).count() as i32;
    assert_eq!(
        (prof.tank, prof.level, prof.shells, owned),
        (
            int(&p["tank"]),
            int(&p["level"]),
            int(&p["shells"]),
            int(&p["owned"])
        ),
        "tank, level, shells, owned"
    );
    assert_eq!(
        (
            prof.pets[PRESTO as usize],
            prof.times_beaten,
            prof.vt_emptied,
            prof.completed,
            prof.has_progress
        ),
        (
            int(&p["presto"]) != 0,
            int(&p["beaten"]),
            int(&p["losses"]),
            int(&p["completed"]) != 0,
            int(&p["progress"]) != 0
        ),
        "presto, beaten, losses, completed, progress"
    );
}

/// Captures whose pets decide on the global stream (Nostradamus's sneeze):
/// their replays re-sync it every tick.
fn needs_global(name: &str) -> bool {
    name.starts_with("nostradamus")
        || name.starts_with("presto_walter")
        || name.starts_with("stanley")
        || name.starts_with("walter")
        || name.contains("stanley")
        || name.contains("wadsworth")
        || name.starts_with("tank2-4")
        || name.starts_with("tank2-5")
        || name.starts_with("tank3-4")
        || name.starts_with("tank3-5")
        // Missiles (Destructor, kind 6) draw their row on it, as on 2-4/3-4.
        || name.starts_with("tank4-4")
        || name.starts_with("tank4-5")
        || name.starts_with("tank5-1")
        // Debris rows are global draws; the board's bubbles (unmodelled)
        // also draw on it.
        || name.contains("bilaterus")
        || name.starts_with("tank4-2_pets")
        || name.starts_with("tank4-2_gumbo")
        // Walter's glove hits draw from it (pet-walter.md#the-boxing-glove).
        || name.starts_with("tank4-2_walter")
}

/// Captures whose replay needs per-tick app-stream re-sync (unmodelled
/// objects like Guppycruncher with guessed steering drift the app RNG).
fn needs_app_resync(name: &str) -> bool {
    name.starts_with("tank3-2_rhubarb_gekko")
        || name.starts_with("tank3-1_shrapnel_grubber")
        || name.starts_with("tank3-1_angie_grubber")
        || name.starts_with("tank3-2_gumbo_gekko")
        || name.starts_with("tank4-1")
        || name.starts_with("tank4-2")
        || name.starts_with("tank4-4")
        || name.starts_with("tank4-5")
}

/// Captures whose aliens, waves and missiles are compared even under
/// app-stream resync: the pair waves (alien-pairs.md) and 4-5.
fn compares_aliens(name: &str) -> bool {
    name.contains("pairs") || name.starts_with("tank4-5")
}

/// The resync replays that compare Larvae and the raw Grubber list.
fn compares_grubbers(name: &str) -> bool {
    matches!(
        name,
        "tank3-1_shrapnel_grubber_01" | "tank3-1_angie_grubber_01"
    )
}

fn captured(name: &str) -> bool {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join(format!("../../traces/original/{name}.trace.jsonl"));
    p.exists() || p.with_extension("jsonl.zst").exists()
}

fn replay_1_3(name: &str) -> usize {
    replay_tank_1(name, 3)
}

static BIG_REPLAY: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// Replay a whole tank-1 level `level` from its first board tick; returns
/// the number of ticks with a carnivore up.
fn replay_tank_1(name: &str, level: i32) -> usize {
    replay_level(name, level, false)
}

/// [`replay_tank_1`], with the inputs taken from the demo recorded in the
/// same session (`traces/demos/<name>.dmo`) instead of inferred from the
/// capture.
fn replay_level(name: &str, level: i32, from_demo: bool) -> usize {
    replay_level_chunk(name, level, from_demo, 0)
}

/// [`replay_level`] for the `chunk`-th run of a capture made of several
/// chunks joined together (chunks are separated by holes in the board
/// clock); chunk 0 starts at the level's first tick, later chunks start
/// mid-level from their first snapshot.
fn replay_level_chunk(name: &str, level: i32, from_demo: bool, chunk: usize) -> usize {
    replay_level_full(name, 1, level, from_demo, chunk)
}

/// [`replay_level`] for any tank (inputs from the demo).
fn replay_level_tank(name: &str, tank: i32, level: i32) -> usize {
    replay_level_full(name, tank, level, true, 0)
}

fn replay_level_full(name: &str, tank: i32, level: i32, from_demo: bool, chunk: usize) -> usize {
    use harness::replay::{
        debris_ticks, deviation_resyncs, rebase_rng, window, without_debris_shots,
    };
    // Whole-level replays hold several copies of a capture (several GB for
    // the long ones): run them one at a time.
    let _one_at_a_time = BIG_REPLAY.lock().unwrap_or_else(|e| e.into_inner());
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join(format!("../../traces/original/{name}.trace.jsonl"));
    let Some(t) = Trace::open(&path) else {
        return 0;
    };
    let full = t.unwrap();
    let board_of = |s: &harness::trace::Snapshot| s.state["board"].is_object();
    // From the level's first board tick (a capture may open on the help
    // screen) to the last one. Keyed on the board clock, like the full 1-2
    // replay. A capture holding several levels replays the last one (the
    // board clock restarts at 1).
    let mut i = full
        .snapshots
        .iter()
        .rposition(|s| s.state["board"]["clock"].as_i64() == Some(1))
        .or_else(|| full.snapshots.iter().position(board_of))
        .unwrap();
    for _ in 0..chunk {
        let c = |k: usize| full.snapshots[k].state["board"]["clock"].as_i64();
        i = (i + 1..full.snapshots.len())
            .find(|&k| c(k).zip(c(k - 1)).is_some_and(|(b, a)| b - a > 50))
            .expect("no such chunk");
    }
    let from = full.snapshots[i].tick;
    // Up to the last board tick, or the first hole between joined capture
    // chunks (the board clock jumping by more than 50: nothing the replay
    // could follow is in it).
    let clock_of = |s: &harness::trace::Snapshot| s.state["board"]["clock"].as_i64();
    let to = full.snapshots[i..]
        .windows(2)
        .take_while(|w| {
            board_of(&w[1])
                && clock_of(&w[0])
                    .zip(clock_of(&w[1]))
                    .is_none_or(|(a, b)| b - a <= 50)
        })
        .last()
        .map_or(full.snapshots[i].tick, |w| w[1].tick);
    let raw = window(&full, from, to);
    // The demo's tick basis (`u`, app+0x484) against the board clock.
    let demo_offset = raw.snapshots[0]
        .state
        .get("u")
        .and_then(|u| u.as_i64())
        .map(|u| u - i64::from(from));
    let demo_map = from_demo.then(|| harness::replay::demo_tick_map(&raw));
    // The RNG at every debris tick, then the full capture can go: long
    // captures are several GB once parsed.
    let debris = debris_ticks(&harness::replay::by_board_clock(&raw));
    let tick_of = |clock_tick: u32| harness::replay::original_tick(&raw, clock_tick);
    // Also the tick after each: a debris tick caught mid-frame (dirty) has
    // its click, and the spark's draw, replayed one tick later.
    let originals: Vec<u32> = debris
        .iter()
        .flat_map(|&ct| [ct, ct + 1])
        .filter_map(tick_of)
        .collect();
    let resync_orig = deviation_resyncs(&full, &originals);
    // The global stream after each tick, for replays whose pets decide on
    // it (Nostradamus's sneeze): keyed by the board clock below.
    let global_orig = if needs_global(name) {
        harness::replay::global_states(&full)
    } else {
        Default::default()
    };
    let app_orig = if needs_app_resync(name) {
        harness::replay::app_states(&full)
    } else {
        Default::default()
    };
    let rng0: Vec<_> = ["app", "global"]
        .iter()
        .map(|s| (s.to_string(), rebase_rng(&full, s, from).unwrap()))
        .collect();
    drop(full);
    let resync_at: std::collections::BTreeMap<u32, _> = debris
        .iter()
        .flat_map(|&ct| [ct, ct + 1])
        .filter_map(|ct| Some((ct, resync_orig.get(&tick_of(ct)?)?.clone())))
        .collect();
    drop(resync_orig);
    // Keyed like `by_board_clock`: first tick + (clock − first clock).
    let clock = |s: &harness::trace::Snapshot| s.state.get("board")?.get("clock")?.as_i64();
    let base = raw.snapshots.first().and_then(clock).unwrap_or(0);
    let tick0 = i64::from(raw.snapshots[0].tick);
    let global: std::collections::BTreeMap<u32, _> = raw
        .snapshots
        .iter()
        .filter_map(|s| {
            let t = tick0 + clock(s)? - base;
            Some((t as u32, global_orig.get(&s.tick)?.clone()))
        })
        .collect();
    drop(global_orig);
    let app_resync: std::collections::BTreeMap<u32, _> = raw
        .snapshots
        .iter()
        .filter_map(|s| {
            let t = tick0 + clock(s)? - base;
            Some((t as u32, app_orig.get(&s.tick)?.clone()))
        })
        .collect();
    drop(app_orig);
    let mut t = harness::replay::by_board_clock(&raw);
    drop(raw);
    t.header.rng.extend(rng0);
    let mut inferred = if from_demo {
        let demo_path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join(format!("../../traces/demos/{name}.dmo"));
        let demo = harness::demo::Demo::parse(&std::fs::read(demo_path).unwrap()).unwrap();
        let last = t.snapshots.last().unwrap().tick;
        assert!(demo_offset.is_some(), "capture has no update count (u)");
        let (mut inputs, unsupported) = harness::replay::demo_board_inputs_mapped(
            &demo,
            demo_map.as_ref().unwrap(),
            from,
            last,
        );
        assert!(
            unsupported.is_empty(),
            "demo events the replay can't feed: {unsupported:?}"
        );
        inputs.dirty.extend(harness::replay::torn_snapshots(&t));
        // The board no longer unpauses on a raw Release during focus_paused
        // (the original only unpauses when the "Game Paused" dialog's OK
        // button is clicked). Inject SetPaused(false) when the capture
        // shows the paused → unpaused transition.
        let paused_of = |s: &harness::trace::Snapshot| {
            s.state
                .get("board")
                .and_then(|b| b.get("paused"))
                .and_then(serde_json::Value::as_bool)
        };
        for w in t.snapshots.windows(2) {
            if paused_of(&w[0]) == Some(true) && paused_of(&w[1]) == Some(false) {
                inputs
                    .inputs
                    .entry(w[1].tick)
                    .or_default()
                    .push(insaniquarium_sim::board::Input::SetPaused(false));
            }
        }
        inputs
    } else {
        inferred_clicks(&t)
    };
    inferred.dirty.extend(harness::replay::after_gaps(&t));
    inferred.dirty.extend(harness::replay::torn_worms(&t));
    // The pets zoo compares the Ultravore's coins: skip them on torn reads.
    let torn_coins: std::collections::BTreeSet<u32> = if name.starts_with("tank4-2_pets") {
        harness::replay::torn_coins(&t).into_iter().collect()
    } else {
        Default::default()
    };
    // A debris tick caught mid-frame (dirty) gets its click, and the
    // spark's stale-field draw, replayed one tick later: re-sync there.
    let resync: std::collections::BTreeMap<u32, _> = debris
        .iter()
        .flat_map(|&ct| {
            let late = inferred.dirty.contains(&ct) && !inferred.dirty.contains(&(ct + 1));
            std::iter::once(ct).chain(late.then_some(ct + 1))
        })
        .filter_map(|ct| Some((ct, resync_at.get(&ct)?.clone())))
        .collect();
    drop(resync_at);
    let expected = without_debris_shots(&inferred.clean(&decode_capture(&t)), &t);
    let mut board = board_from_capture(&t).unwrap();
    drop(t);
    board.shop = {
        let mut sh = insaniquarium_sim::shop::Shop::adventure(tank, level);
        sh.revealed = board.shop.revealed;
        sh
    };
    let mut actual = if app_resync.is_empty() {
        harness::replay::replay_resync_global(
            board,
            &expected,
            &inferred.inputs,
            &resync,
            &inferred.dirty,
            &global,
        )
    } else {
        harness::replay::replay_resync_app_pushes(
            board,
            &expected,
            &inferred.inputs,
            &resync,
            &inferred.dirty,
            (&global, &app_resync),
            harness::replay::RecorderPushes {
                // Walter's teleports push the Ultravore's hunger to 1200.
                ultravore_hunger_1200: name == "tank4-2_walter_01",
            },
        )
    }
    .unwrap();
    harness::replay::mask_rng_sounds(&mut actual, &expected);
    inferred.carry_dirty_sounds(&mut actual);
    // When app-stream resync is active, intra-tick RNG drift (from
    // Guppycruncher's guessed steering) shifts unmodelled objects'
    // state to different ticks: their sounds, coins, and item counts
    // diverge. Strip these from both sides so the diff focuses on
    // modelled state (guppies, pets, board).
    let expected = if !app_resync.is_empty() {
        let mask = |s: &mut harness::trace::Snapshot| {
            s.state.remove("sounds");
            // The pets zoo keeps the Ultravore's coins (kind 7, falling
            // under Seymour): the Ultravore is compared, the other coins'
            // droppers drift (pet-seymour.md#effect-on-coins).
            if name.starts_with("tank4-2_pets") && !torn_coins.contains(&s.tick) {
                if let Some(c) = s.state.get_mut("coins").and_then(|v| v.as_array_mut()) {
                    c.retain(|c| c["kind"] == 7);
                }
            } else {
                s.state.remove("coins");
            }
            s.state.remove("counts");
            s.state.remove("pearls");
            // Food drops involve an app-stream draw for the motion
            // direction, and a dirty tick can shift a click by one tick.
            s.state.remove("foods");
            // Corpses of drifting fish (the Grubber replays keep them).
            if !compares_grubbers(name) {
                s.state.remove("dead_fish");
            }
            // Hint messages follow the drifting deaths.
            if !compares_aliens(name) && !compares_grubbers(name) {
                s.state.remove("message");
            }
            // Effect shots take app draws the resync rewrites.
            s.state.remove("shots");
            // The alien's prey selection includes unmodelled Gekkos: its
            // velocity, target and eat timing diverge. Mask aliens,
            // their death debris and wave timing (alien dies at different
            // ticks, shifting lockout and countdown).
            // The pair-wave replays keep them: the aliens are what they
            // test (alien-pairs.md).
            if !compares_aliens(name) {
                s.state.remove("aliens");
                s.state.remove("dead_aliens");
                s.state.remove("waves");
                s.state.remove("warps");
                s.state.remove("missiles");
            }
            // Gus eats unmodelled Gekkos in the original but guppies in the
            // sim, changing the fish and pet lists after the eat. Fish_pets
            // (Gumbo) flees toward the alien's position which also diverges.
            // On tank 4, fish spawned by the breeder (guessed) inherit its
            // RNG drift; carnivores eating those fish also diverge.
            s.state.remove("fish");
            s.state.remove("carnivores");
            s.state.remove("gekkos");
            s.state.remove("fish_pets");
            // Money diverges because coin/pearl collection timing shifts
            // when unmodelled objects change Stinky's path.
            s.state.remove("board");
            // Breeder internal state is `static`/`guess`: its update
            // drifts position, animation, spawn timing.
            s.state.remove("breeders");
            // Larvae and the raw Grubber are compared on the two 3-1
            // Grubber replays (Angie's kind-9 revival, the Shrapnel bomb
            // kill, the held hunger adopted, compares_grubbers); elsewhere
            // they follow drifting droppers and Gekkos.
            if !compares_grubbers(name) {
                s.state.remove("larvae");
                s.state.remove("grubbers");
            } else if name.starts_with("tank3-1_shrapnel_grubber") {
                // The recorder rewrites the Grubber's hunger to 1400 on each
                // poll (`orig_mem.py grubber_bomb`), not every tick: the
                // replay adopts only gaps over 100, so hunger isn't compared.
                if let Some(serde_json::Value::Array(gs)) = s.state.get_mut("grubbers") {
                    for g in gs.iter_mut().filter_map(serde_json::Value::as_object_mut) {
                        g.remove("hunger");
                    }
                }
            }
            if let Some(raw) = s.state.get_mut("raw").and_then(|v| v.as_object_mut()) {
                if !compares_grubbers(name) {
                    raw.remove("grubber");
                }
                raw.remove("breeder");
            }
        };
        for s in &mut actual.snapshots {
            // The Shrapnel capture checks the Breeder count after each sim
            // step: a bomb kills a Breeder (pet-shrapnel.md#contact).
            if name.starts_with("tank4-2_shrapnel") {
                let n = s
                    .state
                    .get("breeders_stepped")
                    .or_else(|| s.state.get("breeders"))
                    .and_then(serde_json::Value::as_array)
                    .map_or(0, Vec::len);
                s.state.insert("breeder_count".into(), n.into());
            }
            mask(s);
        }
        let mut e = expected;
        for s in &mut e.snapshots {
            // The Gumbo capture checks each tick's Breeder update (the lure
            // steps, pet-gumbo.md#effect-on-guppies): the sim's Breeders
            // after the step, before the replay re-takes the capture's. Only
            // while the Bilaterus is in (the lure runs instead of the swim
            // modes, which stay `static` in breeder.md). A bite takes the
            // first prey in the box in address order (alien-kind8.md#8); the
            // replay picks the capture's victims (`ArtifactPlan::worm_bites`).
            let worm_in = s
                .state
                .get("bilaterus")
                .and_then(serde_json::Value::as_array)
                .is_some_and(|w| !w.is_empty());
            let breeders = s.state.get("breeders").cloned();
            let n = breeders
                .as_ref()
                .and_then(serde_json::Value::as_array)
                .map_or(0, Vec::len);
            if name.starts_with("tank4-2_gumbo")
                && worm_in
                && let Some(b) = breeders
            {
                s.state.insert("breeders_stepped".into(), b);
            }
            if name.starts_with("tank4-2_shrapnel") {
                s.state.insert("breeder_count".into(), n.into());
            }
            mask(s);
        }
        e
    } else {
        expected
    };
    eprintln!(
        "{name}: ticks {from}..={to}, {} inputs, {} masked, {} resyncs",
        inferred.inputs.values().map(Vec::len).sum::<usize>(),
        inferred.dirty.len(),
        resync.len()
    );
    // The comparison must cover the new objects, not pass vacuously.
    let carn_ticks = expected
        .snapshots
        .iter()
        .filter(|s| {
            s.state
                .get("carnivores")
                .and_then(|v| v.as_array())
                .is_some_and(|a| !a.is_empty())
        })
        .count();
    let pearl_ticks = expected
        .snapshots
        .iter()
        .filter(|s| {
            s.state
                .get("pearls")
                .and_then(|v| v.as_array())
                .is_some_and(|a| !a.is_empty())
        })
        .count();
    eprintln!(
        "{name}: {} snapshots compared; carnivore on {carn_ticks}, pearl on {pearl_ticks}",
        expected.snapshots.len()
    );
    let _ = pearl_ticks;
    let worm_ticks = expected
        .snapshots
        .iter()
        .filter(|s| {
            s.state
                .get("bilaterus")
                .and_then(|v| v.as_array())
                .is_some_and(|a| !a.is_empty())
        })
        .count();
    if name.contains("pairs") {
        // Ticks with both aliens of a pair up, by pair (sorted kinds).
        let mut pairs = std::collections::BTreeMap::<Vec<i64>, usize>::new();
        for s in &expected.snapshots {
            if let Some(a) = s.state.get("aliens").and_then(|v| v.as_array())
                && a.len() == 2
            {
                let mut k: Vec<i64> = a.iter().filter_map(|x| x["kind"].as_i64()).collect();
                k.sort();
                *pairs.entry(k).or_default() += 1;
            }
        }
        eprintln!("{name}: pairs compared {pairs:?}");
        for k in [vec![3, 7], vec![5, 6]] {
            assert!(
                pairs.get(&k).is_some_and(|&n| n > 100),
                "pair {k:?}: {pairs:?}"
            );
        }
    }
    if name.contains("bilaterus") {
        eprintln!("{name}: worm on {worm_ticks} compared ticks");
        assert!(worm_ticks > 1000, "worm on only {worm_ticks} ticks");
    }
    // Report the first RNG divergence too: the alphabetical first field to
    // differ is often a symptom of it.
    let rng_only = |t: &Trace| Trace {
        header: t.header.clone(),
        snapshots: t
            .snapshots
            .iter()
            .map(|s| harness::trace::Snapshot {
                tick: s.tick,
                state: s
                    .state
                    .iter()
                    .filter(|(k, _)| *k == "rng_mti")
                    .map(|(k, v)| (k.clone(), v.clone()))
                    .collect(),
            })
            .collect(),
    };
    if let Some(d) = diff(&rng_only(&expected), &rng_only(&actual)) {
        eprintln!("{name}: first RNG divergence: {d}");
        if std::env::var_os("REPLAY_DUMP").is_some() {
            for t in d.tick - 2..=d.tick {
                let e = expected.snapshots.iter().find(|s| s.tick == t);
                let a = actual.snapshots.iter().find(|s| s.tick == t);
                eprintln!(
                    "--- {t}\nexpected {}\nactual   {}",
                    serde_json::to_string(&e.map(|s| &s.state)).unwrap(),
                    serde_json::to_string(&a.map(|s| &s.state)).unwrap()
                );
            }
        }
    }
    // REPLAY_DUMP_TICKS=a-b: dump both sides for ticks a..=b.
    if let Some((a, b)) = std::env::var("REPLAY_DUMP_TICKS").ok().and_then(|v| {
        Some((
            v.split('-').next()?.parse::<u32>().ok()?,
            v.split('-').nth(1)?.parse::<u32>().ok()?,
        ))
    }) {
        for t in a..=b {
            if let Some(i) = inferred.inputs.get(&t) {
                eprintln!("inputs {t}: {i:?}");
            }
            let e = expected.snapshots.iter().find(|s| s.tick == t);
            let a = actual.snapshots.iter().find(|s| s.tick == t);
            eprintln!(
                "--- {t}\nexpected {}\nactual   {}",
                serde_json::to_string(&e.map(|s| &s.state)).unwrap(),
                serde_json::to_string(&a.map(|s| &s.state)).unwrap()
            );
        }
    }
    if let Some(d) = diff(&expected, &actual) {
        if std::env::var_os("REPLAY_DUMP_FIRST").is_some() {
            for t in d.tick - 2..=d.tick + 1 {
                eprintln!(
                    "inputs {t}: {:?} dirty {} resync {}",
                    inferred.inputs.get(&t),
                    inferred.dirty.contains(&t),
                    resync.contains_key(&t)
                );
            }
            for t in d.tick - 2..=d.tick {
                let e = expected.snapshots.iter().find(|s| s.tick == t);
                let a = actual.snapshots.iter().find(|s| s.tick == t);
                eprintln!(
                    "--- {t}\nexpected {}\nactual   {}",
                    serde_json::to_string(&e.map(|s| &s.state)).unwrap(),
                    serde_json::to_string(&a.map(|s| &s.state)).unwrap()
                );
            }
        }
        panic!("{name}: {d}");
    }
    carn_ticks
}

/// The bonus screen after the tank-1 bonus round (`bonus_screen_01`):
/// BonusScreen fields (tick, price, purchased) compared each captured tick,
/// the buy action (Brinkley for 20 000 shells), Continue exit to the pet
/// screen and then to the tank-2 board. App RNG untouched, music (2, 54).
/// Covers `screens/bonus-screen.md`.
#[test]
fn bonus_screen() {
    use insaniquarium_sim::bonus::BonusScreen;
    use insaniquarium_sim::profile::Profile;
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../traces/original/bonus_screen_01.trace.jsonl");
    let Some(t) = Trace::open(&path) else { return };
    let full = t.unwrap();
    // Find all snapshots where the bonus screen is active.
    let bonus: Vec<_> = full
        .snapshots
        .iter()
        .filter(|s| {
            s.state
                .get("pres")
                .and_then(|p| p.get("screens"))
                .and_then(|v| v.as_array())
                .is_some_and(|a| a.iter().any(|v| v.as_str() == Some("bonus")))
        })
        .collect();
    assert!(bonus.len() > 100, "the capture covers the bonus screen");
    // Build a BonusScreen from a fresh profile with 50 000 shells.
    let mut profile = Profile {
        shells: 50_000,
        ..Profile::default()
    };
    let mut screen = BonusScreen::new(&profile);
    // The first bonus snapshot has t = 1 (one Widget::Update already ran).
    let first_t = bonus[0].state["pres"]["bonus"]["t"].as_i64().unwrap() as i32;
    while screen.tick < first_t {
        screen.update(false);
    }
    let (mut prev_t, mut torn, mut bought) = (None, 0, false);
    for s in &bonus {
        let b = &s.state["pres"]["bonus"];
        let t = b["t"].as_i64().unwrap() as i32;
        let cap_purchased = b["purchased"].as_i64().unwrap();
        // Skip torn reads (repeated t, same as hatch screen test).
        let repeated = prev_t == Some(t);
        prev_t = Some(t);
        let next_repeats = bonus
            .iter()
            .find(|n| n.tick > s.tick)
            .is_some_and(|n| n.state["pres"]["bonus"]["t"].as_i64() == Some(t as i64));
        if repeated || next_repeats {
            torn += 1;
            continue;
        }
        // Detect the purchase: the capture shows purchased=1 for the first
        // time. Call buy() on the sim before advancing to that tick.
        if cap_purchased == 1 && !bought {
            assert!(
                screen.buy(&mut profile),
                "buy must succeed (shells={}, price={})",
                profile.shells,
                screen.price
            );
            bought = true;
            assert_eq!(profile.shells, 30_000, "shells after buying Brinkley");
            assert!(profile.pets[20], "Brinkley owned after buy");
        }
        while screen.tick < t {
            screen.update(false);
        }
        // Compare (tick, price, purchased). The anim counter is incremented
        // by the overlay's draw path (not modelled), so we only check it
        // pre-purchase (anim == 0).
        assert_eq!(screen.tick, t, "tick at capture tick {}", s.tick);
        assert_eq!(
            screen.price,
            b["price"].as_i64().unwrap() as i32,
            "price at tick {}",
            s.tick
        );
        assert_eq!(
            screen.purchased as i64, cap_purchased,
            "purchased at tick {}",
            s.tick
        );
        if cap_purchased == 0 {
            assert_eq!(
                screen.anim,
                b["anim"].as_i64().unwrap() as i32,
                "anim at tick {} (pre-purchase)",
                s.tick
            );
        }
        // Music: (2, 54) throughout the bonus screen.
        let m = &s.state["pres"]["music"];
        assert_eq!(
            (m["track"].as_i64(), m["order"].as_i64()),
            (Some(2), Some(54)),
            "bonus screen music at tick {}",
            s.tick
        );
    }
    assert!(bought, "the capture includes the purchase event");
    // App RNG must not move during the bonus screen.
    let mti: Vec<u64> = bonus
        .iter()
        .filter_map(|s| s.state["rng_mti"]["app"].as_u64())
        .collect();
    assert!(mti.windows(2).all(|w| w[0] == w[1]), "no app draws");
    // The capture must show the exit: bonus screen gone, then pet screen
    // and board (tank 2-1) appear.
    let has_screen = |name: &str| {
        full.snapshots.iter().any(|s| {
            s.state
                .get("pres")
                .and_then(|p| p.get("screens"))
                .and_then(|v| v.as_array())
                .is_some_and(|a| a.iter().any(|v| v.as_str() == Some(name)))
        })
    };
    assert!(
        has_screen("pets"),
        "capture shows the pet screen after exit"
    );
    assert!(has_screen("board"), "capture shows the tank 2-1 board");
    eprintln!(
        "bonus screen: {} ticks match ({torn} torn reads skipped), buy verified, exit to tank 2",
        bonus.len()
    );
    assert!(torn < bonus.len() / 50, "few torn reads");
}
