//! The main menu, the tank's Options dialog with Leave Game?, the Game
//! Paused dialog and the preview's end card, as whole-screen layers.
//! Specs: `docs/re/screens/game-selector.md`, `screens/options-dialog.md`,
//! `framework/dialog.md#game-paused-dialog-0x12`. Bevy-free.

use std::collections::HashMap;
use std::sync::Arc;

use sexy_core::data_dir::DataDir;
use sexy_core::image::Rgba;

use crate::assets::GameImages;
use crate::saves::{Notice, confirm_delete_text};
use crate::text::ImageFont;

const W: u32 = 640;
const H: u32 = 480;

/// A screen rect (x, y, w, h).
pub type Rect = (i32, i32, i32, i32);

fn inside((x, y, w, h): Rect, (px, py): (i32, i32)) -> bool {
    (x..x + w).contains(&px) && (y..y + h).contains(&py)
}

/// Main-menu buttons (`game-selector.md#widgets`), in drawing order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MenuWidget {
    Adventure,
    TimeTrial,
    Challenge,
    VirtualTank,
    HallOfFame,
    Options,
    Help,
    Quit,
}

pub const MENU_WIDGETS: [(MenuWidget, Rect); 8] = [
    (MenuWidget::Adventure, (357, 48, 217, 66)),
    (MenuWidget::TimeTrial, (359, 142, 213, 48)),
    (MenuWidget::Challenge, (359, 212, 213, 48)),
    (MenuWidget::VirtualTank, (357, 287, 217, 66)),
    (MenuWidget::HallOfFame, (401, 380, 127, 29)),
    (MenuWidget::Options, (325, 412, 92, 29)),
    (MenuWidget::Help, (419, 412, 93, 29)),
    (MenuWidget::Quit, (514, 412, 89, 29)),
];

/// The preview acts only on these (`game-selector.md#deviations`).
pub fn menu_widget_active(w: MenuWidget) -> bool {
    matches!(
        w,
        MenuWidget::Adventure | MenuWidget::Help | MenuWidget::Quit
    )
}

pub fn menu_widget_at(p: (i32, i32)) -> Option<MenuWidget> {
    MENU_WIDGETS
        .iter()
        .find(|(_, r)| inside(*r, p))
        .map(|(w, _)| *w)
}

/// The tank's Menu button (`options-dialog.md#the-tanks-menu-button`).
pub const TANK_MENU_BUTTON: Rect = (525, 3, 101, 29);

/// Button state for drawing: normal, hovered, pressed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Btn {
    #[default]
    Up,
    Over,
    Down,
}

impl Btn {
    pub fn of(r: Rect, cursor: Option<(i32, i32)>, down: bool) -> Btn {
        match cursor {
            Some(p) if inside(r, p) && down => Btn::Down,
            Some(p) if inside(r, p) => Btn::Over,
            _ => Btn::Up,
        }
    }
}

/// What a menus layer shows; also its cache key.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Layer {
    /// The main menu with one button hovered or pressed, and who's
    /// playing (none before NEW USER).
    Menu {
        hot: Option<(MenuWidget, Btn)>,
        who: Option<Welcome>,
    },
    /// "Stop the insanity?" over the menu; the hovered button (0 QUIT, 1
    /// CANCEL).
    QuitConfirm { hot: Option<(usize, Btn)> },
    /// The tank's Menu button hovered/pressed (over the menu bar).
    TankMenuButton(Btn),
    /// The Options dialog; hot = button index (0 Help, 1 Back to Main Menu,
    /// 2 OK).
    Options { hot: Option<(usize, Btn)> },
    /// Leave Game?; hot = 0 LEAVE, 1 CANCEL.
    Leave { hot: Option<(usize, Btn)> },
    /// Game Paused; Resume Game hovered or not.
    Paused(Btn),
    /// The preview's end card.
    PreviewEnd,
    /// NEW USER with the name typed so far; hot = 0 OK, 1 CANCEL.
    NewUser {
        text: String,
        hot: Option<(usize, Btn)>,
    },
    /// RENAME USER (NEW USER's dialog with that header); hot as NEW USER.
    RenameUser {
        text: String,
        hot: Option<(usize, Btn)>,
    },
    /// "Are You Sure?" before deleting `name`; hot = 0 YES, 1 NO. YES goes
    /// to `Profiles::input`, which drops the entry (`Users::remove`) and
    /// its file (`SaveDir::delete_profile`).
    ConfirmDelete {
        name: String,
        hot: Option<(usize, Btn)>,
    },
    /// A one-button notice over NEW USER.
    Notice { notice: Notice, hot: Btn },
    /// WHO ARE YOU?: the rows, the highlighted one, the one under the
    /// mouse; hot = 0 OK, 1 CANCEL, 2 Rename, 3 Delete.
    WhoAreYou {
        rows: Vec<String>,
        selected: usize,
        over: Option<usize>,
        hot: Option<(usize, Btn)>,
    },
}

