//! Saved progress as bytes: our own versioned format, and an importer for
//! the original's `userdata/*.dat` (`docs/re/assets/save-format.md`).
//!
//! No file I/O here: the app reads and writes the files and hands the
//! bytes over.
//!
//! Our format is line-based UTF-8 text: a header line `<magic> <version>`,
//! then one `key value…` line per field. Unknown keys are skipped and
//! missing keys keep their reset value, so older and newer saves of the
//! same major version load; a higher version is refused.

use std::fmt;

use crate::profile::{LEVEL_SLOTS, PET_COUNT, Profile};

/// Version of our own save files. Bump it when a field changes meaning.
pub const VERSION: u32 = 1;

const PROFILE_MAGIC: &str = "openinsaniquarium-profile";
const USERS_MAGIC: &str = "openinsaniquarium-users";
const SCORES_MAGIC: &str = "openinsaniquarium-highscores";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SaveError {
    /// Not one of our files (wrong header).
    NotOurs,
    /// Written by a newer version of the engine.
    TooNew(u32),
    /// A line that doesn't parse (1-based line number).
    BadLine(usize),
    /// An original `.dat` that is too short or has a wrong version.
    BadDat(&'static str),
}

impl fmt::Display for SaveError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SaveError::NotOurs => write!(f, "not an OpenInsaniquarium save file"),
            SaveError::TooNew(v) => write!(f, "save file version {v} is newer than this build"),
            SaveError::BadLine(n) => write!(f, "save file line {n} is malformed"),
            SaveError::BadDat(what) => write!(f, "original save file: {what}"),
        }
    }
}

impl std::error::Error for SaveError {}

// ---------------------------------------------------------------- our format

fn write_header(out: &mut String, magic: &str) {
    out.push_str(&format!("{magic} {VERSION}\n"));
}

/// The lines after a matching header, with their 1-based line numbers.
fn body<'a>(
    text: &'a str,
    magic: &str,
) -> Result<impl Iterator<Item = (usize, &'a str)>, SaveError> {
    let mut lines = text.lines().enumerate().map(|(i, l)| (i + 1, l));
    let (_, head) = lines.next().ok_or(SaveError::NotOurs)?;
    let mut head = head.split_whitespace();
    if head.next() != Some(magic) {
        return Err(SaveError::NotOurs);
    }
    let v: u32 = head
        .next()
        .and_then(|v| v.parse().ok())
        .ok_or(SaveError::BadLine(1))?;
    if v > VERSION {
        return Err(SaveError::TooNew(v));
    }
    Ok(lines.filter(|(_, l)| !l.trim().is_empty()))
}

fn ints(rest: &str, line: usize) -> Result<Vec<i32>, SaveError> {
    rest.split_whitespace()
        .map(|w| w.parse().map_err(|_| SaveError::BadLine(line)))
        .collect()
}

fn fill<T: Copy, const N: usize>(
    dst: &mut [T; N],
    src: &[i32],
    line: usize,
    f: impl Fn(i32) -> T,
) -> Result<(), SaveError> {
    if src.len() != N {
        return Err(SaveError::BadLine(line));
    }
    for (d, &s) in dst.iter_mut().zip(src) {
        *d = f(s);
    }
    Ok(())
}

fn join<T: Copy>(xs: &[T], f: impl Fn(T) -> i32) -> String {
    xs.iter()
        .map(|&x| f(x).to_string())
        .collect::<Vec<_>>()
        .join(" ")
}

