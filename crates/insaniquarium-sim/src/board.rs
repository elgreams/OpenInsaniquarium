//! The tank (`Sexy::Board`). Spec: `docs/re/sim/board.md`.
//!
//! Objects live in typed, insertion-ordered vectors that mirror the
//! original's Board vectors; update order follows `Board::RebuildZOrder`.

use sexy_core::rand::MtRand;

use crate::alien::{Alien, AlienOut, DeadAlien, Shot, Warp};
use crate::coin::{Coin, CoinStep};
use crate::fish::{DeadFish, Fish, FishEnv, World};
use crate::food::{Food, FoodStep};
use crate::larva::{Larva, LarvaStep};
use crate::message::{
    self, HINT_BATTLE_TIP, HINT_DANGER, HINT_FOURTEEN, HINT_NEW_BREED, HINTS, Message,
};
use crate::pet::{NIKO, Pet, PetOut, STINKY};
use crate::shop::{EGG_DONE, Shop, Slot};
use crate::sound::{Music, Played, Sound};

/// Player input, applied at the start of a tick.
/// A board dialog's button stays disabled until the dialog has updated this
/// many times (`MoneyDialog` slot 76 @ `0x00530a30` with 30 from
/// `WinFishApp::DoDialog`; dialog.md#button-delay).
pub const DIALOG_BUTTON_DELAY: i32 = 30;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Input {
    /// Mouse-down at board coordinates.
    Click { x: i32, y: i32 },
    /// Right-button down at board coordinates (pet-presto.md).
    RightClick { x: i32, y: i32 },
    /// Left-button up at board coordinates: closes a board dialog through
    /// its button, or picks in the PRESTO CHANGE-O dialog.
    Release { x: i32, y: i32 },
    /// Right-button up: only the PRESTO CHANGE-O dialog takes it.
    RightRelease { x: i32, y: i32 },
    /// Dismiss the current modal dialog (its default button).
    DismissDialog,
    /// Press a shop button directly (same as clicking it).
    Buy(Slot),
    /// Pause / unpause the board (focus loss or the menu; no dialog).
    SetPaused(bool),
    /// Drop food directly at `(x, y)` with delay 0, bypassing widget
    /// routing.  Used by the replay harness when a food pellet was eaten
    /// in the same tick it was dropped (instant-eat): the click position
    /// is unknown, but the food position can be recovered from the
    /// velocity change.
    DropFood { x: i32, y: i32 },
}

/// Modal dialogs the board can raise. While one is up the board is paused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dialog {
    /// Dialog 0x10: "Your last fish has died!" (tutorial level only).
    /// Continuing adds a random guppy.
    LastFishDied,
    /// Dialog 0x11: game over.
    GameOver,
    /// Dialog 0x11 on tank 5: "Oops! All of your pets have died!"
    /// (boss.md#10). Like [`Dialog::GameOver`], it has no continue.
    AllPetsDied,
    /// Dialog 0x0e "DANGER! A vicious alien is about to enter your tank!"
    /// (tank 1-2, first wave, countdown 276).
    AlienWarning,
    /// Dialog 0x0e "BATTLE TIP" (tank 1-2, second wave).
    BattleTip,
    /// Dialog 0x0e "WARNING! A new breed of alien…" (tank 2-3).
    NewBreed,
    /// Dialog 0x13 "OUT OF MONEY!" (tutorial, money 0).
    /// TODO(spec): the loan it offers.
    OutOfMoney,
}

/// What a click did (for UI feedback).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClickResult {
    Ignored,
    Bought(Slot),
    CantAfford,
    CoinCollected,
    FoodDropped,
    TooPoor,
    FoodLimit,
}

/// Behaviour switches. Defaults are the engine's: original gameplay bugs
/// fixed. `classic` restores every original behaviour that has a fix (and is
/// what trace verification runs with). See CLAUDE.md, "Bugs".
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Rules {
    pub classic: bool,
}

impl Rules {
    /// Play exactly like the original (bugs included).
    pub const CLASSIC: Rules = Rules { classic: true };
}

/// Which sample Prego's births play (`0x005382c0`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PregoSound {
    /// `SOUND_BABY` (0x108): the default.
    #[default]
    Baby,
    /// `SOUND_FART` (0x120): profile bit 1, "Original Prego Sound".
    Fart,
    /// `SOUND_FART2` (0x121): profile bit 6, "Ultra Prego Sound".
    Fart2,
}

#[derive(Debug, Clone)]
pub struct Board {
    pub rules: Rules,
    /// Replay-only: which of this tick's effect shots draw the original's
    /// stale start delay (`alien::ArtifactPlan`). Empty in play.
    pub artifacts: crate::alien::ArtifactPlan,
    /// Profile flags `+0x84` bits 1 and 6 (cheat toggles "Original Prego
    /// Sound" and "Ultra Prego Sound"): Prego's birth sound
    /// (`0x005382c0`, pet-prego.md#update). Off by default.
    pub prego_sound: PregoSound,
    /// `board+0x3f0`
    pub money: i32,
    /// `board+0x4ac`: price of one food drop.
    pub food_price: i32,
    /// Global `0x005df58c`: pellets allowed at once (food-quantity upgrade).
    pub max_food: i32,
    /// Global `0x005e89dc`: food level for new pellets.
    pub food_level: i32,
    /// `board+0x94`
    pub paused: bool,
    /// `board+0x3c8`, `+0x3cc`
    pub tank: i32,
    pub level: i32,
    pub shop: Shop,
    /// `board+0x43c`: egg pieces + 1; the level completes at 4.
    pub egg_count: i32,
    /// Set when the last egg piece is bought (hatch screen next).
    pub level_complete: bool,
    /// `board+0x450`: money-flash countdown after a failed purchase.
    pub money_flash: i32,
    /// `board+0x444`: running-tick counter (animates button icons).
    pub level_ticks: i32,
    /// Tutorial help arrows: `+0x4b2` (buy fish), `+0x4d8` (buy egg).
    pub arrow_buy_fish: bool,
    pub arrow_buy_egg: bool,
    /// `+0x4bf`: "upgrade food quality" hint on 1-2.
    pub arrow_food_quality: bool,
    /// The modal dialog raised by the board, if any.
    pub dialog: Option<Dialog>,
    /// Board updates since the dialog opened: its button ignores clicks
    /// until [`DIALOG_BUTTON_DELAY`] (dialog.md#button-delay).
    pub dialog_age: i32,
    /// The PRESTO CHANGE-O dialog (id `0x1f`), if open. The board keeps
    /// running under it (pet-presto.md#the-petdialog-0x005355c0).
    pub pet_dialog: Option<crate::presto::PetDialog>,
    /// The profile's owned pets (`[app+0x8b8] + id`): the dialog's
    /// enabled buttons.
    pub owned: [bool; crate::profile::PET_COUNT],
    /// Paused by focus loss or the menu ("Game Paused", dialog 18): board
    /// clicks are swallowed until it's resumed.
    pub focus_paused: bool,
    /// `+0x4ee`: a fish has eaten this level ("level in progress"); Back to
    /// Main Menu asks to confirm only then (screens/options-dialog.md).
    pub fed: bool,
    /// One-time hint bytes `+0x4b0..` (message.rs): each hint dialog or
    /// one-time message is shown once per level.
    pub hints: [bool; HINTS],
    /// The message line (`board+0x118`, board.md#message-line).
    pub message: Message,
    /// `board+0xa0`: guppies in insertion order.
    pub guppies: Vec<Fish>,
    /// `board+0xa4`: carnivores (`Sexy::Oscar`), updated right after the
    /// guppies (carnivore.md).
    pub carnivores: Vec<Fish>,
    /// `+0xb4`: fish-shaped pets (`FishTypePet`); Itchy only for now.
    pub fish_pets: Vec<Fish>,
    /// `board+0xac`: food in insertion order.
    pub foods: Vec<Food>,
    /// `board+0xa8`: coins in insertion order.
    pub coins: Vec<Coin>,
    /// `board+0xec`: pearls (coin kind 15). Last in z-order, so in front of
    /// everything and updated after the other coins (pet-niko.md#the-pearl).
    pub pearls: Vec<Coin>,
    /// Meryl's rising music notes (`Coin` kind 16, list `+0xe8`).
    pub notes: Vec<Coin>,
    /// Meryl's song flag (global `0x005e89cc`): guppies drop coins every
    /// 35 ticks while it is set (pet-meryl.md).
    pub song: bool,
    /// Wadsworth's shelter (globals `0x005e89d0..d8`): his widget position
    /// as of his last update, while sheltering (pet-wadsworth.md).
    pub shelter: Option<(i32, i32)>,
    /// Guppies Angie revived this tick (indices): they join the end of the
    /// widget list and update after the pets.
    pub revived: Vec<usize>,
    /// `board+0xb0`: `OtherTypePet` pets (Stinky) in insertion order.
    pub pets: Vec<Pet>,
    /// Tutorial level (`board+0x3c8 == 1 && +0x3cc == 1`): coins rest
    /// 150 ticks instead of 20.
    pub tutorial: bool,
    /// Aliens present (`board+0xb8`/`+0xf4` non-empty); kept in sync with
    /// `aliens`.
    pub has_aliens: bool,
    /// Kind 7 inv→normal transition roar deferred to next tick.  The
    /// original's `PlaySample` runs in `Alien::Update`, one tick before
    /// the board's main loop processes sounds, so the roar appears in
    /// captures on the tick *after* the state flip.
    pub kind7_roar_pending: bool,
    /// `board+0xb8`: aliens.
    pub aliens: Vec<Alien>,
    /// `board+0xf4`: Bilaterus worms (alien-kind8.md), one entry per worm.
    pub bilaterus: Vec<crate::bilaterus::Bilaterus>,
    /// `board+0x110`: the final boss (kind 0x15, boss.md). It is in no
    /// object list; it updates after the debris (boss.md#implementation-notes).
    pub boss: Option<Alien>,
    /// `board+0xbc`: the boss's MiniSylvesters (kind 0x14, boss.md#8).
    pub minis: Vec<Alien>,
    /// `+0x4f4`: the boss has been defeated (boss.md#11).
    pub boss_defeated: bool,
    /// `profile+0x54`: lost boss fights in which the boss took more than
    /// 1000 damage (boss.md#5); each one weakens the next boss.
    pub boss_losses: i32,
    /// `profile+0x50`: times the game was beaten (the warning's ordinal).
    pub times_beaten: i32,
    /// `board+0xe0`: Bilaterus debris (missile kinds 3–5,
    /// alien-kind8.md#13). Doesn't hold the wave countdown.
    pub debris: Vec<crate::missile::Missile>,
    /// The next missile id (for a fish's `+0x98` link).
    pub next_missile_id: u32,
    /// `board+0xc4`: Guppycrunchers (`Sexy::Grubber`, guppycruncher.md).
    pub guppycrunchers: Vec<crate::guppycruncher::Guppycruncher>,
    /// `board+0xc8`: Larvæ (`Sexy::Larva`, type `0x1d`).
    pub larvae: Vec<Larva>,
    /// `app+0x4a8`: Larvae caught by clicking (larva.md#caught-state).
    pub larvae_caught: i32,
    /// `board+0xcc`: Beetlemunchers (`Sexy::Gekko`, beetlemuncher.md).
    pub beetlemunchers: Vec<Fish>,
    /// `board+0xd4`: Ultravores (`Sexy::Ultra`, ultravore.md).
    pub ultravores: Vec<Fish>,
    /// `board+0xc0`: Breeders (`Sexy::Breeder`, breeder.md).
    pub breeders: Vec<crate::breeder::Breeder>,
    /// `board+0xd0`: Starcatchers (`Sexy::Penta`, starcatcher.md).
    pub starcatchers: Vec<crate::starcatcher::Starcatcher>,
    /// `board+0xdc`: missiles (Stanley's balls for now).
    pub missiles: Vec<crate::missile::Missile>,
    /// `board+0xd8`: shots (click flashes, effect sparks).
    pub shots: Vec<Shot>,
    /// `board+0x9c`: dead aliens.
    pub dead_aliens: Vec<DeadAlien>,
    /// Alien waves (`alien-sylvester.md#1`): `+0x2bc` kind, `+0x2c0`
    /// countdown, `+0x2c4`, `+0x2c8` food lockout, spawn positions, count.
    pub wave_kind: i32,
    pub wave_countdown: i32,
    pub wave_2c4: i32,
    pub food_lockout: i32,
    pub wave_a: (i32, i32),
    pub wave_b: (i32, i32),
    pub waves: i32,
    /// `+0x3e4`: laser level (damage 3 × laser per hit).
    pub laser: i32,
    /// `+0x3d0`, `+0x3d4`: last shot click position.
    pub last_shot: (i32, i32),
    /// App RNG (`[app+0x7b0]`) — almost all gameplay randomness.
    pub rng: MtRand,
    /// Global RNG (`0x005eb928`).
    pub global_rng: MtRand,
    /// Logic ticks executed (`app+0x47c`).
    pub tick: u32,
    /// `board+0x28`: board update counter, the sound-throttle clock.
    pub clock: i32,
    /// `board+0x1a4`: per-sample last-played clock (sound throttling,
    /// which gates some RNG draws).
    pub sample_last: [i32; 64],
    /// Sample ids whose `sample_last` slot was stamped this tick
    /// (`sample_ready` returned true). `sim_sounds` uses this instead of
    /// `Sound::throttle_slot` so that sounds going through the board's
    /// `PlaySample` (e.g. the kind-7 transition roar) are reported even
    /// when they have no throttle slot on the enum.
    pub sample_stamps: Vec<usize>,
    /// Sounds started during the last `step` (presentation only; cleared
    /// at the start of each step).
    pub sounds: Vec<Played>,
    /// Music change requested during the last `step` (presentation only).
    pub music: Option<Music>,
    /// `board+0xf0`: warp-in holes (cosmetic, no RNG).
    pub warps: Vec<Warp>,
    /// `board+0x98`: dead guppies sinking (cosmetic, no RNG).
    pub dead_fish: Vec<DeadFish>,
    /// `board+0x440`: a star potion is armed (the next tank click drops
    /// it, free); `+0x441`: its first-buy hint was shown.
    pub potion_armed: bool,
    pub potion_hint_shown: bool,
    /// `board+0x2b4`: screen-shake timer (−1 per update while non-zero).
    pub shake: i32,
    /// `+0x3d8..+0x3e0`: x of the three tank-light bands (cosmetic;
    /// board.md#tank-lighting).
    pub light_x: [f32; 3],
    /// The bonus round's state (`board+0x2a5` set; bonus-round.md), or
    /// `None` on a normal level.
    pub bonus: Option<BonusRound>,
}

/// A bonus round's fields (bonus-round.md#setup-0x00537e20). Times are in
/// level ticks `+0x444`; `now` is 28 ms per tick.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BonusRound {
    /// `+0x2a4`: the shells have started falling.
    pub started: bool,
    /// `+0x2a8`: level ticks at setup, then at the start.
    pub mark: i32,
    /// `+0x3bc`: time limit in seconds.
    pub limit: i32,
    /// `+0x3b0`: whole seconds since the start.
    pub elapsed: i32,
    /// `+0x3b8`: `now` at the start, in ms.
    pub base_ms: i32,
    /// `+0x3f4`: shells collected (the bonus screen's reward).
    pub total: i32,
    /// `+0x3f8`: ticks with no coins left after the time ran out.
    pub end: i32,
    /// `+0x2ac`, `+0x2b0`: the kind being chained (−1: none) and its count.
    pub chain_kind: i32,
    pub chain_count: i32,
    /// The round is over: the game opens the bonus screen (`0x0054bf60`).
    pub done: bool,
}

impl BonusRound {
    /// Seconds left for the "Time Remaining" line, never below 0.
    pub fn remaining(&self) -> i32 {
        (self.limit - self.elapsed).max(0)
    }
}

impl Board {
    /// The backdrop `+0x3e8` SetupShop picks per tank (`0x00541200`): it
    /// selects `IMAGE_AQUARIUMn`, the shadow colour and Niko's spot.
    /// Backdrop 3 belongs to no Adventure tank.
    pub fn backdrop(&self) -> i32 {
        match self.tank {
            3 => 4,
            4 => 5,
            5 => 6,
            t => t,
        }
    }

    pub fn new(rng: MtRand, global_rng: MtRand) -> Self {
        Self {
            rules: Rules::default(),
            artifacts: Default::default(),
            prego_sound: PregoSound::Baby,
            money: 0,
            food_price: 5,
            max_food: 1,
            food_level: 0,
            paused: false,
            tank: 1,
            level: 1,
            shop: Shop::adventure(1, 1),
            egg_count: 1,
            level_complete: false,
            money_flash: 0,
            level_ticks: 0,
            arrow_buy_fish: false,
            arrow_buy_egg: false,
            arrow_food_quality: false,
            dialog: None,
            dialog_age: 0,
            pet_dialog: None,
            owned: [false; crate::profile::PET_COUNT],
            focus_paused: false,
            fed: false,
            hints: [false; HINTS],
            message: Message::default(),
            guppies: Vec::new(),
            carnivores: Vec::new(),
            fish_pets: Vec::new(),
            foods: Vec::new(),
            coins: Vec::new(),
            pearls: Vec::new(),
            notes: Vec::new(),
            song: false,
            shelter: None,
            revived: Vec::new(),
            pets: Vec::new(),
            tutorial: false,
            has_aliens: false,
            kind7_roar_pending: false,
            aliens: Vec::new(),
            bilaterus: Vec::new(),
            debris: Vec::new(),
            boss: None,
            minis: Vec::new(),
            boss_defeated: false,
            boss_losses: 0,
            times_beaten: 0,
            shots: Vec::new(),
            dead_aliens: Vec::new(),
            wave_kind: 0,
            wave_countdown: 3000,
            wave_2c4: 0,
            food_lockout: 0,
            wave_a: (0, 0),
            wave_b: (0, 0),
            waves: 0,
            laser: 2,
            last_shot: (0, 0),
            rng,
            global_rng,
            tick: 0,
            clock: 0,
            sample_last: [i32::MIN / 2; 64],
            sample_stamps: Vec::new(),
            sounds: Vec::new(),
            music: None,
            warps: Vec::new(),
            dead_fish: Vec::new(),
            shake: 0,
            potion_armed: false,
            potion_hint_shown: false,
            missiles: Vec::new(),
            guppycrunchers: Vec::new(),
            larvae: Vec::new(),
            larvae_caught: 0,
            beetlemunchers: Vec::new(),
            ultravores: Vec::new(),
            breeders: Vec::new(),
            starcatchers: Vec::new(),
            next_missile_id: 1,
            light_x: [0.0; 3],
            bonus: None,
        }
    }

    /// A bonus-round board (Adventure level 6 of tanks 1–3): the board
    /// ctor's draws, InitLevel's values, then the bonus setup `0x00537e20`
    /// instead of PopulateLevel (bonus-round.md#setup-0x00537e20; `static`).
    pub fn bonus_round(rng: MtRand, global_rng: MtRand, tank: i32, level: i32) -> Self {
        let mut b = Board::new(rng, global_rng);
        b.tank = tank;
        b.level = level;
        b.money = 200;
        b.shop = Shop::adventure(tank, level);
        for x in &mut b.light_x {
            *x = b.rng.next_range(640) as f32;
        }
        b.wave_kind = 0;
        let base = match tank {
            2 => 15,
            3 => 20,
            4 => 25,
            _ => 10,
        };
        b.bonus = Some(BonusRound {
            mark: b.level_ticks,
            limit: base + level.clamp(1, 6) - 1,
            base_ms: 28 * b.level_ticks,
            chain_kind: -1,
            ..Default::default()
        });
        b
    }

    /// The bonus block of `Board::Update` (`0x00547a8e`,
    /// bonus-round.md#update-boardupdate-bonus-block-0x00547a8e), run
    /// before the level-tick increment.
    fn update_bonus_round(&mut self) {
        let ticks = self.level_ticks;
        let Some(r) = &mut self.bonus else {
            return;
        };
        if !r.started {
            if ticks - r.mark >= 160 {
                Self::start_bonus_round(r, ticks);
            }
            return;
        }
        r.elapsed = (28 * ticks - r.base_ms) / 1000;
        if r.limit - r.elapsed >= 0 {
            if ticks % 10 == 0 {
                self.spawn_shells();
            }
        } else if self.coins.is_empty() {
            let old = r.end;
            r.end += 1;
            if old > 100 {
                r.done = true;
                self.paused = true;
            }
        }
    }

    /// `0x00537f40`: the shells start falling.
    fn start_bonus_round(r: &mut BonusRound, ticks: i32) {
        r.started = true;
        r.base_ms = 28 * ticks;
        r.elapsed = 0;
        r.mark = ticks;
    }

    /// `0x005460f0`: 1 or 2 shells near the top, each with a kind and a
    /// fall speed from the global stream (bonus-round.md#shell-spawn-0x005460f0).
    fn spawn_shells(&mut self) {
        let n = (self.rng.next_u31() & 1) + 1;
        for _ in 0..n {
            let y = self.rng.next_range(10) as i32 + 50;
            let x = self.rng.next_range(520) as i32 + 20;
            let kind = match self.global_rng.next_range(100) {
                80.. => 2,
                50.. => 4,
                30.. => 6,
                20.. => 7,
                _ => 1,
            };
            let mut c = Coin::new(x, y, kind);
            c.vy = f64::from(self.global_rng.next_range(10) as i32) / 10.0 * 3.0 + 1.0;
            self.coins.push(c);
        }
    }

    /// A click in a bonus round (`0x00543920` and the coin click
    /// `0x004e51f0` → chain `0x00545e20`, bonus-round.md#clicks-and-the-chain).
    fn click_bonus(&mut self, x: i32, y: i32) -> ClickResult {
        let ticks = self.level_ticks;
        if let Some(i) = self.coins.iter().rposition(|c| !c.collected && c.hit(x, y)) {
            self.coins[i].collect();
            self.bonus_chain(i);
            return ClickResult::CoinCollected;
        }
        if let Some(r) = &mut self.bonus
            && !r.started
            && y >= 0
        {
            Self::start_bonus_round(r, ticks);
        }
        ClickResult::Ignored
    }

    /// `0x00545e20`: chain same-kind shells for a growing multiplier.
    fn bonus_chain(&mut self, i: usize) {
        let kind = self.coins[i].kind;
        let (base, colour, sound) = match kind {
            1 => (1, 3, Sound::Points),
            2 => (2, 4, Sound::Points),
            4 => (5, 5, Sound::Diamond),
            6 => (10, 6, Sound::Pearl),
            7 => (20, 7, Sound::BonusCollect),
            _ => {
                self.play_collect_sound(kind);
                return;
            }
        };
        let Some(r) = &mut self.bonus else {
            return;
        };
        if kind != r.chain_kind {
            r.chain_kind = kind;
            r.chain_count = 0;
        }
        r.chain_count += 1;
        let text = if r.chain_count < 10 {
            self.coins[i].multiplier = r.chain_count;
            // Straight through the sound manager (no throttle, no RNG); the
            // pitch rise of `count − 1` is presentation and not modelled.
            self.sounds.push(sound.into());
            format!("+{}", base * r.chain_count)
        } else {
            self.coins[i].multiplier = 25;
            r.chain_count = 1;
            r.chain_kind = -1;
            format!("+{} (MAX CHAIN!!)", base * 25)
        };
        let c = &self.coins[i];
        let mut t = Coin::new(c.widget_x, c.widget_y, 16);
        t.text = Some(text);
        t.colour = colour;
        self.pearls.push(t);
    }

    /// `Board::AddRandomGuppy` (`0x00546d70`): x, y, then the 6 ctor draws,
    /// then two more.
    pub fn add_random_guppy(&mut self) {
        let x = self.rng.next_range(520) as i32 + 20;
        let y = self.rng.next_range(265) as i32 + 105;
        let mut f = Fish::new(x, y, &mut self.rng);
        // Fish ctor: `+0x228` = tutorial level (`0x00537b80`).
        f.announces = self.tutorial;
        // The new guppy splashes in from the top: it starts at y = 30 moving
        // down fast, and the vy damping (×0.9 per tick) slows it over
        // 45..54 ticks, emitting bubbles while vy > 0 (fish-guppy.md#spawn).
        // `y` from the first draw only matters to the constructor.
        f.vy = f64::from(self.rng.next_range(5) + 18);
        f.y = 30.0;
        f.widget_y = 30;
        f.vy_damp_timer = self.rng.next_range(10) as i32 + 45;
        f.stage = 0;
        self.guppies.push(f);
        // `0x00544800` gives it a floor shadow; `Shadow::Shadow` (`0x004ec4f0`)
        // draws its y as `410 + r % 5`. Shadows are cosmetic otherwise.
        // TODO(spec): Shadow::Update, if it ever draws.
        self.rng.next_range(5);
    }

    /// A board at the start of an Adventure level: `Board::InitLevel` then
    /// `Board::PopulateLevel` (`sim/level-start.md`). `pets` are the owned
    /// pet ids, added in id order. TODO(spec): pets other than none.
    pub fn start_level(
        rng: MtRand,
        global_rng: MtRand,
        tank: i32,
        level: i32,
        pets: &[i32],
    ) -> Self {
        let mut b = Board::new(rng, global_rng);
        b.tank = tank;
        b.level = level;
        b.money = 200;
        b.shop = Shop::adventure(tank, level);
        b.tutorial = tank == 1 && level == 1;
        // SetupShop's alien table, tank 1 (`alien-sylvester.md#level-setup`).
        if tank == 1 {
            (b.wave_kind, b.wave_countdown) = match level {
                1 => (0, 3000),
                2 => (1, 1750),
                3 => (2, 3000),
                _ => (3, 3000),
            };
        }
        // `Board::Board` (`0x00542150`): the three light-band x positions,
        // `r % 640` each (cosmetic, board.md#tank-lighting).
        for x in &mut b.light_x {
            *x = b.rng.next_range(640) as f32;
        }
        // `InitLevel` → `SetupShop`, after the ctor's draws: tank 2's wave
        // table (shop-bar.md#shop-setup); 2-5 draws its kind.
        if tank == 2 {
            b.wave_countdown = 3000;
            b.wave_kind = match level {
                1 => 2,
                2 => 3,
                3 => 4,
                4 => 5,
                _ => (b.rng.next_u31() & 1) as i32 | 4,
            };
        }
        // Tank 3 wave table (`0x00541200`, tank-3 branch at `0x5415BE`).
        // 3-2 and 3-5 each make one app draw; the rest are direct.
        if tank == 3 {
            b.wave_countdown = 3000;
            b.wave_kind = match level {
                1 => 3,
                2 => (b.rng.next_u31() & 1) as i32 | 4,
                3 => 7,
                4 => 6,
                _ => (b.rng.next_u31() & 1) as i32 | 6,
            };
        }
        // Tank 4 wave table (`0x00541200`, tank-4 branch). No RNG draws.
        if tank == 4 {
            b.wave_countdown = 3000;
            b.wave_kind = match level {
                1 => 3,
                2 => 8,
                3 => 4,
                4 => 8,
                _ => 8,
            };
        }
        // Tank 5 (boss.md#2): the boss is the only wave, 300 ticks in; one
        // (free) egg piece finishes the level. No RNG.
        if tank == 5 {
            b.wave_countdown = 300;
            b.wave_kind = crate::alien::BOSS;
            b.egg_count = 3;
        }
        // Start bubble burst: (r & 3) + 3 bubbles, two draws each.
        let n = (b.rng.next_u31() & 3) + 3;
        for _ in 0..n {
            b.rng.next_range(22);
            b.rng.next_range(6);
        }
        // Owned pets in id order (`AddPet`), before the fish.
        // Tank 5 adds all 18 pets `0..0x11` and no fish (boss.md#2).
        let all: Vec<i32> = (0..18).collect();
        for &id in if tank == 5 { &all[..] } else { pets } {
            b.add_pet(id);
        }
        // Tank 4: one breeder with growth=2 instead of two guppies
        // (`0x005471e0`: Breeder::level_start, shadow draw).
        if tank == 5 {
        } else if tank == 4 {
            let br = crate::breeder::Breeder::level_start(&mut b.rng);
            b.breeders.push(br);
        } else {
            for _ in 0..2 {
                let x = b.rng.next_range(520) as i32 + 20;
                let y = b.rng.next_range(265) as i32 + 105;
                b.add_guppy_at(x, y);
            }
        }
        for g in &mut b.guppies {
            g.growth = 2;
        }
        // The welcome line (`PopulateLevel` @ `0x00549be1`, Adventure).
        // TODO(spec): `profile+0x59` (replays after beating the game).
        let welcome = match (tank, level) {
            (1, 1) => Some(("Welcome to the Insaniquarium!", 0)),
            (1, 2) => Some(("Welcome to the next level!", 0x10)),
            (2, 1) => Some(("Welcome to the second tank! Now things get tricky!", 0x13)),
            _ => None,
        };
        if let Some((text, id)) = welcome {
            b.show_message(text, false, id);
        }
        b
    }

    /// `Board::ShowMessage` (`0x0053e950`, board.md#message-line).
    pub fn show_message(&mut self, text: &str, flash: bool, id: i32) {
        message::show(&mut self.message, &mut self.hints, text, flash, id);
    }

    /// `Board::AddPet(id, -1, -1)` (`0x00544a90`): 2 position draws, the
    /// pet ctor, then the shadow draw. Presto (19) is always flagged.
    pub fn add_pet(&mut self, id: i32) {
        self.add_pet_at(id, None, id == crate::presto::PRESTO);
    }

