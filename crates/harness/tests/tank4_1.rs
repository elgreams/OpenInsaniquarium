//! Replay tests for tank 4-1 (breeder level).
//!
//! The app stream is never re-synced: it runs from the capture header's MT
//! state, rebased to the level start, and every modelled field is compared
//! (`docs/re/sim/tank4-rng-trace.md`, `objects/breeder.md`).

use std::collections::BTreeMap;
use std::path::PathBuf;

use harness::replay::{
    after_gaps, board_from_capture, by_board_clock, debris_ticks, decode_capture,
    demo_board_inputs_mapped, demo_tick_map, deviation_resyncs, global_states, mask_rng_sounds,
    original_tick, rebase_rng, torn_snapshots, window, without_debris_shots,
};
use harness::trace::{Trace, diff};

static BIG_REPLAY: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// Full replay of `tank4-1_full_01`, no app-stream resync and no masks:
/// the Breeder, its guppies, the pets, coins and sounds match the capture
/// tick by tick.
#[test]
fn tank4_1_matches_original() {
    let name = "tank4-1_full_01";
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join(format!("../../traces/original/{name}.trace.jsonl"));
    let Some(t) = Trace::open(&path) else {
        eprintln!("skipping: {name} not found");
        return;
    };
    let _one_at_a_time = BIG_REPLAY.lock().unwrap_or_else(|e| e.into_inner());
    let full = t.unwrap();

    let board_of = |s: &harness::trace::Snapshot| s.state["board"].is_object();
    // Find the level's first board tick (board clock == 1).
    let i = full
        .snapshots
        .iter()
        .rposition(|s| s.state["board"]["clock"].as_i64() == Some(1))
        .or_else(|| full.snapshots.iter().position(board_of))
        .unwrap();
    let from = full.snapshots[i].tick;

    // Up to the last board tick, or the first hole between joined capture
    // chunks (the board clock jumping by more than 50).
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
    let demo_map = demo_tick_map(&raw);

    // Build debris/deviation resync data.
    let debris = debris_ticks(&by_board_clock(&raw));
    let tick_of = |clock_tick: u32| original_tick(&raw, clock_tick);
    let originals: Vec<u32> = debris
        .iter()
        .flat_map(|&ct| [ct, ct + 1])
        .filter_map(tick_of)
        .collect();
    let resync_orig = deviation_resyncs(&full, &originals);

    // Per-tick RNG states for global and app streams.
    let global_orig = global_states(&full);

    // Rebase RNG to the starting tick.
    let rng0: Vec<_> = ["app", "global"]
        .iter()
        .map(|s| (s.to_string(), rebase_rng(&full, s, from).unwrap()))
        .collect();
    drop(full);

    // Build resync map keyed by board clock.
    let resync_at: BTreeMap<u32, _> = debris
        .iter()
        .flat_map(|&ct| [ct, ct + 1])
        .filter_map(|ct| Some((ct, resync_orig.get(&tick_of(ct)?)?.clone())))
        .collect();
    drop(resync_orig);

    // Remap global/app states to board-clock ticks.
    let clock = |s: &harness::trace::Snapshot| s.state.get("board")?.get("clock")?.as_i64();
    let base = raw.snapshots.first().and_then(clock).unwrap_or(0);
    let tick0 = i64::from(raw.snapshots[0].tick);
    let global: BTreeMap<u32, _> = raw
        .snapshots
        .iter()
        .filter_map(|s| {
            let t = tick0 + clock(s)? - base;
            Some((t as u32, global_orig.get(&s.tick)?.clone()))
        })
        .collect();
    drop(global_orig);

    let mut t = by_board_clock(&raw);
    drop(raw);
    t.header.rng.extend(rng0);

    // Build inputs from the demo file.
    let demo_path =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(format!("../../traces/demos/{name}.dmo"));
    let demo = harness::demo::Demo::parse(&std::fs::read(demo_path).unwrap()).unwrap();
    let last = t.snapshots.last().unwrap().tick;
    let (mut inferred, unsupported) = demo_board_inputs_mapped(&demo, &demo_map, from, last);
    assert!(
        unsupported.is_empty(),
        "demo events the replay can't feed: {unsupported:?}"
    );
    inferred.dirty.extend(torn_snapshots(&t));

    // Inject SetPaused(false) on paused→unpaused transitions.
    let paused_of = |s: &harness::trace::Snapshot| {
        s.state
            .get("board")
            .and_then(|b| b.get("paused"))
            .and_then(serde_json::Value::as_bool)
    };
    for w in t.snapshots.windows(2) {
        if paused_of(&w[0]) == Some(true) && paused_of(&w[1]) == Some(false) {
            inferred
                .inputs
                .entry(w[1].tick)
                .or_default()
                .push(insaniquarium_sim::board::Input::SetPaused(false));
        }
    }

    inferred.dirty.extend(after_gaps(&t));

    // Debris resync.
    let resync: BTreeMap<u32, _> = debris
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

    // Set up shop for tank 4, level 1.
    board.shop = {
        let mut sh = insaniquarium_sim::shop::Shop::adventure(4, 1);
        sh.revealed = board.shop.revealed;
        sh
    };

    let mut actual = harness::replay::replay_resync_global(
        board,
        &expected,
        &inferred.inputs,
        &resync,
        &inferred.dirty,
        &global,
    )
    .unwrap();
    mask_rng_sounds(&mut actual, &expected);
    inferred.carry_dirty_sounds(&mut actual);

    eprintln!(
        "{name}: ticks {from}..={to}, {} inputs, {} masked, {} resyncs",
        inferred.inputs.values().map(Vec::len).sum::<usize>(),
        inferred.dirty.len(),
        resync.len()
    );
    eprintln!("{name}: {} snapshots compared", expected.snapshots.len());

    // Report the first RNG divergence.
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
    }
    if let Some(d) = diff(&expected, &actual) {
        panic!("{name}: {d}");
    }
}

