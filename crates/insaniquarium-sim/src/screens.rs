//! The title, Help/Instructions, story and ending screens: their state and
//! per-tick logic. Specs: `docs/re/screens/title-screen.md`,
//! `docs/re/screens/help-screen.md`, `docs/re/screens/story-screens.md`.
//!
//! None of them touch the level's RNG streams. Their BubbleMgrs draw from
//! the global stream; they aren't modelled (see the specs' Deviations).

use sexy_core::rand::MtRand;

use crate::profile::Profile;

/// `IMAGE_LOADERBAR`'s width: the bar's full width (`+0x98`).
pub const BAR_WIDTH: i32 = 250;
/// Stinky's x before the bar fills (`+0xc4`).
pub const STINKY_X0: i32 = 160;
/// Stinky isn't drawn from here on (title-screen.md#draw, step 4).
pub const STINKY_HIDE_X: i32 = 510;
/// Ticks of the Loading → Click Here To Play crossfade.
pub const CROSSFADE: i32 = 8;

/// `Sexy::TitleScreen` (`title-screen.md#fields`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TitleScreen {
    /// `+0x94`: bar fill width, px.
    pub width: i32,
    /// `+0x9c`: fill speed, px per tick.
    pub speed: i32,
    /// `+0xa1`: loading finished; the play link is shown.
    pub finished: bool,
    /// `+0xc4`: Stinky's x.
    pub stinky_x: i32,
    /// `+0xcc`: Stinky's step counter (his cel is `counter / 4 % 10`).
    pub steps: i32,
    /// `+0xd0`: crossfade ticks left.
    pub fade: i32,
}

impl Default for TitleScreen {
    fn default() -> Self {
        TitleScreen {
            width: 0,
            speed: 0,
            finished: false,
            stinky_x: STINKY_X0,
            steps: 0,
            fade: 0,
        }
    }
}

impl TitleScreen {
    /// `TitleScreen::Update` (`0x0051a7f0`). `progress` is the load
    /// fraction (0..=1) and `loaded` the loading-done flag. No RNG.
    pub fn update(&mut self, progress: f64, loaded: bool, screen_width: i32) {
        if self.fade > 0 {
            self.fade -= 1;
        }
        let target = (f64::from(BAR_WIDTH) * progress.clamp(0.0, 1.0)) as i32;
        if self.width < target {
            self.speed = (self.speed + 1).min(3);
            self.width += self.speed;
            self.steps += 1;
            self.stinky_x = STINKY_X0 + self.width;
            if self.width > BAR_WIDTH {
                self.width = BAR_WIDTH;
                self.speed -= 1;
            }
        } else if !self.finished {
            if loaded {
                self.finished = true;
                self.fade = CROSSFADE;
            }
        } else if self.stinky_x < screen_width {
            self.speed = (self.speed + 1).min(3);
            self.stinky_x += self.speed;
            self.steps += 1;
        }
    }
}

/// Help pages: 0 is Instructions, 1..=8 are Help (`help-screen.md`).
pub const HELP_PAGES: i32 = 8;

/// `Sexy::HelpScreen`: the Instructions page before tank 1 levels 1–3, or
/// the eight Help pages.
#[derive(Debug, Clone)]
pub struct HelpScreen {
    pub instructions: bool,
    /// `+0xa4`: 0 for Instructions, 1..=8 for Help.
    pub page: i32,
    /// The widget update counter (the demos animate from it).
    pub counter: i32,
    /// Instructions: the streams the level will start with.
    pub streams: Option<(MtRand, MtRand)>,
    /// Help opened from the tank's Options: the board behind it ("Back to
    /// Game" uncovers it).
    pub behind: Option<Box<crate::board::Board>>,
}

impl HelpScreen {
    pub fn instructions(rng: MtRand, global_rng: MtRand) -> Self {
        HelpScreen {
            instructions: true,
            page: 0,
            counter: 0,
            streams: Some((rng, global_rng)),
            behind: None,
        }
    }