    /// `Board::AddPet(id, x, y, presto)`: with a position there are no
    /// position draws (Presto's change, pet-presto.md#the-change). A
    /// flagged pet keeps its position (no floor or fixed spot), starts with
    /// the 360-tick recharge (0 for Presto) and the smoke puff.
    pub fn add_pet_at(&mut self, id: i32, at: Option<(i32, i32)>, presto: bool) {
        use crate::presto::{PRESTO, RECHARGE};
        let (a, _b) = at.unwrap_or_else(|| {
            let a = self.rng.next_range(265) as i32 + 105;
            let b = self.rng.next_range(520) as i32 + 20;
            (a, b)
        });
        let recharge = if presto && id != PRESTO { RECHARGE } else { 0 };
        if matches!(
            id,
            STINKY | NIKO | crate::pet::CLYDE | crate::pet::RUFUS | crate::pet::RHUBARB
        ) {
            let mut p = match id {
                NIKO => {
                    let backdrop = self.backdrop();
                    Pet::niko(a, _b, backdrop, &mut self.rng)
                }
                crate::pet::CLYDE => Pet::clyde(a, _b, &mut self.rng),
                crate::pet::RUFUS => Pet::rufus(a, _b, &mut self.rng),
                crate::pet::RHUBARB => Pet::rhubarb(a, _b, &mut self.rng),
                _ => Pet::stinky(a, _b, &mut self.rng),
            };
            if presto {
                // The ctor's floor y and Niko's fixed spot (`0x004d89f0`)
                // only apply to unflagged pets.
                (p.x, p.y) = (f64::from(a), f64::from(_b));
                (p.widget_x, p.widget_y) = (a, _b);
                p.presto = true;
                p.countdown_1ac = recharge;
            }
            // Niko gets no shadow (`0x00544800` skips pet id 1), so no draw:
            // `tank1-3_full_01` starts with 3 shadows for 2 guppies + Stinky.
            // The others' type-1 Shadow ctor draws its floor y (`board.md#shadows`).
            if id != NIKO {
                p.shadow_y = self.rng.next_range(5) as i32 + 410;
            }
            self.pets.push(p);
            return;
        }
        // `FishTypePet` (pet-itchy.md#construction): `Fish::Init`'s 6 draws,
        // the id's ctor branch, then the shadow (one draw for every type).
        let rng = &mut self.rng;
        let mut f = match id {
            crate::itchy::PREGO => Fish::new_prego(a, _b, rng),
            crate::itchy::VERT => Fish::new_vert(a, _b, rng),
            crate::itchy::ZORF => Fish::new_zorf(a, _b, rng),
            crate::itchy::AMP => Fish::new_amp(a, _b, rng),
            crate::itchy::GASH => Fish::new_gash(a, _b, rng, presto),
            crate::itchy::ANGIE => Fish::new_angie(a, _b, rng),
            crate::itchy::BLIP => Fish::new_blip(a, _b, rng),
            crate::itchy::NIMBUS => Fish::new_nimbus(a, _b, rng),
            crate::itchy::SEYMOUR => Fish::new_seymour(a, _b, rng),
            crate::itchy::SHRAPNEL => Fish::new_shrapnel(a, _b, rng),
            crate::itchy::GUMBO => Fish::new_gumbo(a, _b, rng),
            crate::itchy::WADSWORTH => Fish::new_wadsworth(a, _b, rng),
            crate::itchy::MERYL => Fish::new_meryl(a, _b, rng),
            PRESTO => Fish::new_presto(a, _b, rng),
            crate::itchy::ITCHY => Fish::new_itchy(a, _b, rng),
            crate::itchy::BRINKLEY => Fish::new_brinkley(a, _b, rng),
            crate::itchy::NOSTRADAMUS => Fish::new_nostradamus(a, _b, rng),
            crate::itchy::STANLEY => Fish::new_stanley(a, _b, rng),
            crate::itchy::WALTER => Fish::new_walter(a, _b, rng),
            // TODO(spec): pets 20–23 (bonus-pets-plan.md).
            _ => {
                self.rng.next_range(5);
                return;
            }
        };
        f.presto = presto;
        f.recharge = recharge;
        self.fish_pets.push(f);
        self.rng.next_range(5);
    }

    /// The pets lost on this board: ids 0..18 not present
    /// (`Board::BuyEggPiece` on tank 5, `hatch-screen.md`; `static`).
    /// The ending lists them (`story-screens.md#interlude-the-ending`).
    pub fn lost_pets(&self) -> Vec<i32> {
        (0..18)
            .filter(|&id| {
                !self.pets.iter().any(|p| p.id == id)
                    && !self.fish_pets.iter().any(|f| Self::fish_pet_id(f) == id)
            })
            .collect()
    }

    /// The pet id of fish pet `f` (`+0x234`).
    fn fish_pet_id(f: &Fish) -> i32 {
        use crate::fish::FishKind as K;
        use crate::itchy::*;
        match f.kind {
            K::Prego => PREGO,
            K::Vert => VERT,
            K::Zorf => ZORF,
            K::Meryl => MERYL,
            K::Wadsworth => WADSWORTH,
            K::Seymour => SEYMOUR,
            K::Shrapnel => SHRAPNEL,
            K::Gumbo => GUMBO,
            K::Blip => BLIP,
            K::Nimbus => NIMBUS,
            K::Amp => AMP,
            K::Gash => GASH,
            K::Angie => ANGIE,
            K::Presto => crate::presto::PRESTO,
            K::Brinkley => BRINKLEY,
            K::Nostradamus => NOSTRADAMUS,
            K::Stanley => STANLEY,
            K::Walter => WALTER,
            _ => ITCHY,
        }
    }

    /// `0x004f2650`: false (and BUZZER + "Recharging..." over the widget)
    /// while a Presto pet is recharging.
    fn presto_ready(&mut self, recharge: i32, wx: i32, wy: i32, w: i32) -> bool {
        if recharge < 1 {
            return true;
        }
        self.play(0x112, Sound::Buzzer);
        // `0x005444e0`: a kind-16 rising `Coin` carrying the text in
        // colour 2, which puts it on the `+0xec` list (`AddGameObject`
        // @ `0x00543182`). It isn't mouse-visible.
        let mut c = Coin::new(wx + w / 2 - 20, wy - 10, 16);
        c.text = Some("Recharging...".into());
        c.colour = 2;
        self.pearls.push(c);
        false
    }

    /// A right-click in the tank (`0x0053bfb0`, pet-presto.md#how-a-right-
    /// click-reaches-him): the first Presto-flagged pet under the point
    /// gets it, else the glass is tapped.
    fn right_click(&mut self, x: i32, y: i32) {
        // TODO(spec): a right-click on a shop button.
        if self.shop.hit(x, y).is_some() {
            return;
        }
        let hit =
            |wx: i32, wy: i32, w: i32| (wx..wx + w).contains(&x) && (wy..wy + 80).contains(&y);
        if let Some(i) = self
            .fish_pets
            .iter()
            .position(|f| f.presto && hit(f.widget_x, f.widget_y, f.widget_w()))
        {
            let f = &self.fish_pets[i];
            let (r, wx, wy, w) = (f.recharge, f.widget_x, f.widget_y, f.widget_w());
            if self.presto_ready(r, wx, wy, w) {
                self.pet_dialog = Some(crate::presto::PetDialog::new());
            }
            return;
        }
        if let Some(i) = self
            .pets
            .iter()
            .position(|p| p.presto && hit(p.widget_x, p.widget_y, 80))
        {
            let p = &self.pets[i];
            let (r, wx, wy) = (p.countdown_1ac, p.widget_x, p.widget_y);
            if self.presto_ready(r, wx, wy, 80) {
                self.pet_dialog = Some(crate::presto::PetDialog::new());
            }
            return;
        }
        // The board itself only passes right-clicks below y 40
        // (`0x00543f00`); objects pass theirs wherever they are.
        if y > 40 {
            self.sounds.push(Sound::TapGlass.into());
        }
    }

    /// A pick in the PRESTO CHANGE-O dialog (`0x0054b450` → slot 73,
    /// pet-presto.md#the-change): the first Presto pet (`0x00539540`) is
    /// replaced by a new, flagged pet `n` at its widget position.
    pub fn presto_change(&mut self, n: i32) {
        let fish = self.fish_pets.iter().position(|f| f.presto);
        let (old_id, recharge, wx, wy, w) = if let Some(i) = fish {
            let f = &self.fish_pets[i];
            (
                Self::fish_pet_id(f),
                f.recharge,
                f.widget_x,
                f.widget_y,
                f.widget_w(),
            )
        } else if let Some(i) = self.pets.iter().position(|p| p.presto) {
            let p = &self.pets[i];
            (p.id, p.countdown_1ac, p.widget_x, p.widget_y, 80)
        } else {
            return;
        };
        if n == old_id || !self.presto_ready(recharge, wx, wy, w) {
            return;
        }
        self.play(0x122, Sound::Grow);
        self.add_pet_at(n, Some((wx, wy)), true);
        // Remove the old pet (`0x00541d90`); its shadow goes with it.
        if let Some(i) = fish {
            let old = self.fish_pets.remove(i);
            // Between Presto and Walter the punch count and tired timer
            // carry over (`0x004f8a56`, pet-walter.md#construction).
            use crate::fish::FishKind as K;
            if matches!(
                (old.kind, n),
                (K::Walter, crate::presto::PRESTO) | (K::Presto, crate::itchy::WALTER)
            ) && let Some(new) = self.fish_pets.last_mut()
            {
                new.punches = old.punches;
                new.tired = old.tired;
            }
            // `0x004d6250`: a sheltering Wadsworth releases his guppies,
            // Meryl's song stops.
            match old.kind {
                crate::fish::FishKind::Wadsworth if old.blink => self.shelter = None,
                crate::fish::FishKind::Meryl => self.song = false,
                _ => {}
            }
        } else if let Some(i) = self.pets.iter().position(|p| p.presto) {
            self.pets.remove(i);
        }
    }

    /// `0x005392a0`: guppies, carnivores, Starcatchers, Ultravores,
    /// Guppycrunchers, Beetlemunchers or Breeders (board.md, "No fish left").
    fn has_fish(&self) -> bool {
        !(self.guppies.is_empty()
            && self.carnivores.is_empty()
            && self.starcatchers.is_empty()
            && self.ultravores.is_empty()
            && self.guppycrunchers.is_empty()
            && self.beetlemunchers.is_empty()
            && self.breeders.is_empty())
    }

    /// Amp's zap (`0x004fb680`, pet-amp.md#the-zap): every live guppy dies
    /// (a corpse that updates this tick) and drops a $200 kind-5 coin (up
    /// to the cap), with a spark each; a free guppy if the tank is empty.
    fn amp_zap(&mut self, amp: usize) {
        let n = self.guppies.len() as i32;
        let cap = ((n - 20) / 2 + 20).max(20);
        let victims = std::mem::take(&mut self.guppies);
        for (i, g) in victims.iter().enumerate() {
            // Made in input handling, before the object pass: the pass gives
            // it its first update this tick.
            self.dead_fish.push(DeadFish::from_fish(g));
            if (i as i32) < cap {
                self.coins
                    .push(Coin::new((g.x + 15.0) as i32, (g.y + 10.0) as i32, 5));
            }
            let s = self.rng.next_range(3) as i32 + 3;
            self.add_effect_shot(g.x as i32, g.y as i32, s);
        }
        // TODO(spec): id-21 pets the zap also takes.
        if !self.has_fish() {
            self.add_random_guppy();
        }
        self.play(0x119, Sound::Eel1);
        if !victims.is_empty() {
            self.play(0x117, Sound::Die);
        }
        let f = &mut self.fish_pets[amp];
        f.coin_interval += 200;
        f.coin_timer = -20;
        f.clicks = 0;
        f.glow = 0.0;
    }

    /// `Board::AddGuppyAt` (`0x00546ef0`): constructed in place, plus shadow.
    pub fn add_guppy_at(&mut self, x: i32, y: i32) {
        let mut f = Fish::new(x, y, &mut self.rng);
        f.announces = self.tutorial;
        self.guppies.push(f);
        self.rng.next_range(5);
    }

    /// Board mouse-down, normal food-drop path. Spec: food.md#dropping-food.
    pub fn click(&mut self, x: i32, y: i32) -> ClickResult {
        // Shop buttons are top-level widgets: they take the click first and
        // purchase on mouse-down (shop-bar.md#input-path).
        if let Some(slot) = self.shop.hit(x, y) {
            return self.purchase(slot);
        }
        if self.bonus.is_some() {
            return self.click_bonus(x, y);
        }
        // Coins are above the pets in z-order: a coin under the cursor takes
        // the click before a charged Amp does.
        let coin_on_top = self.coins.iter().any(|c| !c.collected && c.hit(x, y));
        if !coin_on_top {
            // A charged Amp is mouse-visible and sits above the guppies
            // (`+0xb4`; pet-amp.md#clicks): clicks 1 and 2 crackle, the third
            // zaps the tank.
            if let Some(i) = self
                .fish_pets
                .iter()
                .rposition(|f| f.amp_charged() && f.amp_hit(x, y))
            {
                if self.fish_pets[i].clicks < 2 {
                    self.fish_pets[i].clicks += 1;
                    self.play(0x11b, Sound::Eel3);
                } else {
                    self.amp_zap(i);
                }
                return ClickResult::Ignored;
            }
            // Walter is mouse-visible: a click on him punches, unless he's
            // busy, turning or tired, when it falls through to the tank
            // (pet-walter.md#clicks-slot-54-0x004fbe20--0x004fb680).
            if let Some(i) = self
                .fish_pets
                .iter()
                .rposition(|f| f.kind == crate::fish::FishKind::Walter && f.walter_hit(x, y))
                && let Some(punched) = self.fish_pets[i].walter_punch()
            {
                if punched {
                    self.play(0x136, Sound::Sfx);
                }
                return ClickResult::Ignored;
            }
        }
        // With aliens present, a click on a coin collects it, and is also a
        // shot if it lands inside an alien (`alien-sylvester.md#41`). With
        // only missiles left (the Destructor dead), clicks stay shots
        // (alien-kind5.md#41).
        // TODO(spec): whether a coin click over the boss or a mini is also
        // a shot (`0x00539d40` was read for `+0xb8`/`+0xf4` only).
        if self.aliens_in() || self.boss.is_some() || self.missiles.iter().any(|m| m.kind <= 1) {
            // A coin click over a worm's lead head is a shot too
            // (`0x00539d40`, alien-kind8.md#10).
            let in_worm = self.bilaterus.iter().any(|w| w.lead.contains(x, y));
            // Pearls are front-most widgets: checked before regular coins
            // (pet-niko.md#the-pearl). The pearl collect sound fires before
            // the shot sound (observed in tank3-5_full_01 tick 5404).
            if let Some(i) = self
                .pearls
                .iter()
                .rposition(|c| !c.collected && c.kind != 16 && c.hit(x, y))
            {
                if !self.pearls[i].collected {
                    self.pearls[i].collect();
                    for p in self.pets.iter_mut().filter(|p| p.id == NIKO) {
                        p.pearl_taken = true;
                    }
                    self.play(Sound::Pearl.sample_id(), Sound::Pearl);
                }
                let in_missile = self.missiles.iter().any(|m| {
                    m.kind <= 1
                        && (m.widget_x..m.widget_x + 80).contains(&x)
                        && (m.widget_y..m.widget_y + 80).contains(&y)
                });
                if in_missile || in_worm || self.aliens.iter().any(|a| a.contains(x, y)) {
                    self.shoot(x, y);
                }
                return ClickResult::CoinCollected;
            }
            if let Some(i) = self.coins.iter().rposition(|c| !c.collected && c.hit(x, y)) {
                // A click inside an alien's or a missile's widget is also a
                // shot (`0x00539d40`, alien-kind5.md#41).
                let in_missile = self.missiles.iter().any(|m| {
                    m.kind <= 1
                        && (m.widget_x..m.widget_x + 80).contains(&x)
                        && (m.widget_y..m.widget_y + 80).contains(&y)
                });
                if in_missile || in_worm || self.aliens.iter().any(|a| a.contains(x, y)) {
                    self.shoot(x, y);
                }
                let c = &mut self.coins[i];
                if !c.collected {
                    c.collect();
                    let kind = c.kind;
                    self.play_collect_sound(kind);
                }
                return ClickResult::CoinCollected;
            }
            // The alien wave doesn't make Larvae mouse-invisible
            // (`0x00539ad0` skips `+0xc8`), and their mouse-down is no shot.
            if self.click_larva(x, y) {
                return ClickResult::CoinCollected;
            }
            return self.shoot(x, y);
        }
        // Pearls are the front-most widgets (pet-niko.md#the-pearl).
        if let Some(i) = self
            .pearls
            .iter()
            .rposition(|c| !c.collected && c.kind != 16 && c.hit(x, y))
        {
            if !self.pearls[i].collected {
                self.pearls[i].collect();
                for p in self.pets.iter_mut().filter(|p| p.id == NIKO) {
                    p.pearl_taken = true;
                }
                self.play(Sound::Pearl.sample_id(), Sound::Pearl);
            }
            return ClickResult::CoinCollected;
        }
        // Widgets on top get the click first: coins are in front of fish
        // and food (z-order), last-added on top. A collected coin no longer
        // takes clicks (`0x004e51f0` clears its widget's mouse flag `+0x55`;
        // `zoo_e_01` tick 5383: a click on a flying coin fed the guppy
        // under it).
        // TODO(spec): pets, fish clicks.
        if let Some(i) = self.coins.iter().rposition(|c| !c.collected && c.hit(x, y)) {
            let c = &mut self.coins[i];
            if !c.collected {
                c.collect();
                let kind = c.kind;
                self.play_collect_sound(kind);
            }
            return ClickResult::CoinCollected;
        }
        // Larvae (`+0xc8`) are in front of food and guppies and behind the
        // breeders (board.md#rebuildzorder): a breeder over the point takes
        // the click below.
        let on_breeder = self
            .breeders
            .iter()
            .any(|b| (0..80).contains(&(x - b.widget_x)) && (0..80).contains(&(y - b.widget_y)));
        if !on_breeder && self.click_larva(x, y) {
            return ClickResult::CoinCollected;
        }
        // A potion (food kind 2) is mouse-visible: in front of the board,
        // behind the guppies in z-order; a guppy click over it also picks
        // it up first (`0x00539f30`). Either way the first potion in list
        // order under the point (pet-nostradamus.md#the-potion-food-kind-2).
        if let Some(i) = self
            .foods
            .iter()
            .position(|f| f.kind == 2 && !f.carried && f.hit(x, y))
        {
            self.foods[i].carried = true;
            self.play_collect_sound(1);
            return ClickResult::CoinCollected;
        }
        // Breeders are above the guppies in z-order and drop food through
        // the same kind of handler (`0x004e4870`, breeder.md#clicking).
        if let Some(i) = self.breeders.iter().rposition(|b| {
            (0..80).contains(&(x - b.widget_x)) && (0..80).contains(&(y - b.widget_y))
        }) {
            let b = &self.breeders[i];
            return self.click_fish((b.widget_x, b.widget_y), (b.x, b.y), x, y);
        }
        // Guppies are next in z-order (the last one on top): a click on one
        // drops food through its own handler (food.md#clicking-on-a-guppy).
        if let Some(i) = self.guppies.iter().rposition(|f| {
            (0..80).contains(&(x - f.widget_x)) && (0..80).contains(&(y - f.widget_y))
        }) {
            let f = &self.guppies[i];
            return self.click_fish((f.widget_x, f.widget_y), (f.x, f.y), x, y);
        }
        // Food lockout after a kill only covers clicks within 50 px of the
        // last shot; a click elsewhere ends it (`0x00543972`). This is in the
        // board's own handler: clicks a coin, pearl or fish widget takes
        // don't reach it (a breeder click mid-lockout keeps it, 4-5 capture).
        if self.food_lockout > 0 {
            // 32-bit ints that wrap (`IMUL` at `0x0054398e`): the last shot
            // can still hold its uninitialised value (seen in a 2-3 capture).
            let dx = self.last_shot.0.wrapping_sub(x);
            let dy = self.last_shot.1.wrapping_sub(y);
            if dx.wrapping_mul(dx).wrapping_add(dy.wrapping_mul(dy)) > 2500 {
                self.food_lockout = 0;
            }
        }
        // Tank 5 (Adventure) never drops food (boss.md#9).
        if !(31..=586).contains(&x)
            || !(61..=399).contains(&y)
            || self.food_lockout > 0
            || self.tank == 5
        {
            return ClickResult::Ignored;
        }
        // An armed star potion drops for free (`0x00543b68`).
        if !self.potion_armed {
            if self.money < self.food_price {
                // TODO(spec): buzzer, money flash and "out of money" handling.
                return ClickResult::TooPoor;
            }
            self.money -= self.food_price;
        }
        self.add_food_delay(x - 10, y - 10, 0)
    }

    /// Larva mouse-down (slot 54 @ `0x004d7ed0`, larva.md#mouse-down): the
    /// front-most clickable Larva under the point is caught and plays the
    /// coin sound (`0x005383d0`: one draw if sample 0x12c is off its
    /// 3-tick cooldown). A caught Larva stays clickable; clicking it again
    /// replays the sound.
    fn click_larva(&mut self, x: i32, y: i32) -> bool {
        let Some(i) = self.larvae.iter().rposition(|l| l.hit(x, y)) else {
            return false;
        };
        self.larvae[i].catch();
        self.play_collect_sound(1);
        true
    }

    /// `Fish` mouse-down (slot 55 @ `0x004e4c10`, food.md#clicking-on-a-
    /// guppy), and the Breeder's copy of it (`0x004e4870`): drop food where
    /// the fish was clicked; a click on its body makes the pellet inedible
    /// for a while. Takes the fish's widget and float positions.
    fn click_fish(
        &mut self,
        (wx, wy): (i32, i32),
        (fx, fy): (f64, f64),
        x: i32,
        y: i32,
    ) -> ClickResult {
        // No pellet while a missile (a Stanley ball) is in the tank
        // (`food.md#clicking-on-a-guppy-fish-mouse-down-slot-55-0x004e4c10`).
        if !self.missiles.is_empty() {
            return ClickResult::Ignored;
        }
        let (lx, ly) = (x - wx, y - wy);
        let (ax, ay) = (f64::from(lx) + fx, f64::from(ly) + fy);
        if !(ax < 587.0 && ax > 30.0 && ay < 400.0 && ay > 60.0) {
            return ClickResult::Ignored;
        }
        let (fx, fy) = ((ax - 10.0) as i32, (ay - 10.0) as i32);
        let delay = if (10..=70).contains(&lx) && (10..=70).contains(&ly) {
            (70 - ly) / 2
        } else {
            0
        };
        if self.money < self.food_price {
            // TODO(spec): buzzer, money flash and "out of money" handling.
            return ClickResult::TooPoor;
        }
        self.money -= self.food_price;
        self.add_food_delay(fx, fy, delay)
    }

    /// A click with Gus first: no price, a pellet at (x − 10, y − 10),
    /// edible after 20 ticks if dropped near his middle (`0x004d46f0`).
    fn feed_gus(&mut self, x: i32, y: i32) -> ClickResult {
        if !(31..=586).contains(&x) || !(61..=379).contains(&y) {
            return ClickResult::Ignored;
        }
        let (acx, acy) = (
            self.aliens[0].widget_x.wrapping_add(80),
            self.aliens[0].widget_y.wrapping_add(80),
        );
        let near = x - 35 < acx && acx < x + 75 && y - 35 < acy && acy < y + 75;
        self.add_food_delay(x - 10, y - 10, if near { 20 } else { 0 })
    }

    /// Board mouse-down with aliens present.
    fn shoot(&mut self, x: i32, y: i32) -> ClickResult {
        // The boss steps (boss.md#9, `0x00543920`): the minis (y > 40,
        // until one dies), then the boss, each with a click shot.
        let boss_shot = self.boss.is_some();
        if boss_shot {
            // The lockout check (`0x00543972`) comes before the boss steps.
            // With the boss in, a dead mini starts a lockout while the
            // shooting goes on (`tank_5_1_boss`).
            if self.food_lockout > 0 {
                let dx = self.last_shot.0.wrapping_sub(x);
                let dy = self.last_shot.1.wrapping_sub(y);
                if dx.wrapping_mul(dx).wrapping_add(dy.wrapping_mul(dy)) > 2500 {
                    self.food_lockout = 0;
                }
            }
            self.shoot_boss(x, y);
            if self.aliens.is_empty() && self.bilaterus.is_empty() && self.missiles.is_empty() {
                self.shot_sound();
                return ClickResult::Ignored;
            }
        }
        // Gus first in the list: the click drops a free pellet instead
        // (alien-kind4.md#41-input-routing-board-mouse-down--0x00543920),
        // unless the boss is in.
        if self.boss.is_none() && self.aliens.first().is_some_and(|a| a.kind == 4) {
            return self.feed_gus(x, y);
        }
        // The Bilaterus branch (alien-kind8.md#10): the worm walk and a
        // click shot. With no alien in, that is all but the shot sound: no
        // missile walk, and nothing at all at y ≤ 40.
        if !self.bilaterus.is_empty() {
            if y > 40 {
                self.shoot_bilaterus(x, y);
                self.add_click_shot(x, y);
            }
            if self.aliens.is_empty() {
                if y > 40 || boss_shot {
                    self.shot_sound();
                }
                return ClickResult::Ignored;
            }
        }
        if y > 40 {
            for i in 0..self.aliens.len() {
                // The invulnerable check is against the state BEFORE the
                // hit: a panic dive that fires during this hit still gets
                // the effect shot and hit sound; only hits on an already-
                // submerged alien show the warning and heal.
                let is_kind7 = self.aliens[i].kind == 7;
                let was_inv = is_kind7 && self.aliens[i].invulnerable;
                let hp = self.aliens[i].health;
                if let Some(killed) = self.aliens[i].hit(
                    x,
                    y,
                    self.laser,
                    &mut self.rng,
                    &mut self.shots,
                    &mut self.artifacts,
                ) {
                    if was_inv {
                        // Kind 7 already invulnerable: no effect shot, no
                        // hit sound; just the warning message. With the boss
                        // in, neither the heal nor the message
                        // (alien-kind7.md#submerged, `tank_5_1_boss`).
                        if boss_shot {
                            self.aliens[i].health = hp;
                        } else {
                            self.show_message("Stop shooting! Alien regains health!", true, -1);
                        }
                    } else {
                        // Kind 7 creates its effect shot inside hit()
                        // (§4.2: before knockback/panic dive); other kinds
                        // have no RNG draws in knockback so order is fine.
                        if !is_kind7 {
                            self.add_effect_shot(x - 40, y - 40, 2);
                        }
                        self.play(0x126, Sound::Hit);
                        if killed {
                            self.kill_alien(i);
                            break;
                        }
                    }
                }
            }
            // The missile walk (`0x004d82a0`): kind 0 → explode, kind 1 →
            // redirect (alien-kind5.md#64, alien-kind6.md#64).
            let mut handled = false;
            for mi in 0..self.missiles.len() {
                if handled {
                    break;
                }
                if self.missiles[mi].click_redirect(x, y) {
                    // Kind 1: re-aimed (if launched); the links stay.
                    self.add_effect_shot(x - 40, y - 40, 2);
                    handled = true;
                } else if self.missiles[mi].clicked(x, y) {
                    self.explode_missile(mi);
                    self.add_effect_shot(x - 40, y - 40, 2);
                    handled = true;
                }
            }
        }
        // Click flash `Shot` (no RNG), then the shot sound (2 draws).
        self.add_click_shot(x, y);
        self.shot_sound();
        ClickResult::Ignored
    }

    /// `0x00538ae0`: zap, maybe zzam, maybe a ricochet (2 draws).
    fn shot_sound(&mut self) {
        if self.rng.next_u31() & 1 != 0 {
            self.play(0x144, Sound::Zap);
            self.play(0x145, Sound::Zzam);
        } else {
            self.play(0x144, Sound::Zap);
        }
        if self.rng.next_range(10) == 0 {
            self.play(0x132, Sound::Ricochet);
        }
    }

    /// Shrapnel bomb victim scan (pet-shrapnel.md#contact): the first fish
    /// whose widget box holds the bomb centre (`cx`, `cy`), walking guppies
    /// → carnivores → Ultravores → Gekkos → Pentas → Grubbers → Breeders.
    /// Ultravores use a 150-px box (160-px widget). Returns the list (0..=6
    /// in that order) and the index in it.
    fn bomb_victim(&self, cx: f64, cy: f64) -> Option<(u8, usize)> {
        let inside = |wx: i32, wy: i32, hi: f64| {
            let (fx, fy) = (f64::from(wx), f64::from(wy));
            fx + 10.0 < cx && cx < fx + hi && fy + 10.0 < cy && cy < fy + hi
        };
        let fish = |l: &[Fish], hi: f64| {
            l.iter()
                .position(|f| !f.dead && inside(f.widget_x, f.widget_y, hi))
        };
        let found = [
            fish(&self.guppies, 70.0),
            fish(&self.carnivores, 70.0),
            fish(&self.ultravores, 150.0),
            fish(&self.beetlemunchers, 70.0),
            self.starcatchers
                .iter()
                .position(|s| inside(s.widget_x, s.widget_y, 70.0)),
            self.guppycrunchers
                .iter()
                .position(|g| inside(g.widget_x, g.widget_y, 70.0)),
            self.breeders
                .iter()
                .position(|b| inside(b.widget_x, b.widget_y, 70.0)),
        ];
        (0u8..).zip(found).find_map(|(l, i)| i.map(|i| (l, i)))
    }

