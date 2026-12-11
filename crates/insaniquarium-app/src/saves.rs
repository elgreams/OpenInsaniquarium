//! Profile files on disk: our own format (`insaniquarium_sim::save`) in
//! `<config dir>/openinsaniquarium/userdata/`, and a one-time import of the
//! original's `userdata/*.dat` (`docs/re/assets/save-format.md`).
//!
//! Layout: `users.txt` (the profile list), `user<N>.txt` (one profile),
//! `highscores.txt`. Files are written to a temporary name and renamed,
//! so a crash never leaves half a save.

use std::io;
use std::path::{Path, PathBuf};

use insaniquarium_sim::profile::Profile;
use insaniquarium_sim::save::{self, HighScores, Users};
use sexy_core::rand::MtRand;

pub struct SaveDir {
    pub dir: PathBuf,
}

/// The original's `userdata` folders worth importing from: an explicit
/// `--import <dir>` first, then the data folder's own
/// (`save-format.md#location-and-files`).
pub fn original_userdata(data_root: &Path, import: Option<PathBuf>) -> Vec<PathBuf> {
    import
        .into_iter()
        .chain([data_root.join("userdata")])
        .collect()
}

/// The original's NEW USER edit box holds at most 12 characters
/// (`0x00534740`, edit widget `+0xf0`; `static`).
pub const NAME_MAX: usize = 12;

/// The first row of WHO ARE YOU?'s list.
pub const CREATE_ROW: &str = "(Create a New User)";

/// One-button notices over NEW USER (`game-selector.md#profiles`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Notice {
    EnterYourName,
    NameConflict,
}

impl Notice {
    pub fn text(self) -> (&'static str, &'static str) {
        match self {
            Notice::EnterYourName => (
                "Enter Your Name",
                "Please enter your name to create a new user profile for storing high score data and game progress.",
            ),
            Notice::NameConflict => (
                "Name Conflict",
                "The name you entered is already being used.  Please enter a unique player name.",
            ),
        }
    }
}

/// The menu's profile dialogs, bottom to top.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Dialog {
    /// WHO ARE YOU?: `rows` index of the highlighted row (0 is
    /// [`CREATE_ROW`]).
    WhoAreYou {
        selected: usize,
    },
    NewUser {
        text: String,
    },
    /// RENAME USER: NEW USER's dialog with that header, opened with the
    /// profile's name in the edit box (`0x0054b770`).
    RenameUser {
        number: i32,
        text: String,
    },
    /// "Are You Sure?" before a profile is deleted (`0x0054f790`).
    ConfirmDelete {
        number: i32,
        name: String,
    },
    Notice(Notice),
}

/// The delete confirmation's header and body (`0x0054f790`).
pub fn confirm_delete_text(name: &str) -> (&'static str, String) {
    (
        "Are You Sure?",
        format!("This will permanently remove '{name}' from the player roster!"),
    )
}

/// Input to the topmost profile dialog, or the bubble's link.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UserInput {
    /// "If this is not you, click here."
    Link,
    Char(char),
    Backspace,
    Ok,
    Cancel,
    /// A WHO ARE YOU? row clicked.
    Row(usize),
    /// WHO ARE YOU?'s Rename and Delete buttons.
    Rename,
    Delete,
}

/// Who is playing, the profile list and the menu's profile dialogs.
/// `dir: None` keeps everything in memory (the dev shortcuts).
pub struct Profiles {
    pub dir: Option<SaveDir>,
    pub users: Users,
    pub current: Option<i32>,
    pub dialogs: Vec<Dialog>,
}

impl Profiles {
    /// Load the list and the current profile; with none, NEW USER opens
    /// (`game-selector.md#no-profile`).
    pub fn load(dir: SaveDir) -> (Profiles, Option<Profile>) {
        let users = dir.load_users();
        let current = users.current().map(|e| e.number);
        let profile = current.and_then(|n| dir.load_profile(n));
        let mut p = Profiles {
            dir: Some(dir),
            users,
            current: current.filter(|_| profile.is_some()),
            dialogs: Vec::new(),
        };
        if p.current.is_none() {
            p.dialogs.push(Dialog::NewUser {
                text: String::new(),
            });
        }
        (p, profile)
    }

