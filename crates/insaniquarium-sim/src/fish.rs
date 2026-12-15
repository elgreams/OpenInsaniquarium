//! Guppy (`Sexy::Fish`, type 0) and carnivore (`Sexy::Oscar`, type 5, a
//! `Fish` with some slots replaced). Specs: `docs/re/objects/fish-guppy.md`,
//! `docs/re/objects/carnivore.md`.
//!
//! Field names follow the spec; raw offsets of the original are noted where
//! they aid cross-referencing captures.

use sexy_core::rand::MtRand;

use crate::coin::Coin;
use crate::food::Food;
use crate::larva::Larva;
use crate::message::{self, HINTS, Message};
use crate::sound::{Played, Sound};

/// Guppy state. All positions/velocities are `f64` (x87 doubles in the
/// original); timers and bounds are `i32`.
/// Which `Fish` subclass this is (`+0x8c`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FishKind {
    #[default]
    Guppy,
    /// `Sexy::Oscar` (type 5): eats small guppies, drops diamonds.
    Carnivore,
    /// `Sexy::FishTypePet` (type 0x15) id 2, Itchy: attacks aliens
    /// (`pet-itchy.md`).
    Itchy,
    /// `Sexy::FishTypePet` id 3, Prego: gives birth to guppies
    /// (`pet-prego.md`).
    Prego,
    /// `Sexy::FishTypePet` id 6, Vert: drops a gold coin every 216 calm
    /// ticks (`pet-vert.md`).
    Vert,
    /// `Sexy::FishTypePet` id 4, Zorf: spits food at hungry guppies
    /// (`pet-zorf.md`).
    Zorf,
    /// `Sexy::FishTypePet` id 8, Meryl: sings; guppies drop coins faster
    /// (`pet-meryl.md`).
    Meryl,
    /// `Sexy::FishTypePet` id 9, Wadsworth: shelters small and medium
    /// guppies from aliens (`pet-wadsworth.md`).
    Wadsworth,
    /// `Sexy::FishTypePet` id 10, Seymour: coins fall slower
    /// (`pet-seymour.md`).
    Seymour,
    /// `Sexy::FishTypePet` id 11, Shrapnel: drops bombs
    /// (`pet-shrapnel.md`).
    Shrapnel,
    /// `Sexy::FishTypePet` id 12, Gumbo: lures guppies during waves
    /// (`pet-gumbo.md`).
    Gumbo,
    /// `Sexy::FishTypePet` id 13, Blip: info displays; reveals the shop
    /// at tick 201 (`pet-blip.md`).
    Blip,
    /// `Sexy::FishTypePet` id 15, Nimbus: tosses coins and food up
    /// (`pet-nimbus.md`).
    Nimbus,
    /// `Sexy::FishTypePet` id 17, Gash: bites aliens, snacks on guppies
    /// (`pet-gash.md`).
    Gash,
    /// `Sexy::FishTypePet` id 18, Angie: revives dead fish
    /// (`pet-angie.md`).
    Angie,
    /// `Sexy::FishTypePet` id 16, Amp: charges, then three clicks zap
    /// every guppy into a $200 coin (`pet-amp.md`).
    Amp,
    /// `Sexy::FishTypePet` id 19, Presto: swims; right-click to change him
    /// into another pet (`pet-presto.md`).
    Presto,
    /// `Sexy::FishTypePet` id 20, Brinkley: sinks, eats pellets, a rising
    /// coin every 3rd (`pet-brinkley.md`).
    Brinkley,
    /// `Sexy::FishTypePet` id 21, Nostradamus: potions turn hungry guppies
    /// into noses; the Sneeze of Power postpones waves (`pet-nostradamus.md`).
    Nostradamus,
    /// `Sexy::FishTypePet` id 22, Stanley: grows with an alien in, throws
    /// balls at it (`pet-stanley.md`).
    Stanley,
    /// `Sexy::FishTypePet` id 23, Walter: click him to punch; the glove
    /// knocks fish aside (`pet-walter.md`).
    Walter,
    /// `Sexy::Gekko` (type 7): eats Larvæ, drops kind 6 coins ($500).
    Beetlemuncher,
    /// `Sexy::Ultra` (type 6): eats carnivores, drops kind 7 coins ($2000).
    Ultravore,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Fish {
    /// `+0x8c`
    pub kind: FishKind,
    /// `+0x158`, `+0x160`
    pub x: f64,
    pub y: f64,
    /// `+0x168`, `+0x170`
    pub vx: f64,
    pub vy: f64,
    /// `+0x180`: position += velocity / divisor.
    pub divisor: f64,
    /// `+0x188`: last non-zero vx (±1.0 at spawn). Turns trigger when vx
    /// changes sign relative to it; drawing uses it when vx == 0.
    pub facing: f64,
    /// `+0x178`: patrol direction (+1 / −1).
    pub patrol_dir: i32,
    /// `+0x190`: floor (max y).
    pub floor_y: i32,
    /// `+0x194`, `+0x19c`: x bounds.
    pub min_x: i32,
    pub max_x: i32,
    /// `+0x198`: ceiling (min y).
    pub ceil_y: i32,
    /// `+0x9c`: counts down; hungry at ≤ 0, dies below −499.
    pub hunger: i32,
    /// `+0x1a0`: 0 small, 1 medium, 2 large, 3/4 king/star.
    pub stage: i32,
    /// `+0x1a4`: pellets eaten toward the next stage.
    pub growth: i32,
    /// `+0x1a8`: pellets needed per stage (4..=6).
    pub growth_needed: i32,
    /// `+0xa4`: hunger at which the hungry colours fade in (300).
    pub hungry_at: i32,
    /// `+0xa8`: the colour fade runs toward hungry (true) or fed.
    pub fade_to_hungry: bool,
    /// `+0x228`: shows hunger messages; starving fish without it die at 0.
    pub announces: bool,
    /// `+0xac`, `+0x11c`: −1 for ordinary guppies.
    pub state_ac: i32,
    pub link_11c: i32,
    /// Set when the fish dies this tick; the board removes it.
    pub dead: bool,
    /// Eaten (by a carnivore) this tick: removed without a corpse.
    pub eaten: bool,
    /// `+0x1ac`: swim mode 0..=9, or 123 (startled).
    pub mode: i32,
    /// `+0x1b0`: ticks in current mode.
    pub mode_timer: i32,
    /// `+0x1b4`: mode-reroll timer (check when > 20).
    pub reroll_timer: i32,
    /// `+0x1bc`: speed bucket, trunc(|vx|); ≤ 1 animates at half rate.
    pub anim_frame: i32,
    /// `+0x1b8`: swim cycle counter 0..20 (cel = counter / 2).
    pub swim_cycle: i32,
    /// `+0x1c0`: sprite-sheet column (cel) to draw.
    pub cel: i32,
    /// `+0x1c4`: turn countdown: +20 (turning to face left) / −20 (to face
    /// right), stepping toward 0.
    pub turn_timer: i32,
    /// `+0x1c8`: eat animation countdown.
    pub eat_timer: i32,
    /// `+0x1cc`: pulse/stretch countdown (draw effect).
    pub pulse_timer: i32,
    /// `+0x108`, `+0x10c`, `+0xf8`: countdowns decremented by PreUpdate.
    /// `+0x108` > 100 holds the eat cel (4).
    pub timer_108: i32,
    pub timer_10c: i32,
    pub timer_f8: i32,
    /// `+0xa0`: hungry→fed colour fade (0 = none, drawn at `n·255/5`).
    pub fade: i32,
    /// `+0x208`: vy damping timer (also gates bubbles).
    pub vy_damp_timer: i32,
    /// `+0x20c`, `+0x218`: x push timer and push velocity.
    pub push_timer: i32,
    pub push: f64,
    /// `+0x210`
    pub misc_timer: i32,
    /// `+0x220`, `+0x224`: coin timer and interval.
    pub coin_timer: i32,
    pub coin_interval: i32,
    /// `+0x30`, `+0x34`: integer widget position (truncated x/y).
    pub widget_x: i32,
    pub widget_y: i32,
    /// FishTypePet `+0x244`: Meryl's blink flag (1 from the ctor).
    pub blink: bool,
    /// Amp's clicks while charged (`+0x260`, 0..2).
    pub clicks: i32,
    /// FishTypePet `+0x230`: the Presto flag (Presto himself and every pet
    /// he turns into; pet-presto.md#fields).
    pub presto: bool,
    /// FishTypePet `+0x238`: Presto recharge (360 → 0, one per tick).
    pub recharge: i32,
    /// FishTypePet `+0x248`: smoke-puff counter (0 → 20, flagged pets).
    pub puff: i32,
    /// FishTypePet `+0x23c`: a countdown (Brinkley's digest cooldown).
    pub timer_23c: i32,
    /// FishTypePet `+0x240`: a counter (Brinkley's pellets eaten).
    pub count_240: i32,
    /// FishTypePet `+0x260`: Stanley's grow counter (0..10).
    pub grow: i32,
    /// Walter: `+0x24c` the glove, `+0x260` punch count, `+0x264` tired
    /// timer (pet-walter.md#fields-used-by-id-23).
    pub glove: Option<crate::missile::Glove>,
    pub punches: i32,
    pub tired: i32,
    /// Set at step 7 when a punched Presto pet reverts (the rest of the
    /// update is skipped by the caller).
    pub reverting: bool,
    /// The pet's state right after step 7 on its revert tick.
    pub revert_state: Option<(f64, f64, f64, f64, i32, i32)>,
    /// `+0x98`: the id of the missile homing on this fish (alien-kind5.md#61).
    pub missile: Option<u32>,
    /// `+0x90`: the crosshair counter (0..19) while a missile is on it.
    pub crosshair: i32,
    /// `+0x28`: widget update counter, +1 per tick (`WidgetContainer::Update`).
    /// Used by the boxing glove: a Presto-flagged pet younger than 30 updates
    /// can't be hit (pet-walter.md#the-boxing-glove, `0x004e0ed0`).
    pub age: i32,
    /// `+0x258`: the glow phase, −1..1, of Gumbo's lantern, Shrapnel's
    /// pre-drop pulse and Amp's charge glow (pet-gumbo/-shrapnel/-amp.md
    /// #animation). Drawing only.
    pub glow: f64,
}