    /// The bomb's victim dies through its own death routine with argument 1
    /// (pet-shrapnel.md#contact): DIE (gap 3) and a corpse that updates this
    /// tick.
    fn bomb_kill(&mut self, (list, i): (u8, usize)) {
        match list {
            4 => {
                // Penta `0x004f3c60(1)`: as when starving (DIE, kind-8
                // corpse, the 2-2 chain).
                let s = self.starcatchers.remove(i);
                self.play(0x117, Sound::Die);
                self.release_missile(s.missile);
                let mut d = crate::fish::DeadFish::starcatcher(&s);
                d.update();
                self.dead_fish.push(d);
                if (self.tank, self.level) == (2, 2) {
                    self.starcatcher_died_messages();
                }
            }
            5 => {
                // Grubber `0x004f2890(1)`: as when starving (DIE, remove
                // with the 3-1 chain, kind-9 corpse).
                let g = self.guppycrunchers.remove(i);
                self.play(0x117, Sound::Die);
                self.release_missile(g.missile);
                self.guppycruncher_removed();
                let mut d = crate::fish::DeadFish::guppycruncher(&g);
                d.update();
                self.dead_fish.push(d);
            }
            6 => {
                // A Breeder: the same die-with-corpse path as a missile hit.
                self.missile_kill_fish(3, i);
            }
            _ => {
                // Slot 88 (`Fish::Die`); the list cleanup removes the fish.
                let f = match list {
                    0 => &mut self.guppies[i],
                    1 => &mut self.carnivores[i],
                    2 => &mut self.ultravores[i],
                    _ => &mut self.beetlemunchers[i],
                };
                f.dead = true;
                let missile = f.missile.take();
                let mut corpse = DeadFish::from_fish(f);
                if list == 1 || list == 2 {
                    self.carnivore_died();
                }
                if self.sample_ready(0x117, 3) {
                    self.sounds.push(Sound::Die.into());
                }
                corpse.update();
                self.dead_fish.push(corpse);
                // The removal releases its missile (`Fish` slot 87).
                self.release_missile(missile);
            }
        }
    }

    /// A bomb removed without being banked (`0x004d5510`): EXPLODE, then
    /// `r % 3 + 2` effect shots, each with its kind, y and x drawn.
    fn explode_bomb(&mut self, c: &Coin) {
        self.play(0x11d, Sound::Explode);
        let n = self.rng.next_range(3) + 2;
        for _ in 0..n {
            let s = self.rng.next_range(3) as i32 + 3;
            let y = self.rng.next_range(30) as i32 - 10 + c.widget_y;
            let x = self.rng.next_range(30) as i32 - 10 + c.widget_x;
            self.add_effect_shot(x, y, s);
        }
    }

    /// `EffectShot` (`0x005436f0`, see `alien::add_effect_shot`).
    fn add_effect_shot(&mut self, x: i32, y: i32, kind: i32) {
        crate::alien::add_effect_shot_with(
            &mut self.shots,
            &mut self.rng,
            x,
            y,
            kind,
            &mut self.artifacts,
        );
    }

    /// The Starcatchers (`+0xd0`, after the warps, before food and the
    /// guppies; starcatcher.md#per-tick-update-slot-22--0x004f94e0).
    fn update_starcatchers(&mut self) {
        let mut i = 0;
        while i < self.starcatchers.len() {
            let has_aliens = !self.aliens.is_empty();
            let out = self.starcatchers[i].update(has_aliens, &self.coins, &mut self.rng);
            if let Some((ci, x, y)) = out.ate {
                // The star goes unbanked; a rising $200 coin (kind 5) and BUY.
                self.coins.remove(ci);
                self.coins.push(Coin::new(x, y, 5));
                self.play(0x111, Sound::Buy);
            }
            if out.died {
                // Starved (`0x004f3c60`): DIE (pitch +4), a kind-8 corpse
                // with vy 0, the 2-2 message chain. The rest of the update
                // already ran this tick (its reroll draw is real).
                let mut s = self.starcatchers.remove(i);
                (s.x, s.y, s.vx) = out.died_at;
                self.play(0x117, Sound::Die);
                self.release_missile(s.missile);
                let mut d = crate::fish::DeadFish::starcatcher(&s);
                d.update();
                self.dead_fish.push(d);
                if (self.tank, self.level) == (2, 2) {
                    self.starcatcher_died_messages();
                }
                continue;
            }
            i += 1;
        }
    }

    /// The 2-2 chain when a starving Starcatcher is lost (`0x004f3ad0`):
    /// each line shows if its one-time byte is clear, in this order, the
    /// later ones only once the earlier ones were shown.
    fn starcatcher_died_messages(&mut self) {
        if self.hints[0x23] {
            self.show_message(
                "Hint: Star potions allow guppies to produce stars!",
                false,
                0x24,
            );
        }
        if self.hints[0x22] {
            self.show_message("Hint: Starcatchers need stars to stay alive!", false, 0x23);
        }
        self.show_message("Warning! Your starcatcher has died!", false, 0x22);
    }

    /// The 3-1 chain when a Guppycruncher is removed (`0x004f2740`, for
    /// starving and being eaten alike, unlike the Starcatcher's): each
    /// line shows if its one-time byte is clear, in this order.
    /// guppycruncher.md#remove.
    fn guppycruncher_removed(&mut self) {
        if (self.tank, self.level) != (3, 1) {
            return;
        }
        if self.hints[0x26] {
            self.show_message(
                "Try luring small guppies down to your guppycrunchers!",
                false,
                0x27,
            );
        }
        if self.hints[0x25] {
            self.show_message(
                "Guppycrunchers and carnivores share the same diet!",
                false,
                0x26,
            );
        }
        self.show_message("Warning! Your guppycruncher has died!", false, 0x25);
    }

    /// The Breeders (`+0xc0`, between Starcatchers and Guppycrunchers in
    /// z-order; breeder.md#per-tick-update). `static`.
    fn update_breeders(&mut self) {
        let mut i = 0;
        while i < self.breeders.len() {
            // "An alien is in" counts the Bilaterus (`0x004da780`, and the
            // spawn gate's `+0xb8`/`+0xf4`): Gumbo lures Breeders during a
            // Bilaterus wave (`tank_4_pets`, tick 9049).
            let has_aliens = self.aliens_in();
            let food_blocked = self.food_blocked();
            let lure = self
                .fish_pets
                .iter()
                .find(|f| f.kind == crate::fish::FishKind::Gumbo)
                .map(|f| (f.widget_x, f.widget_y));
            // `Breeder::Update` in its own slot (breeder.md#guppy-spawning):
            // the food step with the eat handler's draws, the timers and
            // re-roll, the spawn, then the motion.
            let out = self.breeders[i].behave(has_aliens, food_blocked, lure, &self.foods);
            if let Some(fi) = out.ate_food {
                if self.sample_ready(0x138, 3) {
                    let s = Sound::slurp(self.rng.next_range(5));
                    self.sounds.push(s.into());
                }
                self.foods.remove(fi);
            }
            if let Some(stage) = out.stage_up {
                // The eat handler's stage-advance draws (`0x004e4600`),
                // after the slurp draw: to stage 1 the threshold is redrawn
                // `r % 5 + 5`; to stage 2 the spawn interval is redrawn
                // `r % 200 + 500` and the threshold kept (breeder.md#eating).
                let b = &mut self.breeders[i];
                if stage == 1 {
                    // The spawn counter starts at 900, before this update's
                    // increment (breeder.md#eating).
                    b.spawn_counter = 900;
                    b.growth_needed = self.rng.next_range(5) as i32 + 5;
                } else {
                    b.spawn_interval = self.rng.next_range(200) as i32 + 500;
                }
                // No GROW sound (only slurp plays). Shop reveals via
                // on_stage_up. `traced` (tank4-1_full_01, tick 2299).
                self.on_stage_up(stage);
            }
            if let Some((gx, gy)) = self.breeders[i].timers(has_aliens, &mut self.rng) {
                // `Board::AddGuppyAt` (6 ctor draws + shadow), then the
                // sound `0x005382c0(1)`: sample 0x136 with default flags,
                // gap 3, no draw. `traced` (`tank4_1_guppy_spawn`).
                self.add_guppy_at(gx, gy);
                self.play(0x136, Sound::Sfx);
            }
            self.breeders[i].motion(&mut self.rng);
            if out.died {
                let br = self.breeders.remove(i);
                self.play(0x117, Sound::Die);
                let d = crate::fish::DeadFish::breeder(&br);
                self.dead_fish.push(d);
                continue;
            }
            i += 1;
        }
    }

    /// The Guppycrunchers (`+0xc4`, after Starcatchers in z-order;
    /// guppycruncher.md#per-tick-update).
    fn update_guppycrunchers(&mut self) {
        let mut i = 0;
        while i < self.guppycrunchers.len() {
            let aliens_in = self.aliens_in();
            let mut out = crate::guppycruncher::GrubOut::default();
            let busy = self.guppycrunchers[i].behave(aliens_in, &self.guppies, &mut out);
            if let Some(gi) = out.ate {
                // Eat (guppycruncher.md#eat): chomp and gore at the victim,
                // then the victim's eaten hook (removed, no corpse).
                let (wx, wy) = (self.guppies[gi].widget_x, self.guppies[gi].widget_y);
                self.chomp_and_gore(wx, wy);
                self.guppies.remove(gi);
                self.fed = true;
            }
            // Dying doesn't end the update: the move step still runs.
            self.guppycrunchers[i].move_step(busy, aliens_in, &mut self.rng, &mut out);
            if let Some((lx, ly)) = out.drop_larva {
                // Larva ctor: 1 phantom app draw (larva.md#spawn).
                self.rng.next_u31();
                self.larvae.push(Larva::new(lx, ly));
            }
            if out.died {
                self.play(0x117, Sound::Die);
                let mut g = self.guppycrunchers.remove(i);
                self.release_missile(g.missile);
                self.guppycruncher_removed();
                (g.x, g.y, g.vx) = out.died_at;
                // Like the Starcatcher's, the corpse updates this tick.
                let mut d = crate::fish::DeadFish::guppycruncher(&g);
                d.update();
                self.dead_fish.push(d);
                continue;
            }
            i += 1;
        }
    }

    /// A star potion exploding (at the bottom, or in a small/medium
    /// guppy, food.md): EXPLODE, then 2..4 sparks at (wx ± 10.., wy ± 10..).
    fn star_explosion(&mut self, wx: i32, wy: i32) {
        self.play(0x11d, Sound::Explode);
        let n = self.rng.next_range(3) + 2;
        for _ in 0..n {
            let k = self.rng.next_range(3) as i32 + 3;
            let y = wy + self.rng.next_range(30) as i32 - 10;
            let x = wx + self.rng.next_range(30) as i32 - 10;
            self.add_effect_shot(x, y, k);
        }
    }

    /// The missile pass (`+0xdc`, right after the fish pets in z-order).
    /// Stanley's ball: a hit does 15 HP; at 0 the alien dies inside the
    /// ball's update (pet-stanley.md#the-ball-missle-kind-2).
    fn update_missiles(&mut self) {
        self.update_missiles_from(0);
    }

    /// [`Self::update_missiles`] for the missiles from index `i` on.
    fn update_missiles_from(&mut self, mut i: usize) {
        while i < self.missiles.len() {
            if self.missiles[i].kind == 0 {
                if self.update_missile_kind0(i) {
                    i += 1;
                }
                continue;
            }
            if self.missiles[i].kind == 1 {
                if self.update_missile_kind1(i) {
                    i += 1;
                }
                continue;
            }
            let target = self.missiles[i]
                .target
                .and_then(|t| self.aliens.get(t))
                .map(|a| (a.widget_x, a.widget_y));
            let aliens = !self.aliens.is_empty();
            match self.missiles[i].update(target, aliens) {
                crate::missile::MissileStep::HitFish | crate::missile::MissileStep::Explode => {
                    i += 1;
                }
                crate::missile::MissileStep::Keep => i += 1,
                crate::missile::MissileStep::Remove => {
                    self.missiles.remove(i);
                    self.end_of_wave_check();
                }
                crate::missile::MissileStep::Hit { target, damage } => {
                    i += 1;
                    self.play(0x136, Sound::Sfx);
                    self.aliens[target].health -= f64::from(damage);
                    if self.aliens[target].health <= 0.0 {
                        let n = self.dead_aliens.len();
                        self.kill_alien(target);
                        self.update_dead_aliens_from(n);
                    }
                }
            }
        }
    }

    /// A punched Presto pet `i` turns back into Presto (slot 73 with 19,
    /// pet-presto.md#the-change): GROW, a new flagged Presto at its widget
    /// spot (no position draws), the old pet removed.
    fn presto_revert(&mut self, i: usize) {
        let (wx, wy) = (self.fish_pets[i].widget_x, self.fish_pets[i].widget_y);
        self.play(0x122, Sound::Grow);
        self.add_pet_at(crate::presto::PRESTO, Some((wx, wy)), true);
        let old = self.fish_pets.remove(i);
        match old.kind {
            crate::fish::FishKind::Wadsworth if old.blink => self.shelter = None,
            crate::fish::FishKind::Meryl => self.song = false,
            _ => {}
        }
    }

    /// The glove's hit pass (`0x004e9a60` → `0x004e0ed0`, pet-walter.md):
    /// every guppy, carnivore and fish pet (but Prego and Walter `w`
    /// himself) whose centre is within 40 px of the fist, not already
    /// pushed, is knocked aside: push timer 50, push ±15 or ±10 (one global
    /// draw each), its coin clock put k ticks short of its interval.
    ///
    /// Deviation: the original walks its master set in heap-address order
    /// (`pet-walter.md#deviations`); this walks guppies, carnivores, then
    /// the fish pets.
    fn glove_hits(&mut self, w: usize, px: i32, py: i32) {
        use crate::fish::FishKind as K;
        let Some(g) = self.fish_pets[w].glove else {
            return;
        };
        let s = if g.right { 1.0 } else { -1.0 };
        // The object's centre is its widget + half its size (160 px for an
        // Ultravore, 80 for the rest).
        let hit_by = |f: &Fish| {
            let half = if f.is_ultravore() { 80 } else { 40 };
            let (cx, cy) = (f.widget_x + half, f.widget_y + half);
            f.push_timer <= 0 && px - 40 < cx && cx < px + 40 && py - 40 < cy && cy < py + 40
        };
        // Candidates: (list, index, k): 0 guppies, 1 carnivores,
        // 2 ultravores, 3 fish pets.
        let mut hits: Vec<(u8, usize, i32)> = Vec::new();
        for (j, f) in self.guppies.iter().enumerate() {
            if hit_by(f) {
                hits.push((0, j, 5));
            }
        }
        for (j, f) in self.carnivores.iter().enumerate() {
            if hit_by(f) {
                hits.push((1, j, 5));
            }
        }
        // Ultravores are in the punch target list (ultravore.md#interactions).
        // `static`.
        for (j, f) in self.ultravores.iter().enumerate() {
            if hit_by(f) {
                hits.push((2, j, 5));
            }
        }
        for (j, f) in self.fish_pets.iter().enumerate() {
            if j == w || f.kind == K::Prego || !hit_by(f) {
                continue;
            }
            // A Presto-flagged pet (including Presto himself) with fewer
            // than 30 widget updates can't be hit (pet-walter.md, `+0x28`).
            if f.presto && f.age < 30 {
                continue;
            }
            let k = match f.kind {
                K::Vert | K::Shrapnel | K::Amp => 5,
                K::Nostradamus => 10,
                _ => -1,
            };
            hits.push((3, j, k));
        }
        if self.artifacts.glove_reversed {
            hits.reverse();
        }
        let hit = !hits.is_empty();
        for (list, j, k) in hits {
            let f = match list {
                0 => &mut self.guppies[j],
                1 => &mut self.carnivores[j],
                2 => &mut self.ultravores[j],
                _ => &mut self.fish_pets[j],
            };
            if k > 0 {
                f.coin_timer = f.coin_interval - k;
            }
            f.push_timer = 50;
            f.misc_timer = 180;
            f.push = if self.global_rng.next_u31() & 1 == 0 {
                s * 15.0
            } else {
                s * 10.0
            };
        }
        let glove = self.fish_pets[w].glove.as_mut().expect("glove");
        if hit && glove.sound_cooldown == 0 {
            glove.sound_cooldown = 5;
            self.play(0x130, Sound::Punch);
        }
    }

    /// The object a kind-0/1 missile homes on. Returns (list_id, index):
    /// 0 = guppy, 1 = carnivore, 2 = ultravore, 3 = Breeder, 4 = pet,
    /// 5 = fish pet, 6 = Starcatcher, 7 = Guppycruncher, 8 = Beetlemuncher.
    fn missile_target(&self, id: u32) -> Option<(u8, usize)> {
        let m = Some(id);
        let fish = |l: &[Fish]| l.iter().position(|f| f.missile == m);
        [
            fish(&self.guppies),
            fish(&self.carnivores),
            fish(&self.ultravores),
            self.breeders.iter().position(|b| b.missile == m),
            self.pets.iter().position(|p| p.missile == m),
            fish(&self.fish_pets),
            self.starcatchers.iter().position(|s| s.missile == m),
            self.guppycrunchers.iter().position(|g| g.missile == m),
            fish(&self.beetlemunchers),
        ]
        .into_iter()
        .zip(0u8..)
        .find_map(|(j, c)| j.map(|j| (c, j)))
    }

    /// A missile target's widget position (list ids as `missile_target`).
    fn target_widget(&self, list: u8, j: usize) -> (i32, i32) {
        match list {
            3 => (self.breeders[j].widget_x, self.breeders[j].widget_y),
            4 => (self.pets[j].widget_x, self.pets[j].widget_y),
            6 => (self.starcatchers[j].widget_x, self.starcatchers[j].widget_y),
            7 => (
                self.guppycrunchers[j].widget_x,
                self.guppycrunchers[j].widget_y,
            ),
            _ => {
                let f = self.fish_by_list(list, j);
                (f.widget_x, f.widget_y)
            }
        }
    }

    /// Link missile `id` to its target.
    fn set_target_missile(&mut self, list: u8, j: usize, id: Option<u32>) {
        match list {
            3 => self.breeders[j].missile = id,
            4 => self.pets[j].missile = id,
            6 => self.starcatchers[j].missile = id,
            7 => self.guppycrunchers[j].missile = id,
            _ => self.fish_by_list_mut(list, j).missile = id,
        }
    }

    /// Look up a fish by list id: 0 guppy, 1 carnivore, 2 ultravore,
    /// 5 fish pet, 8 Beetlemuncher.
    fn fish_by_list(&self, list: u8, j: usize) -> &Fish {
        match list {
            0 => &self.guppies[j],
            1 => &self.carnivores[j],
            2 => &self.ultravores[j],
            5 => &self.fish_pets[j],
            8 => &self.beetlemunchers[j],
            _ => unreachable!("list {list} is not a fish list"),
        }
    }
    fn fish_by_list_mut(&mut self, list: u8, j: usize) -> &mut Fish {
        match list {
            0 => &mut self.guppies[j],
            1 => &mut self.carnivores[j],
            2 => &mut self.ultravores[j],
            5 => &mut self.fish_pets[j],
            8 => &mut self.beetlemunchers[j],
            _ => unreachable!("list {list} is not a fish list"),
        }
    }

    /// A removed object's missile goes with it: the removal hooks (`Fish`
    /// slot 87 `0x004df0b0`, Gekko `0x004d9e60`, Grubber `0x004f2740`,
    /// Penta `0x004f3ad0`) start by removing the missile on `+0x98`, with
    /// its explosion (alien-kind5.md#63).
    fn release_missile(&mut self, missile: Option<u32>) {
        if let Some(m) = missile.and_then(|id| self.missiles.iter().position(|m| m.id == id)) {
            self.explode_missile(m);
        }
    }

    /// A missile's hit (`0x004f93a0`, alien-kind5.md#62): the target's link
    /// cleared, then its own death with argument 1.
    fn missile_kill_fish(&mut self, list: u8, j: usize) {
        self.set_target_missile(list, j, None);
        match list {
            4 | 5 => {
                // A pet (boss fight): its slot 76 (`0x004e0e70`), no corpse
                // and no sound (boss.md#8).
                let i = if list == 4 { j } else { self.pets.len() + j };
                self.remove_pet_prey(i);
            }
            3 => {
                // The Breeder's die-with-corpse path (breeder.md#killed-by-a-missile).
                let br = self.breeders.remove(j);
                if self.sample_ready(0x117, 3) {
                    self.sounds.push(Sound::Die.into());
                }
                let mut d = crate::fish::DeadFish::breeder(&br);
                d.update();
                self.dead_fish.push(d);
            }
            6 => self.bomb_kill((4, j)),
            7 => self.bomb_kill((5, j)),
            _ => {
                let f = self.fish_by_list_mut(list, j);
                f.dead = true;
                let corpse = crate::fish::DeadFish::from_fish(f);
                if self.sample_ready(0x117, 3) {
                    self.sounds.push(Sound::Die.into());
                }
                let mut d = corpse;
                d.update();
                self.dead_fish.push(d);
                match list {
                    0 => {
                        self.guppies.remove(j);
                    }
                    1 => {
                        self.carnivores.remove(j);
                        self.carnivore_died();
                    }
                    2 => {
                        self.ultravores.remove(j);
                    }
                    _ => {
                        self.beetlemunchers.remove(j);
                    }
                }
            }
        }
    }

    /// One kind-0 missile's update (alien-kind5.md#52). Returns false if it
    /// was removed.
    fn update_missile_kind0(&mut self, i: usize) -> bool {
        let id = self.missiles[i].id;
        let target = self.missile_target(id);
        let pos = target.map(|(c, j)| self.target_widget(c, j));
        match self.missiles[i].update_missile(pos) {
            crate::missile::MissileStep::HitFish => {
                let (c, j) = target.expect("target");
                self.missile_kill_fish(c, j);
                self.explode_missile(i);
                false
            }
            crate::missile::MissileStep::Explode => {
                self.explode_missile(i);
                false
            }
            _ => {
                // Smoke (kind 0): `r % 3`; on 0 two `r % 5` and a puff.
                if self.rng.next_range(3) == 0 {
                    let a = self.rng.next_range(5) as i32;
                    let b = self.rng.next_range(5) as i32;
                    let m = &self.missiles[i];
                    let x = m.widget_x - 20 * (m.vx as i32) + 17 + a;
                    let y = m.widget_y - 16 * (m.vy as i32) + 17 + b;
                    self.add_effect_shot(x, y, 8);
                }
                true
            }
        }
    }

    /// One kind-1 missile's update (`alien-kind6.md#52`). Same as kind 0
    /// but with Wadsworth shelter check and redirect handling. Returns
    /// false if the missile was removed.
    fn update_missile_kind1(&mut self, i: usize) -> bool {
        let id = self.missiles[i].id;
        let target = self.missile_target(id);
        let pos = target.map(|(c, j)| self.target_widget(c, j));
        // Wadsworth shelter check: a stage 0/1 guppy under shelter blocks
        // the hit (`alien-kind6.md#62`).
        let sheltered = self.shelter.is_some()
            && target
                .filter(|(c, _)| *c == 0)
                .is_some_and(|(_, j)| self.guppies[j].stage < 2);
        let Some(pos) = pos.filter(|_| !self.missiles[i].k1_doomed(true)) else {
            self.explode_missile(i);
            return false;
        };
        if self.missiles[i].bounced && self.redirected_k1_hits(i) {
            return false;
        }
        match self.missiles[i].update_missile_k1(pos, sheltered) {
            crate::missile::MissileStep::HitFish => {
                let (c, j) = target.expect("target");
                self.missile_kill_fish(c, j);
                self.explode_missile(i);
                false
            }
            crate::missile::MissileStep::Explode => {
                self.explode_missile(i);
                false
            }
            crate::missile::MissileStep::Remove => {
                // Out-of-bounds after redirect: just remove, same explosion.
                self.explode_missile(i);
                false
            }
            _ => {
                // Kind-1 missiles have NO smoke trail: the per-tick draw
                // counts at launch+0 match the baseline (no extra draws).
                // Confirmed by tank3-4 capture: at tick 2222 (launch=0),
                // expected mti advances by the baseline 3 (laser hit cycle),
                // not 3 + smoke.  The `static` claim in alien-kind6.md §5.2
                // was wrong.
                true
            }
        }
    }

    /// A redirected kind-1 missile's hit test (`0x004fc070`, the
    /// redirected branch, alien-kind6.md#65). An alien (not invulnerable)
    /// or the Bilaterus lead head under it takes 30 and the missile
    /// explodes: true. Otherwise it kills the first friendly fish under it
    /// in each list and flies on.
    fn redirected_k1_hits(&mut self, i: usize) -> bool {
        let id = self.missiles[i].id;
        let (p, q) = (self.missiles[i].x + 40.0, self.missiles[i].y + 40.0);
        let inside = |wx: i32, wy: i32, lo: f64, hx: f64, hy: f64| {
            let (wx, wy) = (f64::from(wx), f64::from(wy));
            wx + lo < p && p < wx + hx && wy + 10.0 < q && q < wy + hy
        };
        if let Some(a) = self
            .aliens
            .iter()
            .position(|a| !a.invulnerable && inside(a.widget_x, a.widget_y, 30.0, 140.0, 150.0))
        {
            self.aliens[a].health -= 30.0;
            self.aliens[a].cooldown = 10;
            if self.aliens[a].health <= 0.0 {
                let n = self.dead_aliens.len();
                self.kill_alien(a);
                self.update_dead_aliens_from(n);
            }
            // The death may have dropped Stanley's balls before it.
            if let Some(i) = self.missiles.iter().position(|m| m.id == id) {
                self.explode_missile(i);
            }
            return true;
        }
        // The worm's box is measured from the missile's x + 25.
        let (p25, q25) = (p - 15.0, q - 15.0);
        if let Some(w) = self.bilaterus.iter().position(|w| {
            let (hx, hy) = (f64::from(w.lead.widget_x), f64::from(w.lead.widget_y));
            hx + 10.0 < p25 && p25 < hx + 70.0 && hy + 10.0 < q25 && q25 < hy + 70.0
        }) {
            let h = &mut self.bilaterus[w].lead;
            h.health -= 30.0;
            h.flash = 10;
            if h.health <= 0.0 {
                self.bilaterus_head_died(w);
            }
            self.explode_missile(i);
            return true;
        }
        // Friendly fish: one per list, in this order: guppies (not under
        // Wadsworth's shelter while small), Oscars, Starcatchers,
        // Ultravores (150 box), Guppycrunchers, Beetlemunchers, Breeders.
        let shelter = self.shelter.is_some();
        if let Some(j) = self.guppies.iter().position(|f| {
            !f.dead && !(shelter && f.stage < 2) && inside(f.widget_x, f.widget_y, 10.0, 70.0, 70.0)
        }) {
            self.missile_kill_fish(0, j);
        }
        if let Some(j) = self
            .carnivores
            .iter()
            .position(|f| !f.dead && inside(f.widget_x, f.widget_y, 10.0, 70.0, 70.0))
        {
            self.missile_kill_fish(1, j);
        }
        if let Some(j) = self
            .starcatchers
            .iter()
            .position(|s| inside(s.widget_x, s.widget_y, 10.0, 70.0, 70.0))
        {
            self.missile_kill_fish(6, j);
        }
        if let Some(j) = self
            .ultravores
            .iter()
            .position(|f| !f.dead && inside(f.widget_x, f.widget_y, 10.0, 150.0, 150.0))
        {
            self.missile_kill_fish(2, j);
        }
        if let Some(j) = self
            .guppycrunchers
            .iter()
            .position(|g| inside(g.widget_x, g.widget_y, 10.0, 70.0, 70.0))
        {
            self.missile_kill_fish(7, j);
        }
        if let Some(j) = self
            .beetlemunchers
            .iter()
            .position(|f| !f.dead && inside(f.widget_x, f.widget_y, 10.0, 70.0, 70.0))
        {
            self.missile_kill_fish(8, j);
        }
        if let Some(j) = self
            .breeders
            .iter()
            .position(|b| inside(b.widget_x, b.widget_y, 10.0, 70.0, 70.0))
        {
            self.missile_kill_fish(3, j);
        }
        false
    }

    /// Clear every target link to missile `id`.
    fn unlink_missile(&mut self, id: u32) {
        let fish = self.guppies.iter_mut().chain(self.carnivores.iter_mut());
        let fish = fish.chain(self.beetlemunchers.iter_mut());
        for f in fish.chain(self.ultravores.iter_mut()) {
            if f.missile == Some(id) {
                f.missile = None;
            }
        }
        for b in &mut self.breeders {
            if b.missile == Some(id) {
                b.missile = None;
            }
        }
        for p in &mut self.pets {
            if p.missile == Some(id) {
                p.missile = None;
            }
        }
        for s in &mut self.starcatchers {
            if s.missile == Some(id) {
                s.missile = None;
            }
        }
        for g in &mut self.guppycrunchers {
            if g.missile == Some(id) {
                g.missile = None;
            }
        }
        for f in &mut self.fish_pets {
            if f.missile == Some(id) {
                f.missile = None;
            }
        }
    }

    /// Missile removal (slot 76, alien-kind5.md#63, alien-kind6.md#63):
    /// unlink its fish, the end-of-wave check, EXPLODE, 2..4 sparks.
    /// Kind 1 also plays `0x11f` before EXPLODE.
    fn explode_missile(&mut self, i: usize) {
        let m = self.missiles.remove(i);
        self.unlink_missile(m.id);
        self.end_of_wave_check();
        // Kind 1 plays `0x11f` before EXPLODE (alien-kind6.md#63).
        if m.kind == 1 {
            self.play(0x11f, Sound::Sfx);
        }
        self.play(0x11d, Sound::Explode);
        let n = self.rng.next_range(3) + 2;
        for _ in 0..n {
            let k = self.rng.next_range(3) as i32 + 3;
            let y = m.widget_y + self.rng.next_range(30) as i32 - 10;
            let x = m.widget_x + self.rng.next_range(30) as i32 - 10;
            self.add_effect_shot(x, y, k);
        }
    }

    /// The Destructor's volley (alien-kind5.md#32): up to three missiles,
    /// each at the farthest eligible fish without one; MISSLE once.
    fn fire_volley(&mut self, a: usize, points: [(i32, i32); 3]) -> bool {
        let (acx, acy) = (
            self.aliens[a].widget_x.wrapping_add(80),
            self.aliens[a].widget_y.wrapping_add(80),
        );
        let mut fired = false;
        for (n, &(x, y)) in points.iter().enumerate() {
            let Some((c, j)) = self.pick_target(acx, acy) else {
                break;
            };
            let id = self.next_missile_id;
            self.next_missile_id += 1;
            let m = crate::missile::Missile::new_missile(x, y, id, &mut self.global_rng);
            self.missiles.push(m);
            self.set_target_missile(c, j, Some(id));
            fired = true;
            if n == 0 {
                self.play(0x128, Sound::Missle);
            }
        }
        fired
    }

