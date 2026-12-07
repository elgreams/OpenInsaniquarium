//! Adventure progress (the parts of the player profile the game flow needs).
//! Spec: `docs/re/screens/hatch-screen.md#1-from-the-last-egg-piece-to-the-hatch-screen`.
//! Every field `user<N>.dat` holds is kept, even the ones no system uses
//! yet, so that saving and importing lose nothing
//! (`docs/re/assets/save-format.md`); `crate::save` turns this into bytes.

use sexy_core::rand::MtRand;

/// Pets in profile order (id = index). Ids 20–23 aren't won from eggs.
pub const PET_COUNT: usize = 24;

/// Hatch id for the tank 4-5 boss reveal (no pet).
pub const BOSS_REVEAL: i32 = 999;

/// Pet 19 (PRESTO), awarded with 5000 shells for beating the final boss.
pub const PRESTO: i32 = 0x13;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Profile {
    /// `+0x1c`, `+0x20`: the next Adventure level.
    pub tank: i32,
    pub level: i32,
    /// `+0x00 + id`: pets owned.
    pub pets: [bool; PET_COUNT],
    /// `+0x48`: Virtual Tank shells.
    pub shells: i32,
    /// `+0x50`: times the game was beaten.
    pub times_beaten: i32,
    /// `+0x59`: game completed.
    pub completed: bool,
    /// `+0x5a + id`: pets chosen on the pet screen for the next level.
    pub chosen: [bool; PET_COUNT],
    /// `+0xb0`: bonus purchases made (0 for a fresh profile). Each
    /// `ShowBonusScreen` visit offers one item; the order is fixed
    /// (`bonus-screen.md#the-offer`).
    pub bonus_purchases: i32,
    /// `+0xb4`: how many pets the pet screen lets you choose (3).
    pub pet_slots: i32,
    /// `+0x58`: Adventure started (set by every advance).
    pub has_progress: bool,
    /// `+0x4c`: levels started.
    pub levels_started: i32,
    /// `+0x54`: Virtual Tank counter read by alien kind 0x15.
    pub vt_emptied: i32,
    /// `+0x90`, `+0x94`: Virtual Tank Bubbulator / Alien Attractor bought.
    pub vt_bubbulator: i32,
    pub vt_attractor: i32,
    /// `+0x8c`: Virtual Tank background in use (0-based).
    pub vt_background: i32,
    /// `+0x72`: Virtual Tank backgrounds owned.
    pub vt_backgrounds: [bool; 6],
    /// `+0xa0`: store-stock key (low dword; the high one isn't saved).
    pub store_key: i32,
    /// `+0x98`: store seed salt.
    pub store_salt: i32,
    /// `+0xa8`: store slot `i` of the current stock bought.
    pub store_bought: [bool; 8],
    /// `+0x78 + t`: Challenge tank `t + 1` cleared.
    pub challenge_cleared: [bool; 4],
    /// `+0x11c + 4t`: Challenge best (lowest), −1 = none.
    pub challenge_best: [i32; 4],
    /// `+0x10c + 4t`: Time Trial best (highest), −1 = none.
    pub trial_best: [i32; 4],
    /// `+0x7c`: unlocked story pages 0..31 (bit mask).
    pub story_pages: u32,
    /// `+0x80`: story page 32 unlocked.
    pub story_page_32: i32,
    /// `+0x84`: cheat/option bit flags (bit 1 set on a new profile).
    pub cheat_flags: i32,
    /// `+0xb8`: best time per Adventure level in seconds, −1 = none
    /// (index [`level_index`]).
    pub best_times: [i32; LEVEL_SLOTS],
    /// `+0x88`: key tying `scr<N>.dat` to this profile.
    pub scr_key: i32,
}

/// Adventure levels with a best-time slot: tanks 1–4 (5 each) and 5-1.
pub const LEVEL_SLOTS: usize = 21;

/// Best-time slot of Adventure level `tank`-`level` (`0x00500dd0`).
pub fn level_index(tank: i32, level: i32) -> Option<usize> {
    let idx = 5 * tank - 6 + level;
    ((1..=5).contains(&level) && (0..LEVEL_SLOTS as i32).contains(&idx)).then_some(idx as usize)
}

/// `Profile::Reset` (`0x00501530`) without its two global-stream draws
/// (`store_salt` and `scr_key` stay 0; see [`Profile::new_user`]).
impl Default for Profile {
    fn default() -> Self {
        let mut vt_backgrounds = [false; 6];
        vt_backgrounds[0] = true;
        Profile {
            tank: 1,
            level: 1,
            pets: [false; PET_COUNT],
            shells: 200,
            times_beaten: 0,
            completed: false,
            chosen: [false; PET_COUNT],
            bonus_purchases: 0,
            pet_slots: 3,
            has_progress: false,
            levels_started: 0,
            vt_emptied: 0,
            vt_bubbulator: 0,
            vt_attractor: 0,
            vt_background: 0,
            vt_backgrounds,
            store_key: 0,
            store_salt: 0,
            store_bought: [false; 8],
            challenge_cleared: [false; 4],
            challenge_best: [-1; 4],
            trial_best: [-1; 4],
            story_pages: 0,
            story_page_32: 0,
            cheat_flags: 1 << 1,
            best_times: [-1; LEVEL_SLOTS],
            scr_key: 0,
        }
    }
}

impl Profile {
    /// A new profile: `Profile::Reset`, which draws the store salt and then
    /// the screensaver key from the global stream.
    pub fn new_user(global_rng: &mut MtRand) -> Self {
        let store_salt = global_rng.next_u31() as i32;
        let scr_key = global_rng.next_u31() as i32;
        Profile {
            store_salt,
            scr_key,
            ..Profile::default()
        }
    }