    /// One unsaved profile under `name` (`--level`, `--finish`).
    pub fn session(name: &str) -> Profiles {
        let mut users = Users::default();
        let current = users.add(name);
        Profiles {
            dir: None,
            users,
            current,
            dialogs: Vec::new(),
        }
    }

    pub fn current_name(&self) -> Option<&str> {
        let n = self.current?;
        self.users
            .entries
            .iter()
            .find(|e| e.number == n)
            .map(|e| e.name.as_str())
    }

    /// WHO ARE YOU?'s rows: [`CREATE_ROW`], the current player, then the
    /// others by name ignoring case (`0x00536450`; `static`).
    pub fn rows(&self) -> Vec<String> {
        let mut others: Vec<&str> = self
            .users
            .entries
            .iter()
            .filter(|e| Some(e.number) != self.current)
            .map(|e| e.name.as_str())
            .collect();
        others.sort_by_key(|n| n.to_ascii_lowercase());
        std::iter::once(CREATE_ROW)
            .chain(self.current_name())
            .chain(others)
            .map(str::to_owned)
            .collect()
    }

    /// Write the current profile, if there's a file to write.
    pub fn save(&self, p: &Profile) {
        if let (Some(dir), Some(n)) = (&self.dir, self.current)
            && let Err(e) = dir.save_profile(n, p)
        {
            eprintln!("saving user{n}: {e}");
        }
    }

    fn save_users(&self) {
        if let Some(dir) = &self.dir
            && let Err(e) = dir.save_users(&self.users)
        {
            eprintln!("saving users: {e}");
        }
    }