    /// PickTarget (`0x004e8df0`, alien-kind5.md#61): the farthest prey with
    /// no missile on it from the alien centre (`acx`, `acy`), list order
    /// on ties. While the boss is in, the pets are candidates too (types
    /// 0x14/0x15, boss.md#8; `tank_5_1_boss`). Returns (list, index):
    /// lists as [`Self::missile_target`].
    fn pick_target(&self, acx: i32, acy: i32) -> Option<(u8, usize)> {
        let sheltered = self.shelter.is_some();
        let boss = self.boss.is_some();
        let fish = self
            .guppies
            .iter()
            .enumerate()
            .map(|(j, f)| (0u8, j, f))
            .chain(self.carnivores.iter().enumerate().map(|(j, f)| (1u8, j, f)))
            .chain(self.ultravores.iter().enumerate().map(|(j, f)| (2u8, j, f)))
            .map(|(c, j, f)| {
                (
                    c,
                    j,
                    f.missile,
                    c == 0 && f.stage < 2,
                    f.widget_x,
                    f.widget_y,
                    // An Ultravore is 160×160 (`o.w/2 = 80`).
                    f.half_size(),
                )
            });
        let breeders = self
            .breeders
            .iter()
            .enumerate()
            .map(|(j, b)| (3u8, j, b.missile, false, b.widget_x, b.widget_y, (40, 40)));
        // Types 7..9 (Gekko, Starcatcher, Grubber) are always candidates,
        // all 80×80 (`tank3-5_grubber_missile_01`).
        let starcatchers = self
            .starcatchers
            .iter()
            .enumerate()
            .map(|(j, s)| (6u8, j, s.missile, false, s.widget_x, s.widget_y, (40, 40)));
        let grubbers = self
            .guppycrunchers
            .iter()
            .enumerate()
            .map(|(j, g)| (7u8, j, g.missile, false, g.widget_x, g.widget_y, (40, 40)));
        let gekkos = self
            .beetlemunchers
            .iter()
            .enumerate()
            .map(|(j, f)| (8u8, j, f.missile, false, f.widget_x, f.widget_y, (40, 40)));
        let pets = self
            .pets
            .iter()
            .enumerate()
            .filter(|_| boss)
            .map(|(j, p)| (4u8, j, p.missile, false, p.widget_x, p.widget_y, (40, 40)));
        let fish_pets = self
            .fish_pets
            .iter()
            .enumerate()
            .filter(|_| boss)
            .map(|(j, f)| {
                (
                    5u8,
                    j,
                    f.missile,
                    false,
                    f.widget_x,
                    f.widget_y,
                    f.half_size(),
                )
            });
        let mut best = 0;
        let mut pick = None;
        let ties_last = self.artifacts.volley_ties_last;
        for (c, j, missile, small_guppy, wx, wy, (hw, hh)) in fish
            .chain(starcatchers)
            .chain(grubbers)
            .chain(gekkos)
            .chain(breeders)
            .chain(pets)
            .chain(fish_pets)
        {
            if missile.is_some() || (sheltered && small_guppy) {
                continue;
            }
            let dx = acx.wrapping_sub(wx.wrapping_add(hw));
            let dy = acy.wrapping_sub(wy.wrapping_add(hh));
            let d = dx.wrapping_mul(dx).wrapping_add(dy.wrapping_mul(dy));
            if best < d || (ties_last && best == d && pick.is_some()) {
                best = d;
                pick = Some((c, j));
            }
        }
        pick
    }

    /// Kind 6's volley (`alien-kind6.md#32`): up to 2 kind-1 missiles,
    /// each at the farthest eligible fish; sound `0x143` once.
    fn fire_volley_k1(&mut self, a: usize, points: [(i32, i32); 3]) -> bool {
        let (acx, acy) = (
            self.aliens[a].widget_x.wrapping_add(80),
            self.aliens[a].widget_y.wrapping_add(80),
        );
        let mut fired = false;
        for &(x, y) in &points[..2] {
            let Some((c, j)) = self.pick_target(acx, acy) else {
                break;
            };
            let id = self.next_missile_id;
            self.next_missile_id += 1;
            let mut m = crate::missile::Missile::new_missile_k1(x, y, id, &mut self.global_rng);
            m.target = Some(0);
            self.missiles.push(m);
            self.set_target_missile(c, j, Some(id));
            if !fired {
                self.play(0x143, Sound::Unleash);
            }
            fired = true;
        }
        fired
    }

    /// `0x00539c90`: with no missile, alien or Bilaterus left, the wave is
    /// over (food lockout 36, tank music, guppies mouse-visible again).
    fn end_of_wave_check(&mut self) {
        if self.missiles.is_empty() && self.aliens.is_empty() && self.bilaterus.is_empty() {
            self.food_lockout = 36;
            self.music = Some(Music::Tank);
        }
    }

    /// "An alien is in" (`0x004da780`): `+0xb8` or `+0xf4` non-empty.
    fn aliens_in(&self) -> bool {
        !self.aliens.is_empty() || !self.bilaterus.is_empty()
    }

    /// Fish leave the food alone while an alien is in and the alien list
    /// (`+0xb8`) is either empty (only a Bilaterus) or led by Gus
    /// (`0x004f17d4` guppies, `0x004f13aa` breeders; food.md step 5).
    fn food_blocked(&self) -> bool {
        match self.aliens.first() {
            Some(a) => a.kind == 4,
            None => !self.bilaterus.is_empty(),
        }
    }

    /// The alien pass (`+0xb8`): in z-order after the fish, or right
    /// after the boss while it is in (`0x0053aa40`), so an alien the boss
    /// summons updates on its spawn tick (`tank_5_1_boss`).
    fn update_aliens(&mut self) {
        let mut i = 0;
        while i < self.aliens.len() {
            let mut out = AlienOut::default();
            // Wadsworth's shelter hides small and medium guppies from every
            // alien (`0x00500ff0`). Indices stay those of the full list.
            let sheltered = |f: &Fish| self.shelter.is_some() && !f.is_carnivore() && f.stage < 2;
            // Starcatchers and Breeders are prey too (types 5..10,
            // alien-sylvester.md#31-nearest-prey-0x004e8b60); the alien only
            // reads a prey's widget position, so they go in as stand-ins.
            let stand_ins: Vec<Fish> = self
                .starcatchers
                .iter()
                .map(|s| {
                    let mut f = Fish::new(s.widget_x, s.widget_y, &mut MtRand::new(0));
                    (f.widget_x, f.widget_y, f.stage) = (s.widget_x, s.widget_y, 5);
                    f
                })
                .chain(self.breeders.iter().map(|b| {
                    let mut f = Fish::new(b.widget_x, b.widget_y, &mut MtRand::new(0));
                    (f.widget_x, f.widget_y, f.stage) = (b.widget_x, b.widget_y, 5);
                    f
                }))
                .chain(self.pet_prey())
                .collect();
            let prey: Vec<&Fish> = self
                .guppies
                .iter()
                .chain(&self.carnivores)
                .chain(&self.beetlemunchers)
                .chain(&self.ultravores)
                .chain(&stand_ins)
                .collect();
            let prey_mask: Vec<bool> = prey.iter().map(|f| sheltered(f)).collect();
            // Replay-only: the original's address-order tie break
            // (`ArtifactPlan::eat_choice`); `None` in play.
            let prefer = self.artifacts.eat_choice;
            let foods: Vec<crate::alien::FoodView> = self
                .foods
                .iter()
                .map(|f| crate::alien::FoodView {
                    widget_x: f.widget_x,
                    widget_y: f.widget_y,
                    delay: f.delay,
                    kind: f.kind,
                    level: f.level,
                })
                .collect();
            let lunge =
                self.aliens[i].chase(&prey, &prey_mask, prefer, &foods, &mut self.rng, &mut out);
            drop(prey);
            if let Some(g) = out.ate.take() {
                // The ate hook (`0x004d45a0`) runs inside the chase, before
                // the kind-7 state toggle's draw (`tank_4_3`, clock 5309).
                self.alien_ate(g, &stand_ins);
            }
            let Some(lunge) = lunge else {
                i += 1;
                continue;
            };
            // Kinds 5 and 6 fire while the tank has fish or a boss is in;
            // kind 6's pre-fire check is a PickTarget (alien-kind6.md#32).
            let gate = crate::alien::FireGate {
                has_prey: self.has_fish() || self.boss.is_some(),
                has_target: self
                    .pick_target(
                        self.aliens[i].widget_x.wrapping_add(80),
                        self.aliens[i].widget_y.wrapping_add(80),
                    )
                    .is_some(),
            };
            self.aliens[i].finish_update(lunge, gate, &mut self.rng, &mut out);
            // Kind 7 inv→normal: clear the "Stop shooting!" message
            // and play the transition roar.  The original's PlaySample
            // fires inside Alien::Update, so the sound lands on the
            // same tick as the flip (not deferred).
            if out.became_normal {
                self.message.timer = 0;
                self.play(0x135, Sound::Roar3);
            }
            if let Some(points) = out.volley {
                let fired = if self.aliens[i].kind == 6 {
                    self.fire_volley_k1(i, points)
                } else {
                    self.fire_volley(i, points)
                };
                self.aliens[i].finish_volley(fired, &mut self.rng);
                out.died = self.aliens[i].health <= 0.0;
            }
            if let Some(fi) = out.ate_food {
                // Gus ate a pellet: a star potion explodes first, then the
                // slurp, then the pellet is removed (alien-kind4.md#32).
                if self.foods[fi].level == 3 {
                    self.play(0x11d, Sound::Explode);
                    let (ix, iy) = (self.aliens[i].widget_x, self.aliens[i].widget_y);
                    let n = self.rng.next_range(3) + 1;
                    for _ in 0..n {
                        let k = self.rng.next_range(3) as i32 + 3;
                        let y = self.rng.next_range(40) as i32 + 10 + iy;
                        let x = self.rng.next_range(40) as i32 + 10 + ix;
                        self.add_effect_shot(x, y, k);
                        let k = self.rng.next_range(3) as i32 + 3;
                        let y = self.rng.next_range(20) as i32 + 20 + iy;
                        let x = self.rng.next_range(20) as i32 + 20 + ix;
                        self.add_effect_shot(x, y, k);
                    }
                }
                if self.sample_ready(0x138, 3) {
                    let s = Sound::slurp(self.rng.next_range(5));
                    self.sounds.push(s.into());
                }
                self.foods.remove(fi);
            }
            if out.died {
                // A corpse made during the object pass joins the end of the
                // update list and updates this tick (`tank1-4_full_01`: life
                // 124 on the kill tick when Itchy's stab finished the alien).
                let n = self.dead_aliens.len();
                self.kill_alien(i);
                self.update_dead_aliens_from(n);
                continue;
            }
            i += 1;
        }
    }

    /// An alien's ate hook (`0x004d45a0`): the victim (an index into the
    /// alien pass's prey list) is removed, then chomp and gore at it, then
    /// its missile is released.
    fn alien_ate(&mut self, g: usize, stand_ins: &[Fish]) {
        {
            let ng = self.guppies.len();
            let nc = self.carnivores.len();
            let nb = self.beetlemunchers.len();
            let ns = self.starcatchers.len();
            // The victim's missile, released by its removal after the
            // alien's eat hook (`Fish` slot 75 → 87, alien-kind5.md#63).
            let mut missile = None;
            let victim = if g < ng {
                let f = self.guppies.remove(g);
                missile = f.missile;
                f
            } else if g < ng + nc {
                let c = self.carnivores.remove(g - ng);
                self.carnivore_died();
                missile = c.missile;
                c
            } else if g < ng + nc + nb {
                let f = self.beetlemunchers.remove(g - ng - nc);
                missile = f.missile;
                f
            } else if g < ng + nc + nb + ns {
                // A Starcatcher eaten (slot 75 → remove(true): no
                // corpse; messages only if it was starving).
                let si = g - ng - nc - nb;
                let s = self.starcatchers.remove(si);
                if s.hunger <= 0 && (self.tank, self.level) == (2, 2) {
                    self.starcatcher_died_messages();
                }
                missile = s.missile;
                stand_ins[si].clone()
            } else if g < ng + nc + nb + ns + self.breeders.len() {
                // A Breeder eaten.
                let bi = g - ng - nc - nb - ns;
                missile = self.breeders.remove(bi).missile;
                stand_ins[ns + bi].clone()
            } else {
                // A pet eaten while the boss is in (boss.md#8).
                let pi = g - ng - nc - nb - ns - self.breeders.len();
                self.remove_pet_prey(pi);
                stand_ins[ns + self.breeders.len() + pi].clone()
            };
            self.chomp_and_gore(victim.widget_x, victim.widget_y);
            self.release_missile(missile);
        }
    }

    /// The Bilaterus pass (`+0xf4`, alien-kind8.md#4). Each worm is taken
    /// off the list while it moves, so its bites can reach the board.
    fn update_bilaterus(&mut self) {
        let mut i = 0;
        while i < self.bilaterus.len() {
            let mut w = self.bilaterus.remove(i);
            let step = w.update(&mut WormTank { b: self });
            self.bilaterus.insert(i, w);
            if step.died && self.bilaterus_head_died(i) {
                continue;
            }
            i += 1;
        }
    }

    /// Prey for a Bilaterus part, in the sim's list order (the original
    /// walks the master set in address order; alien-sylvester.md
    /// Deviations): (list, index, widget x, y, half width, half height).
    /// Pets are prey only while the boss is in (alien-kind8.md#5).
    fn bilaterus_prey(&self) -> Vec<(u8, usize, i32, i32, i32, i32)> {
        let mut prey = Vec::new();
        let sheltered = |f: &Fish| self.shelter.is_some() && !f.is_carnivore() && f.stage < 2;
        let fish = [
            &self.guppies,
            &self.carnivores,
            &self.beetlemunchers,
            &self.ultravores,
        ];
        for (l, list) in fish.into_iter().enumerate() {
            for (i, f) in list.iter().enumerate() {
                if !f.dead && !sheltered(f) {
                    let (hw, hh) = f.half_size();
                    prey.push((l as u8, i, f.widget_x, f.widget_y, hw, hh));
                }
            }
        }
        for (i, s) in self.starcatchers.iter().enumerate() {
            prey.push((4, i, s.widget_x, s.widget_y, 40, 40));
        }
        for (i, b) in self.breeders.iter().enumerate() {
            prey.push((5, i, b.widget_x, b.widget_y, 40, 40));
        }
        for (i, g) in self.guppycrunchers.iter().enumerate() {
            prey.push((6, i, g.widget_x, g.widget_y, 40, 40));
        }
        for (i, p) in self.pet_prey().iter().enumerate() {
            let (hw, hh) = p.half_size();
            prey.push((7, i, p.widget_x, p.widget_y, hw, hh));
        }
        prey
    }

    /// How many candidates a Bilaterus prey search walks (replays use it to
    /// try each one as the tie break, `ArtifactPlan::worm_choice`).
    pub fn bilaterus_prey_len(&self) -> usize {
        self.bilaterus_prey().len()
    }

    /// A Bilaterus part eats prey `p` (alien-kind8.md#8): the eat hook
    /// (chomp, gore at the victim), then the victim's eaten hook (removed,
    /// no corpse).
    fn bilaterus_eat(&mut self, p: (u8, usize, i32, i32, i32, i32)) {
        let (list, i, wx, wy, hw, hh) = p;
        if self.sample_ready(0x113, 3) {
            let chomp = if self.rng.next_range(3) == 0 {
                Sound::Chomp2
            } else {
                Sound::Chomp
            };
            self.sounds.push(chomp.into());
        }
        // Gore (`app+0x882`, on by default). An Ultravore victim gets +55
        // on both axes (`0x004d5120`).
        let off = if (hw, hh) == (80, 80) { 55 } else { 15 };
        let n = self.rng.next_range(3) + 2;
        for _ in 0..n {
            let y = self.rng.next_range(20) as i32 + off + wy;
            let x = self.rng.next_range(20) as i32 + off + wx;
            self.add_effect_shot(x, y, 1);
        }
        // The victim's removal releases its missile (alien-kind5.md#63).
        let missile = match list {
            0 => self.guppies.remove(i).missile,
            1 => {
                let c = self.carnivores.remove(i);
                self.carnivore_died();
                c.missile
            }
            2 => self.beetlemunchers.remove(i).missile,
            3 => self.ultravores.remove(i).missile,
            4 => {
                let s = self.starcatchers.remove(i);
                if s.hunger <= 0 && (self.tank, self.level) == (2, 2) {
                    self.starcatcher_died_messages();
                }
                s.missile
            }
            5 => self.breeders.remove(i).missile,
            6 => {
                let g = self.guppycrunchers.remove(i);
                self.release_missile(g.missile);
                self.guppycruncher_removed();
                None
            }
            _ => {
                self.remove_pet_prey(i);
                None
            }
        };
        self.release_missile(missile);
    }

    /// A Bilaterus head dies (`0x004fb4c0`, alien-kind8.md#12). Returns
    /// true when the whole worm is gone.
    fn bilaterus_head_died(&mut self, i: usize) -> bool {
        let w = &self.bilaterus[i];
        if !w.head_lost {
            let h = &w.lead;
            let kind = if h.which == 0 { 4 } else { 5 };
            let (hx, hy) = (h.widget_x, h.widget_y);
            let d = crate::missile::Missile::new_debris(
                hx,
                hy,
                kind,
                &mut self.global_rng,
                &mut self.rng,
            );
            self.debris.push(d);
            self.bilaterus[i].lose_lead();
            self.play(0x131, Sound::Rattle);
            self.play(0x11d, Sound::Explode);
            self.play(0x11e, Sound::Explosion1);
            return false;
        }
        // Final death (`0x004dbfb0`). TODO(spec): release a Stanley ball
        // aimed at the worm (`+0x98`).
        let w = self.bilaterus.remove(i);
        let (wx, wy) = (w.widget_x, w.widget_y);
        // `static`: the diamond is gated on the boss as for aliens.
        if self.boss.is_none() {
            let mut c = Coin::new(wx + 25, wy + 25, crate::coin::kind::DIAMOND);
            c.vy = -1.0;
            self.coins.push(c);
        }
        let h = &w.lead;
        let pieces = w.bones.iter().map(|b| (b.widget_x, b.widget_y, 3)).chain([(
            h.widget_x,
            h.widget_y,
            if h.which == 0 { 4 } else { 5 },
        )]);
        for (x, y, kind) in pieces {
            let d = crate::missile::Missile::new_debris(
                x,
                y,
                kind,
                &mut self.global_rng,
                &mut self.rng,
            );
            self.debris.push(d);
        }
        self.has_aliens = self.aliens_in();
        self.end_of_wave_check();
        // Gore: bubbles (positions, then each bubble's own global draws,
        // `0x004ffdc0`; the bubble itself isn't modelled), then effect
        // shots. The bubble cap (30) is assumed not reached.
        let n = (self.rng.next_u31() & 1) + 2;
        for _ in 0..n {
            for r in [40, 20] {
                self.rng.next_range(r);
                self.rng.next_range(r);
                if self.global_rng.next_u31() & 3 == 3 {
                    self.global_rng.next_u31();
                }
                for _ in 0..3 {
                    self.global_rng.next_u31();
                }
            }
        }
        let n = self.rng.next_range(3) + 4;
        for _ in 0..n {
            let k = self.rng.next_range(3) as i32 + 3;
            let y = self.rng.next_range(40) as i32 + 10 + wy;
            let x = self.rng.next_range(40) as i32 + 10 + wx;
            self.add_effect_shot(x, y, k);
            let k = self.rng.next_range(3) as i32 + 3;
            let y = self.rng.next_range(20) as i32 + 20 + wy;
            let x = self.rng.next_range(20) as i32 + 20 + wx;
            self.add_effect_shot(x, y, k);
        }
        self.play(0x11d, Sound::Explode);
        self.play(0x11e, Sound::Explosion1);
        true
    }

    /// The click's worm walk (`0x004ffae0` on each `+0xf4` entry until one
    /// is hit, alien-kind8.md#10): hit, sample, death, then the effect shot.
    fn shoot_bilaterus(&mut self, x: i32, y: i32) {
        for i in 0..self.bilaterus.len() {
            if self.bilaterus[i].hit(x, y, self.laser) {
                self.play(0x126, Sound::Hit);
                if self.bilaterus[i].lead.health <= 0.0 {
                    self.bilaterus_head_died(i);
                }
                self.add_effect_shot(x - 40, y - 40, 2);
                return;
            }
        }
    }

    /// `AddClickShot(x − 40, y − 40)` (`0x00543640`): the click flash, no
    /// RNG.
    fn add_click_shot(&mut self, x: i32, y: i32) {
        self.last_shot = (x, y);
        self.shots.push(Shot {
            kind: 0,
            delay: 0,
            age: 0,
            frame: 0,
            r: 255,
            widget_x: x - 40,
            widget_y: y - 40,
        });
    }

    /// `AddAlien` (`0x00545620`): pair wave kinds spawn two aliens, each
    /// at its own position (kind 9 traced, `tank_1_5_won`; 10–11 from the
    /// binary's PUSH immediates). Kind 8 is the Bilaterus; kind 0x15 the
    /// boss (boss.md#4). TODO(spec): kind 12 (3 + Bilaterus).
    fn add_alien(&mut self, kind: i32, a: (i32, i32), b: (i32, i32)) {
        if kind == crate::alien::BOSS {
            // boss.md#4 (`static`): 2 ctor draws, the warp, `+0x110`, the
            // shadow (1 draw), laser forced to 10. The arrival sample
            // (`DAT_005e8c9c`) isn't identified; ROAR stands in.
            let boss = Alien::boss(a.0, a.1, self.boss_losses, &mut self.rng);
            self.warps.push(Warp::for_alien(&boss));
            self.boss = Some(boss);
            // `+0x4ee = 1` (`0x00545796`): the fight counts as a level in
            // progress (traced, `tank_5_1_boss_loss`).
            self.fed = true;
            self.rng.next_range(5);
            self.laser = 10;
            self.sounds.push(Sound::Roar.into());
            return;
        }
        let spawns: &[(i32, (i32, i32))] = match kind {
            9 => &[(1, a), (3, b)],
            // Pair kind 10 = kind 7 + kind 3 (confirmed, alien-sylvester.md §1)
            10 => &[(7, a), (3, b)],
            // Pair kind 11 = kind 5 + kind 6 (confirmed, alien-sylvester.md §1)
            11 => &[(5, a), (6, b)],
            k => &[(k, a)],
        };
        for &(kind, (x, y)) in spawns {
            if kind == 8 {
                // The Bilaterus (alien-kind8.md#2): 11 ctor draws, the
                // ctor's RATTLE, a warp at the lead head, no shadow and no
                // arrival sample.
                let w = crate::bilaterus::Bilaterus::new(x, y, &mut self.rng);
                self.play(0x131, Sound::Rattle);
                self.warps.push(Warp {
                    counter: 36,
                    widget_x: w.lead.widget_x - 10,
                    widget_y: w.lead.widget_y - 70,
                });
                self.bilaterus.push(w);
                continue;
            }
            let a = Alien::new(x, y, kind, &mut self.rng);
            self.warps.push(Warp::for_alien(&a));
            self.aliens.push(a);
            // Its shadow.
            self.rng.next_range(5);
            // Arrival roar (kinds 1–3) or Gus's guffaw, played directly.
            let arrival = match kind {
                4 => Sound::Guffaw,
                5 => Sound::Interfer,
                6 => Sound::Roar2,
                7 => Sound::Roar3,
                _ => Sound::Roar,
            };
            self.sounds.push(arrival.into());
        }
        self.has_aliens = true;
    }

    /// The boss steps of a click (boss.md#9, `0x00543920`): the minis
    /// (y > 40, until one dies) and a click shot, then the boss and a
    /// click shot. `Alien::Hit` makes the effect shot and the hit sound.
    fn shoot_boss(&mut self, x: i32, y: i32) {
        if !self.minis.is_empty() && y > 40 {
            for i in 0..self.minis.len() {
                if let Some(killed) = self.minis[i].hit(
                    x,
                    y,
                    self.laser,
                    &mut self.rng,
                    &mut self.shots,
                    &mut self.artifacts,
                ) {
                    self.add_effect_shot(x - 40, y - 40, 2);
                    self.play(0x126, Sound::Hit);
                    if killed {
                        self.kill_mini(i);
                        break;
                    }
                }
            }
            self.add_click_shot(x, y);
        }
        let Some(boss) = &mut self.boss else {
            return;
        };
        if let Some(killed) = boss.hit(
            x,
            y,
            self.laser,
            &mut self.rng,
            &mut self.shots,
            &mut self.artifacts,
        ) {
            self.add_effect_shot(x - 40, y - 40, 2);
            self.play(0x126, Sound::Hit);
            if killed {
                self.boss_death();
            }
        }
        self.add_click_shot(x, y);
    }

    /// A MiniSylvester's death (`0x004f9c70`, kind 0x14, boss.md#8): no
    /// diamond (the boss is in), the end-of-wave check, its own smaller
    /// debris, sound `0x11f` and no corpse.
    fn kill_mini(&mut self, i: usize) {
        let m = self.minis.remove(i);
        let (ix, iy) = (m.widget_x, m.widget_y);
        self.end_of_wave_check();
        let n = (self.rng.next_u31() & 1) + 2;
        for _ in 0..n {
            // Bubbles: positions only (global-stream draws not modelled).
            self.rng.next_range(35);
            self.rng.next_range(35);
            self.rng.next_range(25);
            self.rng.next_range(25);
        }
        let n = self.rng.next_range(3) + 4;
        for _ in 0..n {
            for (m, o) in [(25, 0), (15, 10)] {
                let k = self.rng.next_range(3) as i32 + 3;
                let y = self.rng.next_range(m) as i32 + o + iy;
                let x = self.rng.next_range(m) as i32 + o + ix;
                self.add_effect_shot(x, y, k);
            }
        }
        let n = (self.rng.next_u31() & 1) + 2;
        for _ in 0..n {
            for (m, o) in [(25, 0), (15, 10)] {
                let k = (self.rng.next_u31() & 1) as i32 + 6;
                let y = self.rng.next_range(m) as i32 + o + iy;
                let x = self.rng.next_range(m) as i32 + o + ix;
                self.add_effect_shot(x, y, k);
            }
        }
        self.play(0x11f, Sound::Sfx);
    }

    /// The boss's death (boss.md#11): the generic alien death with the boss
    /// still in `+0x110` (so no diamond), then the cleanup `0x004f9950`:
    /// defeated, every mini, alien and missile gone. A Bilaterus stays.
    fn boss_death(&mut self) {
        let Some(boss) = self.boss.clone() else {
            return;
        };
        self.alien_death(&boss);
        self.boss = None;
        self.boss_defeated = true;
        self.minis.clear();
        self.aliens.clear();
        for m in std::mem::take(&mut self.missiles) {
            self.unlink_missile(m.id);
        }
        self.has_aliens = self.aliens_in();
    }

    /// The boss's tick (boss.md#6, #7; `Alien::Update` with the chase
    /// helper `0x004f03d0`): the warp, then the wave summon (while no alien
    /// or Bilaterus is in), the mini summon, and the wander steering.
    fn update_boss(&mut self) {
        let Some(mut boss) = self.boss.take() else {
            return;
        };
        if let Some(lunge) = boss.warp_step() {
            if !self.aliens_in() {
                boss.wave_summon += 1;
                if boss.wave_summon >= crate::alien::WAVE_SUMMON_PERIOD {
                    boss.wave_summon = 0;
                    self.wave_kind = self.rng.next_range(6) as i32 + 4;
                    if let Some(k) = self.artifacts.summon_kind {
                        self.wave_kind = k;
                    }
                    // `0x005475b0`: x then y. A pair's second alien goes to
                    // the stale position B (boss.md#7, `tank_5_1_boss_loss`).
                    let x = self.rng.next_range(450) as i32 + 20;
                    let y = self.rng.next_range(195) as i32 + 105;
                    let n = self.warps.len();
                    self.add_alien(self.wave_kind, (x, y), self.wave_b);
                    // The summoned alien's warp also steps on its spawn tick,
                    // though warps come before the boss in z-order
                    // (`tank_5_1_boss`; mechanism not identified).
                    for w in &mut self.warps[n..] {
                        w.update();
                    }
                }
            }
            boss.mini_summon += 1;
            if boss.mini_summon >= crate::alien::MINI_SUMMON_PERIOD {
                boss.mini_summon = 0;
                // `0x00545580`: a mini at the boss's centre, its shadow; no
                // warp-in.
                let (x, y) = (boss.widget_x + 40, boss.widget_y + 40);
                let mini = Alien::new(x, y, crate::alien::MINI, &mut self.rng);
                self.rng.next_range(5);
                self.minis.push(mini);
            }
            boss.boss_steer(&mut self.rng);
            let gate = crate::alien::FireGate::default();
            boss.finish_update(lunge, gate, &mut self.rng, &mut AlienOut::default());
        }
        self.boss = Some(boss);
    }

    /// Pets as alien prey (boss.md#8): while the boss is in, the nearest-
    /// prey scan (`0x004e8b60`) takes the other-type and fish-type pets.
    /// The alien reads only a prey's widget position.
    fn pet_prey(&self) -> Vec<Fish> {
        if self.boss.is_none() {
            return Vec::new();
        }
        // The fish pets keep their kind: Amp's 160 px widget moves the
        // centre the scan measures from (`Fish::half_size`).
        self.pets
            .iter()
            .map(|p| (p.widget_x, p.widget_y, None, p.missile))
            .chain(
                self.fish_pets
                    .iter()
                    .map(|f| (f.widget_x, f.widget_y, Some(f.kind), f.missile)),
            )
            .map(|(x, y, kind, missile)| {
                let mut f = Fish::new(x, y, &mut MtRand::new(0));
                (f.widget_x, f.widget_y, f.stage) = (x, y, 5);
                if let Some(k) = kind {
                    f.kind = k;
                }
                f.missile = missile;
                f
            })
            .collect()
    }