/// Our profile file (the counterpart of `user<N>.dat`). Chosen pets are
/// per level and not saved, as in the original.
pub fn write_profile(p: &Profile) -> Vec<u8> {
    let b = |x: bool| i32::from(x);
    let mut s = String::new();
    write_header(&mut s, PROFILE_MAGIC);
    let mut kv = |k: &str, v: String| s.push_str(&format!("{k} {v}\n"));
    kv("tank", p.tank.to_string());
    kv("level", p.level.to_string());
    kv("shells", p.shells.to_string());
    kv("completed", b(p.completed).to_string());
    kv("has_progress", b(p.has_progress).to_string());
    kv("times_beaten", p.times_beaten.to_string());
    kv("levels_started", p.levels_started.to_string());
    kv("pets", join(&p.pets, b));
    kv("pet_slots", p.pet_slots.to_string());
    kv("bonus_purchases", p.bonus_purchases.to_string());
    kv("best_times", join(&p.best_times, |x| x));
    kv("trial_best", join(&p.trial_best, |x| x));
    kv("challenge_best", join(&p.challenge_best, |x| x));
    kv("challenge_cleared", join(&p.challenge_cleared, b));
    kv("vt_bubbulator", p.vt_bubbulator.to_string());
    kv("vt_attractor", p.vt_attractor.to_string());
    kv("vt_background", p.vt_background.to_string());
    kv("vt_backgrounds", join(&p.vt_backgrounds, b));
    kv("vt_emptied", p.vt_emptied.to_string());
    kv("store_key", p.store_key.to_string());
    kv("store_salt", p.store_salt.to_string());
    kv("store_bought", join(&p.store_bought, b));
    kv("story_pages", (p.story_pages as i32).to_string());
    kv("story_page_32", p.story_page_32.to_string());
    kv("cheat_flags", p.cheat_flags.to_string());
    kv("scr_key", p.scr_key.to_string());
    s.into_bytes()
}

pub fn read_profile(bytes: &[u8]) -> Result<Profile, SaveError> {
    let text = std::str::from_utf8(bytes).map_err(|_| SaveError::NotOurs)?;
    let mut p = Profile::default();
    for (n, line) in body(text, PROFILE_MAGIC)? {
        let (key, rest) = line.split_once(' ').unwrap_or((line, ""));
        let v = ints(rest, n)?;
        let one = || match v.as_slice() {
            [x] => Ok(*x),
            _ => Err(SaveError::BadLine(n)),
        };
        let bool_ = |x: i32| x != 0;
        match key {
            "tank" => p.tank = one()?,
            "level" => p.level = one()?,
            "shells" => p.shells = one()?,
            "completed" => p.completed = one()? != 0,
            "has_progress" => p.has_progress = one()? != 0,
            "times_beaten" => p.times_beaten = one()?,
            "levels_started" => p.levels_started = one()?,
            "pets" => fill::<bool, PET_COUNT>(&mut p.pets, &v, n, bool_)?,
            "pet_slots" => p.pet_slots = one()?,
            "bonus_purchases" => p.bonus_purchases = one()?,
            "best_times" => fill::<i32, LEVEL_SLOTS>(&mut p.best_times, &v, n, |x| x)?,
            "trial_best" => fill(&mut p.trial_best, &v, n, |x| x)?,
            "challenge_best" => fill(&mut p.challenge_best, &v, n, |x| x)?,
            "challenge_cleared" => fill(&mut p.challenge_cleared, &v, n, bool_)?,
            "vt_bubbulator" => p.vt_bubbulator = one()?,
            "vt_attractor" => p.vt_attractor = one()?,
            "vt_background" => p.vt_background = one()?,
            "vt_backgrounds" => fill(&mut p.vt_backgrounds, &v, n, bool_)?,
            "vt_emptied" => p.vt_emptied = one()?,
            "store_key" => p.store_key = one()?,
            "store_salt" => p.store_salt = one()?,
            "store_bought" => fill(&mut p.store_bought, &v, n, bool_)?,
            "story_pages" => p.story_pages = one()? as u32,
            "story_page_32" => p.story_page_32 = one()?,
            "cheat_flags" => p.cheat_flags = one()?,
            "scr_key" => p.scr_key = one()?,
            _ => {}
        }
    }
    Ok(p)
}

/// One entry of the profile list (`users.dat`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UserEntry {
    pub name: String,
    /// The profile's file number (`user<N>.dat`, `profile+0x44`).
    pub number: i32,
    /// Last-used stamp (`+0x40`): the highest is the current profile.
    pub stamp: i32,
}

/// The profile list.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Users {
    /// In file order.
    pub entries: Vec<UserEntry>,
}

impl Users {
    /// The most recently used profile (highest stamp).
    pub fn current(&self) -> Option<&UserEntry> {
        self.entries.iter().max_by_key(|e| e.stamp)
    }