    /// Apply one input. Returns the profile to play with when it changes
    /// (a new user, or another one picked); `playing` is saved first.
    pub fn input(
        &mut self,
        i: UserInput,
        playing: &Profile,
        global: &mut MtRand,
    ) -> Option<Profile> {
        let Some(top) = self.dialogs.last_mut() else {
            if i == UserInput::Link && self.current.is_some() {
                let selected = 1;
                self.dialogs.push(Dialog::WhoAreYou { selected });
            }
            return None;
        };
        match (top, i) {
            (Dialog::Notice(_), UserInput::Ok | UserInput::Cancel) => {
                self.dialogs.pop();
            }
            (Dialog::NewUser { text } | Dialog::RenameUser { text, .. }, UserInput::Char(c)) => {
                if (' '..='~').contains(&c) && text.chars().count() < NAME_MAX {
                    text.push(c);
                }
            }
            (Dialog::NewUser { text } | Dialog::RenameUser { text, .. }, UserInput::Backspace) => {
                text.pop();
            }
            (Dialog::NewUser { .. }, UserInput::Cancel) => {
                if self.current.is_none() {
                    self.dialogs.push(Dialog::Notice(Notice::EnterYourName));
                } else {
                    self.dialogs.pop();
                }
            }
            (Dialog::NewUser { text }, UserInput::Ok) => {
                let name = save::clean_name(text);
                // An empty name gets "Enter Your Name", as CANCEL does
                // (game-selector.md#profiles).
                if name.is_empty() {
                    self.dialogs.push(Dialog::Notice(Notice::EnterYourName));
                } else if self.users.find(&name).is_some() {
                    self.dialogs.push(Dialog::Notice(Notice::NameConflict));
                } else {
                    self.save(playing);
                    self.current = self.users.add(&name);
                    let p = Profile::new_user(global);
                    self.save(&p);
                    self.save_users();
                    self.dialogs.clear();
                    return Some(p);
                }
            }
            (Dialog::WhoAreYou { selected }, UserInput::Row(r)) => {
                if r == 0 {
                    self.dialogs.push(Dialog::NewUser {
                        text: String::new(),
                    });
                } else {
                    *selected = r;
                }
            }
            (&mut Dialog::WhoAreYou { selected }, UserInput::Ok) => {
                let name = self.rows().get(selected).cloned();
                self.dialogs.pop();
                let e = self.users.find(name.as_deref()?)?.clone();
                if Some(e.number) == self.current {
                    return None;
                }
                let p = self.dir.as_ref()?.load_profile(e.number)?;
                self.save(playing);
                self.current = Some(e.number);
                self.users.touch(e.number);
                self.save_users();
                return Some(p);
            }
            (Dialog::WhoAreYou { .. }, UserInput::Cancel) => {
                self.dialogs.pop();
            }
            // Rename and Delete act on the highlighted player, never on
            // the create row (`0x00536990`).
            (&mut Dialog::WhoAreYou { selected }, UserInput::Rename) => {
                if let Some(e) = self.row_entry(selected) {
                    self.dialogs.push(Dialog::RenameUser {
                        number: e.number,
                        text: e.name,
                    });
                }
            }
            (&mut Dialog::WhoAreYou { selected }, UserInput::Delete) => {
                if let Some(e) = self.row_entry(selected) {
                    self.dialogs.push(Dialog::ConfirmDelete {
                        number: e.number,
                        name: e.name,
                    });
                }
            }
            (Dialog::RenameUser { .. }, UserInput::Cancel) => {
                self.dialogs.pop();
            }
            // `0x0054fad0`: an empty name does nothing; a name another
            // player has gets Name Conflict; otherwise the list is saved
            // and WHO ARE YOU? shows the new name.
            (&mut Dialog::RenameUser { number, ref text }, UserInput::Ok) => {
                let name = save::clean_name(text);
                if name.is_empty() {
                    return None;
                }
                if !self.users.rename(number, &name) {
                    self.dialogs.push(Dialog::Notice(Notice::NameConflict));
                } else {
                    self.save_users();
                    self.dialogs.pop();
                    // Our list re-sorts at once; the highlight follows the
                    // renamed row (game-selector.md#deviations).
                    let row = self.rows().iter().position(|r| *r == name);
                    if let (Some(Dialog::WhoAreYou { selected }), Some(row)) =
                        (self.dialogs.last_mut(), row)
                    {
                        *selected = row;
                    }
                }
            }
            (Dialog::ConfirmDelete { .. }, UserInput::Cancel) => {
                self.dialogs.pop();
            }
            (&mut Dialog::ConfirmDelete { number, .. }, UserInput::Ok) => {
                self.dialogs.pop();
                return self.delete(number);
            }
            _ => {}
        }
        None
    }
}

impl Profiles {
    /// The profile on WHO ARE YOU?'s row `row`; none for the create row.
    fn row_entry(&self, row: usize) -> Option<save::UserEntry> {
        if row == 0 {
            return None;
        }
        self.users.find(self.rows().get(row)?).cloned()
    }

    /// Delete profile `number` (YES on "Are You Sure?", `0x0054f8b0`):
    /// its row goes and the one above it is highlighted (never the create
    /// row). If it was the current player, the highlighted player takes
    /// over (returned to play with); with nobody left, NEW USER opens over
    /// WHO ARE YOU?. The list is saved.
    fn delete(&mut self, number: i32) -> Option<Profile> {
        let old = self.rows();
        let row = self
            .users
            .entries
            .iter()
            .find(|e| e.number == number)
            .and_then(|e| old.iter().position(|r| *r == e.name))?;
        if self.current == Some(number) {
            self.current = None;
        }
        self.users.remove(number);
        if let Some(dir) = &self.dir {
            dir.delete_profile(number);
        }
        let selected = row.saturating_sub(1).max(1);
        if let Some(Dialog::WhoAreYou { selected: s }) = self.dialogs.last_mut() {
            *s = selected;
        }
        let mut playing = None;
        if self.current.is_none() {
            // The highlighted player, else the first one whose file loads.
            let rows = self.rows();
            let order = rows.iter().skip(selected).chain(rows.iter().skip(1));
            for name in order {
                let Some(e) = self.users.find(name).cloned() else {
                    continue;
                };
                if let Some(p) = self.dir.as_ref().and_then(|d| d.load_profile(e.number)) {
                    self.current = Some(e.number);
                    self.users.touch(e.number);
                    playing = Some(p);
                    break;
                }
            }
            if playing.is_some() {
                // The new current player is row 1 of our list.
                if let Some(Dialog::WhoAreYou { selected: s }) = self.dialogs.last_mut() {
                    *s = 1;
                }
            } else {
                self.dialogs.push(Dialog::NewUser {
                    text: String::new(),
                });
            }
        }
        self.save_users();
        playing
    }
}