    /// What `ProfileMgr::LoadProfile` does after reading the file
    /// (`save-format.md#load-sequence`): own the pets earlier levels award
    /// (`0x00501450`), then clear cheat bit 6. The owned count isn't
    /// stored, so there is nothing to recompute.
    pub fn apply_load_fixups(&mut self) {
        let n = if self.completed {
            20
        } else {
            5 * self.tank - 6 + self.level - i32::from(self.tank > 4)
        };
        for owned in self
            .pets
            .iter_mut()
            .take(n.clamp(0, PET_COUNT as i32) as usize)
        {
            *owned = true;
        }
        self.cheat_flags &= !(1 << 6);
    }

    /// `0x005013d0`: back to 1-1, keeping pets and shells. The menu does
    /// this when the profile sits past the last level.
    pub fn restart_adventure(&mut self) {
        self.tank = 1;
        self.level = 1;
        self.vt_emptied = 0;
        self.has_progress = false;
    }

    /// Change the shells by `delta`, clamped to 0..9 999 999 (`0x00501200`).
    pub fn add_shells(&mut self, delta: i32) {
        self.shells = self.shells.saturating_add(delta).clamp(0, 9_999_999);
    }

    /// The pets `PopulateLevel` adds (`sim/level-start.md`, step 3): with
    /// at most 3 owned, every owned pet with id 0..=18; otherwise the ones
    /// chosen on the pet screen (ids 0..=23). In id order.
    pub fn level_pets(&self) -> Vec<i32> {
        if self.pet_count() <= 3 {
            (0..19).filter(|&id| self.pets[id as usize]).collect()
        } else {
            (0..PET_COUNT as i32)
                .filter(|&id| self.chosen[id as usize])
                .collect()
        }
    }

    /// Does `App::NextLevel` show the pet screen (`pet-screen.md#when-it-
    /// appears`)? TODO(spec): bonus rounds and Virtual Tank.
    pub fn needs_pet_screen(&self) -> bool {
        self.pet_count() > 3 && self.tank != 5
    }

    /// Number of owned pets (`+0x18`).
    pub fn pet_count(&self) -> usize {
        self.pets.iter().filter(|&&p| p).count()
    }

    /// The end of `Board::BuyEggPiece` (`0x00545960`) after the last egg
    /// piece of board level `tank`-`level`, normal Adventure path: advance
    /// the profile, then award the level's pet. Returns the hatch-screen id.
    /// No RNG.
    pub fn finish_level(&mut self, tank: i32, level: i32) -> i32 {
        self.advance();
        let id = if tank == 4 && level == 5 {
            BOSS_REVEAL
        } else if tank == 5 {
            PRESTO
        } else {
            tank * 5 + level - 6
        };
        if (0..PET_COUNT as i32).contains(&id) {
            self.pets[id as usize] = true;
            if id == PRESTO {
                self.add_shells(5000);
            }
        }
        id
    }

    /// `Profile::AdvanceLevel` (`0x00501370`).
    pub fn advance(&mut self) {
        self.has_progress = true;
        self.level += 1;
        if self.tank == 4 && self.level == 6 {
            // No bonus round after tank 4: straight to the final boss.
            self.tank = 5;
            self.level = 1;
        }
        if self.tank == 5 && self.level >= 2 {
            self.times_beaten += 1;
            self.completed = true;
        }
        if self.level > 6 || (self.completed && self.level > 5) {
            self.tank += 1;
            self.level = 1;
        }
    }

    /// `App::IsBonusRound` (`0x0054b2a0`), Adventure.
    pub fn is_bonus_round(&self) -> bool {
        self.level == 6
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tank_1_awards_and_advance() {
        let mut p = Profile::default();
        assert_eq!(p.finish_level(1, 1), 0, "Stinky");
        assert_eq!((p.tank, p.level), (1, 2));
        assert_eq!(p.level_pets(), vec![0]);
        assert_eq!(p.finish_level(1, 2), 1, "Niko");
        for l in 3..=5 {
            p.finish_level(1, l);
        }
        assert_eq!((p.tank, p.level), (1, 6));
        assert!(p.is_bonus_round());
        assert_eq!(p.pet_count(), 5);
    }

    #[test]
    fn tank_4_skips_its_bonus_round() {
        let mut p = Profile {
            tank: 4,
            level: 5,
            ..Profile::default()
        };
        assert_eq!(p.finish_level(4, 5), BOSS_REVEAL);
        assert_eq!((p.tank, p.level), (5, 1));
        assert_eq!(p.finish_level(5, 1), PRESTO);
        assert!(p.completed && p.shells == 200 + 5000);
    }

    #[test]
    fn load_fixups_grant_earlier_pets() {
        let mut p = Profile {
            tank: 3,
            level: 2,
            cheat_flags: 0x42,
            ..Profile::default()
        };
        p.pets[22] = true;
        p.apply_load_fixups();
        assert_eq!(p.pet_count(), 12, "Stinky..Seymour (0..=10) and Stanley");
        assert!(p.pets[10] && !p.pets[11] && p.pets[22]);
        assert_eq!(p.cheat_flags, 0x02);
        let mut p = Profile {
            tank: 5,
            level: 1,
            ..Profile::default()
        };
        p.apply_load_fixups();
        assert_eq!(p.pet_count(), 19, "no Presto before 5-1 is beaten");
        p.completed = true;
        p.apply_load_fixups();
        assert_eq!(p.pet_count(), 20);
    }

    #[test]
    fn level_slots() {
        assert_eq!(level_index(1, 1), Some(0));
        assert_eq!(level_index(4, 5), Some(19));
        assert_eq!(level_index(5, 1), Some(20));
        assert_eq!(level_index(1, 6), None);
        assert_eq!(level_index(5, 2), None);
    }
}