    /// Names match ignoring ASCII case, as the original's name map does.
    pub fn find(&self, name: &str) -> Option<&UserEntry> {
        self.entries
            .iter()
            .find(|e| e.name.eq_ignore_ascii_case(name))
    }

    /// Make `number` the current profile: it gets the next stamp.
    pub fn touch(&mut self, number: i32) {
        let next = self.next_stamp();
        if let Some(e) = self.entries.iter_mut().find(|e| e.number == number) {
            e.stamp = next;
        }
    }

    /// Add a profile and make it current. Returns its file number
    /// (`max(N) + 1`), or `None` if the name is taken or blank.
    pub fn add(&mut self, name: &str) -> Option<i32> {
        let name = &clean_name(name);
        if name.is_empty() || self.find(name).is_some() {
            return None;
        }
        let number = self.entries.iter().map(|e| e.number).max().unwrap_or(0) + 1;
        let stamp = self.next_stamp();
        self.entries.push(UserEntry {
            name: name.to_owned(),
            number,
            stamp,
        });
        Some(number)
    }

    /// Drop profile `number` from the list (its file is the app's).
    pub fn remove(&mut self, number: i32) {
        self.entries.retain(|e| e.number != number);
    }

    /// Rename profile `number` (`0x00512630`): a case-only change of its
    /// own name is allowed; a name another profile has (ignoring case) is
    /// refused. Returns whether the name changed hands.
    pub fn rename(&mut self, number: i32, name: &str) -> bool {
        let name = clean_name(name);
        if name.is_empty()
            || self
                .entries
                .iter()
                .any(|e| e.number != number && e.name.eq_ignore_ascii_case(&name))
        {
            return false;
        }
        match self.entries.iter_mut().find(|e| e.number == number) {
            Some(e) => {
                e.name = name;
                true
            }
            None => false,
        }
    }

    fn next_stamp(&self) -> i32 {
        self.entries.iter().map(|e| e.stamp).max().unwrap_or(0) + 1
    }

    /// `user <number> <stamp> <name>`, the name running to the line end.
    pub fn write(&self) -> Vec<u8> {
        let mut s = String::new();
        write_header(&mut s, USERS_MAGIC);
        for e in &self.entries {
            s.push_str(&format!(
                "user {} {} {}\n",
                e.number,
                e.stamp,
                one_line(&e.name)
            ));
        }
        s.into_bytes()
    }

    pub fn read(bytes: &[u8]) -> Result<Users, SaveError> {
        let text = std::str::from_utf8(bytes).map_err(|_| SaveError::NotOurs)?;
        let mut users = Users::default();
        for (n, line) in body(text, USERS_MAGIC)? {
            let mut w = line.splitn(4, ' ');
            if w.next() != Some("user") {
                continue;
            }
            let mut int = || {
                w.next()
                    .and_then(|x| x.parse().ok())
                    .ok_or(SaveError::BadLine(n))
            };
            let (number, stamp) = (int()?, int()?);
            let name = w.next().ok_or(SaveError::BadLine(n))?.to_owned();
            users.entries.push(UserEntry {
                name,
                number,
                stamp,
            });
        }
        Ok(users)
    }
}

fn one_line(s: &str) -> String {
    s.replace(['\n', '\r'], " ")
}