/// The current player as the menu shows them (`game-selector.md#profiles`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Welcome {
    pub name: String,
    /// WELCOME BACK once a level has been started, else WELCOME TO.
    pub back: bool,
    /// Adventure's label ([`adventure_label`]).
    pub adventure: &'static str,
    /// At 1-1 and the game not beaten: Adventure's "New to…" hint.
    pub new_player: bool,
    /// The mouse is over "If this is not you, click here."
    pub link_over: bool,
}

/// Adventure's label (`0x0051eb70`): "Bonus Adventure" once the game is
/// beaten, "Start Adventure" at 1-1, else "Adventure" (also with no
/// profile).
pub fn adventure_label(p: Option<&insaniquarium_sim::profile::Profile>) -> &'static str {
    match p {
        Some(p) if p.completed => "Bonus Adventure",
        Some(p) if (p.tank, p.level) == (1, 1) => "Start Adventure",
        _ => "Adventure",
    }
}

/// The bubble's link (`HyperlinkWidget` at (0x61, 0x5a), `FONT_TINY`).
pub const LINK_TEXT: &str = "If this is not you, click here.";
const LINK_POS: (i32, i32) = (0x61, 0x5a);

/// The profile dialogs' width (`0x00534740`, `0x00536450`).
const PROFILE_W: i32 = 400;
/// NEW USER's height (`0x0054b6a0`; measured 400x209 at (120, 135)).
const NEW_USER_H: i32 = 209;
/// The edit box's text colour (measured).
const EDIT_INK: [u8; 3] = [240, 240, 255];
/// WHO ARE YOU? (`0x0054b5f0`): at (0, 17), not centred, 400x316.
const WHO_POS: (i32, i32) = (0, 17);
const WHO_H: i32 = 316;
/// Its list box relative to the dialog (`0x00531f50`: screen (46, 86),
/// 308x130 with its 1 px black border), 15 px rows from 4 px in.
const WHO_LIST: Rect = (46, 69, 308, 130);
const WHO_ROW_H: i32 = 15;
const WHO_BASELINE: i32 = 14;
/// WHO ARE YOU? shows at most this many rows (no scrolling).
pub const WHO_ROWS_MAX: usize = 8;

/// A profile dialog's layout: where it goes, its size, and its parts
/// relative to it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DialogGeom {
    pub pos: (i32, i32),
    pub size: (i32, i32),
    /// OK then CANCEL (YES / NO for the delete confirmation, one button
    /// for a notice); WHO ARE YOU? adds Rename and Delete (2, 3).
    pub buttons: Vec<Rect>,
    pub edit: Option<Rect>,
    pub rows: Vec<Rect>,
}

impl DialogGeom {
    /// A part's rect in screen pixels.
    pub fn screen(&self, (x, y, w, h): Rect) -> Rect {
        (x + self.pos.0, y + self.pos.1, w, h)
    }

    /// The button under `p` (screen pixels).
    pub fn button_at(&self, p: (i32, i32)) -> Option<usize> {
        self.buttons.iter().position(|r| inside(self.screen(*r), p))
    }

    /// The row under `p` (screen pixels).
    pub fn row_at(&self, p: (i32, i32)) -> Option<usize> {
        self.rows.iter().position(|r| inside(self.screen(*r), p))
    }
}

/// Which profile dialog to lay out.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProfileDialog<'a> {
    /// NEW USER or RENAME USER (one layout).
    NewUser,
    Notice(Notice),
    /// "Are You Sure?" for the player named.
    ConfirmDelete(&'a str),
    WhoAreYou {
        rows: usize,
    },
}

/// Fonts and images for the menus, and rendered layers by state.
pub struct MenuArt {
    /// 15 / 10 / 12 outline: dialog header, body, button; big menu labels
    /// use the 15.
    f15: Option<ImageFont>,
    f10: Option<ImageFont>,
    f12: Option<ImageFont>,
    hint: Option<ImageFont>,
    /// `FONT_BLAMBOTPRO15` (the name), `FONT_TINY` (the link),
    /// `FONT_LIDDIE12` (WHO ARE YOU?'s list).
    name: Option<ImageFont>,
    tiny: Option<ImageFont>,
    list: Option<ImageFont>,
    cache: HashMap<Layer, (Arc<Rgba>, (i32, i32))>,
}

/// Dialog geometry the app hit-tests against (`framework/dialog.md`).
pub const DIALOG_X: i32 = 143;
pub const DIALOG_Y: i32 = 142;
const OPTIONS_POS: (i32, i32) = (143, 26);
const OPTIONS_W: i32 = 348;
/// Options' height (slot 73 `0x00530e60`): 0x148 + 0x22 for the Help row.
const OPTIONS_H: i32 = 0x148 + 0x22;
const INSETS: (i32, i32, i32, i32) = (36, 15, 36, 36);
const BTN_H: i32 = 33;