    pub fn help(behind: Option<Box<crate::board::Board>>) -> Self {
        HelpScreen {
            instructions: false,
            page: 1,
            counter: 0,
            streams: None,
            behind,
        }
    }

    /// Next (id 2): after 8 comes 1.
    pub fn next(&mut self) {
        self.page = self.page % HELP_PAGES + 1;
    }

    /// Previous (id 3): before 1 comes 8.
    pub fn previous(&mut self) {
        self.page = (self.page + HELP_PAGES - 2) % HELP_PAGES + 1;
    }
}

/// Story pages (`story-screens.md#pages`).
pub const STORY_PAGES: i32 = 33;
/// Cyrax's page: unlocked by `profile+0x80`, not a bit.
pub const CYRAX_PAGE: i32 = 32;

/// `UnlockStoryPage`'s tier lists (`story-screens.md#page-choice`).
pub const STORY_TIERS: [[i32; 8]; 4] = [
    [0, 1, 2, 3, 4, 20, 24, 25],
    [5, 6, 7, 8, 9, 21, 26, 27],
    [10, 11, 12, 13, 14, 22, 28, 29],
    [15, 16, 17, 18, 19, 23, 30, 31],
];

/// What [`unlock_story_page`] chose.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Unlocked {
    /// The page to open; `None` for the last page viewed.
    pub page: Option<i32>,
    /// The profile changed and is saved.
    pub save: bool,
}

/// Is story page `page` unlocked?
pub fn story_page_unlocked(p: &Profile, page: i32) -> bool {
    match page {
        CYRAX_PAGE => p.story_page_32 == 1,
        0..=31 => p.story_pages & (1 << page) != 0,
        _ => false,
    }
}

/// `Profile::UnlockStoryPage(tier)` (`0x00552e50`) without opening the
/// screen. Random choices draw from the global stream.
pub fn unlock_story_page(p: &mut Profile, tier: i32, global_rng: &mut MtRand) -> Unlocked {
    if p.story_pages == u32::MAX {
        if p.story_page_32 == 0 && p.bonus_purchases > 5 {
            p.story_page_32 = 1;
            return Unlocked {
                page: Some(CYRAX_PAGE),
                save: true,
            };
        }
        let n = if p.story_page_32 == 1 { 33 } else { 32 };
        return Unlocked {
            page: Some((global_rng.next_u31() % n) as i32),
            save: false,
        };
    }
    let Some(list) = usize::try_from(tier - 1)
        .ok()
        .and_then(|t| STORY_TIERS.get(t))
    else {
        return Unlocked {
            page: None,
            save: false,
        };
    };
    let eligible = |page: i32| !(20..=23).contains(&page) || p.pets[page as usize];
    if let Some(&page) = list
        .iter()
        .find(|&&page| p.story_pages & (1 << page) == 0 && eligible(page))
    {
        p.story_pages |= 1 << page;
        return Unlocked {
            page: Some(page),
            save: true,
        };
    }
    let seen: Vec<i32> = list
        .iter()
        .copied()
        .filter(|&page| p.story_pages & (1 << page) != 0)
        .collect();
    let page = if seen.is_empty() {
        list[0]
    } else {
        seen[(global_rng.next_u31() % seen.len() as u32) as usize]
    };
    Unlocked {
        page: Some(page),
        save: false,
    }
}

/// `Sexy::StoryScreen`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoryScreen {
    pub page: i32,
    pub counter: i32,
}

impl StoryScreen {
    /// The ctor: a page outside 0..=32 becomes `last`, then
    /// `0x0052e9d0(0)` moves forward to an unlocked page.
    pub fn new(p: &Profile, page: Option<i32>, last: i32) -> Self {
        let page = page
            .filter(|pg| (0..STORY_PAGES).contains(pg))
            .unwrap_or(last);
        let mut s = StoryScreen { page, counter: 0 };
        s.step(p, 0);
        s
    }

