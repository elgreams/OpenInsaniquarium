//! The Adventure flow across screens: a tank level, then the hatch screen,
//! then the next level. Owns the profile and carries the RNG streams from
//! one screen to the next (`docs/re/screens/hatch-screen.md`).

use sexy_core::rand::MtRand;

use crate::board::{Board, Input};
use crate::bonus::{BonusInput, BonusOutcome, BonusScreen};
use crate::hatch::{Hatch, HatchOut};
use crate::music::MusicState;
use crate::pet_screen::{PetInput, PetOutcome, PetScreen};
use crate::profile::Profile;
use crate::screens::{
    HelpScreen, INTERLUDE_END, InterludeScreen, LULLABY_AT, StoryScreen, TitleScreen,
};

#[derive(Debug, Clone)]
pub enum Screen {
    Tank(Box<Board>),
    /// The hatch screen and the streams it keeps drawing from.
    Hatch(Box<HatchScreen>),
    /// The bonus screen after a bonus round (`bonus-screen.md`). No RNG:
    /// the streams wait here.
    Bonus(Box<BonusScreenState>),
    /// Choosing pets for the next level (`pet-screen.md`). No RNG: the
    /// streams wait here for `StartLevel`.
    Pets(Box<PetsScreen>),
    /// The main menu (`screens/game-selector.md`).
    Menu(MenuScreen),
    /// The title / loading screen (`screens/title-screen.md`).
    Title(TitleScreen),
    /// Instructions or Help (`screens/help-screen.md`).
    Help(Box<HelpScreen>),
    /// A story page (`screens/story-screens.md#story-screen`).
    Story(StoryScreen),
    /// The ending after 5-1 (`screens/story-screens.md#interlude-the-ending`).
    Interlude(Box<InterludeScreen>),
}

/// Main-menu buttons the preview acts on (`game-selector.md#buttons`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MenuButton {
    Adventure,
    Help,
    Quit,
}

/// Main-menu state. The menu draws nothing from the sim's RNG streams
/// (game-selector.md#deviations).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MenuScreen {
    /// "Stop the insanity?" is up (dialog 0x0b).
    pub quit_confirm: bool,
}

/// Inputs to the main menu and the end card.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MenuInput {
    Press(MenuButton),
    /// QUIT / CANCEL on the quit confirm.
    QuitYes,
    QuitNo,
}

/// The tank's Options dialog (`screens/options-dialog.md`): opened by the
/// Menu button, it freezes the board; Leave Game? sits on top of it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Options {
    Open,
    LeaveConfirm,
}

/// Options-dialog inputs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OptionsInput {
    /// The tank's Menu button (id 0x7b).
    Open,
    Ok,
    /// Help (id 1): the Help pages over the board.
    Help,
    BackToMainMenu,
    Leave,
    Cancel,
}

/// What a menu step asks the app to do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MenuOut {
    Stay,
    /// Adventure was pressed: the app supplies fresh RNG streams
    /// ([`Game::start_adventure`]).
    StartAdventure,
    Quit,
}

/// Help-screen buttons (`help-screen.md#buttons`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HelpInput {
    /// "Click Here To Continue" (Instructions).
    Continue,
    /// "Menu", or "Back to Game" over a board.
    Menu,
    Next,
    Previous,
}

/// Story-screen and ending buttons.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StoryInput {
    /// Back to the main menu (story id 0, the ending's link).
    Menu,
    Previous,
    Next,
}

#[derive(Debug, Clone)]
pub struct PetsScreen {
    pub screen: PetScreen,
    pub rng: MtRand,
    pub global_rng: MtRand,
}

#[derive(Debug, Clone)]
pub struct BonusScreenState {
    pub screen: BonusScreen,
    pub rng: MtRand,
    pub global_rng: MtRand,
}

#[derive(Debug, Clone)]
pub struct HatchScreen {
    pub hatch: Hatch,
    pub rng: MtRand,
    pub global_rng: MtRand,
}

/// Hatch-screen inputs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HatchInput {
    /// The mouse button is held down on the screen (skips the egg).
    Held,
    /// Continue button released (`ButtonDepress(99)`).
    Continue,
}

#[derive(Debug, Clone)]
pub struct Game {
    pub profile: Profile,
    pub screen: Screen,
    /// The tank's Options dialog, when open (the board doesn't run).
    pub options: Option<Options>,
    /// The music interface's state (`music.rs`); presentation, but kept
    /// here so it's deterministic and comparable with captures.
    pub music: MusicState,
    /// The profile changed at a point where the original saves it
    /// (`docs/re/assets/save-format.md#when-the-profile-is-saved`); the
    /// app writes the file and clears this ([`Game::take_save_request`]).
    pub save_requested: bool,
    /// The story page last viewed (global `0x5e9088`, written when the
    /// story screen closes).
    pub last_story_page: i32,
    /// Pets lost on the last tank-5 board (`0x005e8fe0[]`), for the ending.
    pub lost_pets: Vec<i32>,
}

impl Game {
    /// Start Adventure at the profile's level.
    /// Starting Adventure from the menu goes through `NextLevel` too, so
    /// with more than 3 pets it opens on the pet screen.
    pub fn new(profile: Profile, rng: MtRand, global_rng: MtRand) -> Self {
        let mut g = Game::menu(profile);
        g.next_level(rng, global_rng);
        g
    }