impl MenuArt {
    pub fn load(data: &DataDir) -> Self {
        let f = |p: &str| ImageFont::load(data, p).ok();
        MenuArt {
            f15: f("data/JungleFever15outline.txt"),
            f10: f("data/JungleFever10outline.txt"),
            f12: f("data/JungleFever12outline.txt"),
            hint: f("data/BlambotPro8.txt"),
            name: f("data/BlambotPro15.txt"),
            tiny: f("data/Pix118.txt"),
            list: f("data/Liddie12.txt"),
            cache: HashMap::new(),
        }
    }

    /// The layer image and where it goes.
    pub fn layer(&mut self, img: &GameImages, l: &Layer) -> Option<(Arc<Rgba>, (i32, i32))> {
        if let Some(v) = self.cache.get(l) {
            return Some(v.clone());
        }
        if self.cache.len() > 256 {
            // Typed names make new layers; don't keep them all.
            self.cache.clear();
        }
        let v = match l {
            Layer::Menu { hot, who } => (self.render_menu(img, *hot, who.as_ref())?, (0, 0)),
            Layer::NewUser { text, hot } => {
                let g = self.profile_geom(img, ProfileDialog::NewUser)?;
                (
                    self.render_new_user(img, &g, "NEW USER", text, *hot)?,
                    g.pos,
                )
            }
            Layer::RenameUser { text, hot } => {
                let g = self.profile_geom(img, ProfileDialog::NewUser)?;
                (
                    self.render_new_user(img, &g, "RENAME USER", text, *hot)?,
                    g.pos,
                )
            }
            Layer::ConfirmDelete { name, hot } => {
                let (header, body) = confirm_delete_text(name);
                let g = self.profile_geom(img, ProfileDialog::ConfirmDelete(name))?;
                let mut out = self.panel(img, g.size.0, g.size.1, header, &body)?;
                for (k, (r, label)) in g.buttons.iter().zip(["YES", "NO"]).enumerate() {
                    let s = hot.filter(|h| h.0 == k).map_or(Btn::Up, |h| h.1);
                    self.button(img, &mut out, *r, label, s)?;
                }
                (out, g.pos)
            }
            Layer::Notice { notice, hot } => {
                let (header, body) = notice.text();
                let g = self.profile_geom(img, ProfileDialog::Notice(*notice))?;
                let mut out = self.panel(img, g.size.0, g.size.1, header, body)?;
                self.button(img, &mut out, g.buttons[0], "OK", *hot)?;
                (out, g.pos)
            }
            Layer::WhoAreYou {
                rows,
                selected,
                over,
                hot,
            } => {
                let g = self.profile_geom(img, ProfileDialog::WhoAreYou { rows: rows.len() })?;
                (
                    self.render_who(img, &g, rows, (*selected, *over), *hot)?,
                    g.pos,
                )
            }
            Layer::QuitConfirm { hot } => {
                let (im, _) = self.two_button_dialog(
                    img,
                    "Quit",
                    "Stop the insanity?",
                    ["QUIT", "CANCEL"],
                    *hot,
                )?;
                (im, (DIALOG_X, DIALOG_Y))
            }
            Layer::TankMenuButton(b) => {
                let id = match b {
                    Btn::Up => return None,
                    Btn::Over => "IMAGE_OPTIONSBUTTON",
                    Btn::Down => "IMAGE_OPTIONSBUTTOND",
                };
                let im = img.get(id)?.clone();
                (im, (TANK_MENU_BUTTON.0, TANK_MENU_BUTTON.1))
            }
            Layer::Options { hot } => (self.render_options(img, *hot)?, OPTIONS_POS),
            Layer::Leave { hot } => {
                let (im, _) = self.two_button_dialog(
                    img,
                    "Leave Game?",
                    "Do you want to return to the\nmain menu?\n\nYour game will be saved.",
                    ["LEAVE", "CANCEL"],
                    *hot,
                )?;
                (im, (DIALOG_X, DIALOG_Y))
            }
            Layer::Paused(b) => {
                let hot = (*b != Btn::Up).then_some((0, *b));
                (
                    self.one_button_dialog(
                        img,
                        "GAME PAUSED",
                        "Click to resume game",
                        "Resume Game",
                        hot,
                    )?,
                    (DIALOG_X, DIALOG_Y),
                )
            }
            Layer::PreviewEnd => (self.render_end(img)?, (0, 0)),
        };
        let v = (Arc::new(v.0), v.1);
        self.cache.insert(l.clone(), v.clone());
        Some(v)
    }