/// Board facts a guppy update reads.
#[derive(Debug, Clone, Copy, Default)]
pub struct FishEnv {
    /// `board+0x94`
    pub paused: bool,
    /// Any alien on the board (`board+0xb8` or `+0xf4` non-empty).
    pub has_aliens: bool,
    /// No food chase: an alien is in and the first is Gus (kind 4), or only
    /// a Bilaterus is in (`Board::food_blocked`).
    pub food_blocked: bool,
}

/// Board state a guppy update reads and writes.
pub struct World<'a> {
    pub foods: &'a mut Vec<Food>,
    pub coins: &'a mut Vec<Coin>,
    pub rng: &'a mut MtRand,
    pub global: &'a mut MtRand,
    /// Board update counter (`board+0x28`), the sound-throttle clock.
    pub clock: i32,
    /// Per-sample last-played clock (`board+0x1a4`, indexed by id − 0x106).
    pub sample_last: &'a mut [i32; 64],
    /// Sample ids stamped this tick (for `sim_sounds`).
    pub sample_stamps: &'a mut Vec<usize>,
    /// Sounds started this tick (presentation only).
    pub sounds: &'a mut Vec<Played>,
    /// New stages reached this tick (`Fish::OnStageUp` triggers), in order.
    pub stage_ups: &'a mut Vec<i32>,
    /// The message line and one-time hint bytes (board.md#message-line).
    pub message: &'a mut Message,
    pub hints: &'a mut [bool; HINTS],
    /// Tutorial 1-1 (`0x00537b80`).
    pub tutorial: bool,
    /// Corpses of guppies that died this tick (`Board::AddDeadFish`).
    pub dead_fish: &'a mut Vec<DeadFish>,
    /// The guppy list, for carnivores' prey (read-only while they update).
    pub guppies: &'a [Fish],
    /// Guppies eaten this tick (indices into `guppies`).
    pub eaten: &'a mut Vec<usize>,
    /// The Larva list, for Beetlemunchers' prey (read-only while they update).
    pub larvae: &'a [Larva],
    /// Larvæ eaten this tick (indices into `larvae`).
    pub larvae_eaten: &'a mut Vec<usize>,
    /// The carnivore list, for Ultravores' prey (read-only while they
    /// update). `static`.
    pub carnivores: &'a [Fish],
    /// Carnivores eaten this tick (indices into `carnivores`).
    pub carnivores_eaten: &'a mut Vec<usize>,
    /// The star-potion hints show (tank 2 levels 1–2, game not beaten).
    pub star_hints: bool,
    /// Noses made this tick by guppies drinking a potion (the board adds
    /// them to the fish pets).
    pub potions: &'a mut Vec<Fish>,
    /// Effect shots (the gore burst).
    pub shots: &'a mut Vec<crate::alien::Shot>,
    /// Replay-only artifact draws (`Board::artifacts`).
    pub artifacts: &'a mut crate::alien::ArtifactPlan,
    /// Meryl's song flag (global `0x005e89cc`, pet-meryl.md).
    pub song: bool,
    /// Wadsworth's shelter (globals `0x005e89d0..d8`): his published
    /// widget position while the count is non-zero (pet-wadsworth.md).
    pub shelter: Option<(i32, i32)>,
    /// The first Gumbo's widget position, if one is in the tank
    /// (`board+0x174`, pet-gumbo.md).
    pub lure: Option<(i32, i32)>,
    /// Set when any fish eats (`board+0x4ee`, "level in progress";
    /// `0x004d6a30`, screens/options-dialog.md#buttons).
    pub fed: bool,
}

impl World<'_> {
    /// `0x005381f0`: may sample `id` play now (≥ `gap` ticks since last)?
    /// Records the play when it may.
    pub fn sample_ready(&mut self, id: usize, gap: i32) -> bool {
        let slot = &mut self.sample_last[id - 0x106];
        if self.clock.wrapping_sub(*slot) >= gap {
            *slot = self.clock;
            self.sample_stamps.push(id);
            true
        } else {
            false
        }
    }

    /// `0x005384c0`: slurp (sample 0x138), variant picked by one draw.
    fn play_slurp(&mut self) {
        if self.sample_ready(0x138, 3) {
            let r = self.rng.next_range(5);
            self.sounds.push(Sound::slurp(r).into());
        }
    }
}

impl Fish {
    /// Half the widget's width and height (`+0x38/2`, `+0x3c/2`): the
    /// centre aliens measure prey from (`0x004e8b60`, `0x004e8f70`).
    /// Amp is 160×80, an Ultravore 160×160, everything else 80×80.
    pub fn half_size(&self) -> (i32, i32) {
        match self.kind {
            FishKind::Amp => (80, 40),
            FishKind::Ultravore => (80, 80),
            _ => (40, 40),
        }
    }

    /// `Fish::Init` (`0x004de370`): 6 app-RNG draws, in this order.
    pub fn new(x: i32, y: i32, rng: &mut MtRand) -> Self {
        let mut f = Fish {
            kind: FishKind::Guppy,
            x: f64::from(x),
            y: f64::from(y),
            vx: 0.0,
            vy: -0.5,
            divisor: 1.0,
            facing: 1.0,
            patrol_dir: 1,
            floor_y: 370,
            min_x: 10,
            max_x: 540,
            ceil_y: 95,
            hunger: 0,
            stage: 0,
            growth: 0,
            growth_needed: 0,
            hungry_at: 300,
            fade_to_hungry: false,
            announces: true,
            state_ac: -1,
            link_11c: -1,
            dead: false,
            eaten: false,
            mode: 0,
            mode_timer: 40,
            reroll_timer: 0,
            anim_frame: 0,
            swim_cycle: 0,
            cel: 0,
            turn_timer: 0,
            eat_timer: 0,
            pulse_timer: 0,
            timer_108: 0,
            timer_10c: 0,
            timer_f8: 0,
            fade: 0,
            vy_damp_timer: 0,
            push_timer: 0,
            push: 0.0,
            misc_timer: 0,
            coin_timer: 0,
            coin_interval: 0,
            blink: false,
            clicks: 0,
            presto: false,
            recharge: 0,
            puff: 0,
            timer_23c: 0,
            count_240: 0,
            grow: 0,
            glove: None,
            punches: 0,
            tired: 0,
            reverting: false,
            revert_state: None,
            missile: None,
            crosshair: 0,
            age: 0,
            glow: 0.0,
            widget_x: x,
            widget_y: y,
        };
        if rng.next_u31() & 1 == 0 {
            f.vx = -0.1;
            f.facing = -1.0;
        }
        f.divisor = [2.0, 1.8, 1.6][rng.next_range(3) as usize];
        f.hunger = rng.next_range(200) as i32 + 400;
        f.growth_needed = rng.next_range(3) as i32 + 4;
        f.mode = rng.next_range(10) as i32;
        f.coin_interval = rng.next_range(200) as i32 + 150;
        f
    }

    /// `Oscar::Oscar` (`0x004efda0`): `Fish::Init` (6 draws), then
    /// `Oscar::Init` (`0x004d84c0`): stage 5, bounds 105..360, no clicks,
    /// and one more draw for hunger (carnivore.md#construction).
    pub fn new_carnivore(x: i32, y: i32, rng: &mut MtRand) -> Self {
        let mut f = Fish::new(x, y, rng);
        f.kind = FishKind::Carnivore;
        f.stage = 5;
        f.ceil_y = 105;
        f.floor_y = 360;
        f.announces = false;
        f.hunger = rng.next_range(200) as i32 + 600;
        f
    }

    pub fn is_carnivore(&self) -> bool {
        self.kind == FishKind::Carnivore
    }

    pub fn is_beetlemuncher(&self) -> bool {
        self.kind == FishKind::Beetlemuncher
    }

    pub fn is_ultravore(&self) -> bool {
        self.kind == FishKind::Ultravore
    }