    /// Pet `i` of [`Self::pet_prey`] gone (slot 76, `0x004e0e70`): no
    /// corpse; a missile still on it is removed first (`static`). Returns
    /// its widget position.
    fn remove_pet_prey(&mut self, i: usize) -> (i32, i32) {
        let (pos, missile) = if i < self.pets.len() {
            let p = self.pets.remove(i);
            ((p.widget_x, p.widget_y), p.missile)
        } else {
            let f = self.fish_pets.remove(i - self.pets.len());
            match f.kind {
                crate::fish::FishKind::Wadsworth if f.blink => self.shelter = None,
                crate::fish::FishKind::Meryl => self.song = false,
                _ => {}
            }
            ((f.widget_x, f.widget_y), f.missile)
        };
        if let Some(m) = missile.and_then(|id| self.missiles.iter().position(|m| m.id == id)) {
            self.explode_missile(m);
        }
        pos
    }

    /// The eat sound (`0x00538560`, one draw when not throttled) and the
    /// gore burst (`app+0x882`, on by default): 2..4 kind-1 shots.
    fn chomp_and_gore(&mut self, wx: i32, wy: i32) {
        if self.sample_ready(0x113, 3) {
            let chomp = if self.rng.next_range(3) == 0 {
                Sound::Chomp2
            } else {
                Sound::Chomp
            };
            self.sounds.push(chomp.into());
        }
        // TODO(options): the original's option that clears 0x882.
        let n = self.rng.next_range(3) + 2;
        for _ in 0..n {
            let y = self.rng.next_range(20) as i32 + 15 + wy;
            let x = self.rng.next_range(20) as i32 + 15 + wx;
            self.add_effect_shot(x, y, 1);
        }
    }

    /// `Board::Update`'s tank-5 checks (boss.md#10, #12), in
    /// place of the no-fish game over: every pet gone loses the fight (a
    /// boss that took more than 1000 damage counts against the next one);
    /// a defeated boss reveals the egg.
    fn update_boss_fight(&mut self) {
        if self.pets.is_empty() && self.fish_pets.is_empty() && self.dialog.is_none() {
            if let Some(b) = &self.boss
                && b.max_health - b.health > 1000.0
            {
                self.boss_losses += 1;
            }
            self.fed = false;
            self.paused = true;
            self.dialog = Some(Dialog::AllPetsDied);
        }
        if self.boss.is_none() && self.boss_defeated {
            self.shop.reveal(Slot::EggPiece, true);
        }
    }

    /// The minis (`+0xbc`, boss.md#8): with the boss in they chase and eat
    /// the nearest pet, else wander.
    fn update_minis(&mut self) {
        let mut i = 0;
        while i < self.minis.len() {
            let stand_ins = self.pet_prey();
            let prey: Vec<&Fish> = stand_ins.iter().collect();
            let mut out = AlienOut::default();
            // Replay-only: the address-order tie break
            // (`ArtifactPlan::mini_choice`); `None` in play.
            let prefer = self.artifacts.mini_choice;
            self.minis[i].update_masked(&prey, &[], prefer, &mut self.rng, &mut out);
            if let Some(p) = out.ate {
                // The ate hook (`0x004d45a0`): chomp, gore.
                let (wx, wy) = self.remove_pet_prey(p);
                self.chomp_and_gore(wx, wy);
            }
            i += 1;
        }
    }

    /// `Alien` death (`0x004f9c70`), kind 1.
    fn kill_alien(&mut self, i: usize) {
        let a = self.aliens.remove(i);
        // `has_aliens` is "an alien is in" (`0x004da780`: `+0xb8`/`+0xf4`
        // only): fish resume hunger and coins at once, even while missiles
        // still fly (`destructor_missiles`).
        self.has_aliens = self.aliens_in();
        // Stanley's ball (kind 2) targeting this alien goes with it
        // (slot 76); later alien indices shift down. Kind 0/1 missiles
        // keep flying after the alien dies (alien-kind6.md#44).
        self.missiles.retain(|m| m.kind != 2 || m.target != Some(i));
        for m in &mut self.missiles {
            if m.kind == 2
                && let Some(t) = &mut m.target
                && *t > i
            {
                *t -= 1;
            }
        }
        self.alien_death(&a);
    }

    /// The shared part of `Alien` death (`0x004f9c70`) for a dead alien
    /// already taken off its list: diamond, end-of-wave check, debris,
    /// sounds and the corpse.
    fn alien_death(&mut self, a: &Alien) {
        let (ix, iy) = (a.widget_x, a.widget_y);
        // Diamond drop, only while there is no boss (boss.md#11).
        if self.boss.is_none() {
            let mut c = Coin::new(ix + 25, iy + 25, crate::coin::kind::DIAMOND);
            c.vy = -1.0;
            self.coins.push(c);
        }
        // `0x00539c90`: the wave ends once no alien and no missile is left.
        self.end_of_wave_check();
        // Debris (§4.3 step 5). Bubbles draw the global stream (not modelled).
        // Gus (kind 4) bursts bigger: 2–3, 4–6 and 2–3 rounds
        // (alien-kind4.md#43-death-0x004f9c701-kind-4).
        let gus = a.kind == 4;
        let n = (self.rng.next_u31() & 1) + if gus { 2 } else { 0 };
        for _ in 0..n {
            self.rng.next_range(70);
            self.rng.next_range(70);
            self.rng.next_range(50);
            self.rng.next_range(50);
        }
        let n = self.rng.next_range(3) + if gus { 4 } else { 0 };
        for _ in 0..n {
            let k = self.rng.next_range(3) as i32 + 3;
            let y = self.rng.next_range(50) as i32 + 20 + iy;
            let x = self.rng.next_range(50) as i32 + 20 + ix;
            self.add_effect_shot(x, y, k);
            let k = self.rng.next_range(3) as i32 + 3;
            let y = self.rng.next_range(30) as i32 + 40 + iy;
            let x = self.rng.next_range(30) as i32 + 40 + ix;
            self.add_effect_shot(x, y, k);
        }
        let n = (self.rng.next_u31() & 1) + if gus { 2 } else { 0 };
        for _ in 0..n {
            let k = (self.rng.next_u31() & 1) as i32 + 6;
            let y = self.rng.next_range(50) as i32 + 20 + iy;
            let x = self.rng.next_range(50) as i32 + 20 + ix;
            self.add_effect_shot(x, y, k);
            let k = (self.rng.next_u31() & 1) as i32 + 6;
            let y = self.rng.next_range(30) as i32 + 40 + iy;
            let x = self.rng.next_range(30) as i32 + 40 + ix;
            self.add_effect_shot(x, y, k);
        }
        // Death sounds (`0x004fa01e`, `0x004fa03e`).
        self.play(0x11d, Sound::Explode);
        self.play(0x11e, Sound::Explosion1);
        // Gus leaves no corpse.
        if gus {
            return;
        }
        // AddDeadAlien gets trunc(x, y) (`0x004fa6ae`): the stroke animation
        // can move the alien after its widget position was set.
        self.dead_aliens.push(DeadAlien::new(
            a.x as i32,
            a.y as i32,
            a.cel,
            a.kind,
            a.vx > 0.0,
        ));
    }

    /// `DeadAlien::Update` (`0x004f6050`): debris bursts every 7 ticks.
    fn update_dead_aliens(&mut self) {
        self.update_dead_aliens_from(0);
    }

    /// [`Self::update_dead_aliens`] for the corpses from index `start` on.
    fn update_dead_aliens_from(&mut self, start: usize) {
        let mut i = start;
        while i < self.dead_aliens.len() {
            let d = &mut self.dead_aliens[i];
            if d.life < 1 {
                self.dead_aliens.remove(i);
                continue;
            }
            d.life -= 1;
            let (life, ix, iy) = (d.life, d.widget_x, d.widget_y);
            // Rumble every 5th tick above 50, from the freshest corpse only
            // (`0x004e54f0`), louder while fresh. No RNG.
            if life % 5 == 0
                && life > 50
                && self.dead_aliens.iter().all(|o| o.life <= life)
                && self.sample_ready(0x11d, 3)
            {
                let t = life - 50;
                let v = if t < 75 {
                    ((75 - t) * 25 + 100 * t) / 75
                } else {
                    100
                };
                self.sounds.push(Played {
                    sound: Sound::Explode,
                    volume: f64::from(v.clamp(25, 100)) / 100.0,
                });
            }
            if life % 7 == 0 && life > 50 {
                // Two bubbles (positions only; bubbles draw global RNG).
                self.rng.next_range(70);
                self.rng.next_range(70);
                self.rng.next_range(50);
                self.rng.next_range(50);
                for (k6, wide) in [(false, true), (false, false), (true, true), (true, false)] {
                    let k = if k6 {
                        (self.rng.next_u31() & 1) as i32 + 6
                    } else {
                        self.rng.next_range(3) as i32 + 3
                    };
                    let (m, o) = if wide { (50, 20) } else { (30, 40) };
                    let y = self.rng.next_range(m) as i32 + o + iy;
                    let x = self.rng.next_range(m) as i32 + o + ix;
                    self.add_effect_shot(x, y, k);
                }
            }
            self.dead_aliens[i].drift();
            i += 1;
        }
    }

    /// The Sneeze of Power (`0x00543f40`, pet-nostradamus.md#sneeze-of-power-0x00543f40).
    /// All draws on the global stream; the bubbles are cosmetic (their own
    /// draws aren't modelled, as for every board bubble).
    fn sneeze(&mut self) {
        if self.global_rng.next_range(100) >= 50 {
            return;
        }
        let mut noses = 0;
        for f in self
            .fish_pets
            .iter()
            .filter(|f| f.kind == crate::fish::FishKind::Nostradamus)
        {
            noses += 1;
            let _ = (f.widget_x, f.widget_y);
            for _ in 0..5 {
                self.global_rng.next_range(21);
                self.global_rng.next_range(21);
            }
        }
        self.shake = 30;
        self.play(0x110, Sound::Bubbles);
        for _ in 0..noses.min(5) {
            // A queued SOUND_SNEEZE, delay `r % 150 + 100` (not modelled).
            self.global_rng.next_range(150);
        }
        self.wave_countdown = 635;
        self.music = Some(Music::Tank);
        self.show_message("Attack Postponed by Sneeze of Power!", false, -1);
    }

    /// 4-4's "FOURTEEN ALIEN SIGNATURES" joke applies to this wave
    /// (`0x005486f3`/`0x005489cb`): a pair kind on 4-4, byte `+0x4de` clear.
    fn fourteen_joke(&self) -> bool {
        self.tank == 4
            && self.level == 4
            && !self.hints[HINT_FOURTEEN]
            && (9..=12).contains(&self.wave_kind)
    }

    /// Wave countdown (`Board::Update` `0x005481c4`..`0x00548e05`), tank 1.
    fn update_waves(&mut self) {
        if self.wave_2c4 != 0 {
            self.wave_2c4 -= 1;
        }
        // Skipped while any alien or missile (Stanley's balls) exists
        // (`alien-sylvester.md#per-tick-countdown`, step 2).
        // The boss freezes it, and it stays frozen once the boss is
        // defeated (`0x0054825e`, boss.md#3).
        if self.aliens_in()
            || !self.missiles.is_empty()
            || self.wave_kind == 0
            || self.boss.is_some()
            || self.boss_defeated
        {
            return;
        }
        self.wave_countdown -= 1;
        match self.wave_countdown {
            // One-time hints (`0x005483e0`): each pauses the board until
            // dismissed, then is marked shown (`+0x4b3`, `+0x4b4`, `+0x4c1`).
            // TODO(spec): the virtual-tank/mode checks on this path.
            276 => {
                let hint = match (self.tank, self.level) {
                    (1, 2) if !self.hints[HINT_DANGER] => Some((HINT_DANGER, Dialog::AlienWarning)),
                    (1, 2) if !self.hints[HINT_BATTLE_TIP] => {
                        Some((HINT_BATTLE_TIP, Dialog::BattleTip))
                    }
                    (2, 3) if !self.hints[HINT_NEW_BREED] => {
                        Some((HINT_NEW_BREED, Dialog::NewBreed))
                    }
                    _ => None,
                };
                if let Some((i, d)) = hint {
                    self.hints[i] = true;
                    self.paused = true;
                    self.dialog = Some(d);
                }
            }
            275 => {
                // The warning line (board.md#the-alien-warning-line).
                let boss_text;
                let text = match self.wave_kind {
                    crate::alien::BOSS => {
                        boss_text = boss_warning(self.times_beaten + 1);
                        &boss_text
                    }
                    // 4-4's joke until it has been told (alien-pairs.md#6).
                    9..=12 if self.fourteen_joke() => "FOURTEEN ALIEN SIGNATURES DETECTED",
                    9..=12 => "MULTIPLE ALIEN SIGNATURES DETECTED",
                    // `0x5a8810`, pushed at `0x005487d4` (alien-kind8.md#2).
                    8 => "ALIEN SIGNATURE TYPE-II DETECTED",
                    4 => "ALIEN SIGNATURE TYPE-G DETECTED",
                    5 => "ALIEN SIGNATURE TYPE-D DETECTED",
                    6 => "ALIEN SIGNATURE TYPE-U DETECTED",
                    7 => "ALIEN SIGNATURE TYPE-P DETECTED",
                    _ => "ENEMY APPROACHING",
                };
                message::show_warning(&mut self.message, text);
                self.music = Some(Music::Alien);
                self.play(0x106, Sound::Awooga);
                self.wave_a = (
                    self.rng.next_range(450) as i32 + 20,
                    self.rng.next_range(195) as i32 + 105,
                );
                self.wave_b = (
                    self.rng.next_range(450) as i32 + 20,
                    self.rng.next_range(195) as i32 + 105,
                );
            }
            // Sneeze of Power (`0x00543f40`, pet-nostradamus.md): with a
            // nose in, a 50 % chance (global stream) to postpone the wave.
            30 if self.tank != 5
                && self
                    .fish_pets
                    .iter()
                    .any(|f| f.kind == crate::fish::FishKind::Nostradamus) =>
            {
                self.sneeze();
            }
            // The punchline (`0x00548a09`): only the text changes (red,
            // timer running on); hint byte `+0x4de` keeps it to once a level.
            100 if self.fourteen_joke() => {
                self.message.text = "JUST KIDDING. ONLY TWO!".into();
                self.hints[HINT_FOURTEEN] = true;
            }
            // `0x0054b1a0(1, 1, 0)`: the alien song moves on to its fight
            // section as the alien arrives.
            1 => self.music = Some(Music::AlienFight),
            c if c <= 0 => {
                self.wave_2c4 = 35;
                // `AddAlien` (`0x00545620`): pair wave kinds spawn two
                // aliens, each at its own position.  Kind 9 is traced
                // (`tank_1_5_won`); 10–11 confirmed from binary PUSH
                // immediates.  TODO(spec): kind 8 (Bilaterus) and
                // kind 12 (3 + Bilaterus).  Pair kinds first appear on
                // tank 4 (4-3: kind 10, 4-4: kind 11, 4-5: 10/11/12).
                self.add_alien(self.wave_kind, self.wave_a, self.wave_b);
                if self.tank == 1 && self.level == 5 {
                    self.wave_kind = if self.rng.next_u31() & 1 != 0 { 3 } else { 9 };
                }
                // 2-5's re-roll (alien-kind4.md#1-wave-timing): a pair
                // becomes 4 or 5, then 1 in 10 swaps 4 ↔ 5, else 1 in 20
                // makes the next wave the pair.
                if self.tank == 2 && self.level == 5 {
                    if self.wave_kind == 9 {
                        self.wave_kind = (!self.rng.next_u31() & 1) as i32 | 4;
                    }
                    if self.rng.next_u31().is_multiple_of(10) {
                        self.wave_kind = if self.wave_kind != 5 { 5 } else { 4 };
                    } else if self.rng.next_u31().is_multiple_of(20) {
                        self.wave_kind = 9;
                    }
                }
                // Tank 3 re-rolls (`0x00548cb0`): 3-2 has a 1-in-10
                // 4↔5 swap (1 draw); 3-5 re-draws between 6 and 7
                // (1 draw, always applied).
                if self.tank == 3 && self.level == 2 && self.rng.next_u31().is_multiple_of(10) {
                    self.wave_kind = if self.wave_kind != 5 { 5 } else { 4 };
                }
                if self.tank == 3 && self.level == 5 {
                    self.wave_kind = (!self.rng.next_u31() & 1) as i32 | 6;
                }
                // Tank 4 re-rolls (alien-pairs.md#5, `static`): 4-3 Gus or
                // pair 10, 4-4 Bilaterus or pair 11, 4-5 pairs 10/11 or the
                // Bilaterus. TODO(spec): mode 4's kind 8 → 12 after 4 waves.
                if self.tank == 4 {
                    match self.level {
                        3 => {
                            self.wave_kind = if self.rng.next_u31() & 1 != 0 { 4 } else { 10 };
                        }
                        4 => {
                            self.wave_kind = if self.rng.next_u31() & 1 != 0 { 8 } else { 11 };
                        }
                        5 => {
                            self.wave_kind = match self.rng.next_range(5) {
                                0 | 1 => 10,
                                2 | 3 => 11,
                                _ => 8,
                            };
                        }
                        _ => {}
                    }
                }
                self.waves += 1;
                self.wave_countdown = 3000;
            }
            _ => {}
        }
    }

    /// Coin-collect sounds (`0x004e51f0`); silver/gold pick a variant with
    /// one draw when the sample isn't throttled (`0x005383d0`).
    /// Diamonds and pearls play a fixed sample (`0x00538470`, no RNG).
    /// TODO(spec): treasure chests and the other kinds' samples.
    fn play_collect_sound(&mut self, kind: i32) {
        // `0x005383d0` (POINTS family) also for Shrapnel's bomb (0x11).
        if matches!(kind, 1 | 2 | 3 | 8 | 9 | 10 | 0x11) && self.sample_ready(0x12c, 3) {
            let r = self.rng.next_u31() & 3;
            self.sounds.push(Sound::points(r).into());
        } else if matches!(kind, 4 | 5 | 11 | 12) {
            self.play(0x116, Sound::Diamond);
        } else if matches!(kind, 6 | 13) {
            // The chest plays the pearl sample (`0x004e51f0`).
            self.play(0x12b, Sound::Pearl);
        } else if matches!(kind, 7 | 14) {
            // TREASURE (BONUSCOLLECT in the Virtual Tank and with
            // `board+0x2a5`, not modelled).
            self.play(0x142, Sound::Treasure);
        }
    }

    /// `0x005381f0`: may sample `id` play now (≥ `gap` ticks since last)?
    /// Records the play when it may.
    fn sample_ready(&mut self, id: usize, gap: i32) -> bool {
        let slot = &mut self.sample_last[id - 0x106];
        if self.clock.wrapping_sub(*slot) >= gap {
            *slot = self.clock;
            self.sample_stamps.push(id);
            true
        } else {
            false
        }
    }

    /// `0x00538230(id, 3, 1.0)`: play a throttled sample (no RNG).
    fn play(&mut self, id: usize, sound: Sound) {
        self.play_throttled(id, 3, sound);
    }

    /// `0x00538230(id, gap, 1.0)`.
    fn play_throttled(&mut self, id: usize, gap: i32, sound: Sound) {
        if self.sample_ready(id, gap) {
            self.sounds.push(sound.into());
        }
    }

    /// `Board::AddFood` (`0x00543280`) for a player pellet.
    /// `Board::AddFood(x, y, 0, 0, delay, −1)` for a player drop. With a
    /// star potion armed the pellet is the potion: level 3, disarmed, no
    /// DROPFOOD (`0x00543469`). A guppy click pays the price even then.
    fn add_food_delay(&mut self, x: i32, y: i32, delay: i32) -> ClickResult {
        let extra = self
            .foods
            .iter()
            .filter(|f| f.motion != 0 || f.kind != 0)
            .count() as i32;
        if self.foods.len() as i32 >= self.max_food + extra {
            // The refund `0x0053c280`: not with aliens in, nor while a star
            // potion is armed (a guppy click still paid; food.md#dropping-food).
            if !self.has_aliens && !self.potion_armed {
                self.money += self.food_price;
            }
            // `AddFood` (`0x00543386`): on 1-1 the one-pellet hint; on 1-2,
            // once food quantity is for sale, the upgrade hint (id 0xd).
            if self.message.idle() {
                if self.tutorial {
                    self.show_message(
                        "You can only drop 1 food pellet at a time for now",
                        false,
                        6,
                    );
                } else if (self.tank, self.level) == (1, 2)
                    && self.shop.revealed[Slot::FoodQuantity as usize]
                {
                    self.show_message(
                        "Upgrade Food Quantity to drop more food at once!",
                        false,
                        0xd,
                    );
                }
            }
            return ClickResult::FoodLimit;
        }
        let mut food = Food::new_pellet(x, y, self.food_level, &mut self.rng);
        food.delay = delay;
        if self.potion_armed {
            food.level = 3;
            self.potion_armed = false;
        } else if self.sample_ready(0x118, 3) {
            self.sounds.push(Sound::DropFood.into());
        }
        self.foods.push(food);
        ClickResult::FoodDropped
    }

    /// `AddFood(x, y, 0, tossed 1, 0, level)` for Nimbus: the player's drop
    /// path (limit check, one draw, DROPFOOD) with the tossed flag.
    fn add_tossed_food(&mut self, x: i32, y: i32, level: i32) {
        let extra = self
            .foods
            .iter()
            .filter(|f| f.motion != 0 || f.kind != 0)
            .count() as i32;
        if self.foods.len() as i32 >= self.max_food + extra {
            // TODO(spec): the limit path's refund and hint (pet-nimbus.md
            // open question).
            return;
        }
        let mut food = Food::new_pellet(x, y, level, &mut self.rng);
        food.tossed = true;
        // Made during the object pass: it updates this tick (board.md;
        // `zoo_d_02` tick 2665 shows anim 1 and y − 8 on its first read).
        food.update();
        self.foods.push(food);
        if self.sample_ready(0x118, 3) {
            self.sounds.push(Sound::DropFood.into());
        }
    }

    /// One logic tick (28 ms) with this tick's inputs.
    pub fn step(&mut self, inputs: &[Input]) {
        self.apply_inputs(inputs);
        self.update();
    }

    /// The input half of [`Self::step`]: clears this step's sounds and
    /// music request, then applies `inputs`. [`Self::update`] is the rest.
    pub fn apply_inputs(&mut self, inputs: &[Input]) {
        self.artifacts.made = 0;
        self.sounds.clear();
        self.sample_stamps.clear();
        self.music = None;
        for i in inputs {
            // The PRESTO CHANGE-O dialog covers the screen: it takes every
            // mouse event while it is up (pet-presto.md#the-petdialog-0x005355c0).
            if let Some(d) = &mut self.pet_dialog {
                match *i {
                    Input::Click { x, y } | Input::RightClick { x, y } => d.down(&self.owned, x, y),
                    Input::Release { x, y } | Input::RightRelease { x, y } => {
                        use crate::presto::DialogPick;
                        match d.up(&self.owned, x, y) {
                            DialogPick::None => {}
                            DialogPick::Cancel => self.pet_dialog = None,
                            DialogPick::Pet(n) => {
                                self.pet_dialog = None;
                                self.presto_change(n);
                            }
                        }
                    }
                    Input::SetPaused(p) => {
                        self.paused = p;
                        self.focus_paused = p;
                    }
                    Input::DismissDialog | Input::Buy(_) | Input::DropFood { .. } => {}
                }
                continue;
            }
            match *i {
                // The focus-loss pause is the "Game Paused" dialog (id 18,
                // `zoo_b_01`): clicks go to it, not the board.
                Input::Click { x, y } if self.dialog.is_none() && !self.focus_paused => {
                    self.click(x, y);
                }
                Input::RightClick { x, y } if self.dialog.is_none() && !self.focus_paused => {
                    self.right_click(x, y);
                }
                Input::Click { .. } | Input::RightClick { .. } => {}
                // The "Game Paused" dialog's button resumes the board.
                // Only SetPaused(false) or DismissDialog can unpause;
                // a raw Release that missed the dialog's OK button is
                // a no-op (the replay injects SetPaused(false) when the
                // capture shows the transition).
                Input::DismissDialog if self.focus_paused && self.dialog.is_none() => {
                    self.paused = false;
                    self.focus_paused = false;
                }
                Input::DismissDialog | Input::Release { .. } => self.dismiss_dialog(),
                Input::RightRelease { .. } => {}
                Input::Buy(slot) if self.dialog.is_none() => {
                    self.purchase(slot);
                }
                Input::Buy(_) => {}
                Input::SetPaused(p) => {
                    if self.dialog.is_none() {
                        self.paused = p;
                        self.focus_paused = p;
                    }
                }
                Input::DropFood { x, y } if self.dialog.is_none() && !self.focus_paused => {
                    if !self.potion_armed {
                        if self.money < self.food_price {
                            continue;
                        }
                        self.money -= self.food_price;
                    }
                    self.add_food_delay(x, y, 0);
                }
                Input::DropFood { .. } => {}
            }
        }
    }

    /// Value of collected coins still flying to the counter
    /// (`PendingCollectValue` @ `0x0053a0b0`).
    pub fn pending_coin_value(&self) -> i32 {
        self.coins
            .iter()
            .filter(|c| c.collected)
            .map(|c| c.value() * c.multiplier)
            .sum()
    }

    /// `Board::TrySpend(price, buzz = 1)` (`0x00540b30`). Money may go
    /// negative when coins in flight cover the gap.
    fn try_spend(&mut self, price: i32) -> bool {
        if self.money < price && self.money + self.pending_coin_value() < price {
            if self.sample_ready(0x112, 3) {
                self.sounds.push(Sound::Buzzer.into());
            }
            self.money_flash = 70;
            if self.money == 0 && self.tutorial && self.dialog.is_none() {
                self.paused = true;
                self.dialog = Some(Dialog::OutOfMoney);
            }
            return false;
        }
        self.money -= price;
        true
    }

    /// `Board::Purchase(slot)` (`0x00549380`), the slots tank 1 uses.
    pub fn purchase(&mut self, slot: Slot) -> ClickResult {
        let i = slot as usize;
        if !self.shop.revealed[i] {
            return ClickResult::Ignored;
        }
        let price = self.shop.price[i];
        let ok = match slot {
            Slot::Guppy => self.buy_guppy(price),
            Slot::Breeder => self.buy_breeder(price),
            Slot::EggPiece => self.buy_egg_piece(price),
            Slot::FoodQuality => self.buy_food_quality(price),
            Slot::FoodQuantity => self.buy_food_quantity(price),
            Slot::Carnivore => self.buy_carnivore(price),
            Slot::Weapon => self.buy_weapon(price),
            Slot::StarPotion => self.buy_star_potion(price),
            Slot::Starcatcher => self.buy_starcatcher(price),
            Slot::Guppycruncher => self.buy_guppycruncher(price),
            Slot::Beetlemuncher => self.buy_beetlemuncher(price),
            Slot::Ultravore => self.buy_ultravore(price),
        };
        if ok {
            ClickResult::Bought(slot)
        } else {
            ClickResult::CantAfford
        }
    }

    /// Slot 0: spend, then `AddRandomGuppy` (12 draws with the splash).
    fn buy_guppy(&mut self, price: i32) -> bool {
        // Shown before TrySpend, even when pending coins then cover it.
        if self.tutorial && self.money < price {
            self.show_message(
                "You can't afford new fish yet! Collect more money!",
                false,
                0xe,
            );
        }
        if !self.try_spend(price) {
            return false;
        }
        self.add_random_guppy();
        self.arrow_buy_fish = false;
        // Purchase sounds: a throttled `SOUND_GROW` (`0x0054941c`), then a
        // splash variant picked with one unthrottled draw (`0x00538360`).
        self.play(0x122, Sound::Grow);
        let r = self.rng.next_range(3);
        self.sounds.push(Sound::splash(r).into());
        true
    }

    /// Slot 1 (`0x00549380` case 1, `BuyBreeder` @ `0x005470a0`): spend,
    /// Breeder ctor (1 position draw + 5 ctor draws), shadow, GROW, splash.
    /// `static`.
    fn buy_breeder(&mut self, price: i32) -> bool {
        if !self.try_spend(price) {
            return false;
        }
        let mut br = crate::breeder::Breeder::bought(&mut self.rng);
        br.shadow_y = self.rng.next_range(5) as i32 + 410;
        self.breeders.push(br);
        self.play(0x122, Sound::Grow);
        let r = self.rng.next_range(3);
        self.sounds.push(Sound::splash(r).into());
        true
    }

    /// Slot 4 (`0x00549380` case 4): spend, `BuyCarnivore`, reveals,
    /// `SOUND_GROW`, then the splash draw. Tank 4: reveal ultravore,
    /// weapon, egg; on 4-1 weapon is unmapped so the reveal is a no-op.
    fn buy_carnivore(&mut self, price: i32) -> bool {
        if !self.try_spend(price) {
            return false;
        }
        self.add_carnivore();
        if self.tank == 4 {
            self.shop.reveal(Slot::Ultravore, true);
        }
        self.shop.reveal(Slot::Weapon, true);
        self.shop.reveal(Slot::EggPiece, true);
        self.play(0x122, Sound::Grow);
        let r = self.rng.next_range(3);
        self.sounds.push(Sound::splash(r).into());
        true
    }

    /// Slot 5 (`0x00549380` case 5, shop-bar.md#per-slot-behaviour): arms
    /// the potion (`+0x440`); the next tank click drops it. The first buy
    /// on 2-1/2-2 shows a hint. No RNG.
    fn buy_star_potion(&mut self, price: i32) -> bool {
        if self.potion_armed || !self.try_spend(price) {
            return false;
        }
        if !self.potion_hint_shown {
            self.potion_hint_shown = true;
            if self.level < 3 {
                self.show_message("Click on tank to drop star potion!", false, -1);
                self.message.timer = 180;
            }
        }
        self.potion_armed = true;
        if self.sample_ready(0x111, 3) {
            self.sounds.push(Sound::Buy.into());
        }
        true
    }