    /// `0x0052e9d0(dir)`: move by `dir` (mod 33) until the page is unlocked.
    /// With no page unlocked, the page stays.
    pub fn step(&mut self, p: &Profile, dir: i32) {
        let d = if dir < 0 { -1 } else { 1 };
        let mut page = (self.page + dir).rem_euclid(STORY_PAGES);
        for _ in 0..STORY_PAGES {
            if story_page_unlocked(p, page) {
                self.page = page;
                return;
            }
            page = (page + d).rem_euclid(STORY_PAGES);
        }
    }

    /// Previous/Next show with at least 2 story bits set.
    pub fn can_browse(p: &Profile) -> bool {
        p.story_pages.count_ones() >= 2
    }
}

/// The ending's end tick (`0x5e907c` = 35 × 12 + 7225).
pub const INTERLUDE_END: i32 = 35 * 12 + 7225;
/// The tick the Lullaby takes over.
pub const LULLABY_AT: i32 = 3000;

/// `Sexy::InterludeScreen`: the ending after 5-1.
#[derive(Debug, Clone, PartialEq)]
pub struct InterludeScreen {
    /// `+0xa4`: ticks, stopping at [`INTERLUDE_END`].
    pub counter: i32,
    /// `+0xb4`: grows by 0.01 per tick up to 1 (Amp's pulse).
    pub fade: f32,
    /// Pets lost in the boss fight (`0x005e8fe0[]`), in id order.
    pub lost: Vec<i32>,
}

impl InterludeScreen {
    pub fn new(lost: Vec<i32>) -> Self {
        InterludeScreen {
            counter: 0,
            fade: 0.0,
            lost,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn title_fill_ramps_to_3_and_stinky_rides_the_front() {
        let mut t = TitleScreen::default();
        t.update(1.0, true, 640);
        t.update(1.0, true, 640);
        t.update(1.0, true, 640);
        t.update(1.0, true, 640);
        assert_eq!((t.width, t.speed), (1 + 2 + 3 + 3, 3));
        assert_eq!(t.stinky_x, STINKY_X0 + t.width);
        while t.width < BAR_WIDTH {
            t.update(1.0, true, 640);
        }
        assert!(!t.finished);
        t.update(1.0, true, 640);
        assert!(t.finished);
        assert_eq!(t.fade, CROSSFADE);
        let x = t.stinky_x;
        t.update(1.0, true, 640);
        assert!(t.stinky_x > x);
    }

    #[test]
    fn help_pages_wrap() {
        let mut h = HelpScreen::help(None);
        h.previous();
        assert_eq!(h.page, 8);
        h.next();
        assert_eq!(h.page, 1);
        for _ in 0..8 {
            h.next();
        }
        assert_eq!(h.page, 1);
    }

    #[test]
    fn story_unlocks_tier_pages_in_order_and_skips_unowned_bonus_pets() {
        let mut p = Profile::default();
        let mut rng = MtRand::new(1);
        let mut got = Vec::new();
        for _ in 0..7 {
            got.push(unlock_story_page(&mut p, 1, &mut rng).page.unwrap());
        }
        // Brinkley (20) isn't owned: the aliens come next, then repeats.
        assert_eq!(&got[..7], &[0, 1, 2, 3, 4, 24, 25]);
        assert!(!story_page_unlocked(&p, 20));
        p.pets[20] = true;
        assert_eq!(unlock_story_page(&mut p, 1, &mut rng).page, Some(20));
        assert_eq!(unlock_story_page(&mut p, -1, &mut rng).page, None);
    }

    #[test]
    fn story_steps_over_locked_pages() {
        let mut p = Profile {
            story_pages: (1 << 3) | (1 << 30),
            ..Profile::default()
        };
        let mut s = StoryScreen::new(&p, Some(5), 0);
        assert_eq!(s.page, 30);
        s.step(&p, 1);
        assert_eq!(s.page, 3);
        s.step(&p, -1);
        assert_eq!(s.page, 30);
        p.story_page_32 = 1;
        s.step(&p, 1);
        assert_eq!(s.page, 32);
    }
}