    /// `Gekko::Gekko` (`0x004ef9a0`): `Fish::Init` (6 draws), then
    /// `Gekko::Init` (`0x004d72b0`): type 7, stage 7, bounds 105..360,
    /// no clicks, and one more draw for coin interval
    /// (beetlemuncher.md#construction).
    pub fn new_beetlemuncher(x: i32, y: i32, rng: &mut MtRand) -> Self {
        let mut f = Fish::new(x, y, rng); // 6 draws R1–R6
        f.kind = FishKind::Beetlemuncher;
        f.stage = 7;
        f.ceil_y = 105;
        f.floor_y = 360;
        f.announces = false;
        // Gekko::Init R7: overwrites Fish::Init's interval.
        f.coin_interval = rng.next_range(250) as i32 + 200;
        f
    }

    /// `Ultra::Ultra` (`0x004f02a0`): `Fish::Init` (6 draws), then
    /// `Ultra::Init` (`0x004d9ee0`): type 6, stage 6, 160×160, floor 310,
    /// ceiling 75, `+0x229` = 0 (no cursor follow), plus two draws for
    /// hunger and coin interval. 8 draws total. `static`.
    pub fn new_ultravore(x: i32, y: i32, rng: &mut MtRand) -> Self {
        let mut f = Fish::new(x, y, rng); // 6 draws R1–R6
        f.kind = FishKind::Ultravore;
        f.stage = 6;
        f.floor_y = 310;
        f.ceil_y = 75;
        f.min_x = 0;
        f.max_x = 480;
        f.announces = false;
        // Ultra::Init R7: hunger (600..799), same range as Oscar.
        f.hunger = rng.next_range(200) as i32 + 600;
        // Ultra::Init R8: coin interval (200..449), overrides Fish::Init's.
        f.coin_interval = rng.next_range(250) as i32 + 200;
        f
    }

    /// `Fish::Update` (`0x004f6970`).
    ///
    /// TODO(spec): the cursor-follow branch, coin drop and alien-present
    /// behaviour are not modelled yet.
    pub fn update(&mut self, env: FishEnv, w: &mut World<'_>) {
        // The crosshair counter while a missile is on it (`0x004d7020`).
        if self.missile.is_some() {
            self.crosshair = (self.crosshair + 1) % 20;
        }
        if env.paused {
            return;
        }
        self.pre_update();
        if self.dead {
            return;
        }
        // Sheltered by Wadsworth (`0x004f69a2`): small and medium guppies
        // home on him and skip hunger and the swim modes.
        let sheltered = match w.shelter {
            Some((wx, wy)) if !self.is_carnivore() && self.stage < 2 => {
                self.home_on(wx, wy);
                true
            }
            _ => false,
        };
        let chasing = if sheltered {
            true
        } else if self.is_carnivore() || self.is_beetlemuncher() || self.is_ultravore() {
            self.update_hunger_carnivore(env, w)
        } else {
            self.update_hunger(env, w)
        };
        // Gumbo's lure (`0x004f6b72`, pet-gumbo.md#effect-on-guppies): with
        // an alien in, non-chasing fish head for his lantern. The branch is
        // gated on the `+0x229` byte, which `Ultra::Init` clears (as Oscar's
        // ctor does): Ultravores are not lured (ultravore.md#interactions).
        let lured = match w.lure {
            Some((gx, gy))
                if !chasing && !self.is_carnivore() && !self.is_ultravore() && env.has_aliens =>
            {
                self.steer_to_lantern(gx, gy);
                true
            }
            _ => false,
        };
        if !chasing && !lured {
            self.swim_modes(w.rng, w.global);
        }
        // Mode reroll, then the coin drop (slot 81) when there are no aliens.
        self.mode_timer += 1;
        self.reroll_timer += 1;
        if self.reroll_timer > 20 {
            self.reroll_timer = 0;
            if w.rng.next_range(10) == 0 {
                self.mode = w.rng.next_range(9) as i32 + 1;
            }
        }
        if !env.has_aliens {
            if self.is_ultravore() {
                self.drop_ultra_coin(w);
            } else if self.is_carnivore() {
                self.drop_diamond(w);
            } else if self.is_beetlemuncher() {
                self.drop_beetle_coin(w);
            } else {
                self.update_coin(w);
            }
        }
        let rng = &mut *w.rng;
        self.damping_timers();
        self.drift_by_vx_bucket();
        if self.floor_y <= 320 {
            self.y -= 0.25;
        }
        self.clamp_and_bubbles(rng);
        self.edge_steer();
        self.animate();
        self.x += self.vx / self.divisor;
        self.y += self.vy / self.divisor;
        self.widget_x = self.x as i32;
        self.widget_y = self.y as i32;
    }

    /// Steer toward Gumbo's lantern at (`gx + 40`, `gy + 20`).
    fn steer_to_lantern(&mut self, gx: i32, gy: i32) {
        let (cx, cy) = (self.x + 40.0, self.y + 40.0);
        let gx = f64::from(gx);
        let gy = f64::from(gy);
        let mut dx = |cond_hi: bool, cond_lo: bool, step: f64| -> bool {
            if cond_hi {
                if self.vx > -4.0 {
                    self.vx -= step;
                }
                true
            } else if cond_lo {
                if self.vx < 4.0 {
                    self.vx += step;
                }
                true
            } else {
                false
            }
        };
        let _ = dx(cx > gx + 50.0, cx < gx + 30.0, 1.3)
            || dx(cx > gx + 45.0, cx < gx + 35.0, 0.2)
            || dx(cx > gx + 40.0, cx < gx + 40.0, 0.05);
        if cy > gy + 25.0 {
            if self.vy > -3.0 {
                self.vy -= 1.0;
            }
        } else if cy < gy + 15.0 {
            if self.vy < 4.0 {
                self.vy += 1.3;
            }
        } else if cy > gy + 20.0 {
            if self.vy > -3.0 {
                self.vy -= 0.5;
            }
        } else if cy < gy + 20.0 && self.vy < 4.0 {
            self.vy += 0.7;
        }
        if self.widget_y <= self.ceil_y && self.vy < 0.0 {
            self.vy = 0.0;
        }
        if self.anim_frame < 5 {
            self.anim_frame += 1;
        }
    }

    /// A sheltered guppy's step toward Wadsworth (pet-wadsworth.md#fishupdate):
    /// ±5/±4 far, ±3 near, a 5-px dead zone; vx ±0.5, vy 0.
    fn home_on(&mut self, wx: i32, wy: i32) {
        if self.push_timer == 0 {
            self.vx = if self.vx >= 0.0 { 0.5 } else { -0.5 };
        }
        if self.vy_damp_timer == 0 {
            self.vy = 0.0;
        }
        let (wx, wy) = (f64::from(wx), f64::from(wy));
        if self.x > wx + 50.0 {
            self.x -= 5.0;
        } else if self.x < wx - 50.0 {
            self.x += 5.0;
        } else if self.x > wx + 5.0 {
            self.x -= 3.0;
        } else if self.x < wx - 5.0 {
            self.x += 3.0;
        }
        if self.y > wy + 50.0 {
            self.y -= 4.0;
        } else if self.y < wy - 50.0 {
            self.y += 4.0;
        } else if self.y > wy + 5.0 {
            self.y -= 3.0;
        } else if self.y < wy - 5.0 {
            self.y += 3.0;
        }
    }

    /// `Fish::UpdateHunger` (`0x004f15c0`). Returns true while chasing food,
    /// which suppresses the swim modes. Spec: food.md#guppy-hunger-and-feeding.
    fn update_hunger(&mut self, env: FishEnv, w: &mut World<'_>) -> bool {
        // Colour fade step.
        if self.fade > 0 {
            if self.fade_to_hungry {
                self.fade += 1;
                if self.fade > 5 {
                    self.fade = 0;
                }
            } else {
                self.fade -= 1;
            }
        }
        if !env.has_aliens {
            if self.link_11c == -1 {
                self.hunger -= 1;
            }
            if self.hunger == self.hungry_at + 4 {
                self.start_fade(true);
            } else if self.hunger < -1000 {
                self.hunger = -1000;
            }
        }
        let starving = self.state_ac < 0 && self.hunger <= 0;
        if starving && !self.announces {
            self.die(w);
            return false;
        }
        if self.announces {
            // Message ticks (−1, −200, −400) skip the chase for that tick.
            match self.hunger {
                -1 => {
                    let text = "Fish are hungry! Click to drop food!";
                    message::show_chain(w.message, w.hints, text, true, [8, 0x17, 0x18]);
                    return false;
                }
                -200 => {
                    if !w.hints[0x15] {
                        let text = "Fish are REALLY hungry! Click to feed!";
                        message::show(w.message, w.hints, text, true, 0x15);
                        if w.sample_ready(0x106, 3) {
                            w.sounds.push(Sound::Awooga.into());
                        }
                    }
                    return false;
                }
                -400 => {
                    let text = "Fish are about to die of hunger! Click on aquarium!";
                    message::show(w.message, w.hints, text, true, 0x16);
                    return false;
                }
                _ => {}
            }
            if self.hunger < -499 {
                // TODO(spec): DeadFish spawn and the mercy-fish rule.
                self.die(w);
                return false;
            }
        }
        // With Gus (kind 4) first in the alien list, or only a Bilaterus
        // in, guppies leave the food (`0x004f17d4`, food.md step 5).
        if self.hunger < 500 && !env.food_blocked {
            return self.chase_food(w);
        }
        false
    }