    /// At the main menu, with the menu music (`game-selector.md#music`).
    pub fn menu(profile: Profile) -> Self {
        let mut g = Game {
            profile,
            screen: Screen::Menu(MenuScreen::default()),
            options: None,
            music: MusicState::default(),
            save_requested: false,
            last_story_page: 0,
            lost_pets: Vec::new(),
        };
        g.show_menu();
        g
    }

    /// At the title screen (`title-screen.md#creation`): `WinFishApp::Init`
    /// plays (2, 45) once and builds the screen.
    pub fn title(profile: Profile) -> Self {
        let mut g = Game::menu(profile);
        g.music.stop_all();
        g.music.play_now(2, 0x2d);
        g.screen = Screen::Title(TitleScreen::default());
        g
    }

    /// `ShowGameSelector`: the music restarts unless it's already on
    /// (2, 0) (`game-selector.md#music`).
    fn show_menu(&mut self) {
        self.options = None;
        // The selector's constructor (`0x0052e873` → `0x005013f0`): a
        // profile past 5-1 (the game just beaten) starts again at 1-1.
        self.restart_if_beaten();
        self.screen = Screen::Menu(MenuScreen::default());
        if self.music.requested != (2, 0) {
            self.music.stop_all();
            self.music.play(2, 0, 1.0);
        }
    }

    /// One tick of the title screen. `progress` and `loaded` are the app's
    /// loader (`title-screen.md#update`); `play` is a click on the play
    /// link, which only exists once loading is done.
    pub fn step_title(&mut self, progress: f64, loaded: bool, play: bool) {
        let Screen::Title(t) = &mut self.screen else {
            return;
        };
        if play && t.finished {
            // `0x00552560`: the title is done; `ShowGameSelector`.
            self.show_menu();
            return;
        }
        t.update(progress, loaded, 640);
        self.music.update();
    }

    /// One tick of Instructions / Help (`help-screen.md#update`).
    pub fn step_help(&mut self, inputs: &[HelpInput]) {
        let Screen::Help(h) = &mut self.screen else {
            return;
        };
        for &i in inputs {
            match i {
                HelpInput::Next if !h.instructions => h.next(),
                HelpInput::Previous if !h.instructions => h.previous(),
                HelpInput::Continue if h.instructions => {
                    // `0x0054cbf0`: the level starts, then help closes.
                    let (rng, global_rng) = h.streams.take().expect("instructions streams");
                    self.next_level(rng, global_rng);
                    return;
                }
                HelpInput::Menu => {
                    match h.behind.take() {
                        // "Back to Game": the board is uncovered.
                        Some(b) => self.screen = Screen::Tank(b),
                        None => self.show_menu(),
                    }
                    return;
                }
                _ => {}
            }
        }
        h.counter += 1;
        self.music.update();
    }

    /// Open the story screen (`UnlockStoryPage(tier)`, `0x00552e50`).
    /// Tier 1..=4 unlocks a page of that tier; any other tier reopens the
    /// last page viewed. Reached from the Challenge bonus screen and the
    /// Virtual Tank, neither of which is built yet.
    pub fn open_story(&mut self, tier: i32, global_rng: &mut MtRand) {
        let u = crate::screens::unlock_story_page(&mut self.profile, tier, global_rng);
        self.save_requested |= u.save;
        self.options = None;
        self.screen = Screen::Story(StoryScreen::new(
            &self.profile,
            u.page,
            self.last_story_page,
        ));
        // The ctor's song (2, 5).
        self.music.play_now(2, 5);
    }

    /// One tick of the story screen (`story-screens.md#story-screen`).
    pub fn step_story(&mut self, inputs: &[StoryInput]) {
        let Screen::Story(s) = &mut self.screen else {
            return;
        };
        for &i in inputs {
            match i {
                StoryInput::Menu => {
                    self.last_story_page = s.page;
                    self.music.stop_all();
                    self.show_menu();
                    return;
                }
                StoryInput::Previous if StoryScreen::can_browse(&self.profile) => {
                    s.step(&self.profile, -1);
                }
                StoryInput::Next if StoryScreen::can_browse(&self.profile) => {
                    s.step(&self.profile, 1);
                }
                _ => {}
            }
        }
        s.counter += 1;
        self.music.update();
    }

    /// `0x0054bd80`: the ending, when the profile is at 5-2.
    fn show_interlude(&mut self) {
        self.options = None;
        self.screen = Screen::Interlude(Box::new(InterludeScreen::new(self.lost_pets.clone())));
    }

    /// One tick of the ending (`InterludeScreen::Update`, `0x0051afd0`).
    pub fn step_interlude(&mut self, inputs: &[StoryInput]) {
        let Screen::Interlude(s) = &mut self.screen else {
            return;
        };
        if inputs.contains(&StoryInput::Menu) {
            self.music.stop_all();
            self.show_menu();
            return;
        }
        if s.counter == 1 {
            self.music.stop_all();
            self.music.play_now(2, 5);
        }
        if s.counter == LULLABY_AT {
            self.music.fade_out(2, true, crate::music::FADE_OUT);
            self.music
                .play(crate::music::LULLABY, 0, crate::music::FADE_IN);
        }
        // A triangle wave through its absolute value: at 1.0 it wraps to -1.0.
        s.fade += 0.01;
        if s.fade >= 1.0 {
            s.fade = -1.0;
        }
        if s.counter < INTERLUDE_END {
            s.counter += 1;
        }
        self.music.update();
    }

