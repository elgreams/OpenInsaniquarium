//! The `.dat` importer against real `userdata/` snapshots of the original
//! (`re/backup/*/`, gitignored). Skips when they're absent.

use std::path::PathBuf;

use insaniquarium_sim::save::{
    HighScores, import_highscores_dat, import_user_dat, import_users_dat, read_profile,
    write_profile,
};

fn snapshots() -> Vec<PathBuf> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../re/backup");
    let Ok(dirs) = std::fs::read_dir(&root) else {
        return Vec::new();
    };
    let mut v: Vec<PathBuf> = dirs
        .filter_map(|d| Some(d.ok()?.path()))
        .filter(|d| d.join("user1.dat").exists())
        .collect();
    v.sort();
    v
}

/// Bytes a list takes in the file: u16 count, then `{u16 len, name, i32}`.
fn dat_size(hs: &HighScores) -> usize {
    let lists = hs.trial.iter().chain(&hs.challenge).chain(&hs.levels);
    4 + lists
        .map(|l| {
            2 + l
                .iter()
                .map(|s| 2 + s.name.chars().count() + 4)
                .sum::<usize>()
        })
        .sum::<usize>()
}

#[test]
fn save_import_original_snapshots() {
    let dirs = snapshots();
    if dirs.is_empty() {
        eprintln!("skip: no re/backup/*/user1.dat");
        return;
    }
    let mut scores = 0;
    for d in &dirs {
        let p = import_user_dat(&std::fs::read(d.join("user1.dat")).unwrap())
            .unwrap_or_else(|e| panic!("{}: {e}", d.display()));
        assert!(
            (1..=5).contains(&p.tank) && (1..=6).contains(&p.level),
            "{}",
            d.display()
        );
        assert!((0..=9_999_999).contains(&p.shells));
        assert!((3..=4).contains(&p.pet_slots));
        assert_eq!(p.cheat_flags & (1 << 6), 0);
        assert!(p.best_times.iter().all(|&t| t >= -1));
        assert_eq!(
            read_profile(&write_profile(&p)).as_ref(),
            Ok(&p),
            "our format keeps it"
        );

        let users = import_users_dat(&std::fs::read(d.join("users.dat")).unwrap()).unwrap();
        assert_eq!(users.entries.len(), 1, "{}", d.display());
        let u = users.current().unwrap();
        assert_eq!(u.number, 1, "the user1.dat profile");
        assert!(!u.name.is_empty());

        let Ok(hs_bytes) = std::fs::read(d.join("highscores.dat")) else {
            continue;
        };
        scores += 1;
        let hs = import_highscores_dat(&hs_bytes).unwrap();
        assert_eq!(
            dat_size(&hs),
            hs_bytes.len(),
            "{}: whole file parsed",
            d.display()
        );
        assert_eq!(HighScores::read(&hs.write()).as_ref(), Ok(&hs));
    }
    eprintln!(
        "imported {} snapshots, {scores} with high scores",
        dirs.len()
    );
}