    /// `GameSelector::Draw`: the backdrop holds the mermaid, the panel and
    /// the purple pills; a hovered big button draws its over image, a
    /// pressed one its down image; small buttons are DialogButtons.
    fn render_menu(
        &self,
        img: &GameImages,
        hot: Option<(MenuWidget, Btn)>,
        who: Option<&Welcome>,
    ) -> Option<Rgba> {
        let (f15, f10, hint) = (self.f15.as_ref()?, self.f10.as_ref()?, self.hint.as_ref()?);
        let mut out = img.get("IMAGE_SELECTORSCREEN")?.clone();
        for (w, r) in MENU_WIDGETS {
            let state = hot.filter(|h| h.0 == w).map_or(Btn::Up, |h| h.1);
            let big = matches!(w, MenuWidget::Adventure | MenuWidget::VirtualTank);
            let label = match w {
                MenuWidget::Adventure => who.map_or("Adventure", |w| w.adventure),
                MenuWidget::TimeTrial => "Time Trial",
                MenuWidget::Challenge => "Challenge",
                MenuWidget::VirtualTank => "Virtual Tank",
                MenuWidget::HallOfFame => "Hall of Fame",
                MenuWidget::Options => "Options",
                MenuWidget::Help => "Help",
                MenuWidget::Quit => "Quit",
            };
            if matches!(
                w,
                MenuWidget::Adventure
                    | MenuWidget::TimeTrial
                    | MenuWidget::Challenge
                    | MenuWidget::VirtualTank
            ) {
                let art = match (state, big) {
                    (Btn::Over, true) => Some("IMAGE_BATTLETANKBUTTON"),
                    (Btn::Down, true) => Some("IMAGE_BATTLETANKBUTTOND"),
                    (Btn::Over, false) => Some("IMAGE_MIDDLEBUTTON"),
                    (Btn::Down, false) => Some("IMAGE_MIDDLEBUTTOND"),
                    _ => None,
                };
                if let Some(a) = art.and_then(|a| img.get(a)) {
                    out.blit(
                        a,
                        (0, 0, a.width as i32, a.height as i32),
                        (r.0, r.1),
                        [255; 3],
                        (0, 0, W as i32, H as i32),
                    );
                }
                // Lavender when hovered/pressed, yellow otherwise (ctor
                // colours (255, 240, 0) / (200, 200, 255)); label centred.
                let colour = if state == Btn::Up {
                    [255, 240, 0]
                } else {
                    [200, 200, 255]
                };
                let (lx, ly) = label_origin(f15, label.as_bytes(), r);
                f15.draw(&mut out, label.as_bytes(), lx, ly, colour);
            } else {
                let id = match w {
                    MenuWidget::HallOfFame => "IMAGE_MAINBUTTON",
                    MenuWidget::Options => "IMAGE_LEFTBUTTON",
                    MenuWidget::Help => "IMAGE_CENTERBUTTON",
                    _ => "IMAGE_RIGHTBUTTON",
                };
                let b = img.get(id)?;
                let cel = match state {
                    Btn::Up => 0,
                    Btn::Over => 1,
                    Btn::Down => 2,
                };
                let third = b.crop(cel * b.width / 3, 0, b.width / 3, b.height);
                out.draw_image_box(&third, r);
                let colour = if state == Btn::Up {
                    [255, 240, 0]
                } else {
                    [255, 255, 255]
                };
                let (lx, ly) = label_origin(f10, label.as_bytes(), r);
                f10.draw(&mut out, label.as_bytes(), lx, ly, colour);
            }
        }
        // The speech bubble: the hovered mode's hint, else the welcome
        // (`game-selector.md#drawing`).
        let text = hot.and_then(|(w, _)| match w {
            MenuWidget::Adventure if who.is_none_or(|w| w.new_player) => {
                Some("New to Insaniquarium? Click here to start your aquatic adventure!")
            }
            MenuWidget::Adventure => {
                Some("Feed fish and fight aliens!\nClick here to continue\nyour adventure...")
            }
            MenuWidget::TimeTrial => Some("How much money can you earn before time runs out?"),
            MenuWidget::Challenge => Some("Can you fend off the increasingly difficult aliens?"),
            MenuWidget::VirtualTank => {
                Some("Buy and raise your own custom fish, then use them as a screensaver!")
            }
            _ => None,
        });
        if let (Some(t), Some(bubble)) = (text, img.get("IMAGE_SELECTORSPEECHBUBBLE")) {
            out.blit(
                bubble,
                (0, 0, bubble.width as i32, bubble.height as i32),
                (45, 20),
                [255; 3],
                (0, 0, W as i32, H as i32),
            );
            let (rx, ry, rw, rh) = (64, 40, 214, 60);
            let lines: Vec<String> = t.split('\n').flat_map(|p| hint.wrap(p, rw)).collect();
            let lh = hint.line_spacing();
            let mut y = ry + (rh - lines.len() as i32 * lh) / 2 + hint.ascent();
            for l in &lines {
                let x = rx + (rw - hint.width(l.as_bytes())) / 2;
                hint.draw(&mut out, l.as_bytes(), x, y, [0, 0, 100]);
                y += lh;
            }
        } else if let (Some(w), Some(bubble)) = (who, img.get("IMAGE_SELECTORSPEECHBUBBLE")) {
            self.draw_welcome(img, &mut out, bubble, w);
        }
        Some(out)
    }