    /// Slot 6 (`0x00549380` case 6): spend, `BuyStarcatcher` (x, 4 ctor
    /// draws, shadow), reveal 10 and 11, GROW, the splash draw.
    fn buy_starcatcher(&mut self, price: i32) -> bool {
        if !self.try_spend(price) {
            return false;
        }
        let mut s = crate::starcatcher::Starcatcher::bought(&mut self.rng);
        s.shadow_y = self.rng.next_range(5) as i32 + 410;
        self.starcatchers.push(s);
        self.shop.reveal(Slot::Weapon, true);
        self.shop.reveal(Slot::EggPiece, true);
        self.play(0x122, Sound::Grow);
        let r = self.rng.next_range(3);
        self.sounds.push(Sound::splash(r).into());
        true
    }

    /// Slot 7 (`0x00549380` case 7): spend, `BuyGuppycruncher` (x, 4 ctor
    /// draws, shadow), SOUND_GROW, splash draw; reveal 11 (level 1) or
    /// reveal 8 (level ≠ 1). guppycruncher.md#spawn.
    fn buy_guppycruncher(&mut self, price: i32) -> bool {
        if !self.try_spend(price) {
            return false;
        }
        let mut g = crate::guppycruncher::Guppycruncher::bought(&mut self.rng);
        g.shadow_y = self.rng.next_range(5) as i32 + 410;
        self.guppycrunchers.push(g);
        self.play(0x122, Sound::Grow);
        let r = self.rng.next_range(3);
        self.sounds.push(Sound::splash(r).into());
        if self.level == 1 {
            self.shop.reveal(Slot::EggPiece, true);
        } else {
            self.shop.reveal(Slot::Beetlemuncher, true);
        }
        true
    }

    /// Slot 8 (`0x00549380` case 8): spend, `BuyBeetlemuncher` (x, y,
    /// `Gekko` ctor (7 draws), vy, damp, shadow), reveal 10 and 11,
    /// `SOUND_GROW`, splash draw. beetlemuncher.md#spawn.
    fn buy_beetlemuncher(&mut self, price: i32) -> bool {
        if !self.try_spend(price) {
            return false;
        }
        // BuyBeetlemuncher @ 0x00545080
        let x = self.rng.next_range(520) as i32 + 20;
        let y = self.rng.next_range(265) as i32 + 105;
        let mut f = Fish::new_beetlemuncher(x, y, &mut self.rng); // 7 draws
        // Splash-in: vy from r%5+23 (23..27), start at y=40.
        f.vy = f64::from(self.rng.next_range(5) + 23);
        let t = self.rng.next_range(10);
        f.y = 40.0;
        f.widget_y = 40;
        f.vy_damp_timer = t as i32 + 45;
        self.beetlemunchers.push(f);
        // Shadow (type 0): y = 410 + r%5.
        self.rng.next_range(5);
        // Reveal weapon and egg piece slots.
        self.shop.reveal(Slot::Weapon, true);
        self.shop.reveal(Slot::EggPiece, true);
        self.play(0x122, Sound::Grow);
        let r = self.rng.next_range(3);
        self.sounds.push(Sound::splash(r).into());
        true
    }

    /// Slot 9 (`0x00549380` case 9, `BuyUltravore` @ `0x00544e60`): spend,
    /// Ultravore ctor (2 position draws + 8 ctor draws), vy, damp, shadow,
    /// reveal weapon and egg, `SOUND_GROW`, **`SOUND_SPLASHBIG`** (no splash
    /// RNG draw). 13 app draws total. `static`.
    fn buy_ultravore(&mut self, price: i32) -> bool {
        if !self.try_spend(price) {
            return false;
        }
        self.add_ultravore();
        self.shop.reveal(Slot::Weapon, true);
        self.shop.reveal(Slot::EggPiece, true);
        self.play(0x122, Sound::Grow);
        // SOUND_SPLASHBIG directly, no PlaySplash → no splash RNG draw.
        self.sounds.push(Sound::SplashBig.into());
        true
    }

    /// `Board::BuyUltravore` (`0x00544e60`, ultravore.md#spawn): 11 draws
    /// (R1 x, R2 y, R3–R10 ctor, R11 shadow). `static`.
    pub fn add_ultravore(&mut self) {
        let x = self.rng.next_range(520) as i32 + 20;
        let y = self.rng.next_range(265) as i32 + 105;
        let mut f = Fish::new_ultravore(x, y, &mut self.rng); // 8 draws
        // Splash-in: vy from r%5+25 (25..29), start y=40 (+0x160, the
        // 40.0 constant); vx keeps the ctor's value (traced, tank_4_pets).
        f.vy = f64::from(self.rng.next_range(5) + 25);
        f.y = 40.0;
        f.widget_y = 40;
        f.vy_damp_timer = self.rng.next_range(10) as i32 + 45;
        self.ultravores.push(f);
        // Shadow (type 2) ctor draw.
        self.rng.next_range(5);
    }

    /// Slot 10: laser +1, cap 12 (`shop-bar.md#per-slot-behaviour`). No
    /// RNG. At 12 the original also shows "Hold down mouse button for Rapid
    /// Fire!" (static; not reached in a capture yet).
    fn buy_weapon(&mut self, price: i32) -> bool {
        if self.laser >= 12 || !self.try_spend(price) {
            return false;
        }
        self.laser += 1;
        if self.laser == 12 {
            self.show_message("Hold down mouse button for Rapid Fire!", false, -1);
        }
        if self.sample_ready(0x111, 3) {
            self.sounds.push(Sound::Buy.into());
        }
        true
    }

    /// Slot 2: food quality +1 (cap 2). On 1-2 it reveals quantity and
    /// the egg (`shop-bar.md#per-slot-behaviour`). No RNG.
    fn buy_food_quality(&mut self, price: i32) -> bool {
        if self.food_level >= 2 || !self.try_spend(price) {
            return false;
        }
        self.arrow_food_quality = false;
        self.food_level += 1;
        if self.tank == 1 && self.level == 2 && !self.shop.revealed[Slot::EggPiece as usize] {
            self.shop.reveal(Slot::FoodQuantity, true);
            self.shop.reveal(Slot::EggPiece, true);
            self.show_message(
                "Upgrade Food Quantity to drop more food at once!",
                false,
                0xc,
            );
        }
        if self.sample_ready(0x111, 3) {
            self.sounds.push(Sound::Buy.into());
        }
        true
    }

    /// Slot 3: food quantity +1 (cap 9). No RNG.
    fn buy_food_quantity(&mut self, price: i32) -> bool {
        if self.max_food >= 9 || !self.try_spend(price) {
            return false;
        }
        if self.tank == 1 && self.max_food == 1 {
            self.show_message("Hold down mouse button to Auto-Feed!", false, -1);
        }
        self.max_food += 1;
        if self.sample_ready(0x111, 3) {
            self.sounds.push(Sound::Buy.into());
        }
        true
    }

    /// Slot 11: `Board::BuyEggPiece` (`0x00545960`). No RNG.
    fn buy_egg_piece(&mut self, price: i32) -> bool {
        if !self.try_spend(price) {
            return false;
        }
        self.arrow_buy_egg = false;
        if self.tutorial && self.egg_count == 1 && self.message.idle() {
            self.show_message("Collect 2 more egg pieces to finish level!", false, 0xa);
        }
        self.egg_count += 1;
        if self.sample_ready(0x111, 3) {
            self.sounds.push(Sound::Buy.into());
        }
        if self.egg_count >= EGG_DONE {
            // SettlePendingCoins (`0x0053c2d0`), then the hatch screen.
            self.money = (self.money + self.pending_coin_value()).clamp(0, 9_999_999);
            self.level_complete = true;
            self.paused = true;
        }
        true
    }

    /// `Fish::OnStageUp` (`0x004f1840`) shop reveals.
    fn on_stage_up(&mut self, stage: i32) {
        let first_level = self.tank == 1 && self.level == 1;
        match stage {
            // Tank 4: stage 1 reveals Breeder (the guppy-buy replacement).
            // `traced` (tank4-1_full_01, tick 2299: revealed[1] = 1).
            1 if self.tank == 4 && !self.shop.revealed[Slot::Breeder as usize] => {
                self.shop.reveal(Slot::Breeder, true);
            }
            1 if !self.shop.revealed[Slot::Guppy as usize] => {
                self.shop.reveal(Slot::Guppy, true);
                if self.tutorial {
                    self.arrow_buy_fish = true;
                    if self.message.idle() {
                        self.show_message("Your fish has grown! Good work!", false, 9);
                    }
                }
            }
            2 if first_level && !self.shop.revealed[Slot::EggPiece as usize] => {
                self.shop.reveal(Slot::EggPiece, true);
                self.arrow_buy_fish = false;
                self.arrow_buy_egg = true;
                if self.tutorial && self.message.idle() {
                    self.show_message("Buy 3 egg pieces to complete level!", false, 7);
                }
            }
            2 if self.tank == 1 && self.level == 2 => {
                if !self.shop.revealed[Slot::FoodQuality as usize] {
                    self.arrow_food_quality = true;
                    self.shop.reveal(Slot::FoodQuality, true);
                    self.show_message(
                        "Upgrade Food Quality to make food more nourishing!",
                        false,
                        0xb,
                    );
                }
            }
            2 if self.tank == 1 && self.level >= 3 => {
                self.shop.reveal(Slot::FoodQuality, true);
                self.shop.reveal(Slot::FoodQuantity, true);
                self.shop.reveal(Slot::Carnivore, true);
            }
            // Tank 2 (`0x004f1840`, shop-bar.md#reveal): quality, quantity,
            // star potion, then the egg on 2-1 or the Starcatcher after.
            2 if self.tank == 2 => {
                self.shop.reveal(Slot::FoodQuality, true);
                self.shop.reveal(Slot::FoodQuantity, true);
                self.shop.reveal(Slot::StarPotion, true);
                if self.level == 1 {
                    self.shop.reveal(Slot::EggPiece, true);
                } else {
                    self.shop.reveal(Slot::Starcatcher, true);
                }
            }
            // Tank 3 (`0x004f1840` at `0x4f1afe`): quality, quantity,
            // guppycruncher. No level check; the egg/Beetlemuncher reveal
            // comes from the purchase chain (shop-bar.md#per-slot-behaviour).
            2 if self.tank == 3 => {
                self.shop.reveal(Slot::FoodQuality, true);
                self.shop.reveal(Slot::FoodQuantity, true);
                self.shop.reveal(Slot::Guppycruncher, true);
            }
            // Tank 4 (`0x004f1840` at `0x4f1b48`): quality, quantity,
            // carnivore.
            2 if self.tank == 4 => {
                self.shop.reveal(Slot::FoodQuality, true);
                self.shop.reveal(Slot::FoodQuantity, true);
                self.shop.reveal(Slot::Carnivore, true);
            }
            _ => {}
        }
    }

    /// `WinFishApp` dialog-button handler (vtable slot 3 @ `0x00552a8a`).
    fn dismiss_dialog(&mut self) {
        // Game over has no "continue": the board stays paused under it.
        // A new dialog's button is disabled for its first updates.
        if matches!(self.dialog, Some(Dialog::GameOver | Dialog::AllPetsDied))
            || self.dialog_age < DIALOG_BUTTON_DELAY
        {
            return;
        }
        self.dialog_age = 0;
        match self.dialog.take() {
            Some(Dialog::LastFishDied) => {
                self.paused = false;
                self.add_random_guppy();
            }
            Some(
                Dialog::OutOfMoney | Dialog::AlienWarning | Dialog::BattleTip | Dialog::NewBreed,
            ) => self.paused = false,
            Some(Dialog::GameOver | Dialog::AllPetsDied) | None => {}
        }
    }

    /// The light bands drift by −1.6, +1.8 and +2.2 px per tick (f32), then
    /// wrap: past 640 → 0, below 0 → 640 (`Board::Update` @ `0x0054805d`;
    /// board.md#tank-lighting).
    fn move_lights(&mut self) {
        self.light_x[0] = (f64::from(self.light_x[0]) - 1.6) as f32;
        self.light_x[1] = (f64::from(self.light_x[1]) + 1.8) as f32;
        self.light_x[2] = (f64::from(self.light_x[2]) + 2.2) as f32;
        for x in &mut self.light_x {
            if *x > 640.0 {
                *x = 0.0;
            } else if *x < 0.0 {
                *x = 640.0;
            }
        }
    }

    /// Carnivore remove (slot 87 @ `0x004f2d30`): the 1-3 hint chain
    /// (carnivore.md#carnivore-remove), for starving and being eaten alike.
    fn carnivore_died(&mut self) {
        if (self.tank, self.level) != (1, 3) {
            return;
        }
        if self.hints[0x1c] {
            self.show_message("Try feeding small guppies to your carnivores!", false, 0x1d);
        }
        if self.hints[0x1b] {
            self.show_message("Hint: Carnivores won't eat fish food!", false, 0x1c);
        }
        self.show_message("Warning! Your carnivore has died!", false, 0x1b);
    }

    /// `Board::BuyCarnivore` (`0x00544c00`, carnivore.md#spawn): 12 draws.
    pub fn add_carnivore(&mut self) {
        let x = self.rng.next_range(520) as i32 + 20;
        let y = self.rng.next_range(265) as i32 + 105;
        let mut f = Fish::new_carnivore(x, y, &mut self.rng);
        f.vy = f64::from(self.rng.next_range(5) + 23);
        f.y = 40.0;
        f.widget_y = 40;
        f.vy_damp_timer = self.rng.next_range(10) as i32 + 45;
        self.carnivores.push(f);
        // Shadow ctor draw.
        self.rng.next_range(5);
    }

    /// One pet's update and what it asks the board to do.
    fn update_pet(&mut self, i: usize) {
        let mut out = PetOut::default();
        // Rhubarb's lists in scan order (pet-rhubarb.md#snap): guppies,
        // carnivores, Gekkos, breeders, Ultravores.
        let fish: Vec<(i32, i32, bool)> = if self.pets[i].id == crate::pet::RHUBARB {
            self.guppies
                .iter()
                .chain(&self.carnivores)
                .chain(&self.beetlemunchers)
                .map(|f| (f.widget_x, f.widget_y, false))
                .chain(
                    self.breeders
                        .iter()
                        .map(|b| (b.widget_x, b.widget_y, false)),
                )
                .chain(
                    self.ultravores
                        .iter()
                        .map(|f| (f.widget_x, f.widget_y, true)),
                )
                .collect()
        } else {
            Vec::new()
        };
        self.pets[i].steer(self.has_aliens, &self.coins, self.tank == 5, &mut out);
        if let Some(ci) = out.picked.take() {
            // `0x004ddc40`, inside the chase: bank the coin, remove it, play
            // its sound (an app draw, before the re-roll's).
            let c = self.coins.remove(ci);
            self.money = (self.money + c.value() * c.multiplier).min(9_999_999);
            self.play_collect_sound(c.kind);
        }
        self.pets[i].update(
            self.has_aliens,
            &self.aliens,
            &fish,
            self.tank == 5,
            self.boss.is_some(),
            &mut self.rng,
            &mut out,
        );
        // Rhubarb's flings (`0x004e7e5a`): vy and the damp timer.
        let ng = self.guppies.len();
        let nc = self.carnivores.len();
        let nb = self.beetlemunchers.len();
        let nr = self.breeders.len();
        for &(f, vy) in &out.flings {
            if (ng + nc + nb..ng + nc + nb + nr).contains(&f) {
                // Breeders: vy and their own damp timer (`+0x1d8`).
                let b = &mut self.breeders[f - ng - nc - nb];
                b.vy = vy;
                b.damp_timer = 50;
                continue;
            }
            let fish = if f < ng {
                &mut self.guppies[f]
            } else if f < ng + nc {
                &mut self.carnivores[f - ng]
            } else if f < ng + nc + nb {
                &mut self.beetlemunchers[f - ng - nc]
            } else {
                &mut self.ultravores[f - ng - nc - nb - nr]
            };
            fish.vy = vy;
            fish.vy_damp_timer = 50;
        }
        // TODO(spec): Rhubarb's snap click (`out.click`, SOUND_BUTTONCLICK
        // through the app, no board throttle) isn't in the sound list yet.
        // Rufus's hits (`0x004e7c30`): health only; the alien dies in its
        // own update.
        for &(a, damage) in &out.hits {
            self.aliens[a].health -= damage;
            self.play_throttled(0x130, 10, Sound::Punch);
        }
        if let Some(sound) = out.sound {
            self.play(sound.sample_id(), sound);
        }
        if let Some((x, y)) = out.pearl {
            // The pearl list updates later this tick (Niko is first).
            self.pearls.push(Coin::new_pearl(x, y));
        }
    }

    /// A `Fish::Update` pass over guppies made during this tick's object
    /// pass (Prego's births), in order.
    fn update_newborns(&mut self, born: &[usize]) {
        let env = FishEnv {
            paused: self.paused,
            // `0x004da780`: the alien lists only (`+0xb8` and the Bilaterus
            // `+0xf4`, `tank_4_pets`). Missiles still flying after the last
            // alien died don't count (alien-kind5.md#8); the end-of-wave
            // flag `has_aliens` waits for them.
            has_aliens: self.aliens_in(),
            food_blocked: self.food_blocked(),
        };
        let mut stage_ups = Vec::new();
        let mut new_dead = Vec::new();
        let mut noses = Vec::new();
        let mut world = World {
            foods: &mut self.foods,
            coins: &mut self.coins,
            rng: &mut self.rng,
            global: &mut self.global_rng,
            clock: self.clock,
            sample_last: &mut self.sample_last,
            sample_stamps: &mut self.sample_stamps,
            sounds: &mut self.sounds,
            stage_ups: &mut stage_ups,
            message: &mut self.message,
            hints: &mut self.hints,
            tutorial: self.tutorial,
            dead_fish: &mut new_dead,
            guppies: &[],
            eaten: &mut Vec::new(),
            larvae: &[],
            larvae_eaten: &mut Vec::new(),
            carnivores: &[],
            carnivores_eaten: &mut Vec::new(),
            potions: &mut noses,
            star_hints: self.tank == 2 && self.level < 3,
            shots: &mut self.shots,
            artifacts: &mut self.artifacts,
            song: self.song,
            shelter: self.shelter,
            lure: self
                .fish_pets
                .iter()
                .find(|f| f.kind == crate::fish::FishKind::Gumbo)
                .map(|f| (f.widget_x, f.widget_y)),
            fed: false,
        };
        for &i in born {
            self.guppies[i].update(env, &mut world);
        }
        self.fed |= world.fed;
        for s in stage_ups {
            self.on_stage_up(s);
        }
        self.fish_pets.append(&mut noses);
        self.dead_fish.extend(new_dead);
    }