/// A typed name as the NEW USER dialog keeps it (`0x005333c0`): runs of
/// spaces become one, with none at either end. Line breaks count as spaces.
pub fn clean_name(s: &str) -> String {
    one_line(s)
        .split(' ')
        .filter(|w| !w.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// The high-score tables (`highscores.dat`): Time Trial and Challenge per
/// tank, and one list per Adventure level. Kept so nothing is lost on
/// import; no screen shows them yet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HighScores {
    pub trial: [Vec<Score>; 4],
    pub challenge: [Vec<Score>; 4],
    pub levels: [Vec<Score>; LEVEL_SLOTS],
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Score {
    pub name: String,
    pub value: i32,
}

impl Default for HighScores {
    fn default() -> Self {
        HighScores {
            trial: Default::default(),
            challenge: Default::default(),
            levels: std::array::from_fn(|_| Vec::new()),
        }
    }
}

impl HighScores {
    fn lists(&self) -> impl Iterator<Item = (String, &Vec<Score>)> {
        let t = self.trial.iter().enumerate();
        let c = self.challenge.iter().enumerate();
        let l = self.levels.iter().enumerate();
        t.map(|(i, s)| (format!("trial{}", i + 1), s))
            .chain(c.map(|(i, s)| (format!("challenge{}", i + 1), s)))
            .chain(l.map(|(i, s)| (format!("level{i}"), s)))
    }

    fn list_mut(&mut self, id: &str) -> Option<&mut Vec<Score>> {
        let idx = |p: &str| id.strip_prefix(p)?.parse::<usize>().ok();
        if let Some(t) = idx("trial") {
            self.trial.get_mut(t.checked_sub(1)?)
        } else if let Some(t) = idx("challenge") {
            self.challenge.get_mut(t.checked_sub(1)?)
        } else {
            self.levels.get_mut(idx("level")?)
        }
    }

    /// `score <list> <value> <name>`, in list order.
    pub fn write(&self) -> Vec<u8> {
        let mut s = String::new();
        write_header(&mut s, SCORES_MAGIC);
        for (id, list) in self.lists() {
            for e in list {
                s.push_str(&format!("score {id} {} {}\n", e.value, one_line(&e.name)));
            }
        }
        s.into_bytes()
    }

    pub fn read(bytes: &[u8]) -> Result<HighScores, SaveError> {
        let text = std::str::from_utf8(bytes).map_err(|_| SaveError::NotOurs)?;
        let mut hs = HighScores::default();
        for (n, line) in body(text, SCORES_MAGIC)? {
            let mut w = line.splitn(4, ' ');
            if w.next() != Some("score") {
                continue;
            }
            let bad = SaveError::BadLine(n);
            let list = w.next().and_then(|id| hs.list_mut(id)).ok_or(bad.clone())?;
            let value = w.next().and_then(|v| v.parse().ok()).ok_or(bad.clone())?;
            let name = w.next().unwrap_or("").to_owned();
            list.push(Score { name, value });
        }
        Ok(hs)
    }
}

// ------------------------------------------------- the original's .dat files

/// A little-endian `DataSync` reader (`save-format.md#encoding`).
struct Dat<'a> {
    b: &'a [u8],
    at: usize,
}

impl<'a> Dat<'a> {
    fn new(b: &'a [u8]) -> Self {
        Dat { b, at: 0 }
    }

    fn take(&mut self, n: usize) -> Result<&'a [u8], SaveError> {
        let s = self
            .b
            .get(self.at..self.at + n)
            .ok_or(SaveError::BadDat("file too short"))?;
        self.at += n;
        Ok(s)
    }

    fn i32(&mut self) -> Result<i32, SaveError> {
        Ok(i32::from_le_bytes(self.take(4)?.try_into().unwrap()))
    }

    fn u16(&mut self) -> Result<u16, SaveError> {
        Ok(u16::from_le_bytes(self.take(2)?.try_into().unwrap()))
    }

    fn bool(&mut self) -> Result<bool, SaveError> {
        Ok(self.take(1)?[0] != 0)
    }

    fn bools<const N: usize>(&mut self) -> Result<[bool; N], SaveError> {
        let mut a = [false; N];
        for x in &mut a {
            *x = self.bool()?;
        }
        Ok(a)
    }

    /// A u16 length and that many single-byte characters (Latin-1).
    fn string(&mut self) -> Result<String, SaveError> {
        let n = self.u16()? as usize;
        Ok(self.take(n)?.iter().map(|&c| c as char).collect())
    }
}