    /// The welcome (`0x0051e280`): WELCOME BACK / WELCOME TO centred in
    /// the bubble at y 0x21, the name in `FONT_BLAMBOTPRO15` centred with
    /// its baseline at 0x4d, and the link under it.
    fn draw_welcome(&self, img: &GameImages, out: &mut Rgba, bubble: &Rgba, w: &Welcome) {
        let full = (0, 0, W as i32, H as i32);
        out.blit(
            bubble,
            (0, 0, bubble.width as i32, bubble.height as i32),
            (45, 20),
            [255; 3],
            full,
        );
        let centre = |width: i32| (250 - width) / 2 + 45;
        let id = if w.back {
            "IMAGE_WELCOMEBACK"
        } else {
            "IMAGE_WELCOMETO"
        };
        if let Some(t) = img.get(id) {
            out.blit(
                t,
                (0, 0, t.width as i32, t.height as i32),
                (centre(t.width as i32), 0x21),
                [255; 3],
                full,
            );
        }
        if let Some(f) = &self.name {
            // The name ends in "!" (seen in the original).
            let n = format!("{}!", w.name);
            let n = n.as_bytes();
            f.draw(out, n, centre(f.width(n)), 0x4d, [0, 0, 100]);
        }
        if let (Some(f), Some(r)) = (&self.tiny, self.link_rect()) {
            let colour = if w.link_over {
                [100, 100, 0xdc]
            } else {
                [0, 0, 0x78]
            };
            let base = r.1 + f.ascent();
            f.draw(out, LINK_TEXT.as_bytes(), r.0, base, colour);
            // Underlined only under the mouse (no underline in the
            // original's frame without hover).
            if w.link_over {
                fill(out, (r.0, base + 1, r.2, 1), colour);
            }
        }
    }

    /// The bubble link's rect (screen pixels).
    pub fn link_rect(&self) -> Option<Rect> {
        let f = self.tiny.as_ref()?;
        Some((
            LINK_POS.0,
            LINK_POS.1,
            f.width(LINK_TEXT.as_bytes()),
            f.ascent() + 2,
        ))
    }

    /// Where a profile dialog goes and its parts
    /// (`game-selector.md#profiles`): NEW USER is 400 wide and centred,
    /// WHO ARE YOU? 400 wide at the upper left; a notice is a one-button
    /// dialog.
    pub fn profile_geom(&self, img: &GameImages, d: ProfileDialog) -> Option<DialogGeom> {
        let (left, _, right, bottom) = INSETS;
        match d {
            ProfileDialog::ConfirmDelete(name) => {
                // A plain two-button DoDialog (`framework/dialog.md`).
                let body = confirm_delete_text(name).1;
                let h = self.dialog_height(img, &body, 13)?;
                Some(DialogGeom {
                    pos: (DIALOG_X, DIALOG_Y),
                    size: (348, h),
                    buttons: two_button_rects(348, h).to_vec(),
                    edit: None,
                    rows: Vec::new(),
                })
            }
            ProfileDialog::Notice(n) => {
                // 13 px taller than a one-button dialog's formula, like the
                // two-button case (measured: 348x183 for a 3-line body).
                let body = n.text().1;
                let h = self.dialog_height(img, body, 13)?;
                Some(DialogGeom {
                    pos: (DIALOG_X, DIALOG_Y),
                    size: (348, h),
                    buttons: vec![(left, h - bottom - BTN_H, 348 - left - right, BTN_H)],
                    edit: None,
                    rows: Vec::new(),
                })
            }
            ProfileDialog::NewUser => {
                let h = NEW_USER_H;
                Some(DialogGeom {
                    pos: ((W as i32 - PROFILE_W) / 2, (H as i32 - h) / 2),
                    size: (PROFILE_W, h),
                    buttons: two_button_rects(PROFILE_W, h).to_vec(),
                    // The edit widget (48, h - 110, w - 96, 24) with
                    // IMAGE_EDITBOX drawn 8 / 4 px outside it.
                    edit: Some((48 - 8, h - 110 - 4, PROFILE_W - 96 + 16, 24 + 8)),
                    rows: Vec::new(),
                })
            }
            ProfileDialog::WhoAreYou { rows } => {
                let h = WHO_H;
                let n = rows.min(WHO_ROWS_MAX) as i32;
                let (lx, ly, lw, _) = WHO_LIST;
                let [ok, cancel] = two_button_rects(PROFILE_W, h);
                let up = |r: Rect| (r.0, r.1 - BTN_H, r.2, r.3);
                Some(DialogGeom {
                    pos: WHO_POS,
                    size: (PROFILE_W, h),
                    buttons: vec![ok, cancel, up(ok), up(cancel)],
                    edit: None,
                    rows: (0..n)
                        .map(|i| (lx + 1, ly + 4 + i * WHO_ROW_H, lw - 2, WHO_ROW_H))
                        .collect(),
                })
            }
        }
    }