    /// `0x005013f0`: at tank 5 past level 1, back to 1-1
    /// (`save-format.md#loading`, the advance and reset).
    fn restart_if_beaten(&mut self) {
        if self.profile.tank == 5 && self.profile.level > 1 {
            self.profile.restart_adventure();
        }
    }

    /// Adventure from the menu: the profile's level, through `NextLevel`.
    pub fn start_adventure(&mut self, rng: MtRand, global_rng: MtRand) {
        // `0x00552380` from the menu: Instructions first on tank 1 levels
        // 1–3 of a game not yet beaten (`help-screen.md#opening-and-closing`).
        let p = &self.profile;
        if p.tank == 1 && p.level <= 3 && !p.completed && !p.is_bonus_round() {
            self.screen = Screen::Help(Box::new(HelpScreen::instructions(rng, global_rng)));
            return;
        }
        self.next_level(rng, global_rng);
    }

    /// Switch to another player's profile (the menu's user dialogs). Only
    /// at the main menu, where no screen holds profile state.
    pub fn set_profile(&mut self, profile: Profile) {
        if matches!(self.screen, Screen::Menu(_)) {
            self.profile = profile;
            self.save_requested = false;
            // The user dialogs' OK (`0x0054ce30`) runs the same reset.
            self.restart_if_beaten();
        }
    }

    /// Is a profile save due? Clears the request.
    pub fn take_save_request(&mut self) -> bool {
        std::mem::take(&mut self.save_requested)
    }

    /// One tick of the main menu.
    pub fn step_menu(&mut self, inputs: &[MenuInput]) -> MenuOut {
        let mut out = MenuOut::Stay;
        let mut help = false;
        if let Screen::Menu(m) = &mut self.screen {
            for &i in inputs {
                match (m.quit_confirm, i) {
                    (false, MenuInput::Press(MenuButton::Adventure)) => {
                        out = MenuOut::StartAdventure;
                    }
                    (false, MenuInput::Press(MenuButton::Quit)) => m.quit_confirm = true,
                    (false, MenuInput::Press(MenuButton::Help)) => help = true,
                    (true, MenuInput::QuitYes) => out = MenuOut::Quit,
                    (true, MenuInput::QuitNo) => m.quit_confirm = false,
                    _ => {}
                }
            }
        }
        if help {
            // Help (id 7): `0x0054c220(0)`, the menu's music keeps playing.
            self.screen = Screen::Help(Box::new(HelpScreen::help(None)));
            return MenuOut::Stay;
        }
        self.music.update();
        out
    }

    /// The tank's Menu button and the Options dialog
    /// (`options-dialog.md#buttons`). Applied before the tick's board step.
    pub fn options_input(&mut self, i: OptionsInput) {
        let Screen::Tank(b) = &self.screen else {
            return;
        };
        match (self.options, i) {
            // The Menu button is a board widget: dialogs and the pause
            // cover it.
            (None, OptionsInput::Open) if b.dialog.is_none() && !b.focus_paused => {
                self.options = Some(Options::Open);
            }
            (Some(Options::Open), OptionsInput::Ok) => self.options = None,
            (Some(Options::Open), OptionsInput::Help) => {
                // `0x0054c220(0)`: Help over the board, which stays frozen
                // until "Back to Game" (`options-dialog.md#buttons`).
                self.options = None;
                let Screen::Tank(b) =
                    std::mem::replace(&mut self.screen, Screen::Menu(MenuScreen::default()))
                else {
                    unreachable!()
                };
                self.screen = Screen::Help(Box::new(HelpScreen::help(Some(b))));
            }
            (Some(Options::Open), OptionsInput::BackToMainMenu) => {
                if b.fed {
                    self.options = Some(Options::LeaveConfirm);
                } else {
                    // Seen in the original: user<N>.dat is written here too
                    // (`save-format.md#when-the-profile-is-saved`).
                    self.save_requested = true;
                    self.show_menu();
                }
            }
            (Some(Options::LeaveConfirm), OptionsInput::Leave) => {
                // `0x00552230`: save the profile, then the menu.
                self.save_requested = true;
                self.show_menu();
            }
            (Some(Options::LeaveConfirm), OptionsInput::Cancel) => {
                self.options = Some(Options::Open);
            }
            _ => {}
        }
    }

    /// GAME OVER's button: back to the main menu, after the dialog's button
    /// delay (`framework/dialog.md#game-over-button`).
    fn game_over_continue(&mut self, inputs: &[Input]) -> bool {
        let Screen::Tank(b) = &self.screen else {
            return false;
        };
        matches!(
            b.dialog,
            Some(crate::board::Dialog::GameOver | crate::board::Dialog::AllPetsDied)
        ) && b.dialog_age >= crate::board::DIALOG_BUTTON_DELAY
            && inputs.contains(&Input::DismissDialog)
    }

    fn level_board(p: &Profile, rng: MtRand, global_rng: MtRand) -> Board {
        let mut b = Board::start_level(rng, global_rng, p.tank, p.level, &p.level_pets());
        b.owned = p.pets;
        // The boss's health and warning read the profile (boss.md#3, #5).
        b.boss_losses = p.vt_emptied;
        b.times_beaten = p.times_beaten;
        b
    }