    /// Death (slot 88 @ `0x004d5f90`): the throttled die sound. No RNG.
    fn die(&mut self, w: &mut World<'_>) {
        self.dead = true;
        // The corpse takes the guppy's state at this moment
        // (`fish-guppy.md#dead-fish`).
        w.dead_fish.push(DeadFish::from_fish(self));
        if w.sample_ready(0x117, 3) {
            w.sounds.push(Sound::Die.into());
        }
    }

    /// `Fish::UpdateCoin` (slot 81 @ `0x004f1400`), normal game.
    fn update_coin(&mut self, w: &mut World<'_>) {
        if self.stage <= 0 && self.state_ac < 0 {
            return;
        }
        self.coin_timer += 1;
        // While Meryl sings the interval is 35 (`0x004f1425`, pet-meryl.md).
        let interval = if w.song { 35 } else { self.coin_interval };
        if self.coin_timer < interval {
            return;
        }
        self.coin_timer = 0;
        // TODO(spec): `+0x22a` (gold-capable) and pet-linked `+0x124` tables.
        if self.stage > 0 {
            w.coins
                .push(Coin::new(self.widget_x + 5, self.widget_y + 10, self.stage));
        }
        // After every drop attempt on 1-1 (board.md#message-line).
        if w.tutorial {
            let text = "Click on coins for extra money!";
            message::show_chain(w.message, w.hints, text, true, [5, 0x19, 0x1a]);
        }
    }

    /// Carnivore hunger (slot 82 @ `0x004e1550`, carnivore.md): no hungry
    /// messages or grace, dies the tick hunger reaches 0, hunts below 500.
    fn update_hunger_carnivore(&mut self, env: FishEnv, w: &mut World<'_>) -> bool {
        if self.fade > 0 {
            if self.fade_to_hungry {
                self.fade += 1;
                if self.fade > 5 {
                    self.fade = 0;
                }
            } else {
                self.fade -= 1;
            }
        }
        if !env.has_aliens {
            if self.link_11c == -1 {
                self.hunger -= 1;
            }
            if self.hunger == self.hungry_at + 4 {
                self.start_fade(true);
            } else if self.hunger < -1000 {
                self.hunger = -1000;
            }
        }
        if self.state_ac < 0 && self.hunger <= 0 {
            self.die(w);
            return false;
        }
        if self.hunger < 500 {
            return if self.is_ultravore() {
                self.chase_carnivore_prey(w)
            } else if self.is_beetlemuncher() {
                self.chase_larva(w)
            } else {
                self.chase_prey(w)
            };
        }
        false
    }

    /// Prey chase (slot 84 @ `0x004d85d0`): find the nearest small guppy,
    /// steer every 3rd tick, then the bite check.
    fn chase_prey(&mut self, w: &mut World<'_>) -> bool {
        let prey = self.find_prey(w.guppies);
        let fx = (self.x + 40.0) as i32;
        let fy = (self.y + 50.0) as i32;
        if self.mode_timer >= 3 {
            let Some(pi) = prey else { return false };
            self.mode_timer = 0;
            let g = &w.guppies[pi];
            self.steer_to_prey(fx, fy, g.widget_x + 40, g.widget_y + 40);
            if self.anim_frame < 5 {
                self.anim_frame += 1;
            }
        }
        let Some(_) = prey else { return false };
        self.bite_check(w);
        true
    }

    /// Find prey (slot 85 @ `0x004eb080`): the first nearest small guppy.
    fn find_prey(&mut self, guppies: &[Fish]) -> Option<usize> {
        let mut best = 100_000_000;
        let mut found = None;
        for (i, g) in guppies.iter().enumerate() {
            let dx = (f64::from(g.widget_x + 40) - (self.x + 40.0)) as i32;
            let dy = (f64::from(g.widget_y + 40) - (self.y + 40.0)) as i32;
            let d = dx.wrapping_mul(dx).wrapping_add(dy.wrapping_mul(dy));
            if d < best && g.stage == 0 && g.state_ac < 0 && !g.dead {
                best = d;
                found = Some(i);
            }
        }
        if best < 10_000 {
            self.timer_f8 = 100;
        }
        found
    }

    fn steer_to_prey(&mut self, fx: i32, fy: i32, tx: i32, ty: i32) {
        let hungry = self.hunger <= 300;
        let (fine, cap) = if hungry { (0.05, 5.0) } else { (0.1, 4.0) };
        let (dec, inc) = if fx > tx + 8 {
            (Some(1.5), None)
        } else if fx < tx - 8 {
            (None, Some(1.5))
        } else if fx > tx + 4 {
            (Some(0.2), None)
        } else if fx < tx - 4 {
            (None, Some(0.2))
        } else if fx > tx {
            (Some(fine), None)
        } else if fx < tx {
            (None, Some(fine))
        } else {
            (None, None)
        };
        if let Some(d) = dec
            && -cap < self.vx
        {
            self.vx -= d;
        }
        if let Some(i) = inc
            && cap > self.vx
        {
            self.vx += i;
        }
        let (fd, fu, nd, nu) = if hungry {
            (1.3, 1.5, 0.5, 0.7)
        } else {
            (0.8, 1.3, 0.3, 0.5)
        };
        if fy > ty + 6 {
            if -3.0 < self.vy {
                self.vy -= fd;
            }
        } else if fy < ty - 6 {
            if 4.0 > self.vy {
                self.vy += fu;
            }
        } else if fy > ty {
            if -3.0 < self.vy {
                self.vy -= nd;
            }
        } else if fy < ty && 4.0 > self.vy {
            self.vy += nu;
        }
    }

    /// Bite check (slot 86 @ `0x004eb230`): eat the first small guppy whose
    /// box the mouth is in; otherwise open the mouth when one is near.
    fn bite_check(&mut self, w: &mut World<'_>) {
        let cx = self.x + 40.0;
        let cy = self.y + 45.0;
        for (i, g) in w.guppies.iter().enumerate() {
            if g.dead {
                continue;
            }
            let (gx, gy) = (f64::from(g.widget_x), f64::from(g.widget_y));
            let small = g.stage == 0;
            if small && gx + 10.0 < cx && cx < gx + 70.0 && gy + 22.0 < cy && cy < gy + 58.0 {
                if g.state_ac < 0 {
                    w.eaten.push(i);
                    self.eat_guppy(w, i);
                    if self.eat_timer == 0 {
                        self.eat_timer = 8;
                    }
                    return;
                }
                continue;
            }
            if self.eat_timer == 0
                && small
                && g.state_ac < 0
                && gx - 7.0 < cx
                && cx < gx + 87.0
                && gy + 10.0 < cy
                && cy < gy + 70.0
            {
                self.eat_timer = 20;
            }
        }
    }

    /// Eat (slot 77 @ `0x004f2b00`, carnivore.md#eat): chomp (1 draw when
    /// off cooldown), hunger +900 capped at 1300, then the gore burst
    /// (1 draw for the count, 2 per piece plus the effect shot's draw).
    fn eat_guppy(&mut self, w: &mut World<'_>, victim: usize) {
        if w.sample_ready(0x113, 3) {
            let chomp = if w.rng.next_range(3) == 0 {
                Sound::Chomp2
            } else {
                Sound::Chomp
            };
            w.sounds.push(chomp.into());
        }
        let was_hungry = self.looks_hungry();
        self.timer_f8 = 0;
        w.fed = true;
        self.hunger = (self.hunger + 900).min(1300);
        let (vx, vy) = (w.guppies[victim].widget_x, w.guppies[victim].widget_y);
        let n = w.rng.next_range(3) + 2;
        for _ in 0..n {
            let y = w.rng.next_range(20) as i32 + 15 + vy;
            let x = w.rng.next_range(20) as i32 + 15 + vx;
            crate::alien::add_effect_shot_with(w.shots, w.rng, x, y, 1, w.artifacts);
        }
        if was_hungry && !self.looks_hungry() {
            self.start_fade(false);
        }
    }

    /// Diamond drop (slot 81 @ `0x004d8560`): every `coin_interval` ticks.
    fn drop_diamond(&mut self, w: &mut World<'_>) {
        self.coin_timer += 1;
        if self.coin_timer < self.coin_interval {
            return;
        }
        self.coin_timer = 0;
        let mut c = Coin::new(
            self.widget_x + 5,
            self.widget_y + 10,
            crate::coin::kind::DIAMOND,
        );
        c.vy = -1.0;
        w.coins.push(c);
    }

    /// Beetle coin drop (slot 81 @ `0x004fbe80`): every `coin_interval`
    /// ticks, drop a kind 6 coin ($500). See beetlemuncher.md#coin-drop.
    fn drop_beetle_coin(&mut self, w: &mut World<'_>) {
        self.coin_timer += 1;
        if self.coin_timer < self.coin_interval {
            return;
        }
        self.coin_timer = 0;
        let mut c = Coin::new(
            self.widget_x + 5,
            self.widget_y + 10,
            crate::coin::kind::BEETLE,
        );
        c.vy = -1.0;
        w.coins.push(c);
    }