impl SaveDir {
    /// `<config dir>/openinsaniquarium/userdata`.
    pub fn default_location() -> Option<SaveDir> {
        let cfg = crate::setup::config_file()?;
        Some(SaveDir {
            dir: cfg.parent()?.join("userdata"),
        })
    }

    fn users_path(&self) -> PathBuf {
        self.dir.join("users.txt")
    }

    fn profile_path(&self, number: i32) -> PathBuf {
        self.dir.join(format!("user{number}.txt"))
    }

    fn scores_path(&self) -> PathBuf {
        self.dir.join("highscores.txt")
    }

    fn write(&self, path: &Path, bytes: &[u8]) -> io::Result<()> {
        std::fs::create_dir_all(&self.dir)?;
        let tmp = path.with_extension("tmp");
        std::fs::write(&tmp, bytes)?;
        std::fs::rename(&tmp, path)
    }

    /// The profile list; empty when there is none yet. A file we can't
    /// read is reported and treated as empty (it's left in place).
    pub fn load_users(&self) -> Users {
        match std::fs::read(self.users_path()) {
            Ok(b) => Users::read(&b).unwrap_or_else(|e| {
                eprintln!("{}: {e}", self.users_path().display());
                Users::default()
            }),
            Err(_) => Users::default(),
        }
    }

    pub fn save_users(&self, users: &Users) -> io::Result<()> {
        self.write(&self.users_path(), &users.write())
    }

    /// Profile `number`, or `None` if it has no readable file.
    pub fn load_profile(&self, number: i32) -> Option<Profile> {
        let path = self.profile_path(number);
        let bytes = std::fs::read(&path).ok()?;
        save::read_profile(&bytes)
            .inspect_err(|e| eprintln!("{}: {e}", path.display()))
            .ok()
    }

    pub fn save_profile(&self, number: i32, p: &Profile) -> io::Result<()> {
        self.write(&self.profile_path(number), &save::write_profile(p))
    }

    pub fn delete_profile(&self, number: i32) {
        let _ = std::fs::remove_file(self.profile_path(number));
    }

    pub fn save_scores(&self, hs: &HighScores) -> io::Result<()> {
        self.write(&self.scores_path(), &hs.write())
    }