    /// `App::NextLevel` (`hatch-screen.md`): clear the chosen pets, then the
    /// pet screen when more than 3 are owned, else straight into the level.
    fn next_level(&mut self, rng: MtRand, global_rng: MtRand) {
        if self.profile.is_bonus_round() {
            // Level 6: the bonus round (`App::StartLevel` with the bonus
            // setup, bonus-round.md). No pets, no pet screen.
            self.profile.levels_started += 1;
            let (tank, level) = (self.profile.tank, self.profile.level);
            self.screen = Screen::Tank(Box::new(Board::bonus_round(rng, global_rng, tank, level)));
            // `0x0054b2d0`: stop all, then (0, 0xd) at once.
            self.music.stop_all();
            self.music.play_now(0, 0xd);
            return;
        }
        self.profile.chosen = Default::default();
        if self.profile.needs_pet_screen() {
            self.screen = Screen::Pets(Box::new(PetsScreen {
                screen: PetScreen::new(&self.profile),
                rng,
                global_rng,
            }));
        } else {
            self.start_level(rng, global_rng);
        }
    }

    fn start_level(&mut self, rng: MtRand, global_rng: MtRand) {
        // `0x0054c540`: a new board counts as a level started (`+0x4c`).
        self.profile.levels_started += 1;
        let board = Self::level_board(&self.profile, rng, global_rng);
        self.screen = Screen::Tank(Box::new(board));
        self.music.tank(self.profile.tank, false);
    }

    /// One tick of the pet screen. Its music isn't touched.
    pub fn step_pets(&mut self, inputs: &[PetInput]) {
        let Screen::Pets(p) = &mut self.screen else {
            return;
        };
        match p.screen.step(inputs, &mut self.profile) {
            PetOutcome::Stay => self.music.update(),
            PetOutcome::StartLevel => {
                let (rng, global_rng) = (p.rng.clone(), p.global_rng.clone());
                self.start_level(rng, global_rng);
            }
            PetOutcome::Menu => self.show_menu(),
        }
    }

    /// One tick of the bonus screen. No RNG. Continue removes the screen
    /// and starts the next level (`App::NextLevel(1, 1)`); Menu goes back.
    pub fn step_bonus(&mut self, inputs: &[BonusInput]) {
        let Screen::Bonus(b) = &mut self.screen else {
            return;
        };
        let mut outcome = BonusOutcome::Stay;
        for &i in inputs {
            match i {
                BonusInput::Continue => outcome = BonusOutcome::NextLevel,
                BonusInput::Menu => outcome = BonusOutcome::Menu,
                BonusInput::Buy => {
                    // A buy saves the profile (`0x005172e0`).
                    self.save_requested |= b.screen.buy(&mut self.profile);
                    // The buy action restops and restarts the same track.
                    self.music.bonus();
                }
                BonusInput::Held => {}
            }
        }
        b.screen.update(inputs.contains(&BonusInput::Held));
        self.music.update();
        match outcome {
            BonusOutcome::Stay => {}
            BonusOutcome::NextLevel => {
                let (rng, global_rng) = (b.rng.clone(), b.global_rng.clone());
                if (self.profile.tank, self.profile.level) == (5, 2) {
                    self.show_interlude();
                    return;
                }
                self.next_level(rng, global_rng);
            }
            BonusOutcome::Menu => {
                // Seen in the original: the bonus screen's Menu saves.
                self.save_requested = true;
                self.show_menu();
            }
        }
    }

    /// One tick of the tank. After the last egg piece, the board is
    /// replaced by the hatch screen (`Board::BuyEggPiece` → `ShowHatchScreen`,
    /// within the same click; no RNG).
    pub fn step_tank(&mut self, inputs: &[Input]) {
        if self.game_over_continue(inputs) {
            // A lost boss fight may have weakened the next boss (boss.md#10).
            if let Screen::Tank(b) = &self.screen {
                self.profile.vt_emptied = b.boss_losses;
            }
            self.show_menu();
            return;
        }
        if self.options.is_some() {
            // Frozen under the Options dialog (`options-dialog.md#dialog`).
            return;
        }
        let Screen::Tank(board) = &mut self.screen else {
            return;
        };
        // The board updates, then the music fades (seen in captures: a cue's
        // tick already shows one fade step).
        board.step(inputs);
        self.music.cue(board.music, board.tank);
        self.music.update();
        if let Some(r) = board.bonus.as_ref().filter(|r| r.done) {
            // `0x00547b6e`: advance the profile, then the bonus screen; its
            // overlay adds the round's shells (bonus-round.md#reward).
            let total = r.total;
            self.profile.advance();
            self.profile.add_shells(total);
            // `ShowBonusScreen` saves the advanced profile.
            self.save_requested = true;
            let (rng, global_rng) = (board.rng.clone(), board.global_rng.clone());
            self.screen = Screen::Bonus(Box::new(BonusScreenState {
                screen: BonusScreen::new(&self.profile),
                rng,
                global_rng,
            }));
            self.music.bonus();
            return;
        }
        if board.level_complete {
            if board.tank == 5 {
                self.lost_pets = board.lost_pets();
            }
            let pet = self.profile.finish_level(board.tank, board.level);
            // `ShowHatchScreen` saves: "Your game has been saved."
            self.save_requested = true;
            let (rng, global_rng) = (board.rng.clone(), board.global_rng.clone());
            self.screen = Screen::Hatch(Box::new(HatchScreen {
                hatch: Hatch::new(pet),
                rng,
                global_rng,
            }));
            self.music.hatch();
        }
    }

