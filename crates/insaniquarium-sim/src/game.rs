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
    /// The v0.1.0 preview's end card, after the last built level's hatch
    /// screen (not in the original; any click returns to the menu).
    PreviewEnd,
}

/// Main-menu buttons the preview acts on (`game-selector.md#buttons`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MenuButton {
    Adventure,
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
    /// Any click on the preview end card.
    Click,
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
    /// The last level this build plays (tank, level): finishing it ends
    /// the preview instead of starting the next level.
    pub last_level: (i32, i32),
    /// The music interface's state (`music.rs`); presentation, but kept
    /// here so it's deterministic and comparable with captures.
    pub music: MusicState,
    /// The profile changed at a point where the original saves it
    /// (`docs/re/assets/save-format.md#when-the-profile-is-saved`); the
    /// app writes the file and clears this ([`Game::take_save_request`]).
    pub save_requested: bool,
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
            last_level: (3, 5),
            music: MusicState::default(),
            save_requested: false,
        };
        g.show_menu();
        g
    }

    fn show_menu(&mut self) {
        self.options = None;
        self.screen = Screen::Menu(MenuScreen::default());
        self.music.stop_all();
        self.music.play(2, 0, 1.0);
    }

    /// Adventure from the menu: the profile's level, through `NextLevel`.
    /// Past the last built level, the preview's end card comes up instead:
    /// the saved progress is kept for a build that has the next level.
    pub fn start_adventure(&mut self, rng: MtRand, global_rng: MtRand) {
        if (self.profile.tank, self.profile.level) > self.last_level
            && !self.profile.is_bonus_round()
        {
            self.screen = Screen::PreviewEnd;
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
        }
    }

    /// Is a profile save due? Clears the request.
    pub fn take_save_request(&mut self) -> bool {
        std::mem::take(&mut self.save_requested)
    }

    /// One tick of the main menu or the end card.
    pub fn step_menu(&mut self, inputs: &[MenuInput]) -> MenuOut {
        let mut out = MenuOut::Stay;
        match &mut self.screen {
            Screen::Menu(m) => {
                for &i in inputs {
                    match (m.quit_confirm, i) {
                        (false, MenuInput::Press(MenuButton::Adventure)) => {
                            out = MenuOut::StartAdventure;
                        }
                        (false, MenuInput::Press(MenuButton::Quit)) => m.quit_confirm = true,
                        (true, MenuInput::QuitYes) => out = MenuOut::Quit,
                        (true, MenuInput::QuitNo) => m.quit_confirm = false,
                        _ => {}
                    }
                }
            }
            Screen::PreviewEnd if inputs.contains(&MenuInput::Click) => self.show_menu(),
            _ => {}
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
            (Some(Options::Open), OptionsInput::BackToMainMenu) => {
                if b.fed {
                    self.options = Some(Options::LeaveConfirm);
                } else {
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
        // TODO(spec): bonus rounds (`0x00537e20`) after each tank's 5th level.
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
            // The bonus round board isn't built yet; advance past it and
            // show the bonus screen (`bonus-screen.md`). In the original,
            // the profile is already advanced by the time the screen opens.
            self.profile.advance();
            // `ShowBonusScreen` saves the advanced profile.
            self.save_requested = true;
            self.screen = Screen::Bonus(Box::new(BonusScreenState {
                screen: BonusScreen::new(&self.profile),
                rng,
                global_rng,
            }));
            self.music.bonus();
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
                let (t, l) = self.last_level;
                if (self.profile.tank, self.profile.level) > (t, l) {
                    self.screen = Screen::PreviewEnd;
                    return;
                }
                self.next_level(rng, global_rng);
            }
            BonusOutcome::Menu => self.show_menu(),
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
        if board.level_complete {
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
            let (t, l) = self.last_level;
            // A bonus round (level 6) is part of the tank's content: show
            // the bonus screen before checking the preview endpoint.
            if (self.profile.tank, self.profile.level) > (t, l) && !self.profile.is_bonus_round() {
                self.screen = Screen::PreviewEnd;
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
    fn finishing_the_last_built_level_ends_the_preview() {
        let mut p = Profile::default();
        for l in 1..5 {
            p.finish_level(1, l);
        }
        let mut g = Game::new(p, MtRand::new(1), MtRand::new(2));
        // Override to end after tank 1 for this test.
        g.last_level = (1, 5);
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
        // After 1-5's hatch, the bonus screen appears (profile advanced to 2-1).
        assert!(matches!(g.screen, Screen::Bonus(_)));
        assert_eq!((g.profile.tank, g.profile.level), (2, 1));
        g.step_bonus(&[BonusInput::Continue]);
        assert!(matches!(g.screen, Screen::PreviewEnd));
        g.step_menu(&[MenuInput::Click]);
        assert!(matches!(g.screen, Screen::Menu(_)));
        // Adventure shows the end card again; the progress is kept.
        g.start_adventure(MtRand::new(3), MtRand::new(4));
        assert!(matches!(g.screen, Screen::PreviewEnd));
        assert_eq!((g.profile.tank, g.profile.level), (2, 1));
        g.step_menu(&[MenuInput::Click]);
        g.profile.restart_adventure();
        g.start_adventure(MtRand::new(3), MtRand::new(4));
        // Back at 1-1 with five pets: the pet screen first.
        assert!(matches!(g.screen, Screen::Pets(_)));
        assert_eq!((g.profile.tank, g.profile.level), (1, 1));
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
        // The bonus screen is up, offering Brinkley for 20 000 shells.
        let Screen::Bonus(b) = &g.screen else {
            panic!("expected bonus screen")
        };
        assert_eq!(b.screen.offer, crate::bonus::Offer::Pet(20));
        assert_eq!(b.screen.price, 20_000);
        // Buy Brinkley.
        g.step_bonus(&[BonusInput::Buy]);
        assert!(g.profile.pets[20], "Brinkley owned");
        assert_eq!(g.profile.shells, 30_000);
        assert_eq!(g.profile.bonus_purchases, 1);
    }

    #[test]
    fn bonus_screen_continue_goes_to_next_tank() {
        let mut p = Profile::default();
        for l in 1..5 {
            p.finish_level(1, l);
        }
        // Raise the last level so we don't hit the preview end.
        let mut g = Game::new(p, MtRand::new(1), MtRand::new(2));
        g.last_level = (5, 5);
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
        g.last_level = (5, 5);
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
        assert!(matches!(g.screen, Screen::Bonus(_)));
        assert!(g.take_save_request(), "the bonus screen saves");
    }
}
