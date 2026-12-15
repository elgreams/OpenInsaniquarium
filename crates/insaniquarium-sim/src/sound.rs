//! Sound events the sim emits for the frontend. The sim decides *which*
//! sample plays (variant choice consumes RNG, so it must happen in the sim);
//! the app only plays them. Names are the `resources.xml` sound ids.

/// One sample to play this tick.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sound {
    DropFood,
    Slurp,
    Slurp2,
    Slurp3,
    Points,
    Points2,
    Points3,
    Points4,
    Splash,
    Splash2,
    Splash3,
    Buy,
    Grow,
    Die,
    Buzzer,
    Awooga,
    Roar,
    Roar2,
    Roar3,
    Zap,
    Zzam,
    Ricochet,
    Hit,
    Chomp,
    Chomp2,
    Explode,
    Explosion1,
    Diamond,
    Hatch,
    Bubbles,
    NikoOpen,
    NikoClose,
    Pearl,
    Punch,
    Baby,
    Fart,
    Fart2,
    Sing,
    Unleash,
    Sonar,
    Heal,
    Eel1,
    Eel2,
    Eel3,
    TapGlass,
    Treasure,
    Sfx,
    Guffaw,
    Missle,
    Interfer,
    /// `SOUND_SPLASHBIG` (`0x140`): Ultravore purchase splash. `static`
    /// (the spec cites `0x13c` but that is SONAR; `0x140` is from the
    /// alphabetical manifest order: SPLASH3 `0x13f` < SPLASHBIG < TAPGLASS
    /// `0x141`).
    SplashBig,
    /// `SOUND_RATTLE` (`0x131`): the Bilaterus's spawn and flips. `static`
    /// (alphabetical manifest order: PUNCH `0x130` < RATTLE < RICOCHET
    /// `0x132`).
    Rattle,
    /// `SOUND_EVILLAFF` (`0x11c`): the hatch screen's boss reveal after 4-5
    /// (`hatch-screen.md#4`, `static`).
    EvilLaff,
    /// `SOUND_BONUSCOLLECT` (`0x10f`): a treasure shell in a bonus round
    /// (bonus-round.md#clicks-and-the-chain, `static`).
    BonusCollect,
}

impl Sound {
    /// The original's sample id (`0x105` + the sound's index in the
    /// manifest's `<Sound>` order; `sound-ids` in `assets/overview.md`).
    pub fn sample_id(self) -> usize {
        match self {
            Sound::Awooga => 0x106,
            Sound::Bubbles => 0x110,
            Sound::Buy => 0x111,
            Sound::Buzzer => 0x112,
            Sound::Chomp => 0x113,
            Sound::Chomp2 => 0x114,
            Sound::Diamond => 0x116,
            Sound::Die => 0x117,
            Sound::DropFood => 0x118,
            Sound::Explode => 0x11d,
            Sound::Explosion1 => 0x11e,
            Sound::Grow => 0x122,
            Sound::Hatch => 0x124,
            Sound::Hit => 0x126,
            Sound::Points => 0x12c,
            Sound::Points2 => 0x12d,
            Sound::Points3 => 0x12e,
            Sound::Points4 => 0x12f,
            Sound::Ricochet => 0x132,
            Sound::Roar => 0x133,
            Sound::Roar2 => 0x134,
            Sound::Roar3 => 0x135,
            Sound::Slurp => 0x138,
            Sound::Slurp2 => 0x139,
            Sound::Slurp3 => 0x13a,
            Sound::Splash => 0x13d,
            Sound::Splash2 => 0x13e,
            Sound::Splash3 => 0x13f,
            Sound::Zap => 0x144,
            Sound::Zzam => 0x145,
            Sound::NikoOpen => 0x129,
            Sound::NikoClose => 0x12a,
            Sound::Pearl => 0x12b,
            Sound::Punch => 0x130,
            Sound::Baby => 0x108,
            Sound::Fart => 0x120,
            Sound::Fart2 => 0x121,
            Sound::Sing => 0x137,
            Sound::Unleash => 0x143,
            Sound::Sonar => 0x13c,
            Sound::Heal => 0x125,
            Sound::Eel1 => 0x119,
            Sound::Eel2 => 0x11a,
            Sound::Eel3 => 0x11b,
            Sound::TapGlass => 0x141,
            Sound::Treasure => 0x142,
            Sound::Sfx => 0x136,
            Sound::Guffaw => 0x123,
            Sound::Missle => 0x128,
            Sound::Interfer => 0x127,
            Sound::SplashBig => 0x140,
            Sound::Rattle => 0x131,
            Sound::EvilLaff => 0x11c,
            Sound::BonusCollect => 0x10f,
        }
    }

    /// The original's per-sample cooldown slot this sound stamps
    /// (`board+0x1a4`; `presentation-capture.md#sound-effects`): variants
    /// share their family's slot, and sounds that bypass the table (splash,
    /// arrival roar, hatch) have none.
    pub fn throttle_slot(self) -> Option<usize> {
        match self {
            Sound::Slurp | Sound::Slurp2 | Sound::Slurp3 => Some(0x138),
            Sound::Points | Sound::Points2 | Sound::Points3 | Sound::Points4 => Some(0x12c),
            Sound::Chomp | Sound::Chomp2 => Some(0x113),
            // The glass tap plays through the app, not the board's table
            // (pet-presto.md#how-a-right-click-reaches-him).
            Sound::Splash
            | Sound::Splash2
            | Sound::Splash3
            | Sound::Roar
            | Sound::Roar2
            | Sound::Roar3
            | Sound::Hatch
            | Sound::EvilLaff
            | Sound::TapGlass
            | Sound::Guffaw
            | Sound::Interfer
            | Sound::SplashBig
            | Sound::BonusCollect => None,
            s => Some(s.sample_id()),
        }
    }