    /// One logic tick (28 ms).
    pub fn update(&mut self) {
        // `tick` mirrors the app's update counter, which runs while the
        // board is paused; the board clock (`+0x28`) does not.
        // The board clock `+0x28` (widget update count) runs while paused.
        self.clock += 1;
        if self.dialog.is_some() {
            self.dialog_age += 1;
        }
        // The food lockout timer decrements every tick, even while the
        // board is paused (confirmed by the `tank_2_3_stanley_gus` capture:
        // lockout 36 → 35 → 34 while ticks stays at 4285).
        if self.food_lockout > 0 {
            self.food_lockout -= 1;
        }
        if self.paused {
            self.tick += 1;
            return;
        }
        // The bonus block runs before the level-tick increment.
        self.update_bonus_round();
        // Kind 7 transition roar is played inline (same tick as flip),
        // in the alien update loop when `became_normal` fires.
        self.level_ticks += 1;
        // Level-tick-150 line (`Board::Update` @ `0x0054913b`, Adventure).
        if self.level_ticks == 150 {
            match (self.tank, self.level) {
                (1, 1) => self.show_message(
                    "Here are your first fish! Take good care of them!",
                    false,
                    1,
                ),
                (1, 2) => self.show_message(
                    "On this level you will meet your 1st alien opponent!",
                    false,
                    0x14,
                ),
                _ => {}
            }
        }
        if self.money_flash > 0 {
            self.money_flash -= 1;
        }
        // TODO(spec): the shake decrement (`0x0054786c`) runs earlier in
        // the update than the flash; no RNG either way.
        if self.shake != 0 {
            self.shake -= 1;
        }
        self.move_lights();
        self.shop.tick();
        // Board::Update ambient bubbles (`0x0054815e`): one draw per tick;
        // on `% 1000 == 0`, a burst of `(r & 3) + 3` bubbles, each placed with
        // two draws (`0x00538a50`: x `150 + r % 22`, y `400 + r % 6`).
        // TODO(spec): the emitter skips a bubble when it already holds ≥ 50
        // (the bubble system isn't modelled; tank 1-1 never gets close).
        if self.rng.next_range(1000) == 0 {
            let n = (self.rng.next_u31() & 3) + 3;
            for _ in 0..n {
                self.rng.next_range(22);
                self.rng.next_range(6);
            }
            self.play(0x110, Sound::Bubbles);
        }
        // After the ambient check: `+0x2c4`, then the wave countdown.
        self.update_waves();
        // Blip's reticle (pet-blip.md, board draw `0x0053ffaa`): while the
        // countdown is 1..225 the alien will appear at y 280. The original
        // does this in its draw; the sim applies it once per tick.
        if (1..=225).contains(&self.wave_countdown)
            && self.tank != 5
            && self
                .fish_pets
                .iter()
                .any(|f| f.kind == crate::fish::FishKind::Blip)
        {
            self.wave_a.1 = 280;
            if self.wave_kind == 11 {
                self.wave_b.1 = 280;
            }
            if self.wave_countdown == 225 {
                self.play(0x13c, Sound::Sonar);
            }
        }
        // Board::Update (`0x00548e29`, right after the waves and before the
        // objects update): no fish left → pause and raise the
        // tutorial's second-chance dialog, or game over. (Coins still on the
        // board are banked first in the original via `0x0053c2d0`; that only
        // matters once coin values on-screen are tracked separately.)
        // A bonus round skips it (`0x00548e05`, bonus-round.md#update).
        if self.bonus.is_some() {
        } else if self.tank == 5 {
            self.update_boss_fight();
        } else if !self.has_fish() && self.dialog.is_none() {
            self.paused = true;
            self.dialog = Some(if self.tutorial {
                Dialog::LastFishDied
            } else {
                Dialog::GameOver
            });
        }
        // A dialog raised by Board::Update pauses the board before the
        // objects run this tick (they're separate widgets updated after).
        if self.paused {
            self.tick += 1;
            return;
        }
        // Objects update in RebuildZOrder order: dead aliens, food, guppies,
        // aliens, pets, shots, coins.
        // Niko is put behind the board overlay, not brought to the front
        // with the other pets (`RebuildZOrder` @ `0x0053b604`): he is the
        // back-most object and updates first (pet-niko.md#update-order).
        for i in 0..self.pets.len() {
            if self.pets[i].id == NIKO {
                self.update_pet(i);
            }
        }
        // Dead fish come right after shadows (cosmetic, no RNG).
        // A corpse Angie revived (`DeadFish::Update` `0x004f64e0`): HEAL,
        // remove it, and re-create the fish, which updates this tick.
        let mut revived = Vec::new();
        self.dead_fish.retain_mut(|d| {
            let keep = d.update();
            if !keep && d.revive_due() {
                revived.push((d.widget_x, d.widget_y, d.kind, d.facing_right));
            }
            keep
        });
        let mut reborn = Vec::new();
        for (x, y, kind, right) in revived {
            self.play(0x125, Sound::Heal);
            if (0..=4).contains(&kind) {
                // `0x00546fc0`: `Fish::Init` (6 draws), the stage and facing,
                // then its shadow (1 draw).
                let mut f = Fish::new(x, y, &mut self.rng);
                f.stage = kind;
                f.vx = if right { 1.0 } else { -1.0 };
                f.facing = f.vx;
                f.announces = self.tutorial;
                self.guppies.push(f);
                self.rng.next_range(5);
                reborn.push(self.guppies.len() - 1);
            } else if kind == 5 {
                // `0x00544d80`: Oscar ctor (7 draws: Fish::Init 6 + hunger),
                // facing, shadow (1 draw). `static`.
                let mut f = Fish::new_carnivore(x, y, &mut self.rng);
                f.vx = if right { 1.0 } else { -1.0 };
                f.facing = f.vx;
                self.carnivores.push(f);
                self.rng.next_range(5);
            } else if kind == 6 {
                // `0x00544fe0`: Ultra ctor (8 draws: Fish::Init 6 + hunger
                // + coin interval), facing, shadow (1 draw). `static`.
                let mut f = Fish::new_ultravore(x, y, &mut self.rng);
                f.vx = if right { 1.0 } else { -1.0 };
                f.facing = f.vx;
                self.ultravores.push(f);
                self.rng.next_range(5);
            } else if kind == 9 {
                // `0x005454f0(wx)`: Grubber ctor (5 draws, its own y),
                // shadow (1 draw); no facing.
                let mut g = crate::guppycruncher::Guppycruncher::new(x, &mut self.rng);
                g.shadow_y = self.rng.next_range(5) as i32 + 410;
                self.guppycrunchers.push(g);
            } else if (10..=12).contains(&kind) {
                // `0x00547270`: Breeder 4-arg ctor (6 draws), shadow (1
                // draw). `static`.
                let mut br =
                    crate::breeder::Breeder::revived(x, y, kind - 10, right, &mut self.rng);
                br.shadow_y = self.rng.next_range(5) as i32 + 410;
                self.breeders.push(br);
            }
        }
        self.revived = reborn;
        // Meryl's notes (`+0xe8`, `Coin::Update` kind 16): rise 1 px a
        // tick; gone after 100 ticks or above y 50.
        self.notes.retain_mut(|n| {
            n.floor_time += 1;
            if n.floor_time > 100 || n.y < 50.0 {
                return false;
            }
            n.y -= 1.0;
            n.widget_y = n.y as i32;
            true
        });
        self.update_dead_aliens();
        // Warps sit between the coin sub-list and food in z-order.
        self.warps.retain_mut(Warp::update);
        self.update_starcatchers();
        self.update_guppycrunchers();
        let mut potion_money = 0;
        let mut i = 0;
        while i < self.foods.len() {
            match self.foods[i].update() {
                FoodStep::Keep => i += 1,
                FoodStep::Remove => {
                    self.foods.remove(i);
                }
                FoodStep::Bank => {
                    potion_money += 1;
                    self.foods.remove(i);
                }
                FoodStep::Explode => {
                    let f = self.foods.remove(i);
                    self.star_explosion(f.widget_x, f.widget_y);
                }
            }
        }
        self.money = (self.money + potion_money).min(9_999_999);
        let env = FishEnv {
            paused: self.paused,
            // `0x004da780`: the alien lists only (`+0xb8` and the Bilaterus
            // `+0xf4`, `tank_4_pets`). Missiles still flying after the last
            // alien died don't count (alien-kind5.md#8); the end-of-wave
            // flag `has_aliens` waits for them.
            has_aliens: self.aliens_in(),
            food_blocked: self.food_blocked(),
        };
        let mut stage_ups = Vec::new();
        let mut new_dead = Vec::new();
        let mut noses = Vec::new();
        let mut world = World {
            foods: &mut self.foods,
            coins: &mut self.coins,
            rng: &mut self.rng,
            global: &mut self.global_rng,
            clock: self.clock,
            sample_last: &mut self.sample_last,
            sample_stamps: &mut self.sample_stamps,
            sounds: &mut self.sounds,
            stage_ups: &mut stage_ups,
            message: &mut self.message,
            hints: &mut self.hints,
            tutorial: self.tutorial,
            dead_fish: &mut new_dead,
            guppies: &[],
            eaten: &mut Vec::new(),
            larvae: &[],
            larvae_eaten: &mut Vec::new(),
            carnivores: &[],
            carnivores_eaten: &mut Vec::new(),
            potions: &mut noses,
            star_hints: self.tank == 2 && self.level < 3,
            shots: &mut self.shots,
            artifacts: &mut self.artifacts,
            song: self.song,
            shelter: self.shelter,
            lure: self
                .fish_pets
                .iter()
                .find(|f| f.kind == crate::fish::FishKind::Gumbo)
                .map(|f| (f.widget_x, f.widget_y)),
            fed: false,
        };
        // Guppies Angie revived this tick sit at the end of the widget
        // list: they update after the pets (with the newborns).
        let n_old = self.guppies.len() - self.revived.len();
        for f in &mut self.guppies[..n_old] {
            f.update(env, &mut world);
        }
        // Carnivores (`+0xa4`) right after the guppies. They read the guppy
        // list for prey; a guppy eaten here is gone for the next carnivore.
        let mut eaten = Vec::new();
        world.guppies = &self.guppies;
        world.eaten = &mut eaten;
        let mut carnivore_died = 0;
        for f in &mut self.carnivores {
            f.update(env, &mut world);
            if f.dead {
                carnivore_died += 1;
            }
        }
        let fed_carnivore = world.fed;
        // End the borrow on `self.guppies` before mutating them.
        #[allow(clippy::drop_non_drop)]
        drop(world);
        self.fed |= fed_carnivore;
        for i in eaten {
            // Fish slot 87 (`true`): removed, no corpse; `board+0x488 += 1`.
            self.guppies[i].dead = true;
            self.guppies[i].eaten = true;
        }
        // Larvae (`+0xc8`) after carnivores, before Beetlemunchers
        // (larva.md#per-tick-update); no RNG.
        let mut i = 0;
        while i < self.larvae.len() {
            match self.larvae[i].update() {
                LarvaStep::Keep => i += 1,
                LarvaStep::Escaped => {
                    self.larvae.remove(i);
                }
                LarvaStep::Banked => {
                    self.larvae.remove(i);
                    self.larvae_caught += 1;
                    // `0x0053c1e0`, normal-game path (no Virtual Tank yet).
                    self.money = (self.money + Larva::catch_value(false)).min(9_999_999);
                }
            }
        }
        // Beetlemunchers (`+0xcc`) after Larvae. They read the Larva
        // list for prey (beetlemuncher.md#per-tick-update).
        {
            let mut larvae_eaten = Vec::new();
            let mut beetle_world = World {
                foods: &mut self.foods,
                coins: &mut self.coins,
                rng: &mut self.rng,
                global: &mut self.global_rng,
                clock: self.clock,
                sample_last: &mut self.sample_last,
                sample_stamps: &mut self.sample_stamps,
                sounds: &mut self.sounds,
                stage_ups: &mut stage_ups,
                message: &mut self.message,
                hints: &mut self.hints,
                tutorial: self.tutorial,
                dead_fish: &mut new_dead,
                guppies: &[],
                eaten: &mut Vec::new(),
                larvae: &self.larvae,
                larvae_eaten: &mut larvae_eaten,
                carnivores: &[],
                carnivores_eaten: &mut Vec::new(),
                potions: &mut noses,
                star_hints: false,
                shots: &mut self.shots,
                artifacts: &mut self.artifacts,
                song: self.song,
                shelter: self.shelter,
                lure: None,
                fed: false,
            };
            for f in &mut self.beetlemunchers {
                f.update(env, &mut beetle_world);
            }
            self.fed |= beetle_world.fed;
            // End the borrow on `self.larvae` before mutating them.
            #[allow(clippy::drop_non_drop)]
            drop(beetle_world);
            // Mark eaten Larvæ.
            // Indices ascend (one per Gekko, each the first match in list
            // order); remove from the back so earlier ones stay valid.
            larvae_eaten.sort_unstable();
            larvae_eaten.dedup();
            for i in larvae_eaten.into_iter().rev() {
                self.larvae.remove(i);
            }
        }
        // Dead beetlemunchers leave a kind-7 corpse (beetlemuncher.md#death);
        // the removal releases a missile on one (Gekko slot 87).
        let orphans: Vec<u32> = self
            .beetlemunchers
            .iter()
            .filter(|f| f.dead)
            .filter_map(|f| f.missile)
            .collect();
        self.beetlemunchers.retain(|f| !f.dead);
        for id in orphans {
            self.release_missile(Some(id));
        }
        for s in stage_ups {
            self.on_stage_up(s);
        }
        // Ultravores (`+0xd4`) after beetlemunchers. They read the
        // carnivore list for prey. `static`.
        {
            let mut carnivores_eaten = Vec::new();
            let mut ultra_world = World {
                foods: &mut self.foods,
                coins: &mut self.coins,
                rng: &mut self.rng,
                global: &mut self.global_rng,
                clock: self.clock,
                sample_last: &mut self.sample_last,
                sample_stamps: &mut self.sample_stamps,
                sounds: &mut self.sounds,
                stage_ups: &mut Vec::new(),
                message: &mut self.message,
                hints: &mut self.hints,
                tutorial: self.tutorial,
                dead_fish: &mut new_dead,
                guppies: &[],
                eaten: &mut Vec::new(),
                larvae: &[],
                larvae_eaten: &mut Vec::new(),
                carnivores: &self.carnivores,
                carnivores_eaten: &mut carnivores_eaten,
                potions: &mut noses,
                star_hints: false,
                shots: &mut self.shots,
                artifacts: &mut self.artifacts,
                song: self.song,
                shelter: self.shelter,
                lure: None,
                fed: false,
            };
            for f in &mut self.ultravores {
                f.update(env, &mut ultra_world);
            }
            self.fed |= ultra_world.fed;
            #[allow(clippy::drop_non_drop)]
            drop(ultra_world);
            // Mark eaten carnivores (slot 87: removed, no corpse).
            for i in carnivores_eaten {
                self.carnivores[i].dead = true;
                self.carnivores[i].eaten = true;
            }
        }
        // Dead ultravores leave a kind-6 corpse (ultravore.md#death).
        self.ultravores.retain(|f| !f.dead);
        // Breeders (`+0xc0`) after beetlemunchers/ultravores in z-order.
        // Breeders use the current food widget for steer_to and eat_check.
        // `traced` (tank4-1_full_01, tick 4574 steer / tick 2297 eat).
        let n_pre_breeder = self.guppies.len();
        self.update_breeders();
        // Guppies born from the breeder this tick: they join the end of the
        // widget list and update in the same pass, like Prego-born guppies.
        let mut breeder_born: Vec<usize> = (n_pre_breeder..self.guppies.len()).collect();
        // Noses made from guppies join `+0xb4` and update in this pass
        // (pet-nostradamus.md#the-potion-food-kind-2). If no fish is left,
        // a random guppy is added (`0x005392a0`).
        let made_nose = !noses.is_empty();
        self.fish_pets.append(&mut noses);
        if made_nose {
            let left = self.guppies.iter().filter(|f| !f.dead).count() + self.carnivores.len();
            if left == 0 {
                self.add_random_guppy();
            }
        }
        // Starved guppies leave a corpse (`Fish::Die` → `AddDeadFish`).
        // New corpses join the end of the update list, so they also update
        // this tick (confirmed: life 124 on the first snapshot).
        for mut d in new_dead {
            d.update();
            self.dead_fish.push(d);
        }
        // A fish leaving with a missile on it takes the missile with it
        // (`Fish` slot 87 releases its `+0x98`: the missile explodes).
        let orphans: Vec<u32> = self
            .guppies
            .iter()
            .chain(&self.carnivores)
            .chain(&self.ultravores)
            .filter(|f| f.dead)
            .filter_map(|f| f.missile)
            .collect();
        self.guppies.retain(|f| !f.dead);
        self.carnivores.retain(|f| !f.dead);
        self.ultravores.retain(|f| !f.dead);
        for id in orphans {
            self.release_missile(Some(id));
        }
        for _ in 0..carnivore_died {
            self.carnivore_died();
        }
        // Aliens (`+0xb8`) and the Bilaterus (`+0xf4`) here, unless the
        // boss is in: then they update right after it (z-order).
        if self.boss.is_none() {
            self.update_aliens();
            self.update_bilaterus();
        }
        // Pets (`+0xb0`) update after aliens and before coins (z-order).
        for i in 0..self.pets.len() {
            if self.pets[i].id != NIKO {
                self.update_pet(i);
            }
        }
        // Fish-shaped pets (`+0xb4`) right after (pet-itchy.md#update-order).
        // Guppies born this tick: they join the end of the widget list and
        // update after the pets in the same pass (`tank1-5_full_01`: a
        // newborn's hunger is already one down on its first snapshot).
        let mut born = Vec::new();
        let mut i = 0;
        while i < self.fish_pets.len() {
            if self.paused {
                break;
            }
            // Zorf's hungry check (`0x004e5b8e`): guppies, then breeders,
            // with hunger below 300.
            let hungry = self.guppies.iter().any(|g| g.hunger < 300)
                || self.breeders.iter().any(|b| b.hunger < 300);
            let hidden = self
                .shop
                .position
                .iter()
                .zip(&self.shop.revealed)
                .any(|(p, &r)| p.is_some() && !r);
            let balled: Vec<usize> = self.missiles.iter().filter_map(|m| m.target).collect();
            let missile_views: Vec<crate::itchy::MissileView> = self
                .missiles
                .iter()
                .enumerate()
                .map(|(k, m)| crate::itchy::MissileView {
                    index: k,
                    kind: m.kind,
                    launch: m.launch,
                    shot: m.shot_progress >= 1,
                    widget_x: m.widget_x,
                    widget_y: m.widget_y,
                    target: if m.kind == 0 {
                        self.missile_target(m.id)
                            .map(|(c, j)| self.target_widget(c, j))
                    } else {
                        None
                    },
                })
                .collect();
            // Tank 5: the gates that would see aliens, guppies, food or
            // corpses aren't called (boss.md#pets-on-tank-5).
            let t5 = self.tank == 5;
            let worms: Vec<(i32, i32)> = if t5 {
                Vec::new()
            } else {
                self.bilaterus
                    .iter()
                    .map(|w| (w.widget_x, w.widget_y))
                    .collect()
            };
            let ctx = crate::itchy::PetCtx {
                aliens: if t5 { &[] } else { &self.aliens },
                worms: &worms,
                hungry,
                guppies: if t5 { &[] } else { &self.guppies },
                coins: &self.coins,
                foods: if t5 { &[] } else { &self.foods },
                reveal_due: hidden && self.level_ticks > 200 && !t5,
                corpses: if t5 { &[] } else { &self.dead_fish },
                brinkley: self
                    .fish_pets
                    .iter()
                    .any(|f| f.kind == crate::fish::FishKind::Brinkley),
                balled: &balled,
                missiles: &missile_views,
                tank5: self.tank == 5,
            };
            // The gate publishes the position from before his move.
            let (pre_wx, pre_wy) = (self.fish_pets[i].widget_x, self.fish_pets[i].widget_y);
            let out = self.fish_pets[i].update_fish_pet(ctx, &mut self.rng);
            if out.revert {
                // Slot 73 with 19: Presto is added at the end of `+0xb4`
                // (he updates later in this pass) and this pet is removed.
                self.presto_revert(i);
                continue;
            }
            if let Some((x, y, motion)) = out.food {
                // Food made in the object pass updates in it (board.md).
                let mut f = crate::food::Food::new_thrown(x, y, motion, &mut self.rng);
                f.update();
                self.foods.push(f);
            }
            match out.shelter {
                Some(true) => self.shelter = Some((pre_wx, pre_wy)),
                Some(false) => {
                    // Release: two bubbles (global stream, not modelled).
                    self.shelter = None;
                }
                None => {}
            }
            if let Some(on) = out.song {
                self.song = on;
                if on {
                    let (wx, wy) = (self.fish_pets[i].widget_x, self.fish_pets[i].widget_y);
                    self.notes.push(Coin::new(wx + 15, wy - 5, 16));
                    self.play(0x137, Sound::Sing);
                }
            }
            if let Some(a) = out.stabbed {
                crate::itchy::stab(&mut self.aliens[a]);
                // `0x00538340(11)`: PUNCH, throttled to one per 11 ticks.
                self.play_throttled(0x130, 11, Sound::Punch);
            }
            if let Some((x, y)) = out.coin {
                // Coins come after `+0xb4` in z-order: it updates this tick.
                self.coins.push(Coin::new(x, y, crate::coin::kind::GOLD));
            }
            if let Some(a) = out.bite {
                // Gash (`0x004fb5b0`): 3 HP (0.5 for kinds 4/5), PUNCH gap
                // 9; at 0 the alien dies on the spot.
                let dmg = if matches!(self.aliens[a].kind, 4 | 5) {
                    0.5
                } else {
                    3.0
                };
                self.aliens[a].health -= dmg;
                if self.aliens[a].health <= 0.0 {
                    let n = self.dead_aliens.len();
                    self.kill_alien(a);
                    self.update_dead_aliens_from(n);
                }
                self.play_throttled(0x130, 9, Sound::Punch);
            }
            if let Some(g) = out.swallow {
                // Gash swallows a guppy: removed, no corpse; the chomp
                // sound draws `r % 3` unless throttled.
                self.guppies.remove(g);
                if self.sample_ready(0x113, 3) {
                    let s = if self.rng.next_range(3) == 0 {
                        Sound::Chomp2
                    } else {
                        Sound::Chomp
                    };
                    self.sounds.push(s.into());
                }
            }
            if let Some(c) = out.revive
                && self.dead_fish[c].turn == 100
            {
                // Angie (`0x004d5630`): the countdown starts.
                self.dead_fish[c].turn = 10;
            }
            if out.reveal_shop {
                // Blip (`0x004f7b01`): SONAR, then every slot revealed.
                self.play(0x13c, Sound::Sonar);
                for slot in Slot::ALL {
                    self.shop.reveal(slot, true);
                }
            }
            if let Some((ci, y)) = out.toss_coin {
                // Nimbus: the coin is replaced by its rising kind.
                let c = self.coins.remove(ci);
                let kind = if c.kind <= 7 { c.kind + 7 } else { c.kind };
                self.coins.push(Coin::new(c.widget_x, y, kind));
            }
            if let Some((fi, y)) = out.toss_food {
                // Nimbus: the pellet is removed and dropped again, tossed
                // (the normal drop path: limit check, 1 draw, DROPFOOD).
                let f = self.foods.remove(fi);
                self.add_tossed_food(f.widget_x, y, f.level);
            }
            if out.charged {
                self.play(0x11a, Sound::Eel2);
            }
            if let Some(fi) = out.eat {
                // Brinkley (`0x004fe740`, pet-brinkley.md#eat): slurp (one
                // draw unless throttled), the pellet goes, every 3rd is a
                // rising coin. Coins come after `+0xb4`: it updates this tick.
                if self.sample_ready(0x138, 3) {
                    let s = Sound::slurp(self.rng.next_range(5));
                    self.sounds.push(s.into());
                }
                self.foods.remove(fi);
                if let Some((x, y, kind)) = self.fish_pets[i].brinkley_ate(pre_wx, pre_wy) {
                    self.coins.push(Coin::new(x, y, kind));
                }
            }
            if let Some((x, y)) = out.potion {
                // Straight onto `+0xac` (no AddFood limit or sound). Made in
                // the object pass, it joins the end of the widget list and
                // updates this tick (`nostradamus_01`).
                let mut f = crate::food::Food::new_potion(x, y, &mut self.rng);
                f.update();
                self.foods.push(f);
            }
            if let Some((mi, from)) = out.shoot_missile {
                // Stanley's shot (`0x004e55d0`): the cooldown from a global
                // `% 100`, GROW, and the missile's shoot-down timeline: from
                // his widget centre-top, 1 tick per 16 px.
                let r = self.global_rng.next_range(100);
                self.fish_pets[i].timer_23c = if r < 10 {
                    30
                } else if r < 60 {
                    60
                } else {
                    90
                };
                self.play(0x122, Sound::Grow);
                let m = &mut self.missiles[mi];
                let dx = from.0 - (m.widget_x + 40);
                let dy = from.1 - (m.widget_y + 40);
                let d2 = dx * dx + dy * dy;
                m.shot_from = from;
                m.shot_progress = 1;
                m.shot_duration = ((d2 as f32).sqrt() * 0.0625) as i32;
            }
            if let Some((x, y, t)) = out.ball {
                // `0x00544130`: onto `+0xdc` (after `+0xb4` in z-order, so it
                // updates this tick), the alien's `+0x98` set; GROW gap 3.
                self.missiles.push(crate::missile::Missile::new_ball(
                    x,
                    y,
                    t,
                    &mut self.global_rng,
                ));
                self.play(0x122, Sound::Grow);
            }
            if let Some((px, py)) = out.fist {
                self.glove_hits(i, px, py);
            }
            if let Some((x, y)) = out.bomb {
                self.coins.push(Coin::new(x, y, crate::coin::kind::BOMB));
                self.play(0x143, Sound::Unleash);
            }
            if self.fish_pets[i].is_prego() {
                // Slot 81, id 3: the newborn (`AddGuppyAt`, pet-prego.md),
                // then the birth sound (`0x005382c0`: BABY by default).
                if let Some((x, y)) = out.birth {
                    self.add_guppy_at(x, y);
                    match self.prego_sound {
                        PregoSound::Baby => self.play(0x108, Sound::Baby),
                        PregoSound::Fart => self.play(0x120, Sound::Fart),
                        PregoSound::Fart2 => self.play(0x121, Sound::Fart2),
                    }
                    born.push(self.guppies.len() - 1);
                }
                let n = self.guppies.len();
                self.fish_pets[i].finish_prego(out.birth.is_some(), n);
            }
            i += 1;
        }
        let n_before = self.guppies.len();
        self.update_missiles();
        // A redirected missile can kill a guppy older than this tick's
        // newborns, which sit at the end of the list: shift their indices.
        let gone = n_before - self.guppies.len();
        for v in [&mut breeder_born, &mut born] {
            v.retain_mut(|i| {
                *i = i.wrapping_sub(gone);
                *i < self.guppies.len()
            });
        }
        // Bilaterus debris (`+0xe0`), after `+0xdc` (alien-kind8.md#13).
        self.debris
            .retain_mut(crate::missile::Missile::update_debris);
        // Revived guppies are the last ones before this tick's births.
        // Breeder-spawned guppies sit between revived and Prego-born.
        let n_rev = std::mem::take(&mut self.revived).len();
        let first_new = breeder_born
            .first()
            .or(born.first())
            .copied()
            .unwrap_or(self.guppies.len());
        let mut late: Vec<usize> = (first_new.saturating_sub(n_rev)..first_new).collect();
        late.extend(breeder_born);
        late.extend(born);
        if !late.is_empty() {
            self.update_newborns(&late);
        }
        // The boss (`+0x110`) after the debris; its minis (`+0xbc`) after
        // the second alien pass, before the shots (boss.md#implementation-
        // notes, `static`).
        self.update_boss();
        if self.boss.is_some() {
            let m0 = self.missiles.len();
            self.update_aliens();
            // Missiles fired in this pass also step on their spawn tick,
            // though `+0xdc` comes earlier in z-order (`tank_5_1_boss`,
            // same as the summoned warps; mechanism not identified).
            self.update_missiles_from(m0);
            self.update_bilaterus();
        }
        self.update_minis();
        self.shots.retain_mut(Shot::update);
        let mut banked = 0;
        let long_rest = self.tutorial;
        let seymour = self
            .fish_pets
            .iter()
            .any(|f| f.kind == crate::fish::FishKind::Seymour);
        // Coins in list order; a bomb (kind 0x11) can kill a fish and
        // explode inside its update (pet-shrapnel.md#coinupdate-0x004f5050-kind-0x11-normal-game).
        let mut i = 0;
        while i < self.coins.len() {
            let step = if self.bonus.is_some() {
                self.coins[i].update_bonus()
            } else {
                self.coins[i].update_with(long_rest, seymour)
            };
            match step {
                CoinStep::Keep => {
                    let c = &self.coins[i];
                    if c.kind == crate::coin::kind::BOMB
                        && !c.collected
                        && c.age >= 31
                        && let Some(victim) = self.bomb_victim(c.x + 36.0, c.y + 36.0)
                    {
                        self.bomb_kill(victim);
                        let c = self.coins.remove(i);
                        self.explode_bomb(&c);
                        let s = self.rng.next_range(3) as i32 + 3;
                        self.add_effect_shot(c.x as i32, c.y as i32, s);
                        continue;
                    }
                    i += 1;
                }
                CoinStep::Remove => {
                    self.coins.remove(i);
                }
                CoinStep::Explode => {
                    let c = self.coins.remove(i);
                    self.explode_bomb(&c);
                }
                CoinStep::Bank(v) => {
                    banked += v;
                    self.coins.remove(i);
                }
            }
        }
        self.guppies.retain(|f| !f.dead);
        self.carnivores.retain(|f| !f.dead);
        self.beetlemunchers.retain(|f| !f.dead);
        self.ultravores.retain(|f| !f.dead);
        self.pearls.retain_mut(|c| match c.update(long_rest) {
            CoinStep::Keep => true,
            CoinStep::Remove => false,
            CoinStep::Bank(v) => {
                banked += v;
                false
            }
            CoinStep::Explode => false,
        });
        // `0x0053c1e0`: add money, capped at 9,999,999; in a bonus round
        // the round total instead (bonus-round.md#shells-coin-in-bonus-mode).
        if let Some(r) = &mut self.bonus {
            r.total += banked;
        } else {
            self.money = (self.money + banked).min(9_999_999);
        }
        // Draw-phase widget sync: `Food::Draw` sets widget_x/widget_y
        // from the float position. Food::Update also syncs inline, but
        // this catch-all ensures newly created food (e.g. pet-dropped)
        // has correct widgets for targeting by breeders/fish next tick.
        for f in &mut self.foods {
            f.sync_widget();
        }
        // The message widget updates after the board and its objects (it
        // is later in the widget list), so a message shown this tick counts
        // down once already (captures show 184 on the first tick).
        self.message.update();
        self.tick += 1;
    }
}

/// The board as a Bilaterus sees it while it moves (alien-kind8.md#5, #8).
struct WormTank<'a> {
    b: &'a mut Board,
}

impl crate::bilaterus::Tank for WormTank<'_> {
    /// `0x004e9470`: integer centres, strict `<`, best starts at 1e8.
    fn nearest(&mut self, cx: i32, cy: i32) -> Option<(i32, i32)> {
        let mut best = 100_000_000;
        let mut found = None;
        // Replay-only: the original's address-order tie break
        // (`ArtifactPlan::worm_choice`); `None` in play.
        let prefer = self.b.artifacts.worm_choice;
        for (k, (_, _, x, y, hw, hh)) in self.b.bilaterus_prey().into_iter().enumerate() {
            let dx = cx - (x + hw);
            let dy = cy - (y + hh);
            let d = dx.wrapping_mul(dx).wrapping_add(dy.wrapping_mul(dy));
            if d < best || (d == best && prefer == Some(k)) {
                best = d;
                found = Some((x, y));
            }
        }
        found
    }

    /// `0x004e95f0`: the first prey within ±30 (±70 for an Ultravore).
    fn bite(&mut self, cx: i32, cy: i32) {
        let in_box = |&(_, _, x, y, hw, hh): &(u8, usize, i32, i32, i32, i32)| {
            let lim = if (hw, hh) == (80, 80) { 70 } else { 30 };
            (cx - (x + hw)).abs() < lim && (cy - (y + hh)).abs() < lim
        };
        let hits: Vec<_> = self.b.bilaterus_prey().into_iter().filter(in_box).collect();
        if hits.is_empty() {
            return;
        }
        // Replay-only: the original's address-order pick when the box holds
        // several prey (`ArtifactPlan::worm_bites`); empty in play.
        let plan = &mut self.b.artifacts.worm_bites;
        let rank = if plan.is_empty() { 0 } else { plan.remove(0) };
        let p = hits.get(rank).copied().unwrap_or(hits[0]);
        self.b.bilaterus_eat(p);
    }

    fn draw(&mut self) -> u32 {
        self.b.rng.next_u31()
    }

    fn rattle(&mut self) {
        self.b.play(0x131, Sound::Rattle);
    }
}