/// Import `user<N>.dat` (`Profile::Sync`, `save-format.md#field-order`):
/// the current 232-byte format and the legacy one, then the load fix-ups.
/// Fields the file lacks keep their reset values.
pub fn import_user_dat(bytes: &[u8]) -> Result<Profile, SaveError> {
    let mut r = Dat::new(bytes);
    let mut p = Profile::default();
    // A first dword below 0x7fffffff (unsigned) is no marker: an older
    // file that starts with the shells.
    let legacy = (r.i32()? as u32) < 0x7fff_ffff;
    if legacy {
        r.at = 0;
    }
    p.shells = r.i32()?;
    p.tank = r.i32()?;
    p.level = r.i32()?;
    p.completed = r.bool()?;
    p.has_progress = r.bool()?;
    p.vt_bubbulator = r.i32()?;
    p.vt_attractor = r.i32()?;
    p.vt_background = r.i32()?;
    p.levels_started = r.i32()?;
    p.times_beaten = r.i32()?;
    p.vt_emptied = r.i32()?;
    p.store_key = r.i32()?;
    p.store_salt = r.i32()?;
    p.bonus_purchases = r.i32()?;
    p.pet_slots = r.i32()?;
    p.pets = r.bools()?;
    p.vt_backgrounds = r.bools()?;
    p.store_bought = r.bools()?;
    for t in 0..4 {
        p.challenge_cleared[t] = if legacy { r.i32()? != 0 } else { r.bool()? };
        p.challenge_best[t] = r.i32()?;
        p.trial_best[t] = r.i32()?;
    }
    if !legacy {
        p.story_pages = r.i32()? as u32;
        p.story_page_32 = r.i32()?;
        p.cheat_flags = r.i32()?;
    }
    for t in &mut p.best_times {
        *t = r.i32()?;
    }
    if !legacy {
        p.scr_key = r.i32()?;
    }
    p.apply_load_fixups();
    Ok(p)
}

/// Import `users.dat` (`ProfileMgr::SyncUserList`, version 14). Another
/// version reads as an empty list, as in the original.
pub fn import_users_dat(bytes: &[u8]) -> Result<Users, SaveError> {
    let mut r = Dat::new(bytes);
    let mut users = Users::default();
    if r.i32()? != 14 {
        return Ok(users);
    }
    for _ in 0..r.u16()? {
        let name = r.string()?;
        let stamp = r.i32()?;
        let number = r.i32()?;
        users.entries.push(UserEntry {
            name,
            number,
            stamp,
        });
    }
    Ok(users)
}

/// Import `highscores.dat` (`HighScores::Sync`, version 2). Another
/// version gives empty tables (the original loads its placeholder ones).
pub fn import_highscores_dat(bytes: &[u8]) -> Result<HighScores, SaveError> {
    let mut r = Dat::new(bytes);
    let mut hs = HighScores::default();
    if r.i32()? != 2 {
        return Ok(hs);
    }
    let list = |r: &mut Dat| -> Result<Vec<Score>, SaveError> {
        (0..r.u16()?)
            .map(|_| {
                Ok(Score {
                    name: r.string()?,
                    value: r.i32()?,
                })
            })
            .collect()
    };
    for t in 0..4 {
        hs.trial[t] = list(&mut r)?;
        hs.challenge[t] = list(&mut r)?;
    }
    for l in &mut hs.levels {
        *l = list(&mut r)?;
    }
    Ok(hs)
}

/// Shells banked in `scr<N>.dat` for a profile with key `scr_key`
/// (`ScrFile::Read`): the dword after the key and 50 filler dwords. `None`
/// if the key doesn't match.
pub fn scr_banked_shells(bytes: &[u8], scr_key: i32) -> Result<Option<i32>, SaveError> {
    let mut r = Dat::new(bytes);
    if r.i32()? != scr_key {
        return Ok(None);
    }
    r.take(50 * 4)?;
    Ok(Some(r.i32()?))
}