    /// Ultravore coin drop (slot 81 @ `0x004d9f90`): every `coin_interval`
    /// ticks, drop a kind-7 coin ($2000) at (wx+40, wy+90), vy −1.0.
    /// No RNG. `static`.
    fn drop_ultra_coin(&mut self, w: &mut World<'_>) {
        self.coin_timer += 1;
        if self.coin_timer < self.coin_interval {
            return;
        }
        self.coin_timer = 0;
        let mut c = Coin::new(
            self.widget_x + 40,
            self.widget_y + 90,
            crate::coin::kind::ULTRA,
        );
        c.vy = -1.0;
        w.coins.push(c);
    }

    /// Ultravore prey chase (slot 84 @ `0x004da260`): find the nearest
    /// carnivore, steer every 3rd tick, then the bite check. `static`.
    fn chase_carnivore_prey(&mut self, w: &mut World<'_>) -> bool {
        let prey = self.find_carnivore_prey(w.carnivores);
        let fx = (self.x + 80.0) as i32;
        let fy = (self.y + 100.0) as i32;
        if self.mode_timer >= 3 {
            let Some(pi) = prey else { return false };
            self.mode_timer = 0;
            let g = &w.carnivores[pi];
            self.steer_ultra_to_prey(fx, fy, g.widget_x + 40, g.widget_y + 40);
            if self.anim_frame < 5 {
                self.anim_frame += 1;
            }
        }
        let Some(_) = prey else { return false };
        self.bite_check_carnivore(w);
        true
    }

    /// The Ultravore's own steering (ultravore.md#prey-chase): tighter x
    /// bands than the Oscar's (±4/±2/0) and its own y steps.
    fn steer_ultra_to_prey(&mut self, fx: i32, fy: i32, tx: i32, ty: i32) {
        let hungry = self.hunger <= 300;
        let (fine, cap) = if hungry { (0.05, 5.0) } else { (0.1, 4.0) };
        let (dec, inc) = if fx > tx + 4 {
            (Some(1.5), None)
        } else if fx < tx - 4 {
            (None, Some(1.5))
        } else if fx > tx + 2 {
            (Some(0.2), None)
        } else if fx < tx - 2 {
            (None, Some(0.2))
        } else if fx > tx {
            (Some(fine), None)
        } else if fx < tx {
            (None, Some(fine))
        } else {
            (None, None)
        };
        if let Some(d) = dec
            && -cap < self.vx
        {
            self.vx -= d;
        }
        if let Some(i) = inc
            && cap > self.vx
        {
            self.vx += i;
        }
        let (dec, inc) = if hungry {
            if fy > ty {
                (Some(1.3), None)
            } else if fy < ty {
                (None, Some(1.3))
            } else {
                (None, None)
            }
        } else if fy > ty + 3 {
            (Some(0.8), None)
        } else if fy < ty - 3 {
            (None, Some(1.3))
        } else if fy > ty {
            (Some(0.3), None)
        } else if fy < ty {
            (None, Some(0.5))
        } else {
            (None, None)
        };
        if let Some(d) = dec
            && -3.0 < self.vy
        {
            self.vy -= d;
        }
        if let Some(i) = inc
            && 4.0 > self.vy
        {
            self.vy += i;
        }
    }

    /// Find prey (slot 85 @ `0x004eca70`): the first nearest eligible
    /// carnivore from `board+0xa4`. Filters: `+0xac < 0` (not claimed)
    /// and `+0x120 <= 0` (not in a special state). `static`.
    fn find_carnivore_prey(&mut self, carnivores: &[Fish]) -> Option<usize> {
        let mut best = 100_000_000;
        let mut found = None;
        for (i, c) in carnivores.iter().enumerate() {
            if c.dead || c.state_ac >= 0 {
                continue;
            }
            let dx = (f64::from(c.widget_x + 40) - (self.x + 80.0)) as i32;
            let dy = (f64::from(c.widget_y + 40) - (self.y + 80.0)) as i32;
            let d = dx.wrapping_mul(dx).wrapping_add(dy.wrapping_mul(dy));
            if d < best {
                best = d;
                found = Some(i);
            }
        }
        if best < 10_000 {
            self.timer_f8 = 100;
        }
        found
    }

    /// Bite check (slot 86 @ `0x004ecbf0`): two boxes around the Ultra's
    /// double-precision position. Inner 160×80 → eat, outer 220×120 →
    /// approach. `static`.
    fn bite_check_carnivore(&mut self, w: &mut World<'_>) {
        for (i, c) in w.carnivores.iter().enumerate() {
            if c.dead || c.state_ac >= 0 {
                continue;
            }
            let (cx, cy) = (f64::from(c.widget_x), f64::from(c.widget_y));
            // The Ultra's mouth (x + 80, y + 90) against boxes around the
            // carnivore's widget (ultravore.md#bite-check, traced
            // tank_4_pets). Inner: cx − 40 < ux < cx + 120, cy < uy < cy + 80.
            let (ux, uy) = (self.x + 80.0, self.y + 90.0);
            if ux < cx + 120.0 && cx - 40.0 < ux && uy < cy + 80.0 && cy < uy {
                w.carnivores_eaten.push(i);
                self.eat_carnivore(w, i);
                if self.eat_timer == 0 {
                    self.eat_timer = 8;
                }
                return;
            }
            // Outer (approach) box, only when eat_timer is 0:
            // cx − 70 < ux < cx + 150, cy − 20 < uy < cy + 100.
            if self.eat_timer == 0
                && ux < cx + 150.0
                && cx - 70.0 < ux
                && uy < cy + 100.0
                && cy - 20.0 < uy
            {
                self.eat_timer = 20;
            }
        }
    }

    /// Eat (slot 77 @ `0x004e3c60`): hunger +900 capped at 1300, chomp,
    /// gore burst (r%3+2 pieces × 2 position draws). `static`.
    fn eat_carnivore(&mut self, w: &mut World<'_>, victim: usize) {
        if w.sample_ready(0x113, 3) {
            let chomp = if w.rng.next_range(3) == 0 {
                Sound::Chomp2
            } else {
                Sound::Chomp
            };
            w.sounds.push(chomp.into());
        }
        let was_hungry = self.looks_hungry();
        self.timer_f8 = 0;
        w.fed = true;
        self.hunger = (self.hunger + 900).min(1300);
        let (vx, vy) = (w.carnivores[victim].widget_x, w.carnivores[victim].widget_y);
        let n = w.rng.next_range(3) + 2;
        for _ in 0..n {
            let y = w.rng.next_range(20) as i32 + 15 + vy;
            let x = w.rng.next_range(20) as i32 + 15 + vx;
            crate::alien::add_effect_shot_with(w.shots, w.rng, x, y, 1, w.artifacts);
        }
        if was_hungry && !self.looks_hungry() {
            self.start_fade(false);
        }
    }

    /// Gekko prey chase (slot 84 @ `0x004d73a0`): find the nearest Larva,
    /// steer every 3rd tick, then the bite check.
    /// See beetlemuncher.md#prey-chase.
    fn chase_larva(&mut self, w: &mut World<'_>) -> bool {
        let prey = self.find_larva(w.larvae);
        let fx = (self.x + 40.0) as i32;
        let fy = (self.y + 45.0) as i32;
        if self.mode_timer >= 3 {
            let Some(pi) = prey else { return false };
            self.mode_timer = 0;
            let l = &w.larvae[pi];
            self.steer_to_larva(fx, fy, l.widget_x, l.widget_y);
            if self.anim_frame < 5 {
                self.anim_frame += 1;
            }
        }
        let Some(_) = prey else { return false };
        self.bite_larva(w);
        true
    }

    /// Find prey (slot 85 @ `0x004ea3f0`): the nearest uncaught Larva,
    /// measured in widget ints from the Gekko's widget centre to the
    /// Larva's widget + 20. See beetlemuncher.md#find-prey.
    fn find_larva(&mut self, larvae: &[Larva]) -> Option<usize> {
        let (cx, cy) = (self.widget_x + 40, self.widget_y + 40);
        let mut best = 100_000_000;
        let mut found = None;
        for (i, l) in larvae.iter().enumerate() {
            if l.caught {
                continue;
            }
            let dx = l.widget_x - cx + 20;
            let dy = l.widget_y - cy + 20;
            let d = dx.wrapping_mul(dx).wrapping_add(dy.wrapping_mul(dy));
            if d < best {
                best = d;
                found = Some(i);
            }
        }
        if best < 10_000 {
            self.timer_f8 = 100;
        }
        found
    }