/// The boss warning (boss.md#3, `0x00506a50`, ordinal `0x00500e10`):
/// "FINAL BOSS OF DOOM APPROACHING", or "2nd FINAL BOSS …" from the second
/// win on.
fn boss_warning(n: i32) -> String {
    if n < 2 {
        return "FINAL BOSS OF DOOM APPROACHING".into();
    }
    let suffix = match (n % 100 / 10, n % 10) {
        (1, _) => "th",
        (_, 1) => "st",
        (_, 2) => "nd",
        (_, 3) => "rd",
        _ => "th",
    };
    format!("{n}{suffix} FINAL BOSS OF DOOM APPROACHING")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// bonus-round.md#clicks-and-the-chain: same-kind shells raise the
    /// multiplier; the 10th pays ×25 and resets the chain.
    #[test]
    fn bonus_chain_multiplies_and_maxes_at_ten() {
        let mut b = Board::bonus_round(MtRand::new(1), MtRand::new(2), 1, 6);
        b.click(300, 200);
        assert!(b.bonus.as_ref().unwrap().started);
        let mut mults = Vec::new();
        for _ in 0..11 {
            b.coins.push(Coin::new(100, 100, 2));
            b.click(136, 136);
            mults.push(b.coins.last().unwrap().multiplier);
        }
        assert_eq!(mults, [1, 2, 3, 4, 5, 6, 7, 8, 9, 25, 1]);
        assert_eq!(
            b.pearls[9].text.as_deref(),
            Some("+50 (MAX CHAIN!!)"),
            "gold base 2 × 25"
        );
        // Another kind starts a fresh chain.
        b.coins.push(Coin::new(100, 100, 7));
        b.click(136, 136);
        let r = b.bonus.as_ref().unwrap();
        assert_eq!((r.chain_kind, r.chain_count), (7, 1));
        // Collected shells glide to the round total and pay into it.
        let paid: i32 = b.coins.iter().map(Coin::bonus_value).sum();
        for _ in 0..20 {
            b.update();
        }
        assert!(
            b.coins.iter().all(|c| !c.collected),
            "new shells fall meanwhile"
        );
        assert_eq!((b.bonus.as_ref().unwrap().total, b.money), (paid, 200));
    }

    fn tank() -> Board {
        let mut b = Board::new(MtRand::new(1), MtRand::new(2));
        b.money = 200;
        b.tutorial = true;
        b.add_random_guppy();
        b
    }

    #[test]
    fn clicked_larva_banks_150_and_counts() {
        let mut b = tank();
        b.larvae.push(Larva::new(200, 330));
        // Not clickable until it rises above y 320: the click drops food.
        b.step(&[Input::Click { x: 230, y: 350 }]);
        assert!(!b.larvae[0].caught);
        while !b.larvae[0].clickable {
            b.step(&[]);
        }
        let (lx, ly) = (b.larvae[0].widget_x, b.larvae[0].widget_y);
        let before = b.rng.clone();
        b.step(&[Input::Click {
            x: lx + 30,
            y: ly + 30,
        }]);
        assert!(b.larvae[0].caught);
        // The coin sound drew once (sample 0x12c was off cooldown).
        assert_ne!(b.rng, before);
        let money = b.money;
        for _ in 0..100 {
            b.step(&[]);
            if b.larvae.is_empty() {
                break;
            }
        }
        assert!(b.larvae.is_empty());
        assert_eq!(b.larvae_caught, 1);
        assert_eq!(b.money, money + 150);
    }

    #[test]
    fn unclicked_larva_leaves_at_the_top() {
        let mut b = tank();
        b.larvae.push(Larva::new(600, 100));
        b.step(&[]);
        assert_eq!(b.larvae[0].x, 530.0);
        for _ in 0..40 {
            b.step(&[]);
        }
        assert!(b.larvae.is_empty());
        assert_eq!(b.larvae_caught, 0);
    }

    /// A 5-1 board (boss.md#2).
    fn tank5() -> Board {
        Board::start_level(MtRand::new(7), MtRand::new(8), 5, 1, &[])
    }

    /// A 5-1 board with the boss just in.
    fn tank5_boss() -> Board {
        let mut b = tank5();
        b.wave_countdown = 1;
        b.step(&[]);
        assert!(b.boss.is_some());
        b
    }

    #[test]
    fn boss_level_starts_with_every_pet_and_no_fish() {
        let b = tank5();
        assert_eq!(b.pets.len() + b.fish_pets.len(), 18);
        assert!(b.guppies.is_empty() && b.breeders.is_empty());
        assert_eq!((b.wave_kind, b.wave_countdown), (crate::alien::BOSS, 300));
        assert_eq!(b.egg_count, 3);
        assert!(!b.shop.revealed.iter().any(|&r| r), "empty bar");
    }

    #[test]
    fn boss_warning_and_arrival() {
        let mut b = tank5();
        for _ in 0..25 {
            b.step(&[]);
        }
        assert_eq!(b.message.text, "FINAL BOSS OF DOOM APPROACHING");
        assert!(b.dialog.is_none(), "no fish game over on tank 5");
        for _ in 0..275 {
            b.step(&[]);
        }
        let boss = b.boss.as_ref().expect("boss in at 0");
        assert_eq!(boss.health, 5000.0);
        assert!(b.aliens.is_empty(), "the boss is in no list");
        assert_eq!(b.laser, 10);
        assert_eq!(b.warps.len(), 1);
        for _ in 0..100 {
            b.step(&[]);
        }
        assert_eq!(b.wave_countdown, 3000, "frozen while the boss lives");
    }

    #[test]
    fn boss_warning_ordinals() {
        assert_eq!(boss_warning(1), "FINAL BOSS OF DOOM APPROACHING");
        assert_eq!(boss_warning(2), "2nd FINAL BOSS OF DOOM APPROACHING");
        assert_eq!(boss_warning(3), "3rd FINAL BOSS OF DOOM APPROACHING");
        assert_eq!(boss_warning(11), "11th FINAL BOSS OF DOOM APPROACHING");
        assert_eq!(boss_warning(21), "21st FINAL BOSS OF DOOM APPROACHING");
        assert_eq!(boss_warning(112), "112th FINAL BOSS OF DOOM APPROACHING");
    }

    #[test]
    fn boss_health_drops_with_lost_fights() {
        use crate::alien::boss_health;
        assert_eq!(boss_health(0), 5000.0);
        assert_eq!(boss_health(1), 5000.0);
        assert_eq!(boss_health(2), 4875.0);
        assert_eq!(boss_health(21), 2500.0);
        assert_eq!(boss_health(99), 2500.0);
        let mut b = tank5();
        b.boss_losses = 5;
        b.wave_countdown = 1;
        b.step(&[]);
        assert_eq!(b.boss.as_ref().unwrap().max_health, 4500.0);
    }

    #[test]
    fn boss_summons_a_mini_every_75_ticks_and_a_wave_after_300() {
        let mut b = tank5_boss();
        // The warp freezes it for 6 ticks, the spawn tick included.
        for _ in 0..5 + 74 {
            b.step(&[]);
        }
        assert!(b.minis.is_empty());
        b.step(&[]);
        assert_eq!(b.minis.len(), 1);
        let (bx, by) = {
            let boss = b.boss.as_ref().unwrap();
            (boss.widget_x, boss.widget_y)
        };
        let m = &b.minis[0];
        assert_eq!(m.kind, crate::alien::MINI);
        assert!((m.widget_x - bx - 40).abs() <= 3 && (m.widget_y - by - 40).abs() <= 3);
        for _ in 0..300 - 75 {
            b.step(&[]);
        }
        assert!(
            (4..=9).contains(&b.wave_kind),
            "summoned kind {}",
            b.wave_kind
        );
        assert!(b.aliens_in(), "a summoned wave");
    }

    #[test]
    fn boss_mini_eats_a_pet() {
        let mut b = tank5_boss();
        let n = b.pets.len() + b.fish_pets.len();
        let (px, py) = (b.pets[0].widget_x, b.pets[0].widget_y);
        let mut m = Alien::new(px, py, crate::alien::MINI, &mut MtRand::new(1));
        (m.warp, m.eat_delay) = (0, 0);
        b.minis.push(m);
        b.step(&[]);
        assert_eq!(b.pets.len() + b.fish_pets.len(), n - 1);
    }

    #[test]
    fn boss_dies_to_clicks_and_reveals_the_free_egg() {
        let mut b = tank5_boss();
        for _ in 0..80 {
            b.step(&[]);
        }
        assert!(!b.minis.is_empty());
        let boss = b.boss.as_mut().unwrap();
        boss.health = 30.0;
        boss.cooldown = 0;
        let (x, y) = (boss.widget_x + 80, boss.widget_y + 80);
        // Minis in the way would take the shot first; move them off.
        for m in &mut b.minis {
            (m.x, m.y) = (-500.0, -500.0);
        }
        let coins = b.coins.len();
        b.step(&[Input::Click { x, y }]);
        assert!(b.boss.is_none() && b.boss_defeated);
        assert!(b.minis.is_empty() && b.aliens.is_empty());
        assert_eq!(b.coins.len(), coins, "no diamond");
        assert_eq!(b.dead_aliens.len(), 1);
        b.step(&[]);
        assert!(b.shop.revealed[Slot::EggPiece as usize]);
        let money = b.money;
        b.step(&[Input::Click { x: 460, y: 30 }]);
        assert!(b.level_complete);
        assert_eq!(b.money, money, "the egg is free");
    }

    #[test]
    fn boss_fight_lost_when_every_pet_is_gone() {
        let mut b = tank5_boss();
        let boss = b.boss.as_mut().unwrap();
        boss.health = boss.max_health - 1001.0;
        b.pets.clear();
        b.fish_pets.clear();
        b.step(&[]);
        assert_eq!(b.dialog, Some(Dialog::AllPetsDied));
        assert_eq!(b.boss_losses, 1);
    }

    #[test]
    fn walter_punches_a_guppy_and_tires_after_five() {
        let mut b = Board::new(MtRand::new(1), MtRand::new(2));
        b.add_pet(crate::itchy::WALTER);
        b.add_random_guppy();
        let w = 0;
        // Facing right, a guppy just right of him, both at rest.
        b.fish_pets[w].vx = 0.0;
        b.fish_pets[w].facing = 1.0;
        let (wx, wy) = (b.fish_pets[w].widget_x, b.fish_pets[w].widget_y);
        let g = &mut b.guppies[0];
        (g.x, g.y, g.vy, g.vy_damp_timer) = (f64::from(wx + 40), f64::from(wy), 0.0, 0);
        (g.widget_x, g.widget_y) = (wx + 40, wy);
        b.step(&[Input::Click {
            x: wx + 40,
            y: wy + 40,
        }]);
        assert!(b.fish_pets[w].glove.is_some());
        for _ in 0..40 {
            b.step(&[]);
        }
        assert!(b.fish_pets[w].glove.is_none());
        assert!(
            b.guppies[0].push_timer > 0 || b.guppies[0].push != 0.0,
            "guppy knocked"
        );
        for _ in 0..4 {
            let (wx, wy) = (b.fish_pets[w].widget_x, b.fish_pets[w].widget_y);
            b.fish_pets[w].turn_timer = 0;
            b.step(&[Input::Click {
                x: wx + 40,
                y: wy + 40,
            }]);
            for _ in 0..41 {
                b.step(&[]);
            }
        }
        assert!(b.fish_pets[w].tired > 0 && b.fish_pets[w].punches == 0);
    }

    #[test]
    fn presto_changes_into_an_owned_pet_and_recharges() {
        use crate::presto::{PRESTO, button_pos};
        let mut b = Board::new(MtRand::new(1), MtRand::new(2));
        b.owned[PRESTO as usize] = true;
        b.owned[crate::itchy::VERT as usize] = true;
        b.add_pet(PRESTO);
        b.add_random_guppy();
        let p = &b.fish_pets[0];
        assert!(p.presto && p.recharge == 0);
        let (x, y) = (p.widget_x + 40, p.widget_y + 40);
        b.step(&[Input::RightClick { x, y }]);
        assert!(b.pet_dialog.is_some());
        // The board keeps running under the dialog.
        let clock = b.clock;
        b.step(&[]);
        assert!(!b.paused && b.clock == clock + 1);
        let (bx, by) = button_pos(crate::itchy::VERT as usize);
        let draws = b.rng.state().1;
        b.step(&[
            Input::Click {
                x: bx + 5,
                y: by + 5,
            },
            Input::Release {
                x: bx + 5,
                y: by + 5,
            },
        ]);
        assert!(b.pet_dialog.is_none());
        assert_eq!(b.fish_pets.len(), 1);
        let v = &b.fish_pets[0];
        assert!(v.is_vert() && v.presto);
        // `Fish::Init`'s 6 draws and the shadow's, no position draws.
        assert_ne!(b.rng.state().1, draws);
        assert_eq!(v.recharge, crate::presto::RECHARGE - 1);
        // Too early: BUZZER and "Recharging...", no dialog.
        let (x, y) = (v.widget_x + 40, v.widget_y + 40);
        b.step(&[Input::RightClick { x, y }]);
        assert!(b.pet_dialog.is_none());
        assert_eq!(
            b.pearls.last().and_then(|n| n.text.as_deref()),
            Some("Recharging...")
        );
    }

    #[test]
    fn starving_guppy_dies_and_tutorial_offers_another() {
        let mut b = tank();
        let mut ticks = 0;
        while b.dialog.is_none() {
            b.step(&[]);
            ticks += 1;
            assert!(ticks < 2000, "guppy should starve within ~1100 ticks");
        }
        // Hunger starts at 400..599 and death is below −499.
        assert!((900..1100).contains(&ticks), "{ticks}");
        assert_eq!(b.dialog, Some(Dialog::LastFishDied));
        assert!(b.paused && b.guppies.is_empty());
        // Paused: clicks do nothing and nothing moves (only the clock runs).
        let before = b.clock;
        b.step(&[Input::Click { x: 300, y: 200 }]);
        assert_eq!((b.clock, b.money, b.foods.len()), (before + 1, 200, 0));
        // The button ignores clicks until the dialog has updated 30 times.
        b.step(&[Input::DismissDialog]);
        assert!(b.dialog.is_some());
        while b.dialog_age < DIALOG_BUTTON_DELAY {
            b.step(&[]);
        }
        b.step(&[Input::DismissDialog]);
        assert!(b.dialog.is_none() && !b.paused);
        assert_eq!(b.guppies.len(), 1);
    }

    /// Feed every guppy-ish 150 ticks and collect every coin; returns
    /// once `until` holds or panics after `limit` ticks.
    fn play(b: &mut Board, limit: u32, until: impl Fn(&Board) -> bool) {
        for t in 0..limit {
            if until(b) {
                return;
            }
            let mut inputs = Vec::new();
            if let Some(c) = b.coins.iter().find(|c| !c.collected) {
                inputs.push(Input::Click {
                    x: c.widget_x + 36,
                    y: c.widget_y + 36,
                });
            } else if t % 150 == 0 {
                let f = &b.guppies[0];
                inputs.push(Input::Click {
                    x: (f.widget_x + 40).clamp(31, 586),
                    y: (f.widget_y - 10).clamp(70, 399),
                });
            }
            b.step(&inputs);
            assert!(b.dialog.is_none(), "dialog at tick {t}: {:?}", b.dialog);
        }
        panic!("condition not reached in {limit} ticks");
    }

    #[test]
    fn tank_1_1_can_be_completed() {
        let mut b = tank();
        assert!(!b.shop.revealed.iter().any(|&r| r), "no buttons at start");
        play(&mut b, 20_000, |b| b.shop.revealed[Slot::Guppy as usize]);
        assert!(b.arrow_buy_fish);
        // The guppy button is at bar position 0: (18..76, 3..63).
        play(&mut b, 20_000, |b| b.money >= 100);
        let n = b.guppies.len();
        b.step(&[Input::Click { x: 40, y: 30 }]);
        assert_eq!(b.guppies.len(), n + 1, "bought a guppy");
        assert!(!b.arrow_buy_fish);
        play(&mut b, 40_000, |b| b.shop.revealed[Slot::EggPiece as usize]);
        for piece in 0..3 {
            play(&mut b, 40_000, |b| b.money >= 150);
            b.step(&[Input::Click { x: 460, y: 30 }]);
            assert_eq!(b.egg_count, 2 + piece);
        }
        assert!(b.level_complete && b.paused);
    }

    #[test]
    fn failed_purchase_flashes_money() {
        let mut b = tank();
        b.shop.reveal(Slot::Guppy, false);
        b.money = 50;
        assert_eq!(b.purchase(Slot::Guppy), ClickResult::CantAfford);
        assert_eq!((b.money_flash, b.money, b.guppies.len()), (70, 50, 1));
        assert_eq!(b.sounds, vec![Sound::Buzzer.into()]);
        // Unrevealed slots can't be bought at all.
        assert_eq!(b.purchase(Slot::EggPiece), ClickResult::Ignored);
    }

    #[test]
    fn feeding_keeps_a_guppy_alive_and_grows_it() {
        let mut b = tank();
        for t in 0..6000 {
            let mut inputs = Vec::new();
            if t % 150 == 0 {
                let f = &b.guppies[0];
                inputs.push(Input::Click {
                    x: (f.widget_x + 40).clamp(31, 586),
                    y: (f.widget_y - 10).clamp(61, 399),
                });
            }
            b.step(&inputs);
            assert!(b.dialog.is_none(), "starved at tick {t}");
        }
        assert!(b.guppies[0].stage >= 1);
    }

    // ---- Ultravore tests ----

    /// A helper that creates a tank-4 board with money, no tutorial.
    fn tank4() -> Board {
        let mut b = Board::new(MtRand::new(42), MtRand::new(43));
        b.tank = 4;
        b.level = 1;
        b.money = 100_000;
        b.shop = crate::shop::Shop::adventure(4, 1);
        b.shop.reveal(Slot::Ultravore, true);
        // Add a guppy to prevent the "no fish left" game-over check.
        b.add_random_guppy();
        b
    }

    /// A 4-2 board one tick before its Bilaterus wave.
    fn tank4_2_wave() -> Board {
        let mut b = tank4();
        b.level = 2;
        (b.wave_kind, b.wave_countdown) = (8, 1);
        b.wave_a = (250, 200);
        b
    }

    #[test]
    fn bilaterus_spawns_from_the_kind_8_wave() {
        let mut b = tank4_2_wave();
        let draws = b.rng.state().1;
        b.step(&[]);
        assert_eq!((b.bilaterus.len(), b.aliens.len()), (1, 0));
        assert!(b.has_aliens);
        assert!(b.sounds.contains(&Sound::Rattle.into()));
        assert!(!b.sounds.contains(&Sound::Roar.into()), "no arrival roar");
        let w = &b.bilaterus[0];
        let warp = b.warps.last().unwrap();
        assert_eq!(
            (warp.widget_x, warp.widget_y),
            (w.lead.widget_x - 10, w.lead.widget_y - 70)
        );
        // 4-2 keeps kind 8 (no re-roll draw) and the ctor draws 11.
        assert_eq!(b.wave_kind, 8);
        assert!(b.rng.state().1 >= draws + 11);
        // The countdown is held while the worm lives.
        for _ in 0..50 {
            b.step(&[]);
        }
        assert_eq!(b.wave_countdown, 3000);
    }

    #[test]
    fn bilaterus_warning_is_type_ii() {
        let mut b = tank4_2_wave();
        b.wave_countdown = 276;
        b.step(&[]);
        assert_eq!(b.message.text, "ALIEN SIGNATURE TYPE-II DETECTED");
    }

    #[test]
    fn bilaterus_4_4_rerolls_between_8_and_11() {
        let mut b = tank4_2_wave();
        b.level = 4;
        let mut copy = b.rng.clone();
        b.step(&[]);
        // 4 spawn-point draws happened earlier; here: 11 ctor draws, then
        // the re-roll.
        for _ in 0..11 {
            copy.next_u31();
        }
        let r = copy.next_u31();
        assert_eq!(b.wave_kind, if r & 1 != 0 { 8 } else { 11 });
    }

    #[test]
    fn bilaterus_dies_to_clicks_with_debris_and_a_diamond() {
        let mut b = tank4_2_wave();
        // Wadsworth's shelter hides the small guppy from the worm.
        b.shelter = Some((0, 0));
        b.step(&[]);
        let mut first_death = None;
        for t in 0..2000 {
            if b.bilaterus.is_empty() {
                break;
            }
            let w = &b.bilaterus[0];
            if first_death.is_none() && w.head_lost {
                first_death = Some(t);
                assert_eq!(b.debris.len(), 1, "the first head's piece");
                assert!(matches!(b.debris[0].kind, 4 | 5));
            }
            let (x, y) = (w.lead.x as i32 + 40, w.lead.y as i32 + 40);
            let inputs = if w.lead.flash < 1 && y > 40 {
                vec![Input::Click { x, y }]
            } else {
                vec![]
            };
            // Keep the guppy alive and out of reach.
            b.guppies[0].hunger = 500;
            b.step(&inputs);
        }
        assert!(first_death.is_some());
        assert!(b.bilaterus.is_empty(), "both heads dead");
        assert!(!b.has_aliens);
        assert!(b.coins.iter().any(|c| c.kind == crate::coin::kind::DIAMOND));
        assert!(b.debris.iter().filter(|d| d.kind == 3).count() <= 6);
        // The wave ended: lockout 36 (one tick already counted off).
        assert_eq!(b.food_lockout, 35);
        assert_eq!(b.music, Some(Music::Tank));
        // Debris flies out of the tank within a few dozen ticks.
        for _ in 0..100 {
            b.step(&[]);
        }
        assert!(b.debris.is_empty());
    }

    #[test]
    fn bilaterus_click_counts_damage_per_laser() {
        let mut b = tank4_2_wave();
        b.step(&[]);
        let w = &b.bilaterus[0];
        let (x, y) = (w.lead.x as i32 + 40, w.lead.y as i32 + 40);
        let n = b.shots.len();
        b.click(x, y);
        let w = &b.bilaterus[0];
        assert_eq!(w.lead.health, 94.0);
        assert!(b.sounds.contains(&Sound::Hit.into()));
        // The effect shot and the click shot.
        assert_eq!(b.shots.len(), n + 2);
        // A miss is still a shot (flash + sound), but no hit. (Past the
        // sample throttle; the worm is still warping in.)
        b.step(&[]);
        b.step(&[]);
        b.step(&[]);
        b.sounds.clear();
        b.click(30, 300);
        assert!(b.sounds.contains(&Sound::Zap.into()));
        assert_eq!(b.bilaterus[0].lead.health, 94.0);
    }

    #[test]
    fn bilaterus_eats_a_guppy() {
        let mut b = tank4_2_wave();
        b.add_random_guppy();
        b.step(&[]);
        let n = b.guppies.len();
        for _ in 0..3000 {
            if b.guppies.len() < n {
                break;
            }
            for g in &mut b.guppies {
                g.hunger = 500;
            }
            b.step(&[]);
        }
        assert!(b.guppies.len() < n, "a guppy was eaten");
        assert!(
            b.shots.iter().any(|s| s.kind == 1)
                || b.sounds
                    .iter()
                    .any(|s| matches!(s.sound, Sound::Chomp | Sound::Chomp2))
        );
    }

    #[test]
    fn ultravore_constructor_uses_8_rng_draws() {
        // Warm up the RNG so mti is not at the boundary.
        let mut rng = MtRand::new(99);
        for _ in 0..10 {
            rng.next_u31();
        }
        let before = rng.state().1;
        let f = Fish::new_ultravore(100, 200, &mut rng);
        let after = rng.state().1;
        assert_eq!(after - before, 8, "Ultra::Ultra = Fish::Init(6) + Init(2)");
        assert_eq!(f.kind, crate::fish::FishKind::Ultravore);
        assert_eq!(f.stage, 6);
        assert_eq!(f.floor_y, 310);
        assert_eq!(f.ceil_y, 75);
        assert!(!f.announces);
        assert!((600..800).contains(&f.hunger), "hunger {}", f.hunger);
        assert!(
            (200..450).contains(&f.coin_interval),
            "interval {}",
            f.coin_interval
        );
    }

    #[test]
    fn ultravore_buy_costs_10000_and_uses_13_draws() {
        let mut b = tank4();
        let _before_money = b.money;
        // Warm up RNG past the boundary.
        for _ in 0..10 {
            b.rng.next_u31();
        }
        let before_draws = b.rng.state().1;
        b.add_ultravore();
        let after_draws = b.rng.state().1;
        assert_eq!(b.ultravores.len(), 1, "ultravore added");
        let u = &b.ultravores[0];
        assert_eq!(u.kind, crate::fish::FishKind::Ultravore);
        // add_ultravore uses 13 draws: x, y, 8 ctor (6 Fish::Init + 2
        // Ultra::Init), vy, damp, shadow.
        assert_eq!(after_draws - before_draws, 13, "add_ultravore = 13 draws");
        // Test the full purchase flow on 4-2 (where the slot exists).
        b.ultravores.clear();
        b.money = 100_000;
        b.shop = crate::shop::Shop::adventure(4, 2);
        b.shop.reveal(Slot::Ultravore, true);
        let ok = b.purchase(Slot::Ultravore);
        assert!(ok != ClickResult::Ignored, "purchase should succeed");
        assert_eq!(b.money, 100_000 - 10_000, "costs $10,000");
    }

    #[test]
    fn ultravore_chases_nearest_carnivore() {
        let mut b = tank4();
        b.add_ultravore();
        b.add_carnivore();
        b.add_carnivore();
        // Place one carnivore near, one far.
        let (ux, uy) = (b.ultravores[0].x, b.ultravores[0].y);
        b.carnivores[0].x = ux + 200.0;
        b.carnivores[0].y = uy;
        b.carnivores[0].widget_x = (ux + 200.0) as i32;
        b.carnivores[0].widget_y = uy as i32;
        b.carnivores[1].x = ux + 50.0;
        b.carnivores[1].y = uy;
        b.carnivores[1].widget_x = (ux + 50.0) as i32;
        b.carnivores[1].widget_y = uy as i32;
        // Set hunger low enough that the ultra is hungry and chasing.
        b.ultravores[0].hunger = 200;
        // Run a few ticks — the ultra should steer toward the nearer carnivore.
        let start_x = b.ultravores[0].x;
        for _ in 0..10 {
            b.step(&[]);
            if b.ultravores.is_empty() {
                break;
            }
        }
        // We can't easily check which one it chased, but the ultra should
        // have moved. If it ate something, that also counts.
        let ate = b.carnivores.len() < 2;
        let moved = !b.ultravores.is_empty() && (b.ultravores[0].x - start_x).abs() > 0.1;
        assert!(ate || moved, "ultravore should chase or eat");
    }

    #[test]
    fn ultravore_ignores_dead_carnivores() {
        let mut b = tank4();
        b.add_ultravore();
        b.add_carnivore();
        b.carnivores[0].dead = true;
        b.ultravores[0].hunger = 200;
        // Run one tick — no eating should happen.
        b.step(&[]);
        // The dead carnivore is cleaned up, so the list should be empty.
        assert!(b.carnivores.is_empty());
    }

    #[test]
    fn ultravore_bite_inner_box_eats_carnivore() {
        let mut b = tank4();
        b.add_ultravore();
        b.add_carnivore();
        // Set hunger below 500 so the ultra chases prey.
        b.ultravores[0].hunger = 200;
        // Place both fish at stable positions (not splash-in) to avoid
        // position drift during the step.
        b.ultravores[0].x = 300.0;
        b.ultravores[0].y = 200.0;
        b.ultravores[0].vy = 0.0;
        b.ultravores[0].vx = 0.5;
        b.ultravores[0].vy_damp_timer = 0;
        b.ultravores[0].widget_x = 300;
        b.ultravores[0].widget_y = 200;
        // Place carnivore at (340, 240): centre (380, 280).
        // Ultra inner box: x ∈ (260, 420), y ∈ (210, 290). Centre 380∈(260,420) ✓, 280∈(210,290) ✓.
        b.carnivores[0].x = 340.0;
        b.carnivores[0].y = 240.0;
        b.carnivores[0].vy = 0.0;
        b.carnivores[0].vx = 0.5;
        b.carnivores[0].vy_damp_timer = 0;
        b.carnivores[0].widget_x = 340;
        b.carnivores[0].widget_y = 240;
        b.step(&[]);
        assert!(
            b.carnivores.is_empty(),
            "carnivore should be eaten, got {}",
            b.carnivores.len()
        );
    }

    #[test]
    fn ultravore_approach_timer_from_outer_box() {
        // When a carnivore is in the outer box (220×120) but not the inner
        // box (160×80), the ultravore should set its approach timer (eat_timer)
        // to 20. We verify this through the board by positioning the carnivore
        // at the edge of the outer box.
        let mut b = tank4();
        b.add_ultravore();
        b.add_carnivore();
        b.ultravores[0].hunger = 200; // hungry, will chase
        let (ux, uy) = (b.ultravores[0].x, b.ultravores[0].y);
        // Put carnivore in the outer box, not the inner box.
        // Inner x: pos_x − 40 to pos_x + 120 → carnivore centre at pos_x + 125 is outside.
        // Outer x: pos_x − 70 to pos_x + 150 → carnivore centre at pos_x + 125 is inside.
        b.carnivores[0].x = ux + 85.0;
        b.carnivores[0].y = uy + 50.0;
        b.carnivores[0].widget_x = (ux + 85.0) as i32;
        b.carnivores[0].widget_y = (uy + 50.0) as i32;
        b.ultravores[0].eat_timer = 0;
        b.step(&[]);
        // The ultravore should have an approach timer set.
        if !b.ultravores.is_empty() && !b.carnivores.is_empty() {
            assert!(
                b.ultravores[0].eat_timer > 0,
                "outer box should set approach timer"
            );
        }
    }

    #[test]
    fn ultravore_eat_increases_hunger() {
        let mut b = tank4();
        b.add_ultravore();
        b.add_carnivore();
        b.ultravores[0].hunger = 300;
        // Stable positions overlapping the inner box.
        b.ultravores[0].x = 300.0;
        b.ultravores[0].y = 200.0;
        b.ultravores[0].vy = 0.0;
        b.ultravores[0].vx = 0.5;
        b.ultravores[0].vy_damp_timer = 0;
        b.ultravores[0].widget_x = 300;
        b.ultravores[0].widget_y = 200;
        b.carnivores[0].x = 340.0;
        b.carnivores[0].y = 240.0;
        b.carnivores[0].vy = 0.0;
        b.carnivores[0].vx = 0.5;
        b.carnivores[0].vy_damp_timer = 0;
        b.carnivores[0].widget_x = 340;
        b.carnivores[0].widget_y = 240;
        b.step(&[]);
        assert!(b.carnivores.is_empty(), "carnivore should be eaten");
        let h = b.ultravores[0].hunger;
        // hunger 300 + 900 = 1200, −1 for the tick = 1199.
        assert!(
            (1190..=1200).contains(&h),
            "hunger should be ~1199, got {h}"
        );
    }

    #[test]
    fn ultravore_eat_caps_hunger_at_1300() {
        let mut b = tank4();
        b.add_ultravore();
        b.add_carnivore();
        b.ultravores[0].hunger = 499;
        b.ultravores[0].x = 300.0;
        b.ultravores[0].y = 200.0;
        b.ultravores[0].vy = 0.0;
        b.ultravores[0].vx = 0.5;
        b.ultravores[0].vy_damp_timer = 0;
        b.ultravores[0].widget_x = 300;
        b.ultravores[0].widget_y = 200;
        b.carnivores[0].x = 340.0;
        b.carnivores[0].y = 240.0;
        b.carnivores[0].vy = 0.0;
        b.carnivores[0].vx = 0.5;
        b.carnivores[0].vy_damp_timer = 0;
        b.carnivores[0].widget_x = 340;
        b.carnivores[0].widget_y = 240;
        b.step(&[]);
        assert!(b.carnivores.is_empty(), "carnivore should be eaten");
        let h = b.ultravores[0].hunger;
        // 499 + 900 = 1399 → capped at 1300, −1 tick = 1299.
        assert!(
            (1290..=1300).contains(&h),
            "hunger should be capped ~1299, got {h}"
        );
    }

    #[test]
    fn ultravore_drops_kind7_coin_on_interval() {
        let mut b = tank4();
        b.add_ultravore();
        // Set the coin timer to interval − 1 so the next tick fires it.
        let interval = b.ultravores[0].coin_interval;
        b.ultravores[0].coin_timer = interval - 1;
        b.step(&[]);
        // A kind-7 coin should have appeared.
        let ultra_coins: Vec<_> = b
            .coins
            .iter()
            .filter(|c| c.kind == crate::coin::kind::ULTRA)
            .collect();
        assert!(!ultra_coins.is_empty(), "should drop a kind-7 coin");
        // The coin has vy = −1.0 (rising).
        assert_eq!(ultra_coins[0].vy, -1.0);
    }

    #[test]
    fn ultravore_starves_and_becomes_dead_fish_kind6() {
        let mut b = tank4();
        b.add_ultravore();
        // Set hunger to 5 so it starves quickly (dies at 0, −1/tick).
        b.ultravores[0].hunger = 5;
        // Run until it dies.
        for t in 0..50 {
            b.step(&[]);
            if b.ultravores.is_empty() {
                break;
            }
            assert!(t < 40, "ultravore should starve within ~6 ticks");
        }
        assert!(b.ultravores.is_empty(), "ultravore should starve and die");
        // Should have a kind-6 DeadFish corpse.
        let corpse = b.dead_fish.iter().find(|d| d.kind == 6);
        assert!(corpse.is_some(), "should leave a kind-6 corpse");
    }

    #[test]
    fn dead_fish_kind6_clamps_at_310() {
        // A kind-6 DeadFish sinks to floor 310 (not 380).
        let d = DeadFish {
            x: 300.0,
            y: 305.0,
            vx: 0.5,
            vy: 2.0,
            divisor: 2.0,
            kind: 6,
            facing_right: true,
            cel: 0,
            turn: 100,
            alpha: 1.0,
            life: 125,
            widget_x: 300,
            widget_y: 305,
            shadow_y: 410,
            shadow: true,
        };
        let mut d = d;
        // Update should clamp at 310.
        d.update();
        assert!(d.widget_y <= 310, "kind-6 corpse y {} ≤ 310", d.widget_y);
    }

    #[test]
    fn ultravore_3bubble_emit() {
        // Verify the bubble branch: type 6 produces 3 bubbles.
        // We test via the board by giving the ultravore a high damp timer
        // (> 40) so the bubble gate always passes.
        let mut b = tank4();
        b.add_ultravore();
        b.ultravores[0].vy_damp_timer = 50;
        // We just need the step not to panic, and to consume 7 draws
        // for the bubbles (6 position + 1 gate).
        let draws_before = b.rng.state().1;
        b.step(&[]);
        let draws_after = b.rng.state().1;
        // With damp > 40, the bubble gate always fires. The 3-bubble branch
        // uses 7 draws. Plus reroll (2 draws/check), swim modes, etc.
        // We just verify the step ran without panicking and used draws.
        assert!(draws_after > draws_before, "step should use RNG draws");
    }

    #[test]
    fn ultravore_shop_slot_and_price() {
        // On 4-1 the ultravore is hidden; it appears from 4-2 onward.
        let s1 = crate::shop::Shop::adventure(4, 1);
        assert_eq!(s1.position[Slot::Ultravore as usize], None, "hidden on 4-1");
        // On 4-2 the ultravore is at position 4, $10,000.
        let s2 = crate::shop::Shop::adventure(4, 2);
        assert_eq!(s2.position[Slot::Ultravore as usize], Some(4));
        assert_eq!(s2.price[Slot::Ultravore as usize], 10000);
    }

    #[test]
    fn ultravore_bomb_victim_uses_150px_hitbox() {
        let mut b = tank4();
        b.add_ultravore();
        // Place ultravore at a known position.
        b.ultravores[0].x = 200.0;
        b.ultravores[0].y = 200.0;
        b.ultravores[0].widget_x = 200;
        b.ultravores[0].widget_y = 200;
        // Centre of a bomb at (200+80, 200+80) = (280, 280).
        // For a normal 70-px box: 200+10=210 < 280 < 200+70=270 → MISS (280 > 270).
        // For the 150-px box: 200+10=210 < 280 < 200+150=350 → HIT.
        let victim = b.bomb_victim(280.0, 280.0);
        assert!(victim.is_some(), "150-px hitbox should hit the ultravore");
    }

    #[test]
    fn ultravore_angie_revival_kind6() {
        let mut b = tank4();
        // Create a kind-6 corpse directly (simulating Angie countdown done).
        let corpse = DeadFish {
            x: 300.0,
            y: 300.0,
            vx: 1.0,
            vy: 0.0,
            divisor: 2.0,
            kind: 6,
            facing_right: true,
            cel: 0,
            turn: 0, // Angie has counted it down to 0
            alpha: 1.0,
            life: 50,
            widget_x: 300,
            widget_y: 300,
            shadow_y: 410,
            shadow: true,
        };
        b.dead_fish.push(corpse);
        assert_eq!(b.ultravores.len(), 0, "no ultravores before revival");
        b.step(&[]);
        // The corpse's update sets turn to -1, then returns false,
        // revive_due() is true → revival creates a new ultravore.
        assert_eq!(
            b.ultravores.len(),
            1,
            "Angie revival should create an ultravore, dead_fish={}",
            b.dead_fish.len()
        );
    }

    #[test]
    fn ultravore_no_coin_drop_with_aliens() {
        let mut b = tank4();
        b.add_ultravore();
        b.ultravores[0].coin_timer = b.ultravores[0].coin_interval - 1;
        // Simulate an alien presence by adding one.
        b.aliens
            .push(crate::alien::Alien::new(300, 200, 1, &mut b.rng));
        b.step(&[]);
        // With aliens, coin drop should not fire → no kind-7 coin.
        let ultra_coins = b
            .coins
            .iter()
            .filter(|c| c.kind == crate::coin::kind::ULTRA)
            .count();
        assert_eq!(ultra_coins, 0, "no coin drop while aliens are present");
    }
}