/// Replay of `tank4-1_full_02`, captured with the game process paused during
/// the CE header read (clean MT state array, no race condition). Breeders,
/// fish and sounds are compared for the whole run, through the Breeder's
/// guppy spawns (breeder.md#guppy-spawning).
#[test]
fn tank4_1_clean_header() {
    replay_full_02(None);
}

/// `tank4-1_full_02` up to the Breeder's first guppy (tick 15129), with fish
/// and sounds compared: the spawn's draws, order, position and sound
/// (breeder.md#guppy-spawning).
#[test]
fn tank4_1_guppy_spawn() {
    replay_full_02(Some(15129));
}

/// Replays `tank4-1_full_02` (no app-stream resync), comparing
/// ticks up to `until` if given.
fn replay_full_02(until: Option<u32>) {
    let name = "tank4-1_full_02";
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join(format!("../../traces/original/{name}.trace.jsonl"));
    let Some(t) = Trace::open(&path) else {
        eprintln!("skipping: {name} not found");
        return;
    };
    let _one_at_a_time = BIG_REPLAY.lock().unwrap_or_else(|e| e.into_inner());
    let full = t.unwrap();

    let board_of = |s: &harness::trace::Snapshot| s.state["board"].is_object();
    let i = full
        .snapshots
        .iter()
        .rposition(|s| s.state["board"]["clock"].as_i64() == Some(1))
        .or_else(|| full.snapshots.iter().position(board_of))
        .unwrap();
    let from = full.snapshots[i].tick;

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
    let demo_map = demo_tick_map(&raw);

    let debris = debris_ticks(&by_board_clock(&raw));
    let tick_of = |clock_tick: u32| original_tick(&raw, clock_tick);
    let originals: Vec<u32> = debris
        .iter()
        .flat_map(|&ct| [ct, ct + 1])
        .filter_map(tick_of)
        .collect();
    let resync_orig = deviation_resyncs(&full, &originals);

    let global_orig = global_states(&full);

    let rng0: Vec<_> = ["app", "global"]
        .iter()
        .map(|s| (s.to_string(), rebase_rng(&full, s, from).unwrap()))
        .collect();
    drop(full);

    let resync_at: BTreeMap<u32, _> = debris
        .iter()
        .flat_map(|&ct| [ct, ct + 1])
        .filter_map(|ct| Some((ct, resync_orig.get(&tick_of(ct)?)?.clone())))
        .collect();
    drop(resync_orig);

    let clock = |s: &harness::trace::Snapshot| s.state.get("board")?.get("clock")?.as_i64();
    let base = raw.snapshots.first().and_then(clock).unwrap_or(0);
    let tick0 = i64::from(raw.snapshots[0].tick);
    let global: BTreeMap<u32, _> = raw
        .snapshots
        .iter()
        .filter_map(|s| {
            let t = tick0 + clock(s)? - base;
            Some((t as u32, global_orig.get(&s.tick)?.clone()))
        })
        .collect();
    drop(global_orig);

    let mut t = by_board_clock(&raw);
    drop(raw);
    t.header.rng.extend(rng0);

    let demo_path =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(format!("../../traces/demos/{name}.dmo"));
    let demo = harness::demo::Demo::parse(&std::fs::read(demo_path).unwrap()).unwrap();
    let last = t.snapshots.last().unwrap().tick;
    let (mut inferred, unsupported) = demo_board_inputs_mapped(&demo, &demo_map, from, last);
    assert!(
        unsupported.is_empty(),
        "demo events the replay can't feed: {unsupported:?}"
    );
    inferred.dirty.extend(torn_snapshots(&t));

    let paused_of = |s: &harness::trace::Snapshot| {
        s.state
            .get("board")
            .and_then(|b| b.get("paused"))
            .and_then(serde_json::Value::as_bool)
    };
    for w in t.snapshots.windows(2) {
        if paused_of(&w[0]) == Some(true) && paused_of(&w[1]) == Some(false) {
            inferred
                .inputs
                .entry(w[1].tick)
                .or_default()
                .push(insaniquarium_sim::board::Input::SetPaused(false));
        }
    }

    inferred.dirty.extend(after_gaps(&t));

    let resync: BTreeMap<u32, _> = debris
        .iter()
        .flat_map(|&ct| {
            let late = inferred.dirty.contains(&ct) && !inferred.dirty.contains(&(ct + 1));
            std::iter::once(ct).chain(late.then_some(ct + 1))
        })
        .filter_map(|ct| Some((ct, resync_at.get(&ct)?.clone())))
        .collect();
    drop(resync_at);

    let mut expected = without_debris_shots(&inferred.clean(&decode_capture(&t)), &t);
    if let Some(until) = until {
        expected.snapshots.retain(|s| s.tick <= until);
    }
    let mut board = board_from_capture(&t).unwrap();
    drop(t);

    board.shop = {
        let mut sh = insaniquarium_sim::shop::Shop::adventure(4, 1);
        sh.revealed = board.shop.revealed;
        sh
    };

    let mut actual = harness::replay::replay_resync_global(
        board,
        &expected,
        &inferred.inputs,
        &resync,
        &inferred.dirty,
        &global,
    )
    .unwrap();
    mask_rng_sounds(&mut actual, &expected);
    inferred.carry_dirty_sounds(&mut actual);

    eprintln!(
        "{name}: ticks {from}..={to}, {} inputs, {} masked, {} resyncs",
        inferred.inputs.values().map(Vec::len).sum::<usize>(),
        inferred.dirty.len(),
        resync.len()
    );
    eprintln!("{name}: {} snapshots compared", expected.snapshots.len());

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
    }
    if let Some(d) = diff(&expected, &actual) {
        panic!("{name}: {d}");
    }
}