    /// Gekko steering (beetlemuncher.md#prey-chase): `fx`/`fy` against the
    /// Larva's widget position `lx`/`ly`. Peckish (hunger > 300) steps are
    /// 1.0/0.1/0.05 with cap 3; hungry ones 1.3/0.2/0.05 with cap 4, and the
    /// hungry y axis has a single ±1.3 step.
    fn steer_to_larva(&mut self, fx: i32, fy: i32, lx: i32, ly: i32) {
        let hungry = self.hunger <= 300;
        let (big, mid, cap) = if hungry {
            (1.3, 0.2, 4.0)
        } else {
            (1.0, 0.1, 3.0)
        };
        let dx = if fx > lx + 40 {
            -big
        } else if fx < lx + 32 {
            big
        } else if fx > lx + 38 {
            -mid
        } else if fx < lx + 34 {
            mid
        } else if fx > lx + 36 {
            -0.05
        } else if fx < lx + 36 {
            0.05
        } else {
            0.0
        };
        if (dx < 0.0 && -cap < self.vx) || (dx > 0.0 && self.vx < cap) {
            self.vx += dx;
        }
        let dy = if hungry {
            match fy.cmp(&(ly + 36)) {
                std::cmp::Ordering::Greater => -1.3,
                std::cmp::Ordering::Less => 1.3,
                std::cmp::Ordering::Equal => 0.0,
            }
        } else if fy > ly + 39 {
            -1.0
        } else if fy < ly + 33 {
            1.0
        } else if fy > ly + 36 {
            -0.5
        } else if fy < ly + 36 {
            0.5
        } else {
            0.0
        };
        if (dy < 0.0 && -cap < self.vy) || (dy > 0.0 && self.vy < cap) {
            self.vy += dy;
        }
    }

    /// Bite check (slot 86 @ `0x004ea590`): eat the first uncaught Larva
    /// whose box the Gekko's mouth is in. See beetlemuncher.md#bite-check.
    fn bite_larva(&mut self, w: &mut World<'_>) {
        // Both axes use +40 here (`0x004d7740`), unlike the chase's y + 45.
        let cx = self.x + 40.0;
        let cy = self.y + 40.0;
        for (i, l) in w.larvae.iter().enumerate() {
            if l.caught {
                continue;
            }
            let (lx, ly) = (f64::from(l.widget_x), f64::from(l.widget_y));
            if lx + 18.0 < cx && cx < lx + 54.0 && ly + 18.0 < cy && cy < ly + 54.0 {
                w.larvae_eaten.push(i);
                self.eat_larva(w);
                if self.eat_timer == 0 {
                    self.eat_timer = 8;
                }
                return;
            }
            // Mouth open when a Larva is near.
            if self.eat_timer == 0
                && lx - 4.0 < cx
                && cx < lx + 76.0
                && ly + 6.0 < cy
                && cy < ly + 66.0
            {
                self.eat_timer = 20;
            }
        }
    }

    /// Eat (slot 77 @ `0x004e1950`): hunger +700 cap 1000, chomp, no gore.
    /// See beetlemuncher.md#eat.
    fn eat_larva(&mut self, w: &mut World<'_>) {
        let was_hungry = self.looks_hungry();
        self.timer_f8 = 0;
        w.fed = true;
        if w.sample_ready(0x113, 3) {
            let chomp = if w.rng.next_range(3) == 0 {
                Sound::Chomp2
            } else {
                Sound::Chomp
            };
            w.sounds.push(chomp.into());
        }
        self.hunger = (self.hunger + 700).min(1000);
        if was_hungry && !self.looks_hungry() {
            self.start_fade(false);
        }
    }

    /// `0x004d6920`: start the hungry (true) or fed (false) colour fade.
    fn start_fade(&mut self, to_hungry: bool) {
        self.fade_to_hungry = to_hungry;
        self.fade = if to_hungry { 1 } else { 5 };
    }

    /// `0x004d6f30`: drawn with the hungry sheet.
    pub fn looks_hungry(&self) -> bool {
        self.hunger < 301 && self.fade == 0
    }

    /// Food chase (slot 84 @ `0x004d5b20`).
    fn chase_food(&mut self, w: &mut World<'_>) -> bool {
        let target = self.find_food(w.foods);
        let fx = (self.x + 40.0) as i32;
        let fy = (self.y + 40.0) as i32;
        let Some(ti) = target else {
            return false;
        };
        if self.mode_timer >= 3 {
            self.mode_timer = 0;
            let f = &w.foods[ti];
            let (tx, ty) = (f.widget_x + 20, f.widget_y + 20);
            self.steer_to(fx, fy, tx, ty);
            if self.anim_frame < 5 {
                self.anim_frame += 1;
            }
        }
        self.eat_check(w);
        true
    }

    fn steer_to(&mut self, fx: i32, fy: i32, tx: i32, ty: i32) {
        // (big, mid, cap) for x; (far_down, near_down, down_cap,
        // far_up, near_up, up_cap) for y.
        let hungry = self.hunger <= 300;
        let (big, mid, cap) = if hungry {
            (1.3, 0.2, 4.0)
        } else {
            (1.0, 0.1, 3.0)
        };
        let (fd, nd, dcap, fu, nu, ucap) = if hungry {
            (1.0, 0.5, -3.0, 1.3, 0.7, 4.0)
        } else {
            (0.6, 0.3, -2.0, 1.0, 0.5, 3.0)
        };
        let (dec, inc) = if fx > tx + 8 {
            (Some(big), None)
        } else if fx < tx - 8 {
            (None, Some(big))
        } else if fx > tx + 4 {
            (Some(mid), None)
        } else if fx < tx - 4 {
            (None, Some(mid))
        } else if fx > tx {
            (Some(0.05), None)
        } else if fx < tx {
            (None, Some(0.05))
        } else {
            (None, None)
        };
        if let Some(d) = dec
            && -cap < self.vx
        {
            self.vx -= d;
        }
        if let Some(i) = inc
            && cap > self.vx
        {
            self.vx += i;
        }
        if fy > ty + 6 {
            if dcap < self.vy {
                self.vy -= fd;
            }
        } else if fy < ty - 6 {
            if ucap > self.vy {
                self.vy += fu;
            }
        } else if fy > ty {
            if dcap < self.vy {
                self.vy -= nd;
            }
        } else if fy < ty && ucap > self.vy {
            self.vy += nu;
        }
    }

    /// Find food (slot 85 @ `0x004ef050`): the first nearest edible pellet.
    fn find_food(&mut self, foods: &[Food]) -> Option<usize> {
        let mut best = 100_000_000;
        let mut found = None;
        for (i, f) in foods.iter().enumerate() {
            let dx = (f64::from(f.widget_x + 20) - (self.x + 40.0)) as i32;
            let dy = (f64::from(f.widget_y + 20) - (self.y + 40.0)) as i32;
            let d = dx.wrapping_mul(dx).wrapping_add(dy.wrapping_mul(dy));
            if f.edible_by(self.stage, self.hunger) && d < best {
                best = d;
                found = Some(i);
            }
        }
        if best < 10_000 {
            self.timer_f8 = 100;
        }
        found
    }

    /// Eat check (slot 86 @ `0x004ef1b0`).
    fn eat_check(&mut self, w: &mut World<'_>) {
        let cx = self.x + 40.0;
        let cy = self.y + 40.0;
        let mut i = 0;
        while i < w.foods.len() {
            let f = &w.foods[i];
            let (wx, wy) = (f64::from(f.widget_x), f64::from(f.widget_y));
            let bite = wx + 35.0 > cx && wx + 5.0 < cx && wy + 35.0 > cy && wy < cy;
            if bite && f.edible_by(self.stage, self.hunger) {
                let food = w.foods.remove(i);
                if food.kind == 2 {
                    // A potion (`Fish::Eat`, pet-nostradamus.md): slurp,
                    // then the guppy goes and a nose takes its place.
                    // `AddPet(21, wx, wy)` happens right here, inside this
                    // guppy's update: 6 + 1 + 1 draws (no position draws).
                    w.play_slurp();
                    let mut nose = Fish::new_nostradamus(self.widget_x, self.widget_y, w.rng);
                    nose.count_240 = 1;
                    w.rng.next_range(5);
                    w.potions.push(nose);
                    self.dead = true;
                    self.eaten = true;
                    return;
                }
                self.eat(&food, w);
                if self.eat_timer == 0 {
                    self.eat_timer = 8;
                }
                return;
            }
            if self.eat_timer == 0
                && wx + 50.0 > cx
                && wx - 10.0 < cx
                && wy + 40.0 > cy
                && wy - 5.0 < cy
                && f.edible_by(self.stage, self.hunger)
            {
                self.eat_timer = 20;
            }
            i += 1;
        }
    }