    /// With no profiles of our own yet, import the original's from the
    /// first `userdata` folder holding a readable `users.dat`. Returns the
    /// number of profiles imported. Pending screensaver shells
    /// (`scr<N>.dat`) are credited as the original does on load, but the
    /// original's file is left alone.
    pub fn import_original(&self, candidates: &[PathBuf], global: &mut MtRand) -> usize {
        if self.users_path().exists() {
            return 0;
        }
        for src in candidates {
            let Ok(bytes) = std::fs::read(src.join("users.dat")) else {
                continue;
            };
            let Ok(users) = save::import_users_dat(&bytes) else {
                continue;
            };
            if users.entries.is_empty() {
                continue;
            }
            let mut kept = Users::default();
            for e in &users.entries {
                let Some(mut p) = std::fs::read(src.join(format!("user{}.dat", e.number)))
                    .ok()
                    .and_then(|b| save::import_user_dat(&b).ok())
                else {
                    eprintln!("import: user{}.dat unreadable, skipped", e.number);
                    continue;
                };
                if let Ok(scr) = std::fs::read(src.join(format!("scr{}.dat", e.number)))
                    && let Ok(Some(banked)) = save::scr_banked_shells(&scr, p.scr_key)
                {
                    save::credit_scr_shells(&mut p, banked, global);
                }
                if self.save_profile(e.number, &p).is_ok() {
                    kept.entries.push(e.clone());
                }
            }
            if let Ok(b) = std::fs::read(src.join("highscores.dat"))
                && let Ok(hs) = save::import_highscores_dat(&b)
            {
                let _ = self.save_scores(&hs);
            }
            if kept.entries.is_empty() || self.save_users(&kept).is_err() {
                continue;
            }
            eprintln!(
                "imported {} profile(s) from {}",
                kept.entries.len(),
                src.display()
            );
            return kept.entries.len();
        }
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!(
            "openinsaniquarium-save-test-{name}-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&d);
        d
    }

    #[test]
    fn save_dir_round_trip() {
        let s = SaveDir {
            dir: temp("roundtrip"),
        };
        assert!(s.load_users().entries.is_empty());
        let mut u = Users::default();
        let n = u.add("Ann").unwrap();
        let mut p = Profile::default();
        p.finish_level(1, 1);
        s.save_users(&u).unwrap();
        s.save_profile(n, &p).unwrap();
        assert_eq!(s.load_users(), u);
        assert_eq!(s.load_profile(n), Some(p));
        assert_eq!(s.load_profile(n + 1), None);
        s.delete_profile(n);
        assert_eq!(s.load_profile(n), None);
        let _ = std::fs::remove_dir_all(&s.dir);
    }

    #[test]
    fn save_profiles_new_user_and_switch() {
        let dir = temp("profiles");
        let (mut ps, p) = Profiles::load(SaveDir { dir: dir.clone() });
        assert_eq!(p, None);
        assert!(matches!(ps.dialogs[..], [Dialog::NewUser { .. }]));
        let mut g = MtRand::new(5);
        let playing = Profile::default();
        // Cancel with no profile: "Enter Your Name", then back to NEW USER.
        assert_eq!(ps.input(UserInput::Cancel, &playing, &mut g), None);
        assert_eq!(
            ps.dialogs.last(),
            Some(&Dialog::Notice(Notice::EnterYourName))
        );
        ps.input(UserInput::Ok, &playing, &mut g);
        ps.input(UserInput::Char(' '), &playing, &mut g);
        ps.input(UserInput::Ok, &playing, &mut g);
        assert_eq!(
            ps.dialogs.last(),
            Some(&Dialog::Notice(Notice::EnterYourName))
        );
        ps.input(UserInput::Ok, &playing, &mut g);
        ps.input(UserInput::Backspace, &playing, &mut g);
        for c in "Ann Bonny the pirate".chars() {
            ps.input(UserInput::Char(c), &playing, &mut g);
        }
        assert_eq!(
            ps.dialogs.last(),
            Some(&Dialog::NewUser {
                text: "Ann Bonny th".into()
            }),
            "12 characters at most"
        );
        let ann = ps.input(UserInput::Ok, &playing, &mut g).unwrap();
        assert!(ps.dialogs.is_empty());
        assert_eq!(ps.current_name(), Some("Ann Bonny th"));

        // A second player through WHO ARE YOU?.
        let mut ann_played = ann.clone();
        ann_played.finish_level(1, 1);
        ps.input(UserInput::Link, &ann_played, &mut g);
        ps.input(UserInput::Row(0), &ann_played, &mut g);
        for c in "ANN BONNY TH".chars() {
            ps.input(UserInput::Char(c), &ann_played, &mut g);
        }
        ps.input(UserInput::Ok, &ann_played, &mut g);
        assert_eq!(
            ps.dialogs.last(),
            Some(&Dialog::Notice(Notice::NameConflict))
        );
        ps.input(UserInput::Ok, &ann_played, &mut g);
        for _ in 0..12 {
            ps.input(UserInput::Backspace, &ann_played, &mut g);
        }
        ps.input(UserInput::Char('B'), &ann_played, &mut g);
        let bea = ps.input(UserInput::Ok, &ann_played, &mut g).unwrap();
        assert_eq!((bea.tank, bea.level), (1, 1));
        assert_eq!(ps.rows(), [CREATE_ROW, "B", "Ann Bonny th"]);

        // Back to Ann: her progress was saved when Bea was made.
        ps.input(UserInput::Link, &bea, &mut g);
        ps.input(UserInput::Row(2), &bea, &mut g);
        let back = ps.input(UserInput::Ok, &bea, &mut g).unwrap();
        assert_eq!(back, ann_played);

        // A fresh start finds Ann current.
        let (ps2, p2) = Profiles::load(SaveDir { dir: dir.clone() });
        assert!(ps2.dialogs.is_empty());
        assert_eq!(ps2.current_name(), Some("Ann Bonny th"));
        assert_eq!(p2, Some(ann_played));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn save_profiles_rename_and_delete() {
        let dir = temp("rename-delete");
        let (mut ps, _) = Profiles::load(SaveDir { dir: dir.clone() });
        let mut g = MtRand::new(9);
        let blank = Profile::default();
        let mut make = |ps: &mut Profiles, name: &str| {
            if ps.dialogs.is_empty() {
                ps.input(UserInput::Link, &blank, &mut g);
                ps.input(UserInput::Row(0), &blank, &mut g);
            }
            for c in name.chars() {
                ps.input(UserInput::Char(c), &blank, &mut g);
            }
            ps.input(UserInput::Ok, &blank, &mut g).unwrap()
        };
        make(&mut ps, "Ann");
        make(&mut ps, "Bea");
        let mut cy = make(&mut ps, "Cy");
        cy.finish_level(1, 1);
        assert_eq!(ps.rows(), [CREATE_ROW, "Cy", "Ann", "Bea"]);

        // Rename and Delete do nothing on the create row.
        let who = |s| Dialog::WhoAreYou { selected: s };
        ps.dialogs = vec![who(0)];
        ps.input(UserInput::Rename, &cy, &mut g);
        ps.input(UserInput::Delete, &cy, &mut g);
        assert_eq!(ps.dialogs, [who(0)]);

        // Rename Ann: the box starts with her name; an empty name does
        // nothing; Bea's name conflicts.
        ps.dialogs = vec![who(2)];
        ps.input(UserInput::Rename, &cy, &mut g);
        assert_eq!(
            ps.dialogs.last(),
            Some(&Dialog::RenameUser {
                number: 1,
                text: "Ann".into()
            })
        );
        for _ in 0..3 {
            ps.input(UserInput::Backspace, &cy, &mut g);
        }
        ps.input(UserInput::Ok, &cy, &mut g);
        assert!(matches!(ps.dialogs.last(), Some(Dialog::RenameUser { .. })));
        for c in "bea".chars() {
            ps.input(UserInput::Char(c), &cy, &mut g);
        }
        ps.input(UserInput::Ok, &cy, &mut g);
        assert_eq!(
            ps.dialogs.last(),
            Some(&Dialog::Notice(Notice::NameConflict))
        );
        ps.input(UserInput::Ok, &cy, &mut g);
        ps.input(UserInput::Char('z'), &cy, &mut g);
        ps.input(UserInput::Ok, &cy, &mut g);
        assert_eq!(ps.rows(), [CREATE_ROW, "Cy", "Bea", "beaz"]);
        assert_eq!(ps.dialogs, [who(3)], "the highlight follows the name");
        assert_eq!(ps.current_name(), Some("Cy"));
        let disk = ps.dir.as_ref().unwrap();
        assert_eq!(disk.load_users(), ps.users, "the list is saved");

        // Delete Bea (not playing): NO keeps her, YES removes her file.
        ps.dialogs = vec![who(2)];
        ps.input(UserInput::Delete, &cy, &mut g);
        assert_eq!(
            ps.dialogs.last(),
            Some(&Dialog::ConfirmDelete {
                number: 2,
                name: "Bea".into()
            })
        );
        ps.input(UserInput::Cancel, &cy, &mut g);
        assert_eq!(ps.dialogs, [who(2)]);
        ps.input(UserInput::Delete, &cy, &mut g);
        assert_eq!(ps.input(UserInput::Ok, &cy, &mut g), None);
        assert_eq!(ps.rows(), [CREATE_ROW, "Cy", "beaz"]);
        assert_eq!(ps.dialogs, [who(1)]);
        let disk = ps.dir.as_ref().unwrap();
        assert_eq!(disk.load_profile(2), None);
        assert_eq!(disk.load_users(), ps.users);

        // Delete Cy, who is playing: the highlighted player takes over.
        ps.input(UserInput::Delete, &cy, &mut g);
        // (Ann, renamed beaz, has never played: her saved profile.)
        let beaz = ps.input(UserInput::Ok, &cy, &mut g).unwrap();
        assert_eq!((beaz.tank, beaz.level), (1, 1));
        assert_eq!(ps.current_name(), Some("beaz"));
        assert_eq!(ps.rows(), [CREATE_ROW, "beaz"]);
        assert_eq!(ps.dialogs, [who(1)]);
        assert_eq!(ps.dir.as_ref().unwrap().load_profile(3), None);

        // Delete the last one: NEW USER opens over WHO ARE YOU?.
        ps.input(UserInput::Delete, &beaz, &mut g);
        assert_eq!(ps.input(UserInput::Ok, &beaz, &mut g), None);
        assert_eq!(ps.current, None);
        assert_eq!(ps.rows(), [CREATE_ROW]);
        assert!(matches!(
            ps.dialogs[..],
            [Dialog::WhoAreYou { .. }, Dialog::NewUser { .. }]
        ));
        let (ps2, p2) = Profiles::load(SaveDir { dir: dir.clone() });
        assert_eq!((ps2.users.entries.len(), p2), (0, None));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn save_import_from_original_userdata() {
        let src = temp("orig-src");
        std::fs::create_dir_all(&src).unwrap();
        let mut users = 14i32.to_le_bytes().to_vec();
        users.extend_from_slice(&1u16.to_le_bytes());
        users.extend_from_slice(&3u16.to_le_bytes());
        users.extend_from_slice(b"Bea");
        users.extend_from_slice(&7i32.to_le_bytes());
        users.extend_from_slice(&2i32.to_le_bytes());
        std::fs::write(src.join("users.dat"), users).unwrap();
        let mut user = vec![0u8; 232];
        user[0..4].copy_from_slice(&i32::MIN.to_le_bytes());
        user[4..8].copy_from_slice(&900i32.to_le_bytes());
        user[8..12].copy_from_slice(&1i32.to_le_bytes());
        user[12..16].copy_from_slice(&3i32.to_le_bytes());
        std::fs::write(src.join("user2.dat"), user).unwrap();

        let s = SaveDir {
            dir: temp("orig-dst"),
        };
        let mut g = MtRand::new(1);
        let missing = src.join("nope");
        assert_eq!(s.import_original(&[missing, src.clone()], &mut g), 1);
        let u = s.load_users();
        assert_eq!(
            u.current().map(|e| (e.name.as_str(), e.number)),
            Some(("Bea", 2))
        );
        let p = s.load_profile(2).unwrap();
        assert_eq!((p.tank, p.level, p.shells, p.pet_count()), (1, 3, 900, 2));
        // Ours exist now: no second import.
        assert_eq!(s.import_original(std::slice::from_ref(&src), &mut g), 0);
        let _ = std::fs::remove_dir_all(&s.dir);
        let _ = std::fs::remove_dir_all(&src);
    }
}