    fn render_new_user(
        &self,
        img: &GameImages,
        g: &DialogGeom,
        header: &str,
        text: &str,
        hot: Option<(usize, Btn)>,
    ) -> Option<Rgba> {
        let (w, h) = g.size;
        let mut out = self.panel(img, w, h, header, NEW_USER_BODY)?;
        let e = g.edit?;
        if let Some(b) = img.get("IMAGE_EDITBOX") {
            out.draw_image_box(b, e);
        }
        let f = self.list.as_ref()?;
        let t = text.as_bytes();
        // FONT_LIDDIE12, placed to match the original's frames.
        let (x, base) = (e.0 + 12, e.1 + 22);
        f.draw(&mut out, t, x, base, EDIT_INK);
        // The caret after the text.
        fill(
            &mut out,
            (x + f.width(t) + 1, base - f.ascent() + 2, 2, f.ascent()),
            EDIT_INK,
        );
        // NEW USER's OK / CANCEL labels are white (seen in the original).
        for (k, (r, label)) in g.buttons.iter().zip(["OK", "CANCEL"]).enumerate() {
            let s = hot.filter(|h| h.0 == k).map_or(Btn::Up, |h| h.1);
            self.button_ink(img, &mut out, *r, label, s, [255; 3])?;
        }
        Some(out)
    }

    fn render_who(
        &self,
        img: &GameImages,
        g: &DialogGeom,
        rows: &[String],
        (selected, over): (usize, Option<usize>),
        hot: Option<(usize, Btn)>,
    ) -> Option<Rgba> {
        let (w, h) = g.size;
        let mut out = self.panel(img, w, h, "WHO ARE YOU?", "")?;
        let f = self.list.as_ref()?;
        let (lx, ly, lw, lh) = WHO_LIST;
        fill(&mut out, WHO_LIST, [0, 0, 0]);
        fill(&mut out, (lx + 1, ly + 1, lw - 2, lh - 2), [53, 43, 29]);
        for (i, (r, name)) in g.rows.iter().zip(rows).enumerate() {
            // The selection is a red bar; the row under the mouse is
            // white, the rest yellow (seen in the original).
            if i == selected {
                fill(&mut out, *r, [188, 22, 22]);
            }
            let colour = if over == Some(i) {
                [255, 255, 255]
            } else {
                [255, 225, 73]
            };
            let t = name.as_bytes();
            let x = r.0 + (r.2 - f.width(t)) / 2;
            f.draw(&mut out, t, x, r.1 + WHO_BASELINE, colour);
        }
        // Rename and Delete have white labels (seen in the original).
        let labels = ["OK", "CANCEL", "Rename", "Delete"];
        for (k, (r, label)) in g.buttons.iter().zip(labels).enumerate() {
            let s = hot.filter(|h| h.0 == k).map_or(Btn::Up, |h| h.1);
            let ink = if k < 2 { [255, 255, 100] } else { [255; 3] };
            self.button_ink(img, &mut out, *r, label, s, ink)?;
        }
        Some(out)
    }

    /// The standard dialog panel with header and body
    /// (`framework/dialog.md`), height for `buttons` button rows.
    fn panel(&self, img: &GameImages, w: i32, h: i32, header: &str, body: &str) -> Option<Rgba> {
        let (head, f10) = (self.f15.as_ref()?, self.f10.as_ref()?);
        let panel = img.get("IMAGE_DIALOG")?;
        let (left, top, right, _) = INSETS;
        let inner = w - left - right;
        let mut out = Rgba::new_transparent(w as u32, h as u32);
        out.draw_image_box(panel, (0, 0, w, h));
        let hy = top - head.ascent_padding() + head.ascent();
        head.draw(
            &mut out,
            header.as_bytes(),
            left + (inner - head.width(header.as_bytes())) / 2,
            hy,
            [255, 200, 0],
        );
        let mut y =
            hy - head.ascent() + head.glyph_height() + 15 + f10.ascent() - f10.ascent_padding();
        for para in body.split('\n') {
            for l in f10.wrap(para, inner - 4) {
                let x = left + 2 + (inner - 4 - f10.width(l.as_bytes())) / 2;
                f10.draw(&mut out, l.as_bytes(), x, y, [255; 3]);
                y += f10.line_spacing();
            }
            if para.is_empty() {
                y += f10.line_spacing();
            }
        }
        Some(out)
    }

    fn body_lines(&self, body: &str, inner: i32) -> i32 {
        let Some(f10) = &self.f10 else { return 0 };
        body.split('\n')
            .map(|p| {
                if p.is_empty() {
                    1
                } else {
                    f10.wrap(p, inner - 4).len() as i32
                }
            })
            .sum()
    }

    fn dialog_height(&self, img: &GameImages, body: &str, extra: i32) -> Option<i32> {
        self.dialog_height_w(img, 348, body, extra)
    }