    /// Eat (slot 77 @ `0x004f1ba0`), pellet outside Virtual Tank.
    fn eat(&mut self, food: &Food, w: &mut World<'_>) {
        let was_hungry = self.looks_hungry();
        w.play_slurp();
        self.timer_f8 = 0;
        w.fed = true;
        if food.level == 3 {
            // A star potion (food.md#guppy-hunger-and-feeding, level 3).
            match self.stage {
                0 | 1 => {
                    // Too small: it explodes, and the guppy dies.
                    if w.sample_ready(0x11d, 3) {
                        w.sounds.push(Sound::Explode.into());
                    }
                    let n = w.rng.next_range(3) + 2;
                    for _ in 0..n {
                        let k = w.rng.next_range(3) as i32 + 3;
                        let y = self.widget_y + w.rng.next_range(30) as i32 - 10;
                        let x = self.widget_x + w.rng.next_range(30) as i32 - 10;
                        crate::alien::add_effect_shot_with(w.shots, w.rng, x, y, k, w.artifacts);
                    }
                    if w.star_hints {
                        message::show(
                            w.message,
                            w.hints,
                            "Warning! Use star potions carefully!",
                            false,
                            0x1e,
                        );
                    }
                    self.die(w);
                }
                2 => {
                    self.hunger = (self.hunger + 1100).min(1400);
                    self.stage = 3;
                    if w.sample_ready(0x122, 3) {
                        w.sounds.push(Sound::Grow.into());
                    }
                }
                _ => self.hunger = (self.hunger + 1100).min(1400),
            }
            if self.dead {
                return;
            }
            // The growth check below still runs (no growth was added): a
            // well-grown guppy can go on to stage 4 (`0x004f20e7`).
            if self.growth >= self.growth_needed
                && self.growth >= 15 * self.growth_needed
                && self.stage >= 2
                && self.stage != 4
            {
                self.stage = 4;
            }
            if was_hungry && !self.looks_hungry() {
                self.start_fade(false);
            }
            return;
        }
        // Pellet levels (`0x004f1ba0`): 0 +500 cap 800 growth 1; 1 +700 cap
        // 1000 growth 2; 2 +1100 cap 1400 growth 3.
        let (gain, cap, growth) = match food.level {
            0 => (500, 800, 1),
            1 => (700, 1000, 2),
            _ => (1100, 1400, 3),
        };
        self.hunger += gain;
        if food.level == 0 && self.announces {
            self.hunger += 200;
        }
        if self.hunger > cap {
            self.hunger = cap;
        }
        self.growth += growth;
        if self.growth >= self.growth_needed {
            if self.stage < 2 {
                self.stage += 1;
                self.growth = 0;
                self.pulse_timer = 10;
                w.stage_ups.push(self.stage);
                if w.sample_ready(0x122, 3) {
                    w.sounds.push(Sound::Grow.into());
                }
            }
            if self.growth >= 15 * self.growth_needed && self.stage >= 2 && self.stage != 4 {
                self.stage = 4;
            }
        }
        if was_hungry && !self.looks_hungry() {
            self.start_fade(false);
        }
    }

    /// `Fish::PreUpdate`: countdowns. (Its emote-bubble branch needs
    /// `+0x114` > 0, which tank 1-1 guppies never set.)
    pub(crate) fn pre_update(&mut self) {
        for t in [&mut self.timer_108, &mut self.timer_10c, &mut self.timer_f8] {
            if *t != 0 {
                *t -= 1;
            }
        }
    }

    /// Animation/turn update (vtable slot 89). Spec: fish-guppy.md#drawing.
    pub(crate) fn animate(&mut self) {
        if self.facing > 0.0 && self.vx < 0.0 {
            self.turn_timer = 20;
        } else if self.facing < 0.0 && self.vx > 0.0 {
            self.turn_timer = -20;
        }
        if self.turn_timer != 0 {
            self.turn_timer -= self.turn_timer.signum();
            if self.eat_timer != 0 {
                self.eat_timer -= 1;
            }
        }
        // The Ultravore's own slot 89 drops a bite animation while it turns
        // (ultravore.md#animation).
        if self.turn_timer != 0 && self.is_ultravore() {
            self.eat_timer = 0;
        }
        if self.turn_timer > 0 {
            self.cel = 9 - self.turn_timer / 2;
        } else if self.turn_timer < 0 {
            self.cel = self.turn_timer / 2 + 9;
        } else if self.eat_timer > 0 {
            self.eat_timer -= 1;
            self.cel = 9 - self.eat_timer / 2;
        } else {
            self.swim_cycle += if self.anim_frame <= 1 { 1 } else { 2 };
            if self.swim_cycle >= 20 {
                self.swim_cycle = 0;
            }
            self.cel = self.swim_cycle / 2;
        }
        if self.pulse_timer > 0 {
            self.pulse_timer -= 1;
        }
        #[allow(clippy::float_cmp)]
        if self.vx != self.facing && self.vx != 0.0 && self.facing != 0.0 {
            self.facing = self.vx;
        }
        if self.timer_108 > 100 && self.turn_timer == 0 {
            self.cel = 4;
        }
    }

    pub(crate) fn swim_modes(&mut self, rng: &mut MtRand, global: &mut MtRand) {
        match self.mode {
            123 => {
                self.anim_frame = self.vx.abs() as i32;
                self.reroll_timer = 0;
                if self.mode_timer > 30 {
                    if self.vx.abs() > 2.0 {
                        self.vx *= 0.95;
                    }
                    if self.vy.abs() > 2.0 {
                        self.vy *= 0.95;
                    }
                }
                if self.mode_timer > 50 {
                    self.mode = rng.next_range(9) as i32 + 1;
                    self.mode_timer = 0;
                    let near_edge =
                        f64::from(self.max_x - 20) < self.x || self.x < f64::from(self.min_x + 20);
                    if near_edge || global.next_u31().is_multiple_of(3) {
                        self.vx = -self.vx;
                    }
                }
            }
            m if m > 4 => self.patrol(),
            0 => {
                if self.vy_damp_timer == 0 {
                    // A tired Walter sinks twice as fast (pet-walter.md, step 4).
                    self.vy = if self.tired >= 1 { 1.0 } else { 0.5 };
                }
                if self.mode_timer >= 40 {
                    self.mode_timer = 0;
                    // Ease vx toward 0 in 0.5 steps; |vx| == 0.5 is left alone.
                    if self.vx > 0.5 {
                        self.vx -= 0.5;
                    } else if self.vx < -0.5 {
                        self.vx += 0.5;
                    }
                    self.anim_frame = self.vx.abs() as i32;
                }
                self.y -= 0.25 / self.divisor;
            }
            1 | 2 => {
                if self.vy_damp_timer == 0 {
                    self.vy = -0.5;
                }
                if self.mode_timer >= 40 {
                    self.mode_timer = 0;
                    let target = if self.mode == 1 { 1.0 } else { -1.0 };
                    if self.vx > target {
                        self.vx -= 1.0;
                    } else if self.vx < target {
                        self.vx += 1.0;
                    }
                    self.anim_frame = self.vx.abs() as i32;
                }
                self.y -= 0.5 / self.divisor;
            }
            3 | 4 => {
                if self.mode_timer >= 40 {
                    self.mode_timer = 0;
                    let target = if self.mode == 3 { -1.0 } else { 1.0 };
                    if self.vx > target {
                        self.vx -= 1.0;
                    } else if self.vx < target {
                        self.vx += 1.0;
                    }
                    if self.vy > 3.0 {
                        self.vy -= 1.0;
                    } else if self.vy < 3.0 {
                        self.vy += 1.0;
                    }
                    if self.anim_frame > 4 {
                        self.anim_frame -= 1;
                    } else if self.vy < 4.0 {
                        self.anim_frame += 1;
                    }
                }
                if self.y > 240.0 {
                    self.mode = 0;
                }
            }
            _ => {}
        }
    }

    /// Modes 5–9.
    fn patrol(&mut self) {
        if self.vy_damp_timer == 0 {
            self.vy = if self.y < 115.0 { -0.1 } else { -0.5 };
        }
        if self.mode_timer < 40 {
            return;
        }
        self.mode_timer = 0;
        // Accelerate along the patrol direction, harder while still moving
        // against it.
        match self.patrol_dir {
            1 => {
                self.vx += if self.vx < 0.0 { 2.0 } else { 1.0 };
                self.anim_frame = self.vx.abs() as i32;
                if self.x > 250.0 {
                    self.patrol_dir = -1;
                    self.vx -= 2.0;
                }
            }
            -1 => {
                self.vx -= if self.vx > 0.0 { 2.0 } else { 1.0 };
                self.anim_frame = self.vx.abs() as i32;
                if self.x < 175.0 {
                    self.patrol_dir = 1;
                    self.vx += 2.0;
                }
            }
            _ => {}
        }
    }

    pub(crate) fn damping_timers(&mut self) {
        if self.vy_damp_timer != 0 {
            self.vy *= 0.9;
            self.vy_damp_timer -= 1;
        }
        if self.push_timer != 0 {
            self.push *= 0.9;
            self.push_timer -= 1;
            self.x += self.push;
            // A punched Presto pet turns back into Presto once the timer is
            // below 41 (pet-presto.md#update-0x004f7ad0-id-19).
            if self.presto && self.kind != FishKind::Presto && self.push_timer < 41 {
                self.recharge = 0;
                self.reverting = true;
                // The update returns here: the rest (drift, clamp, move,
                // widget) doesn't run. Undo the steps the callers chain
                // after this one by saving the state they'd change.
                self.revert_state = Some((
                    self.x,
                    self.y,
                    self.vx,
                    self.vy,
                    self.widget_x,
                    self.widget_y,
                ));
            }
        }
        if self.misc_timer > 0 {
            self.misc_timer -= 1;
        }
    }