/// `ScrFile::CreditShells`: add the banked shells (at most 100 000) and
/// draw a new key from the global stream. The caller deletes the file.
pub fn credit_scr_shells(p: &mut Profile, banked: i32, global_rng: &mut sexy_core::rand::MtRand) {
    p.add_shells(banked.min(100_000));
    p.scr_key = global_rng.next_u31() as i32;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_profile() -> Profile {
        let mut p = Profile {
            tank: 3,
            level: 4,
            shells: 123_456,
            completed: true,
            has_progress: true,
            times_beaten: 2,
            levels_started: 40,
            pet_slots: 4,
            bonus_purchases: 3,
            vt_bubbulator: 1,
            vt_background: 2,
            vt_emptied: 5,
            store_key: -7,
            store_salt: 0x1234_5678,
            story_pages: 0x8000_0001,
            story_page_32: 1,
            cheat_flags: 0x23,
            scr_key: 99,
            ..Profile::default()
        };
        p.pets[3] = true;
        p.pets[23] = true;
        p.best_times[0] = 61;
        p.best_times[20] = 999;
        p.trial_best[1] = 5000;
        p.challenge_best[3] = 3300;
        p.challenge_cleared[2] = true;
        p.vt_backgrounds[5] = true;
        p.store_bought[7] = true;
        p
    }

    #[test]
    fn save_profile_round_trips() {
        let p = sample_profile();
        let bytes = write_profile(&p);
        assert_eq!(read_profile(&bytes), Ok(p));
        let fresh = Profile::default();
        assert_eq!(read_profile(&write_profile(&fresh)), Ok(fresh));
    }

    #[test]
    fn save_profile_tolerates_unknown_and_missing_keys() {
        let text = "openinsaniquarium-profile 1\ntank 2\nfuture_thing 1 2 3\n\nshells 5\n";
        let p = read_profile(text.as_bytes()).unwrap();
        assert_eq!((p.tank, p.level, p.shells), (2, 1, 5));
        assert_eq!(p.best_times, [-1; LEVEL_SLOTS]);
    }

    #[test]
    fn save_rejects_foreign_newer_and_malformed() {
        assert_eq!(read_profile(b"hello 1\n"), Err(SaveError::NotOurs));
        assert_eq!(read_profile(b""), Err(SaveError::NotOurs));
        assert_eq!(
            read_profile(b"openinsaniquarium-profile 2\n"),
            Err(SaveError::TooNew(2))
        );
        assert_eq!(
            read_profile(b"openinsaniquarium-profile 1\ntank x\n"),
            Err(SaveError::BadLine(2))
        );
        assert_eq!(
            read_profile(b"openinsaniquarium-profile 1\npets 1 0\n"),
            Err(SaveError::BadLine(2))
        );
        assert_eq!(
            Users::read(b"openinsaniquarium-profile 1\n"),
            Err(SaveError::NotOurs)
        );
    }

    #[test]
    fn save_users_round_trip_and_stamps() {
        let mut u = Users::default();
        assert_eq!(u.add("Ann"), Some(1));
        assert_eq!(u.add("Bob Two"), Some(2));
        assert_eq!(u.add("Ann"), None, "names are unique");
        assert_eq!(u.add(" aNN "), None, "ignoring case and spaces");
        assert_eq!(u.add("  "), None);
        assert_eq!(clean_name("  Bob   Two "), "Bob Two");
        assert_eq!(u.current().unwrap().name, "Bob Two");
        u.touch(1);
        assert_eq!(u.current().unwrap().name, "Ann");
        let back = Users::read(&u.write()).unwrap();
        assert_eq!(back, u);
        assert_eq!(u.add("Cy\nX"), Some(3));
        let back = Users::read(&u.write()).unwrap();
        assert_eq!(back.entries[2].name, "Cy X");
        assert!(!u.rename(3, "bob two"), "taken by another, ignoring case");
        assert!(!u.rename(3, "   "));
        assert!(!u.rename(9, "Nobody"));
        assert!(u.rename(1, "ANN"), "a case-only change of its own name");
        assert!(u.rename(3, "  Cy   Z "));
        assert_eq!(
            u.entries
                .iter()
                .map(|e| e.name.as_str())
                .collect::<Vec<_>>(),
            ["ANN", "Bob Two", "Cy Z"]
        );
        u.remove(3);
        assert_eq!(u.entries.len(), 2);
        assert_eq!(u.add("Dee"), Some(3), "numbers follow the highest left");
    }

    #[test]
    fn save_highscores_round_trip() {
        let mut hs = HighScores::default();
        hs.trial[0].push(Score {
            name: "Ann".into(),
            value: 1000,
        });
        hs.challenge[3].push(Score {
            name: "Bob Two".into(),
            value: 3300,
        });
        hs.levels[20].push(Score {
            name: "".into(),
            value: -5,
        });
        assert_eq!(HighScores::read(&hs.write()), Ok(hs));
    }

    /// A 232-byte `user<N>.dat` built field by field from the offsets in
    /// `save-format.md#field-order`.
    fn current_dat() -> Vec<u8> {
        let mut b = vec![0u8; 232];
        let put = |b: &mut Vec<u8>, at: usize, v: i32| {
            b[at..at + 4].copy_from_slice(&v.to_le_bytes());
        };
        put(&mut b, 0x00, i32::MIN);
        put(&mut b, 0x04, 4321);
        put(&mut b, 0x08, 2);
        put(&mut b, 0x0c, 3);
        b[0x10] = 0;
        b[0x11] = 1;
        put(&mut b, 0x12, 1);
        put(&mut b, 0x16, 1);
        put(&mut b, 0x1a, 4);
        put(&mut b, 0x1e, 17);
        put(&mut b, 0x22, 0);
        put(&mut b, 0x26, 6);
        put(&mut b, 0x2a, 77);
        put(&mut b, 0x2e, 0x0bad_cafe);
        put(&mut b, 0x32, 2);
        put(&mut b, 0x36, 4);
        b[0x3a + 21] = 1; // Nostradamus
        b[0x52] = 1;
        b[0x52 + 3] = 1;
        b[0x58 + 6] = 1;
        for t in 0..4 {
            let at = 0x60 + 9 * t;
            b[at] = u8::from(t == 1);
            put(&mut b, at + 1, -1);
            put(&mut b, at + 5, 100 * t as i32);
        }
        put(&mut b, 0x84, 0x0000_0105);
        put(&mut b, 0x88, 0);
        put(&mut b, 0x8c, 0x42);
        for i in 0..21 {
            put(&mut b, 0x90 + 4 * i, if i < 7 { 50 + i as i32 } else { -1 });
        }
        put(&mut b, 0xe4, 0x5151);
        b
    }

    #[test]
    fn save_import_user_dat_offsets() {
        let p = import_user_dat(&current_dat()).unwrap();
        assert_eq!((p.shells, p.tank, p.level), (4321, 2, 3));
        assert!(!p.completed && p.has_progress);
        assert_eq!(
            (p.vt_bubbulator, p.vt_attractor, p.vt_background),
            (1, 1, 4)
        );
        assert_eq!((p.levels_started, p.times_beaten, p.vt_emptied), (17, 0, 6));
        assert_eq!((p.store_key, p.store_salt), (77, 0x0bad_cafe));
        assert_eq!((p.bonus_purchases, p.pet_slots), (2, 4));
        // 2-3: pets 0..=6 from progress, plus Nostradamus from the file.
        let owned: Vec<usize> = (0..PET_COUNT).filter(|&i| p.pets[i]).collect();
        assert_eq!(owned, vec![0, 1, 2, 3, 4, 5, 6, 21]);
        assert_eq!(p.vt_backgrounds, [true, false, false, true, false, false]);
        assert!(p.store_bought[6] && p.store_bought.iter().filter(|&&x| x).count() == 1);
        assert_eq!(p.challenge_cleared, [false, true, false, false]);
        assert_eq!(p.challenge_best, [-1; 4]);
        assert_eq!(p.trial_best, [0, 100, 200, 300]);
        assert_eq!((p.story_pages, p.story_page_32), (0x105, 0));
        assert_eq!(p.cheat_flags, 0x02, "bit 6 cleared on load");
        assert_eq!(&p.best_times[..8], &[50, 51, 52, 53, 54, 55, 56, -1]);
        assert_eq!(p.scr_key, 0x5151);
    }

    #[test]
    fn save_import_legacy_user_dat() {
        // Legacy: no marker, i32 cleared flags, no +0x7c/+0x80/+0x84/+0x88.
        let cur = current_dat();
        let mut b = Vec::new();
        b.extend_from_slice(&cur[0x04..0x60]);
        for t in 0..4 {
            let at = 0x60 + 9 * t;
            b.extend_from_slice(&i32::from(cur[at]).to_le_bytes());
            b.extend_from_slice(&cur[at + 1..at + 9]);
        }
        b.extend_from_slice(&cur[0x90..0xe4]);
        assert_eq!(b.len(), 224);
        let p = import_user_dat(&b).unwrap();
        assert_eq!((p.shells, p.tank, p.level), (4321, 2, 3));
        assert_eq!(p.challenge_cleared, [false, true, false, false]);
        assert_eq!(p.trial_best, [0, 100, 200, 300]);
        assert_eq!(p.story_pages, 0);
        assert_eq!(p.cheat_flags, 0x02, "reset value");
        assert_eq!(p.best_times[6], 56);
        assert_eq!(p.scr_key, 0, "reset value");
    }

    #[test]
    fn save_import_rejects_short_files() {
        assert!(import_user_dat(&current_dat()[..231]).is_err());
        assert!(import_users_dat(&[14, 0, 0, 0, 1]).is_err());
    }

    fn dat_string(b: &mut Vec<u8>, s: &[u8]) {
        b.extend_from_slice(&(s.len() as u16).to_le_bytes());
        b.extend_from_slice(s);
    }

    #[test]
    fn save_import_users_dat() {
        let mut b = 14i32.to_le_bytes().to_vec();
        b.extend_from_slice(&2u16.to_le_bytes());
        for (name, stamp, n) in [(&b"Ren\xe9"[..], 3, 1), (b"Abe", 5, 4)] {
            dat_string(&mut b, name);
            b.extend_from_slice(&i32::to_le_bytes(stamp));
            b.extend_from_slice(&i32::to_le_bytes(n));
        }
        let u = import_users_dat(&b).unwrap();
        assert_eq!(u.entries.len(), 2);
        assert_eq!(u.entries[0].name, "René", "Latin-1");
        assert_eq!(u.current().unwrap().number, 4);
        let mut u2 = u.clone();
        assert_eq!(u2.add("New"), Some(5));
        assert_eq!(u2.current().unwrap().stamp, 6);
        b[0] = 13;
        assert_eq!(import_users_dat(&b), Ok(Users::default()));
    }

    #[test]
    fn save_import_highscores_dat() {
        let mut b = 2i32.to_le_bytes().to_vec();
        for list in 0..29u16 {
            let n = list % 3;
            b.extend_from_slice(&n.to_le_bytes());
            for k in 0..n {
                dat_string(&mut b, b"AB");
                b.extend_from_slice(&i32::to_le_bytes(i32::from(list * 10 + k)));
            }
        }
        let hs = import_highscores_dat(&b).unwrap();
        // Lists in file order: trial1, challenge1, trial2, … then levels.
        assert_eq!(hs.trial[0].len(), 0);
        assert_eq!(hs.challenge[0].len(), 1);
        assert_eq!(hs.challenge[0][0].value, 10);
        assert_eq!(hs.trial[1][1].value, 21);
        assert_eq!(hs.levels[0].len(), 2, "list 8");
        assert_eq!(hs.levels[20].len(), 1, "list 28");
        assert_eq!(hs.levels[20][0].value, 280);
        assert_eq!(HighScores::read(&hs.write()), Ok(hs));
    }

    #[test]
    fn save_scr_credit() {
        let mut b = 0x5151i32.to_le_bytes().to_vec();
        b.extend(std::iter::repeat_n(0xaa, 200));
        b.extend_from_slice(&250_000i32.to_le_bytes());
        b.extend(std::iter::repeat_n(0xaa, 200));
        assert_eq!(scr_banked_shells(&b, 1), Ok(None));
        assert_eq!(scr_banked_shells(&b, 0x5151), Ok(Some(250_000)));
        let mut p = Profile::default();
        let mut g = sexy_core::rand::MtRand::new(5);
        credit_scr_shells(&mut p, 250_000, &mut g);
        assert_eq!(p.shells, 200 + 100_000);
        assert_eq!(p.scr_key, sexy_core::rand::MtRand::new(5).next_u31() as i32);
    }
}