    fn dialog_height_w(&self, img: &GameImages, w: i32, body: &str, extra: i32) -> Option<i32> {
        let (head, f10) = (self.f15.as_ref()?, self.f10.as_ref()?);
        let panel = img.get("IMAGE_DIALOG")?;
        let (left, top, right, bottom) = INSETS;
        let inner = w - left - right;
        let pref = top
            + head.line_spacing()
            + 10
            + self.body_lines(body, inner) * f10.line_spacing()
            + 8
            + BTN_H
            + bottom
            + extra;
        Some(pref.max(panel.height as i32 * 2 / 3 + 10))
    }

    fn button(
        &self,
        img: &GameImages,
        out: &mut Rgba,
        r: Rect,
        label: &str,
        state: Btn,
    ) -> Option<()> {
        self.button_ink(img, out, r, label, state, [255, 255, 100])
    }

    fn button_ink(
        &self,
        img: &GameImages,
        out: &mut Rgba,
        r: Rect,
        label: &str,
        state: Btn,
        ink: [u8; 3],
    ) -> Option<()> {
        let f12 = self.f12.as_ref()?;
        let b = img.get("IMAGE_DIALOGBUTTON")?;
        let cel = match state {
            Btn::Up => 0,
            Btn::Over => 1,
            Btn::Down => 2,
        };
        out.draw_image_box(&b.crop(cel * b.width / 3, 0, b.width / 3, b.height), r);
        let (lx, ly) = label_origin(f12, label.as_bytes(), r);
        f12.draw(out, label.as_bytes(), lx, ly, ink);
        Some(())
    }

    fn one_button_dialog(
        &self,
        img: &GameImages,
        header: &str,
        body: &str,
        label: &str,
        hot: Option<(usize, Btn)>,
    ) -> Option<Rgba> {
        let h = self.dialog_height(img, body, 0)?;
        let mut out = self.panel(img, 348, h, header, body)?;
        let (left, _, right, bottom) = INSETS;
        let r = (left, h - bottom - BTN_H, 348 - left - right, BTN_H);
        self.button(img, &mut out, r, label, hot.map_or(Btn::Up, |h| h.1))?;
        Some(out)
    }

    /// Two side-by-side buttons, 8 px apart, 13 px taller than one
    /// (`framework/dialog.md`, two buttons). Returns the buttons' rects
    /// relative to the dialog.
    fn two_button_dialog(
        &self,
        img: &GameImages,
        header: &str,
        body: &str,
        labels: [&str; 2],
        hot: Option<(usize, Btn)>,
    ) -> Option<(Rgba, [Rect; 2])> {
        let h = self.dialog_height(img, body, 13)?;
        let mut out = self.panel(img, 348, h, header, body)?;
        let rects = two_button_rects(348, h);
        for (k, r) in rects.iter().enumerate() {
            let s = hot.filter(|h| h.0 == k).map_or(Btn::Up, |h| h.1);
            self.button(img, &mut out, *r, labels[k], s)?;
        }
        Some((out, rects))
    }

    /// Screen rects of a two-button dialog's buttons (QUIT/CANCEL,
    /// LEAVE/CANCEL).
    pub fn two_button_screen_rects(&self, img: &GameImages, body: &str) -> Option<[Rect; 2]> {
        let h = self.dialog_height(img, body, 13)?;
        Some(two_button_rects(348, h).map(|(x, y, w, hh)| (x + DIALOG_X, y + DIALOG_Y, w, hh)))
    }

    /// Screen rect of a one-button dialog's button (Game Paused).
    pub fn one_button_screen_rect(&self, img: &GameImages, body: &str) -> Option<Rect> {
        let h = self.dialog_height(img, body, 0)?;
        let (left, _, right, bottom) = INSETS;
        Some((
            DIALOG_X + left,
            DIALOG_Y + h - bottom - BTN_H,
            348 - left - right,
            BTN_H,
        ))
    }