    /// Resource id in `resources.xml`.
    pub fn id(self) -> &'static str {
        match self {
            Sound::DropFood => "SOUND_DROPFOOD",
            Sound::Slurp => "SOUND_SLURP",
            Sound::Slurp2 => "SOUND_SLURP2",
            Sound::Slurp3 => "SOUND_SLURP3",
            Sound::Points => "SOUND_POINTS",
            Sound::Points2 => "SOUND_POINTS2",
            Sound::Points3 => "SOUND_POINTS3",
            Sound::Points4 => "SOUND_POINTS4",
            Sound::Splash => "SOUND_SPLASH",
            Sound::Splash2 => "SOUND_SPLASH2",
            Sound::Splash3 => "SOUND_SPLASH3",
            Sound::Buy => "SOUND_BUY",
            Sound::Grow => "SOUND_GROW",
            Sound::Die => "SOUND_DIE",
            Sound::Buzzer => "SOUND_BUZZER",
            Sound::Awooga => "SOUND_AWOOGA",
            Sound::Roar => "SOUND_ROAR",
            Sound::Roar2 => "SOUND_ROAR2",
            Sound::Roar3 => "SOUND_ROAR3",
            Sound::Zap => "SOUND_ZAP",
            Sound::Zzam => "SOUND_ZZAM",
            Sound::Ricochet => "SOUND_RICOCHET",
            Sound::Hit => "SOUND_HIT",
            Sound::Chomp => "SOUND_CHOMP",
            Sound::Chomp2 => "SOUND_CHOMP2",
            Sound::Explode => "SOUND_EXPLODE",
            Sound::Explosion1 => "SOUND_EXPLOSION1",
            Sound::Diamond => "SOUND_DIAMOND",
            Sound::Hatch => "SOUND_HATCH",
            Sound::Bubbles => "SOUND_BUBBLES",
            Sound::NikoOpen => "SOUND_NIKOOPEN",
            Sound::NikoClose => "SOUND_NIKOCLOSE",
            Sound::Pearl => "SOUND_PEARL",
            Sound::Punch => "SOUND_PUNCH",
            Sound::Baby => "SOUND_BABY",
            Sound::Fart => "SOUND_FART",
            Sound::Fart2 => "SOUND_FART2",
            Sound::Sing => "SOUND_SING",
            Sound::Unleash => "SOUND_UNLEASH",
            Sound::Sonar => "SOUND_SONAR",
            Sound::Heal => "SOUND_HEAL",
            Sound::Eel1 => "SOUND_EEL1",
            Sound::Eel2 => "SOUND_EEL2",
            Sound::Eel3 => "SOUND_EEL3",
            Sound::TapGlass => "SOUND_TAPGLASS",
            Sound::Treasure => "SOUND_TREASURE",
            Sound::Sfx => "SOUND_SFX",
            Sound::Guffaw => "SOUND_GUFFAW",
            Sound::Missle => "SOUND_MISSLE",
            Sound::Interfer => "SOUND_INTERFER",
            Sound::SplashBig => "SOUND_SPLASHBIG",
            Sound::Rattle => "SOUND_RATTLE",
            Sound::EvilLaff => "SOUND_EVILLAFF",
            Sound::BonusCollect => "SOUND_BONUSCOLLECT",
        }
    }

    /// Slurp variant for `r = Next() % 5` (`0x005384c0`).
    pub fn slurp(r: u32) -> Sound {
        match r {
            0 => Sound::Slurp3,
            1 => Sound::Slurp2,
            _ => Sound::Slurp,
        }
    }

    /// Coin "points" variant for `r = Next() & 3` (`0x005383d0`).
    pub fn points(r: u32) -> Sound {
        match r {
            1 => Sound::Points2,
            2 => Sound::Points3,
            3 => Sound::Points4,
            _ => Sound::Points,
        }
    }

    /// Splash variant for `r = Next() % 3` (`0x00538360`).
    pub fn splash(r: u32) -> Sound {
        match r {
            0 => Sound::Splash,
            1 => Sound::Splash2,
            _ => Sound::Splash3,
        }
    }
}

/// One sound event: a sample and its volume (1.0 = the sample's own level).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Played {
    pub sound: Sound,
    pub volume: f64,
}

/// Music changes the board asks for (`assets/music.md`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Music {
    /// `PlayAlienMusic` (`0x0054c480`): fade the tank song out, start the
    /// alien song.
    Alien,
    /// `PlayTankMusic(1)` (`0x0054c390`): fade back to the tank song.
    Tank,
    /// Countdown 1 (`0x0054b1a0(1, 1, 0)`): the alien song jumps to its
    /// order 1 (the fight section) at full volume.
    AlienFight,
}

impl From<Sound> for Played {
    fn from(sound: Sound) -> Self {
        Played { sound, volume: 1.0 }
    }
}