    /// One tick of the hatch screen. Continue (once clickable) removes it
    /// and starts the next level (`App::NextLevel` → `StartLevel`).
    pub fn step_hatch(&mut self, inputs: &[HatchInput]) -> HatchOut {
        let Screen::Hatch(h) = &mut self.screen else {
            return HatchOut::default();
        };
        let HatchScreen {
            hatch,
            rng,
            global_rng,
        } = &mut **h;
        if inputs.contains(&HatchInput::Continue) && hatch.can_continue() {
            let (rng, global_rng) = (rng.clone(), global_rng.clone());
            // Beating 5-1 leads to the ending (`0x00517ce5`).
            if (self.profile.tank, self.profile.level) == (5, 2) {
                self.show_interlude();
                return HatchOut::default();
            }
            self.next_level(rng, global_rng);
            return HatchOut::default();
        }
        let out = hatch.update(rng, inputs.contains(&HatchInput::Held));
        self.music.update();
        out
    }

    pub fn board(&self) -> Option<&Board> {
        match &self.screen {
            Screen::Tank(b) => Some(b),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shop::Slot;

    #[test]
    fn finishing_1_1_hatches_stinky_then_starts_1_2_with_him() {
        let mut g = Game::new(Profile::default(), MtRand::new(1), MtRand::new(2));
        let Screen::Tank(b) = &mut g.screen else {
            unreachable!()
        };
        // Skip to the last egg piece.
        b.money = 1000;
        b.egg_count = 3;
        b.shop.reveal(Slot::EggPiece, false);
        g.step_tank(&[Input::Buy(Slot::EggPiece)]);
        let Screen::Hatch(h) = &g.screen else {
            panic!("expected the hatch screen")
        };
        assert_eq!(h.hatch.pet, 0);
        assert_eq!((g.profile.tank, g.profile.level), (1, 2));
        // Continue is ignored until it's clickable.
        g.step_hatch(&[HatchInput::Continue]);
        assert!(g.board().is_none());
        while !matches!(&g.screen, Screen::Hatch(h) if h.hatch.can_continue()) {
            g.step_hatch(&[]);
        }
        g.step_hatch(&[HatchInput::Continue]);
        let b = g.board().expect("level 1-2");
        assert_eq!((b.tank, b.level, b.money), (1, 2, 200));
        assert_eq!(b.pets.len(), 1);
    }

    /// Play a bonus round to its end, clicking every falling shell.
    /// Returns the shells collected.
    fn play_bonus_round(g: &mut Game) -> i32 {
        let b = g.board().expect("the bonus round");
        assert!(b.bonus.is_some(), "a bonus-round board");
        for _ in 0..10_000 {
            let Screen::Tank(b) = &g.screen else {
                assert!(matches!(g.screen, Screen::Bonus(_)));
                return 0;
            };
            let total = b.bonus.as_ref().unwrap().total;
            let inputs: Vec<Input> = b
                .coins
                .iter()
                .find(|c| !c.collected)
                .map(|c| Input::Click {
                    x: c.widget_x + 36,
                    y: c.widget_y + 36,
                })
                .into_iter()
                .collect();
            g.step_tank(&inputs);
            if matches!(g.screen, Screen::Bonus(_)) {
                return total;
            }
        }
        panic!("the bonus round didn't end");
    }

    #[test]
    fn bonus_round_after_1_5_pays_its_shells() {
        let mut p = Profile::default();
        for l in 1..=5 {
            p.finish_level(1, l);
        }
        let shells = p.shells;
        let mut g = Game::new(p, MtRand::new(5), MtRand::new(6));
        let b = g.board().expect("the bonus round");
        let r = b.bonus.as_ref().unwrap();
        assert_eq!((b.tank, b.level, r.limit, r.chain_kind), (1, 6, 15, -1));
        assert!(b.guppies.is_empty() && b.pets.is_empty());
        assert_eq!(g.music.requested, (0, 0xd));
        // Before the start (160 ticks, or a click), nothing falls.
        for _ in 0..100 {
            g.step_tank(&[]);
        }
        assert!(g.board().unwrap().coins.is_empty());
        g.step_tank(&[Input::Click { x: 300, y: 200 }]);
        assert!(g.board().unwrap().bonus.as_ref().unwrap().started);
        let total = play_bonus_round(&mut g);
        assert!(total > 0);
        assert_eq!((g.profile.tank, g.profile.level), (2, 1));
        assert_eq!(g.profile.shells, shells + total);
        assert!(g.take_save_request());
    }

    fn feed_until_fed(g: &mut Game) {
        for _ in 0..3000 {
            if g.board().unwrap().fed {
                return;
            }
            g.step_tank(&[Input::Click { x: 300, y: 250 }]);
        }
        panic!("no fish ate");
    }

    #[test]
    fn menu_starts_adventure_and_quit_asks_first() {
        let mut g = Game::menu(Profile::default());
        assert_eq!(
            g.step_menu(&[MenuInput::Press(MenuButton::Quit)]),
            MenuOut::Stay
        );
        assert!(matches!(&g.screen, Screen::Menu(m) if m.quit_confirm));
        // Adventure is covered by the confirm.
        assert_eq!(
            g.step_menu(&[MenuInput::Press(MenuButton::Adventure)]),
            MenuOut::Stay
        );
        g.step_menu(&[MenuInput::QuitNo]);
        assert_eq!(
            g.step_menu(&[MenuInput::Press(MenuButton::Adventure)]),
            MenuOut::StartAdventure
        );
        g.start_adventure(MtRand::new(1), MtRand::new(2));
        // 1-1: the Instructions page first; its Continue starts the level.
        assert!(matches!(&g.screen, Screen::Help(h) if h.instructions && h.page == 0));
        g.step_help(&[HelpInput::Next]);
        g.step_help(&[]);
        assert!(g.board().is_none());
        g.step_help(&[HelpInput::Continue]);
        assert_eq!(g.board().map(|b| (b.tank, b.level)), Some((1, 1)));
        g.show_menu();
        g.step_menu(&[MenuInput::Press(MenuButton::Quit)]);
        assert_eq!(g.step_menu(&[MenuInput::QuitYes]), MenuOut::Quit);
    }

    #[test]
    fn options_freeze_the_board_and_leave_asks_only_once_fed() {
        let mut g = Game::new(Profile::default(), MtRand::new(1), MtRand::new(2));
        g.options_input(OptionsInput::Open);
        assert_eq!(g.options, Some(Options::Open));
        let tick = g.board().unwrap().tick;
        g.step_tank(&[]);
        assert_eq!(g.board().unwrap().tick, tick, "frozen under Options");
        g.options_input(OptionsInput::Ok);
        g.step_tank(&[]);
        assert_eq!(g.board().unwrap().tick, tick + 1);
        // Nothing has eaten: Back to Main Menu leaves at once.
        g.options_input(OptionsInput::Open);
        g.options_input(OptionsInput::BackToMainMenu);
        assert!(matches!(g.screen, Screen::Menu(_)));
        assert_eq!(g.options, None);
        // Once fed, it asks; Cancel returns to Options, Leave to the menu.
        g.start_adventure(MtRand::new(1), MtRand::new(2));
        g.step_help(&[HelpInput::Continue]);
        feed_until_fed(&mut g);
        g.options_input(OptionsInput::Open);
        g.options_input(OptionsInput::BackToMainMenu);
        assert_eq!(g.options, Some(Options::LeaveConfirm));
        g.options_input(OptionsInput::Cancel);
        assert_eq!(g.options, Some(Options::Open));
        g.options_input(OptionsInput::BackToMainMenu);
        g.options_input(OptionsInput::Leave);
        assert!(matches!(g.screen, Screen::Menu(_)));
    }

    #[test]
    fn game_over_button_goes_to_the_menu_after_its_delay() {
        let mut p = Profile::default();
        p.finish_level(1, 1);
        let mut g = Game::new(p, MtRand::new(1), MtRand::new(2));
        if let Screen::Tank(b) = &mut g.screen {
            b.guppies.clear();
        }
        g.step_tank(&[]);
        assert_eq!(
            g.board().unwrap().dialog,
            Some(crate::board::Dialog::GameOver)
        );
        g.step_tank(&[Input::DismissDialog]);
        assert!(g.board().is_some(), "button delay");
        for _ in 0..crate::board::DIALOG_BUTTON_DELAY {
            g.step_tank(&[]);
        }
        g.step_tank(&[Input::DismissDialog]);
        assert!(matches!(g.screen, Screen::Menu(_)));
    }

    #[test]
    fn bonus_screen_continue_starts_tank_2() {
        let mut p = Profile::default();
        for l in 1..5 {
            p.finish_level(1, l);
        }
        let mut g = Game::new(p, MtRand::new(1), MtRand::new(2));
        if let Screen::Pets(_) = g.screen {
            g.step_pets(&[PetInput::Continue]);
            g.step_pets(&[PetInput::ConfirmYes]);
        }
        let Screen::Tank(b) = &mut g.screen else {
            panic!("expected 1-5")
        };
        b.money = 100_000;
        b.egg_count = 3;
        b.shop.reveal(Slot::EggPiece, false);
        g.step_tank(&[Input::Buy(Slot::EggPiece)]);
        while !matches!(&g.screen, Screen::Hatch(h) if h.hatch.can_continue()) {
            g.step_hatch(&[]);
        }
        g.step_hatch(&[HatchInput::Continue]);
        play_bonus_round(&mut g);
        // After 1-5's hatch and the bonus round, the bonus screen appears
        // (profile advanced to 2-1).
        assert!(matches!(g.screen, Screen::Bonus(_)));
        assert_eq!((g.profile.tank, g.profile.level), (2, 1));
        g.step_bonus(&[BonusInput::Continue]);
        // Five pets owned: the pet screen, then 2-1.
        assert!(matches!(g.screen, Screen::Pets(_)));
        g.step_pets(&[PetInput::Continue]);
        g.step_pets(&[PetInput::ConfirmYes]);
        assert_eq!(g.board().map(|b| (b.tank, b.level)), Some((2, 1)));
    }

    /// `0x005013f0`: the menu puts a profile that has beaten the game
    /// (5-2) back at 1-1, keeping pets, shells and the completed flag.
    #[test]
    fn beaten_game_restarts_at_1_1_from_the_menu() {
        let mut p = Profile::default();
        (p.tank, p.level) = (5, 1);
        p.advance();
        assert_eq!((p.tank, p.level, p.completed), (5, 2, true));
        let g = Game::menu(p.clone());
        assert_eq!((g.profile.tank, g.profile.level), (1, 1));
        assert!(g.profile.completed && !g.profile.has_progress);

        // Switching to such a player at the menu does the same.
        let mut g = Game::menu(Profile::default());
        g.set_profile(p);
        assert_eq!((g.profile.tank, g.profile.level), (1, 1));
        // A completed game skips the Instructions.
        g.start_adventure(MtRand::new(3), MtRand::new(4));
        assert!(matches!(g.screen, Screen::Tank(_)));
    }

    #[test]
    fn bonus_screen_after_tank_1_offers_brinkley() {
        // Set up a profile that has finished levels 1-1 through 1-4.
        let mut p = Profile::default();
        for l in 1..5 {
            p.finish_level(1, l);
        }
        p.shells = 50_000;
        let mut g = Game::new(p, MtRand::new(1), MtRand::new(2));
        if let Screen::Pets(_) = g.screen {
            g.step_pets(&[PetInput::Continue]);
            g.step_pets(&[PetInput::ConfirmYes]);
        }
        // Complete 1-5 to trigger the hatch then bonus flow.
        let Screen::Tank(b) = &mut g.screen else {
            panic!("expected 1-5")
        };
        b.money = 100_000;
        b.egg_count = 3;
        b.shop.reveal(Slot::EggPiece, false);
        g.step_tank(&[Input::Buy(Slot::EggPiece)]);
        while !matches!(&g.screen, Screen::Hatch(h) if h.hatch.can_continue()) {
            g.step_hatch(&[]);
        }
        g.step_hatch(&[HatchInput::Continue]);
        let won = play_bonus_round(&mut g);
        // The bonus screen is up, offering Brinkley for 20 000 shells.
        let Screen::Bonus(b) = &g.screen else {
            panic!("expected bonus screen")
        };
        assert_eq!(b.screen.offer, crate::bonus::Offer::Pet(20));
        assert_eq!(b.screen.price, 20_000);
        // Buy Brinkley.
        g.step_bonus(&[BonusInput::Buy]);
        assert!(g.profile.pets[20], "Brinkley owned");
        assert_eq!(g.profile.shells, 30_000 + won);
        assert_eq!(g.profile.bonus_purchases, 1);
    }

    #[test]
    fn bonus_screen_continue_goes_to_next_tank() {
        let mut p = Profile::default();
        for l in 1..5 {
            p.finish_level(1, l);
        }
        let mut g = Game::new(p, MtRand::new(1), MtRand::new(2));
        if let Screen::Pets(_) = g.screen {
            g.step_pets(&[PetInput::Continue]);
            g.step_pets(&[PetInput::ConfirmYes]);
        }
        let Screen::Tank(b) = &mut g.screen else {
            panic!("expected 1-5")
        };
        b.money = 100_000;
        b.egg_count = 3;
        b.shop.reveal(Slot::EggPiece, false);
        g.step_tank(&[Input::Buy(Slot::EggPiece)]);
        while !matches!(&g.screen, Screen::Hatch(h) if h.hatch.can_continue()) {
            g.step_hatch(&[]);
        }
        g.step_hatch(&[HatchInput::Continue]);
        play_bonus_round(&mut g);
        assert!(matches!(g.screen, Screen::Bonus(_)));
        g.step_bonus(&[BonusInput::Continue]);
        // With 5 pets owned, the pet screen appears first.
        if let Screen::Pets(_) = g.screen {
            g.step_pets(&[PetInput::Continue]);
            g.step_pets(&[PetInput::ConfirmYes]);
        }
        let b = g.board().expect("level 2-1");
        assert_eq!((b.tank, b.level), (2, 1));
    }

    #[test]
    fn bonus_screen_menu_goes_back() {
        let mut p = Profile::default();
        for l in 1..5 {
            p.finish_level(1, l);
        }
        let mut g = Game::new(p, MtRand::new(1), MtRand::new(2));
        if let Screen::Pets(_) = g.screen {
            g.step_pets(&[PetInput::Continue]);
            g.step_pets(&[PetInput::ConfirmYes]);
        }
        let Screen::Tank(b) = &mut g.screen else {
            panic!("expected 1-5")
        };
        b.money = 100_000;
        b.egg_count = 3;
        b.shop.reveal(Slot::EggPiece, false);
        g.step_tank(&[Input::Buy(Slot::EggPiece)]);
        while !matches!(&g.screen, Screen::Hatch(h) if h.hatch.can_continue()) {
            g.step_hatch(&[]);
        }
        g.step_hatch(&[HatchInput::Continue]);
        play_bonus_round(&mut g);
        assert!(matches!(g.screen, Screen::Bonus(_)));
        g.step_bonus(&[BonusInput::Menu]);
        assert!(matches!(g.screen, Screen::Menu(_)));
        // Profile was already advanced to 2-1.
        assert_eq!((g.profile.tank, g.profile.level), (2, 1));
    }

    #[test]
    fn save_requested_at_hatch_bonus_and_leave() {
        let mut g = Game::new(Profile::default(), MtRand::new(1), MtRand::new(2));
        assert!(!g.take_save_request());
        let Screen::Tank(b) = &mut g.screen else {
            panic!("expected 1-1")
        };
        b.money = 100_000;
        b.egg_count = 3;
        b.shop.reveal(Slot::EggPiece, false);
        g.step_tank(&[Input::Buy(Slot::EggPiece)]);
        assert!(matches!(g.screen, Screen::Hatch(_)));
        assert!(g.take_save_request(), "the hatch screen saves");
        assert!(!g.take_save_request(), "taken once");
        while !matches!(&g.screen, Screen::Hatch(h) if h.hatch.can_continue()) {
            g.step_hatch(&[]);
        }
        g.step_hatch(&[HatchInput::Continue]);
        assert!(!g.take_save_request(), "starting a level doesn't");
        let Screen::Tank(b) = &mut g.screen else {
            panic!("expected 1-2")
        };
        b.fed = true;
        g.options_input(OptionsInput::Open);
        g.options_input(OptionsInput::BackToMainMenu);
        g.options_input(OptionsInput::Leave);
        assert!(matches!(g.screen, Screen::Menu(_)));
        assert!(g.take_save_request(), "LEAVE saves");

        let mut p = Profile::default();
        for l in 1..=5 {
            p.finish_level(1, l);
        }
        let mut g = Game::menu(p);
        g.start_adventure(MtRand::new(1), MtRand::new(2));
        play_bonus_round(&mut g);
        assert!(matches!(g.screen, Screen::Bonus(_)));
        assert!(g.take_save_request(), "the bonus screen saves");
        g.step_bonus(&[BonusInput::Menu]);
        assert!(matches!(g.screen, Screen::Menu(_)));
        assert!(g.take_save_request(), "the bonus screen's Menu saves");

        let mut g = Game::new(Profile::default(), MtRand::new(1), MtRand::new(2));
        g.options_input(OptionsInput::Open);
        g.options_input(OptionsInput::BackToMainMenu);
        assert!(matches!(g.screen, Screen::Menu(_)));
        assert!(
            g.take_save_request(),
            "Back to Main Menu before feeding saves"
        );
    }
    #[test]
    fn instructions_only_on_tank_1_levels_1_to_3_of_an_unbeaten_game() {
        let at = |tank, level, completed| {
            let mut p = Profile::default();
            (p.tank, p.level, p.completed) = (tank, level, completed);
            let mut g = Game::menu(p);
            g.start_adventure(MtRand::new(1), MtRand::new(2));
            matches!(g.screen, Screen::Help(_))
        };
        assert!(at(1, 1, false));
        assert!(at(1, 3, false));
        assert!(!at(1, 4, false));
        assert!(!at(2, 1, false));
        assert!(!at(1, 1, true));
    }

    #[test]
    fn help_from_the_menu_and_from_options() {
        let mut g = Game::menu(Profile::default());
        g.step_menu(&[MenuInput::Press(MenuButton::Help)]);
        assert!(matches!(&g.screen, Screen::Help(h) if !h.instructions && h.page == 1));
        g.step_help(&[HelpInput::Continue]);
        assert!(matches!(g.screen, Screen::Help(_)), "no Continue on Help");
        g.step_help(&[HelpInput::Menu]);
        assert!(matches!(g.screen, Screen::Menu(_)));

        let mut g = Game::new(Profile::default(), MtRand::new(1), MtRand::new(2));
        g.step_tank(&[]);
        let tick = g.board().unwrap().tick;
        g.options_input(OptionsInput::Open);
        g.options_input(OptionsInput::Help);
        assert!(matches!(&g.screen, Screen::Help(h) if h.behind.is_some()));
        g.step_help(&[HelpInput::Next]);
        g.step_help(&[HelpInput::Menu]);
        assert_eq!(g.options, None);
        assert_eq!(g.board().unwrap().tick, tick, "back to the same board");
    }

    #[test]
    fn beating_5_1_shows_the_ending_and_its_music() {
        let mut p = Profile::default();
        (p.tank, p.level) = (5, 1);
        p.pets = [true; crate::profile::PET_COUNT];
        let mut g = Game::new(p, MtRand::new(1), MtRand::new(2));
        let Screen::Tank(b) = &mut g.screen else {
            panic!("expected 5-1")
        };
        b.pets.retain(|p| p.id != 0);
        b.level_complete = true;
        g.step_tank(&[]);
        assert!(g.lost_pets.contains(&0));
        while !matches!(&g.screen, Screen::Hatch(h) if h.hatch.can_continue()) {
            g.step_hatch(&[]);
        }
        g.step_hatch(&[HatchInput::Continue]);
        let Screen::Interlude(s) = &g.screen else {
            panic!("expected the ending")
        };
        assert!(s.lost.contains(&0));
        for _ in 0..=LULLABY_AT {
            g.step_interlude(&[]);
        }
        assert!(g.music.tracks[crate::music::LULLABY as usize].playing);
        g.step_interlude(&[StoryInput::Menu]);
        assert!(matches!(g.screen, Screen::Menu(_)));
    }
}