    /// The Options dialog (`options-dialog.md#dialog`): sliders and
    /// checkboxes drawn (inactive in v0.1.0), then Help, Back to Main Menu
    /// and OK stacked upward from the bottom.
    fn render_options(&self, img: &GameImages, hot: Option<(usize, Btn)>) -> Option<Rgba> {
        let f10 = self.f10.as_ref()?;
        let (w, h) = (OPTIONS_W, OPTIONS_H);
        let mut out = self.panel(img, w, h, "Options", "")?;
        let line = [255, 255, 255];
        f10.draw(&mut out, b"Music", 0x30, 0x4e, line);
        f10.draw(&mut out, b"Sound Fx", 0x30, 0x6e, line);
        if let (Some(track), Some(thumb)) =
            (img.get("IMAGE_SLIDERTRACK"), img.get("IMAGE_SLIDERTHUMB"))
        {
            for y in [0x3a, 0x5a] {
                let sw = w - 0xc0;
                let ty = y + (33 - track.height as i32) / 2;
                out.draw_image_box(track, (0x98, ty, sw, track.height as i32));
                // Thumbs at full volume (the original's defaults here).
                let tx = 0x98 + sw - thumb.width as i32;
                out.blit(
                    thumb,
                    (0, 0, thumb.width as i32, thumb.height as i32),
                    (tx, y + (33 - thumb.height as i32) / 2),
                    [255; 3],
                    (0, 0, w, h),
                );
            }
        }
        for (x, y, label, on) in [
            (0x21, 0x80, "Fullscreen", false),
            (0xa1, 0x80, "Custom Cursors", false),
            (0x21, 0xac, "Hardware Acceleration", true),
        ] {
            if let Some(c) = img.get(if on {
                "IMAGE_CHECKED"
            } else {
                "IMAGE_UNCHECKED"
            }) {
                out.blit(
                    c,
                    (0, 0, c.width as i32, c.height as i32),
                    (x, y),
                    [255; 3],
                    (0, 0, w, h),
                );
            }
            f10.draw(&mut out, label.as_bytes(), x + 0x2b, y + 0x18, line);
        }
        for (k, (r, label)) in options_buttons().iter().enumerate() {
            let s = hot.filter(|h| h.0 == k).map_or(Btn::Up, |h| h.1);
            self.button(img, &mut out, *r, label, s)?;
        }
        Some(out)
    }

    fn render_end(&self, img: &GameImages) -> Option<Rgba> {
        let f15 = self.f15.as_ref()?;
        let f10 = self.f10.as_ref()?;
        let mut out = img.get("IMAGE_SELECTORSCREEN")?.clone();
        let (pw, ph) = (420, 200);
        let mut p = self.panel(img, pw, ph, "End of the Preview", "")?;
        let lines = [
            "Thanks for playing the OpenInsaniquarium preview!",
            "Tanks 1-4 and level 5-1 are playable in this build.",
            "Tank 5 and the other modes are coming.",
            "",
            "Click to return to the main menu.",
        ];
        let mut y = 70;
        for l in lines {
            let x = (pw - f10.width(l.as_bytes())) / 2;
            f10.draw(&mut p, l.as_bytes(), x, y, [255; 3]);
            y += 22;
        }
        let _ = f15;
        out.blit(
            &p,
            (0, 0, pw, ph),
            ((W as i32 - pw) / 2, 140),
            [255; 3],
            (0, 0, W as i32, H as i32),
        );
        Some(out)
    }
}

fn two_button_rects(w: i32, h: i32) -> [Rect; 2] {
    let (left, _, right, bottom) = INSETS;
    let inner = w - left - right;
    let bw = (inner - 8) / 2;
    let by = h - bottom - BTN_H;
    [(left, by, bw, BTN_H), (left + bw + 8, by, bw, BTN_H)]
}

/// Options' buttons relative to the dialog: Help, Back to Main Menu, OK,
/// 34 px apart upward from the footer (`OptionsDialog::Resize`).
fn options_buttons() -> [(Rect, &'static str); 3] {
    let (left, _, right, bottom) = INSETS;
    let inner = OPTIONS_W - left - right;
    let ok_y = OPTIONS_H - bottom - BTN_H;
    [
        ((left, ok_y - 0x44, inner, BTN_H), "Help"),
        ((left, ok_y - 0x22, inner, BTN_H), "Back to Main Menu"),
        ((left, ok_y, inner, BTN_H), "OK"),
    ]
}

/// Options' buttons in screen pixels: Help, Back to Main Menu, OK.
pub fn options_screen_rects() -> [Rect; 3] {
    options_buttons().map(|((x, y, w, h), _)| (x + OPTIONS_POS.0, y + OPTIONS_POS.1, w, h))
}

const NEW_USER_BODY: &str = "\nPlease enter your name.";

/// Fill a rect with an opaque colour, clipped to the image.
fn fill(img: &mut Rgba, (x, y, w, h): Rect, [r, g, b]: [u8; 3]) {
    for j in y.max(0)..(y + h).min(img.height as i32) {
        for i in x.max(0)..(x + w).min(img.width as i32) {
            img.pixels[(j as u32 * img.width + i as u32) as usize] = [r, g, b, 255];
        }
    }
}

pub const LEAVE_BODY: &str = "Do you want to return to the\nmain menu?\n\nYour game will be saved.";
pub const QUIT_BODY: &str = "Stop the insanity?";
pub const PAUSED_BODY: &str = "Click to resume game";

/// A DialogButton's label origin (`framework/dialog.md#buttons`), text
/// offset (−2, 0).
fn label_origin(f: &ImageFont, label: &[u8], (x, y, w, h): Rect) -> (i32, i32) {
    let a = f.ascent();
    (
        x + (w - f.width(label)) / 2 - 2,
        y + (h - a / 6 - f.ascent_padding() - 1 + a) / 2,
    )
}