    /// Exact-equality buckets on vx (reproduced deliberately).
    pub(crate) fn drift_by_vx_bucket(&mut self) {
        #[allow(clippy::float_cmp)]
        {
            if self.vx == 0.0 {
                self.y += 1.0 / self.divisor;
            }
            if self.vx == 1.0 {
                self.y += 0.75 / self.divisor;
            }
            if self.vx == 2.0 {
                self.y += 0.5 / self.divisor;
            }
            if self.vx == 3.0 {
                self.y += 0.25 / self.divisor;
            }
        }
    }

    fn clamp_and_bubbles(&mut self, rng: &mut MtRand) {
        if f64::from(self.max_x) < self.x {
            self.x = f64::from(self.max_x);
        }
        if self.x < f64::from(self.min_x) {
            self.x = f64::from(self.min_x);
        }
        if f64::from(self.floor_y) < self.y {
            self.y = f64::from(self.floor_y);
        }
        if self.vy_damp_timer > 0 && self.vy > 0.0 {
            // Bubble emission while rising out of a startle; positions only
            // feed the (cosmetic) bubble system but the RNG draws matter.
            if self.vy_damp_timer > 30 {
                let n = if self.vy_damp_timer > 40 { 1 } else { 2 };
                if rng.next_u31().is_multiple_of(n) {
                    self.emit_bubbles(rng);
                }
            }
        } else if self.y < f64::from(self.ceil_y) {
            self.y = f64::from(self.ceil_y);
        }
    }

    fn emit_bubbles(&mut self, rng: &mut MtRand) {
        if self.stage == 0 {
            if rng.next_u31() & 1 != 0 {
                return;
            }
            rng.next_range(30);
            rng.next_range(30);
        } else if self.is_ultravore() {
            // Type 6 (Ultravore): 3 bubbles, 6 position draws
            // (ultravore.md#per-tick-update). `static`.
            rng.next_range(120);
            rng.next_range(120);
            rng.next_range(80);
            rng.next_range(80);
            rng.next_range(80);
            rng.next_range(80);
        } else {
            // Other stage ≠ 0 fish: 2 bubbles, 4 position draws.
            rng.next_range(60);
            rng.next_range(60);
            rng.next_range(40);
            rng.next_range(40);
        }
    }

    pub(crate) fn edge_steer(&mut self) {
        if f64::from(self.max_x - 5) < self.x && self.vx > 0.1 {
            self.vx -= 0.1;
        }
        if self.x < 15.0 && self.vx < -0.1 {
            self.vx += 0.1;
        }
    }
}

/// `DeadFish` (type 0x1b, list `board+0x98`): a dead guppy rolling over,
/// sinking and fading (`fish-guppy.md#dead-fish`). Cosmetic: no RNG.
#[derive(Debug, Clone, PartialEq)]
pub struct DeadFish {
    pub x: f64,
    pub y: f64,
    pub vx: f64,
    pub vy: f64,
    pub divisor: f64,
    /// `+0x1a4`: the guppy's stage (the sprite row).
    pub kind: i32,
    /// `+0x158`: faces right (the art is mirrored).
    pub facing_right: bool,
    /// `+0x18c`
    pub cel: i32,
    /// `+0x190`
    pub turn: i32,
    /// `+0x198`, 0..=1
    pub alpha: f64,
    /// `+0x1a0`: counts down from 125; removed below 1.
    pub life: i32,
    pub widget_x: i32,
    pub widget_y: i32,
    /// The owner's type-1 shadow y (`410 + rand(5)`), kept by a kind-8/9
    /// corpse (`sim/board.md#shadows`). Unused for guppy corpses, whose
    /// shadow follows them.
    pub shadow_y: i32,
    /// It kept a shadow from its owner (`+0x94`; none when the board held
    /// 40 shadows as the owner was made, `sim/board.md#shadows`).
    pub shadow: bool,
}

impl DeadFish {
    /// Angie's revival finished this update (counter run down from 10).
    pub fn revive_due(&self) -> bool {
        self.turn < 1 && self.life >= 1
    }

    /// `DeadFish::DeadFish` (`0x004eed20`) from a dying guppy.
    pub fn from_fish(f: &Fish) -> Self {
        // `Fish::Die` passes the position as ints.
        let (x, y) = (f64::from(f.x as i32), f64::from(f.y as i32));
        let vy = if y >= 115.0 && f.vy >= -3.0 {
            f.vy - 2.0
        } else {
            f.vy - 1.0
        };
        DeadFish {
            x,
            y,
            vx: f.vx,
            vy,
            divisor: f.divisor,
            kind: f.stage,
            facing_right: f.vx > 0.0,
            cel: 0,
            turn: 100,
            alpha: 1.0,
            life: 125,
            widget_x: x as i32,
            widget_y: y as i32,
            shadow_y: 410,
            shadow: true,
        }
    }

    /// A starved Starcatcher's corpse (`0x004f3c60`): kind 8, vy 0 (then
    /// AddDeadFish's start rule).
    pub fn starcatcher(s: &crate::starcatcher::Starcatcher) -> Self {
        let (x, y) = (f64::from(s.x as i32), f64::from(s.y as i32));
        let vy = if y >= 115.0 { -2.0 } else { -1.0 };
        DeadFish {
            x,
            y,
            vx: s.vx,
            vy,
            divisor: s.divisor,
            kind: 8,
            facing_right: s.vx > 0.0,
            cel: 0,
            turn: 100,
            alpha: 1.0,
            life: 125,
            widget_x: x as i32,
            widget_y: y as i32,
            shadow_y: s.shadow_y,
            shadow: true,
        }
    }

    /// A starved Guppycruncher's corpse: kind 9, same path as Starcatcher.
    pub fn guppycruncher(g: &crate::guppycruncher::Guppycruncher) -> Self {
        let (x, y) = (f64::from(g.x as i32), f64::from(g.y as i32));
        let vy = if y >= 115.0 { -2.0 } else { -1.0 };
        DeadFish {
            x,
            y,
            vx: g.vx,
            vy,
            divisor: g.divisor,
            kind: 9,
            facing_right: g.vx > 0.0,
            cel: 0,
            turn: 100,
            alpha: 1.0,
            life: 125,
            widget_x: x as i32,
            widget_y: y as i32,
            shadow_y: g.shadow_y,
            shadow: true,
        }
    }

    /// A dead Breeder's corpse: kind = stage + 10. `static`.
    pub fn breeder(br: &crate::breeder::Breeder) -> Self {
        let (x, y) = (f64::from(br.x as i32), f64::from(br.y as i32));
        let vy = if y >= 115.0 { -2.0 } else { -1.0 };
        DeadFish {
            x,
            y,
            vx: br.vx,
            vy,
            divisor: br.divisor,
            kind: br.stage + 10,
            facing_right: br.vx > 0.0,
            cel: 0,
            turn: 100,
            alpha: 1.0,
            life: 125,
            widget_x: x as i32,
            widget_y: y as i32,
            shadow_y: br.shadow_y,
            shadow: br.shadow,
        }
    }

    /// `DeadFish::Update` (`0x004f64e0`), unpaused ticks. Returns false
    /// when it's gone.
    pub fn update(&mut self) -> bool {
        if (0..=10).contains(&self.turn) {
            self.turn -= 1;
            self.cel = self.turn;
            if self.turn == 10 {
                self.turn = 10;
            }
        } else {
            self.cel = match self.life {
                l if l > 105 => 9 - (l - 106) / 2,
                // Kinds 8/9 use only the first rule (fish-guppy.md#dead-fish).
                _ if matches!(self.kind, 8 | 9) => 9,
                103 | 104 => 8,
                101 | 102 => 7,
                l if l > 100 => 9,
                _ => 6,
            };
        }
        if self.life < 105 {
            self.alpha = (self.alpha - 0.02).max(0.0);
        }
        if self.life < 1 {
            return false;
        }
        // Angie's revival ran out (pet-angie.md#the-revival): the board
        // re-creates the fish; the caller sees `revive()`.
        if self.turn < 1 {
            return false;
        }
        // Kind 6 (Ultravore) counts its life below y 300 and clamps at
        // 310 (ultravore.md#death). Kinds 8 and 9 (Starcatcher,
        // Guppycruncher) count below y 365 (starcatcher.md,
        // guppycruncher.md#starvation). `static` for kind 6.
        let floor = match self.kind {
            6 => 300.0,
            8 | 9 => 365.0,
            _ => 370.0,
        };
        if self.y > floor || self.life > 105 {
            self.life -= 1;
        }
        if self.vx > 0.0 {
            self.vx = (self.vx - 0.03).max(0.0);
        } else if self.vx < 0.0 {
            self.vx = (self.vx + 0.03).min(0.0);
        }
        if self.vy < 2.0 {
            self.vy += 0.05;
        }
        self.y += self.vy / self.divisor;
        self.x += self.vx / self.divisor;
        let max_y = match self.kind {
            6 => 310.0,
            8 | 9 => 370.0,
            _ => 380.0,
        };
        self.y = self.y.clamp(85.0, max_y);
        self.x = self.x.clamp(10.0, 540.0);
        self.widget_x = self.x as i32;
        self.widget_y = self.y as i32;
        true
    }
}
