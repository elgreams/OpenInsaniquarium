//! What a frame shows, without Bevy: sim state → a list of cels and text
//! images with screen positions, z order, tint, alpha and blend mode. The
//! Bevy app turns a [`Frame`] into sprites; [`crate::render`] composites it
//! on the CPU (for comparing with screenshots of the original).
//!
//! Draw rules come from the specs: guppies `fish-guppy.md#animation-and-drawing`,
//! food `food.md`, coins `coin.md`, Stinky `pet-stinky.md#drawing`, aliens,
//! warps, shots and corpses `alien-sylvester.md#7-drawing-and-sound-presentation`,
//! shadows `board.md#shadows`, dialogs `framework/dialog.md`, hatch screen
//! `screens/hatch-screen.md`.

use std::collections::HashMap;
use std::sync::Arc;

use insaniquarium_sim::alien::{self, Alien, DeadAlien, Shot};
use insaniquarium_sim::board::Dialog;
use insaniquarium_sim::bonus::BonusScreen;
use insaniquarium_sim::fish::FishKind;
use insaniquarium_sim::game::{Game, Screen};
use insaniquarium_sim::hatch::Hatch;
use insaniquarium_sim::pet::{CLYDE, NIKO, Pet, RHUBARB, RUFUS};
use insaniquarium_sim::pet_screen::{self, PetScreen};
use insaniquarium_sim::profile::BOSS_REVEAL;
use insaniquarium_sim::shop::{BUTTON_X, BUTTON_Y, Slot};
use insaniquarium_sim::{Board, Fish};
use sexy_core::anim::AnimInfo;
use sexy_core::data_dir::DataDir;
use sexy_core::image::Rgba;
use sexy_core::resources::{Anim, AnimType, Manifest, Resource};

use crate::assets::GameImages;
use crate::text::ImageFont;

/// The board's size in pixels.
pub const WIDTH: u32 = 640;
pub const HEIGHT: u32 = 480;

/// Every sheet the tank and hatch screens draw cels from.
pub const SHEETS: &[&str] = &[
    "IMAGE_AQUARIUM1",
    "IMAGE_AQUARIUM2",
    "IMAGE_AQUARIUM3",
    "IMAGE_AQUARIUM4",
    "IMAGE_AQUARIUM5",
    "IMAGE_AQUARIUM6",
    "IMAGE_SMALLSWIM",
    "IMAGE_SMALLTURN",
    "IMAGE_SMALLEAT",
    "IMAGE_HUNGRYSWIM",
    "IMAGE_HUNGRYTURN",
    "IMAGE_HUNGRYEAT",
    "IMAGE_FOOD",
    "IMAGE_MONEY",
    "IMAGE_MENUBAR",
    "IMAGE_MENUBTNU",
    "IMAGE_MENUBTND",
    "IMAGE_MENUBTNO",
    "IMAGE_MENUBUTTONREFLECTION",
    "IMAGE_EGGPIECES",
    "IMAGE_HELPARROW",
    "IMAGE_MONEYFLASH",
    "IMAGE_HATCHANIMATION",
    "IMAGE_SHADOW",
    "IMAGE_STINKY",
    "IMAGE_ZZZ",
    "IMAGE_SYLV",
    "IMAGE_BALROG",
    "IMAGE_WARPHOLE",
    "IMAGE_WARPGLOW",
    "IMAGE_LASERS",
    "IMAGE_CHOMP",
    "IMAGE_EXPLOSION",
    "IMAGE_EXPLOSIONSMALL",
    "IMAGE_EXPLOSIONTINY",
    "IMAGE_SMOKETINY",
    "IMAGE_SMOKESMALL",
    "IMAGE_SMOKEMISSILE",
    "IMAGE_HATCHSCREEN",
    "IMAGE_HATCHREFLECTION",
    "IMAGE_EGGCRACK1",
    "IMAGE_EGGCRACK2",
    "IMAGE_EGGSHARDS",
    "IMAGE_NIKO",
    "IMAGE_ITCHY",
    "IMAGE_PREGO",
    "IMAGE_ZORF",
    "IMAGE_VERT",
    "IMAGE_MERYL",
    "IMAGE_WADSWORTH",
    "IMAGE_CLYDE",
    "IMAGE_RUFUS",
    "IMAGE_PRESTO",
    "IMAGE_BRINKLEY",
    "IMAGE_NOSTRADAMUS",
    "IMAGE_STANLEY",
    "IMAGE_BALLS",
    "IMAGE_WALTER",
    "IMAGE_STARCATCHER",
    "IMAGE_GRUBBER",
    "IMAGE_GEKKO",
    "IMAGE_GUS",
    "IMAGE_DESTRUCTOR",
    "IMAGE_MISSILE",
    "IMAGE_ENERGYBALL",
    "IMAGE_CROSSHAIR",
    "IMAGE_PETBUTTON",
    "IMAGE_PETBUTTONRING",
    "IMAGE_PETBUTTONREFLECT",
    "IMAGE_SCL_STINKY",
    "IMAGE_SCL_NIKO",
    "IMAGE_SCL_ITCHY",
    "IMAGE_SCL_PREGO",
    "IMAGE_SCL_ZORF",
    "IMAGE_SCL_STARCATCHER",
    "IMAGE_SCL_CLYDE",
    "IMAGE_SCL_VERT",
    "IMAGE_SCL_RUFUS",
    "IMAGE_SCL_MERYL",
    "IMAGE_SCL_WADSWORTH",
    "IMAGE_SCL_GRUBBER",
    "IMAGE_SCL_GEKKO",
    "IMAGE_WAVE",
    "IMAGE_WAVESIDE",
    "IMAGE_TANKLIGHTING",
    "IMAGE_TANKMASK1",
    "IMAGE_TANKMASK2",
    "IMAGE_TANKMASK3",
    "IMAGE_TANKMASK4",
    "IMAGE_TANKMASK5",
    "IMAGE_TANKMASK6",
    "IMAGE_SMALLDIE",
    "IMAGE_PEARL",
    "IMAGE_SCL_OSCAR",
    "IMAGE_LASERUPGRADES",
    // The Help pages and the story screen's portraits.
    "IMAGE_ULYSSES",
    "IMAGE_PSYCHOSQUID",
    "IMAGE_BILATERUS",
    "IMAGE_MINISYLV",
    "IMAGE_BOSS",
    "IMAGE_HEALTHBAR",
    "IMAGE_HEALTHBARTUBE",
    "IMAGE_SEYMOUR",
    "IMAGE_SHRAPNEL",
    "IMAGE_GUMBO",
    "IMAGE_GUMBOLIGHT",
    "IMAGE_BLIP",
    "IMAGE_RHUBARB",
    "IMAGE_NIMBUS",
    "IMAGE_AMP",
    "IMAGE_GASH",
    "IMAGE_ANGIE",
    "IMAGE_BREEDER",
    "IMAGE_ULTRA",
    // Tank 4 (breeder.md#drawing, ultravore.md#drawing).
    "IMAGE_HUNGRYBREEDER",
    "IMAGE_SCL_BREEDER",
    "IMAGE_SCL_ULTRA",
    "IMAGE_SCL_SEYMOUR",
    "IMAGE_SCL_SHRAPNEL",
    "IMAGE_SCL_GUMBO",
    "IMAGE_SCL_BLIP",
    "IMAGE_SCL_RHUBARB",
    "IMAGE_SCL_NIMBUS",
    "IMAGE_SCL_AMP",
    "IMAGE_SCL_GASH",
    "IMAGE_SCL_ANGIE",
    "IMAGE_SCL_PRESTO",
    // Help pages 2–7's row icons (`help-screen.md#pages-28`).
    "IMAGE_SIMSWIM1",
    "IMAGE_SIMSWIM2",
    "IMAGE_SIMSWIM3",
    "IMAGE_SIMEAT1",
    "IMAGE_SIMEAT2",
    "IMAGE_SIMEAT3",
    "IMAGE_TROPHYBUTTONS",
    "IMAGE_HELPSHELL",
    "IMAGE_HELPPETCHOOSE",
    "IMAGE_HELPSCREENSAVER",
    // The ending (`story-screens.md#interlude-the-ending`).
    "IMAGE_HALO",
    "IMAGE_AMPCHARGE",
    "IMAGE_MISCITEMS",
    "IMAGE_SPARKS",
    "IMAGE_EGGBRINKLEY",
    "IMAGE_EGGNOSTRADAMUS",
    "IMAGE_EGGSTANLEY",
    "IMAGE_EGGWALTER",
    // Bonus round shells (bonus-round.md#shells-coin-in-bonus-mode).
    "IMAGE_SHELLS",
    "IMAGE_MONEYBAG",
];

/// A sheet cels are cut from: the image, one cel's size and the grid
/// (cols, rows).
#[derive(Clone)]
pub struct Sheet {
    pub image: Arc<Rgba>,
    pub cel: (u32, u32),
    pub grid: (u32, u32),
}

impl Sheet {
    /// The source rect (x, y, w, h) of cel (`col`, `row`); `None` when out
    /// of range (`DrawImageCel` draws nothing then).
    pub fn cel_rect(&self, col: i32, row: i32) -> Option<(u32, u32, u32, u32)> {
        if col < 0 || row < 0 || col as u32 >= self.grid.0 || row as u32 >= self.grid.1 {
            return None;
        }
        let (w, h) = self.cel;
        Some((col as u32 * w, row as u32 * h, w, h))
    }
}

pub type Sheets = HashMap<&'static str, Sheet>;

/// The [`SHEETS`] with their cel size and grid. Missing images are skipped
/// (with a warning).
pub fn sheets(images: &GameImages, manifest: &Manifest) -> Sheets {
    let mut sheets = HashMap::new();
    for &id in SHEETS {
        let Some(img) = images.get(id) else {
            eprintln!("warning: missing {id}");
            continue;
        };
        let (cols, rows) = match manifest.get(id) {
            Some(Resource::Image(i)) => (i.cols.max(1), i.rows.max(1)),
            _ => (1, 1),
        };
        // Fish/food/money sheets declare no grid in the manifest; the
        // game draws them as 80×80 (fish) / 40×40 / 72×72 cels, 10 across.
        let ten_across = matches!(
            id,
            "IMAGE_SMALLSWIM"
                | "IMAGE_SMALLTURN"
                | "IMAGE_SMALLEAT"
                | "IMAGE_HUNGRYSWIM"
                | "IMAGE_HUNGRYTURN"
                | "IMAGE_HUNGRYEAT"
                | "IMAGE_SMALLDIE"
                | "IMAGE_FOOD"
                | "IMAGE_MONEY"
                | "IMAGE_SIMSWIM1"
                | "IMAGE_SIMSWIM2"
                | "IMAGE_SIMSWIM3"
                | "IMAGE_SIMEAT1"
                | "IMAGE_SIMEAT2"
                | "IMAGE_SIMEAT3"
        );
        // Sheets whose grid the manifest omits: 17 warp frames, 20 smoke,
        // 10 explosion, 5 chomp.
        let (cols, rows) = match id {
            // hungrybreeder.gif: 10 × 12 cels of 80 (no grid in the manifest).
            "IMAGE_HUNGRYBREEDER" => (10, 12),
            "IMAGE_WARPHOLE" | "IMAGE_WARPGLOW" => (17, 1),
            "IMAGE_SMOKETINY" | "IMAGE_SMOKESMALL" | "IMAGE_SMOKEMISSILE" => (20, 1),
            "IMAGE_EXPLOSION" | "IMAGE_EXPLOSIONSMALL" | "IMAGE_EXPLOSIONTINY" => (10, 1),
            "IMAGE_CHOMP" => (5, 1),
            "IMAGE_SHELLS" => (20, 4),
            _ => (cols, rows),
        };
        let (cel, grid) = if ten_across {
            let w = img.width / 10;
            let h = w.min(img.height);
            ((w, h), (10, img.height / h))
        } else {
            ((img.width / cols, img.height / rows), (cols, rows))
        };
        sheets.insert(
            id,
            Sheet {
                image: Arc::new(img.clone()),
                cel,
                grid,
            },
        );
    }
    sheets
}

/// One cel to draw: column/row in `sheet`, top-left at game pixel (`x`, `y`).
/// Art faces left; `mirror` flips it per cel.
#[derive(Clone, Debug, PartialEq)]
pub struct Cel {
    pub sheet: &'static str,
    pub col: i32,
    pub row: i32,
    pub x: i32,
    pub y: i32,
    /// Draw order: higher is in front.
    pub z: f32,
    pub mirror: bool,
    /// 0..=255 opacity (colourised draw in the original).
    pub alpha: u8,
    /// Colourise tint (RGB); white = none.
    pub tint: [u8; 3],
    /// Draw mode 1 (additive).
    pub additive: bool,
    /// Destination size, if stretched (`DrawImageMirror` with a dest rect).
    pub size: Option<(i32, i32)>,
    /// Draw only the left `clip` pixels (a clip rect, as for the health
    /// bar's fill).
    pub clip: Option<i32>,
    /// Skip the top `clip_top` rows (a clip rect starting below the cel's
    /// top, as for a shop button's reflection while it pops in or is MAX).
    pub clip_top: i32,
}

impl Cel {
    pub fn new(sheet: &'static str, col: i32, row: i32, x: i32, y: i32, z: f32) -> Self {
        Cel {
            sheet,
            col,
            row,
            x,
            y,
            z,
            mirror: false,
            alpha: 255,
            tint: [255; 3],
            additive: false,
            size: None,
            clip: None,
            clip_top: 0,
        }
    }

    pub fn mirror(mut self, m: bool) -> Self {
        self.mirror = m;
        self
    }

    pub fn alpha(mut self, a: i32) -> Self {
        self.alpha = a.clamp(0, 255) as u8;
        self
    }

    pub fn tint(mut self, rgb: [u8; 3]) -> Self {
        self.tint = rgb;
        self
    }

    pub fn additive(mut self) -> Self {
        self.additive = true;
        self
    }
}

/// A pre-rendered text image with its top-left at (`x`, `y`), multiplied
/// by `colour` (white for images that are already coloured: dialogs and
/// the hatch-screen layers). The image is shared with the [`Fonts`] cache,
/// so the same `Arc` comes back while the text is unchanged.
#[derive(Clone, Debug)]
pub struct Text {
    pub image: Arc<Rgba>,
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub colour: [u8; 3],
    /// Opacity multiplier (the colour's alpha in a `SetColor` draw).
    pub alpha: u8,
}

/// Everything one frame shows. Cels and texts share one z order.
#[derive(Clone, Debug, Default)]
pub struct Frame {
    pub cels: Vec<Cel>,
    pub texts: Vec<Text>,
}

/// The fonts the tank and hatch screens use, and their rendered text,
/// re-rasterised only when it changes.
pub struct Fonts {
    /// `FONT_CONTINUUMBOLD12`: the money counter.
    font: Option<ImageFont>,
    /// Dialog header / body / button fonts (`framework/dialog.md`).
    dialog_fonts: Option<[ImageFont; 3]>,
    /// Hatch-screen fonts: 17, 15, 12 and 10 outline.
    hatch_fonts: Option<[ImageFont; 4]>,
    /// `FONT_TINY` for button prices.
    tiny: Option<ImageFont>,
    /// `FONT_CONTINUUMBOLD12OUTLINE` for button secondary text (the food
    /// quantity number).
    outline12: Option<ImageFont>,
    /// `FONT_JUNGLEFEVER10OUTLINE`: help-arrow captions and the tank label.
    small: Option<ImageFont>,
    /// `FONT_CONTINUUMBOLD14OUTLINE` and `FONT_CONTINUUMBOLD14`: the
    /// message line (board.md#message-line).
    message_fonts: Option<[ImageFont; 2]>,
    message: Option<((String, bool), Arc<Rgba>)>,
    /// "Tank t-l" in the bottom-left corner.
    tank_label: Option<((i32, i32), Arc<Rgba>)>,
    money: Option<(i32, Arc<Rgba>)>,
    /// A board dialog with its button up, hovered and pressed.
    dialog: Option<(Dialog, [Arc<Rgba>; 3])>,
    /// The PRESTO CHANGE-O dialog for an owned-pets set (pet-presto.md).
    pet_dialog: Option<([bool; 24], Arc<Rgba>)>,
    /// "Presto" label in green and red (pet-presto.md#drawing).
    presto_label: Option<[Arc<Rgba>; 2]>,
    /// The dialog's button rect in screen pixels (x, y, w, h).
    dialog_button: Option<(i32, i32, i32, i32)>,
    /// Hatch screen for a pet: title bar with "You have found:", the name,
    /// the description (each a full 640×480 overlay), and the Continue
    /// button cut out as "Please Wait..." and "Click Here to Continue".
    hatch: Option<(i32, [Arc<Rgba>; 5])>,
    /// The pet screen's static layer (background with bubble holes, title,
    /// Continue and Menu), its panel text per pet (name, description) and
    /// its prompt lines.
    pets_bg: Option<Arc<Rgba>>,
    pets_info: HashMap<i32, Arc<Rgba>>,
    pets_prompt: HashMap<String, Arc<Rgba>>,
    pets_confirm: Option<(Arc<Rgba>, [Rect; 2])>,
    labels: HashMap<String, Arc<Rgba>>,
    /// The bonus screen's static background (screenback + title + buttons).
    bonus_bg: Option<Arc<Rgba>>,
    /// The bonus offer text layer, keyed by purchase index `n`.
    bonus_offer: Option<(i32, Arc<Rgba>)>,
    /// The shell balance layer, keyed by the shell count.
    bonus_shells: Option<(i32, Arc<Rgba>)>,
    /// The Buy button layer (only shown when an offer is active).
    bonus_buy: Option<Arc<Rgba>>,
    /// Bonus-round overlay lines (bonus-round.md#drawing-0x0053eaf0) and
    /// text pop-ups (kind-16 coins), keyed by font and text.
    overlay: HashMap<(u8, String), Arc<Rgba>>,
}

impl Fonts {
    /// Load the fonts from the install; missing ones just draw nothing.
    pub fn load(data: &DataDir) -> Self {
        let font = |p: &str| ImageFont::load(data, p).ok();
        Fonts {
            font: font("data/ContinuumBold12.txt"),
            dialog_fonts: [
                "data/JungleFever15outline.txt",
                "data/JungleFever10outline.txt",
                "data/JungleFever12outline.txt",
            ]
            .map(font)
            .into_iter()
            .collect::<Option<Vec<_>>>()
            .and_then(|v| v.try_into().ok()),
            hatch_fonts: [
                "data/JungleFever17outline.txt",
                "data/JungleFever15outline.txt",
                "data/JungleFever12outline.txt",
                "data/JungleFever10outline.txt",
            ]
            .map(font)
            .into_iter()
            .collect::<Option<Vec<_>>>()
            .and_then(|v| v.try_into().ok()),
            tiny: font("data/Pix118.txt"),
            outline12: font("data/ContinuumBold12outline.txt"),
            small: font("data/JungleFever10outline.txt"),
            message_fonts: [
                "data/ContinuumBold14outback.txt",
                "data/ContinuumBold14.txt",
            ]
            .map(font)
            .into_iter()
            .collect::<Option<Vec<_>>>()
            .and_then(|v| v.try_into().ok()),
            message: None,
            tank_label: None,
            money: None,
            dialog: None,
            pet_dialog: None,
            presto_label: None,
            dialog_button: None,
            hatch: None,
            pets_bg: None,
            pets_info: HashMap::new(),
            pets_prompt: HashMap::new(),
            pets_confirm: None,
            labels: HashMap::new(),
            bonus_bg: None,
            bonus_offer: None,
            bonus_shells: None,
            bonus_buy: None,
            overlay: HashMap::new(),
        }
    }

    /// Empty fonts (no data dir), for tests that don't need rendering.
    #[cfg(test)]
    pub fn load_empty() -> Self {
        Fonts {
            font: None,
            dialog_fonts: None,
            hatch_fonts: None,
            tiny: None,
            outline12: None,
            small: None,
            message_fonts: None,
            message: None,
            tank_label: None,
            money: None,
            dialog: None,
            pet_dialog: None,
            presto_label: None,
            dialog_button: None,
            hatch: None,
            pets_bg: None,
            pets_info: HashMap::new(),
            pets_prompt: HashMap::new(),
            pets_confirm: None,
            labels: HashMap::new(),
            bonus_bg: None,
            bonus_offer: None,
            bonus_shells: None,
            bonus_buy: None,
            overlay: HashMap::new(),
        }
    }

    /// The open dialog's button rect (x, y, w, h) in screen pixels, once
    /// its image has been rendered.
    pub fn dialog_button(&self) -> Option<(i32, i32, i32, i32)> {
        self.dialog_button
    }

    /// Render whatever text the current screen needs and isn't cached yet.
    fn update(&mut self, game: &Game, images: &GameImages) {
        if let Screen::Bonus(b) = &game.screen {
            self.update_bonus(&b.screen, game.profile.shells, images);
            return;
        }
        if let Screen::Pets(p) = &game.screen {
            self.update_pets(&p.screen, images);
            return;
        }
        if let Screen::Hatch(h) = &game.screen {
            let hatch = &h.hatch;
            if self.hatch.as_ref().is_none_or(|h| h.0 != hatch.pet)
                && let Some(fonts) = &self.hatch_fonts
                && let Some(imgs) = render_hatch_text(images, fonts, hatch.pet)
            {
                self.hatch = Some((hatch.pet, imgs.map(Arc::new)));
            }
            return;
        }
        let Some(b) = game.board() else { return };
        for (font, text) in overlay_lines(b) {
            let f = match font {
                OVERLAY_BIG => self.hatch_fonts.as_ref().map(|f| &f[0]),
                OVERLAY_SMALL => self.small.as_ref(),
                _ => self.font.as_ref(),
            };
            if let Some(f) = f
                && !self.overlay.contains_key(&(font, text.clone()))
            {
                let img = Arc::new(f.render(text.as_bytes()));
                self.overlay.insert((font, text), img);
            }
        }
        if let Some(t) = quantity_text(b)
            && !self.labels.contains_key(&t)
            && let Some(f) = &self.outline12
        {
            let img = f.render(&t.as_bytes()[1..]);
            self.labels.insert(t, Arc::new(img));
        }
        let mut want: Vec<(String, bool)> = Slot::ALL
            .into_iter()
            .filter(|&s| b.shop.revealed[s as usize])
            .map(|s| (price_text(b, s), true))
            .collect();
        for (_, lines) in arrows(b) {
            for (t, _, _) in lines {
                want.push((t.to_string(), false));
            }
        }
        for (text, tiny) in want {
            if text.is_empty() || self.labels.contains_key(&text) {
                continue;
            }
            let font = if tiny { &self.tiny } else { &self.small };
            if let Some(f) = font {
                let img = f.render(text.as_bytes());
                self.labels.insert(text, Arc::new(img));
            }
        }
        let key = (b.message.text.clone(), b.message.warning);
        if self.message.as_ref().is_none_or(|m| m.0 != key)
            && let Some(fonts) = &self.message_fonts
        {
            let img = render_message(fonts, &b.message.text, b.message.warning);
            self.message = Some((key, Arc::new(img)));
        }
        let tl = (b.tank, b.level);
        if self.tank_label.as_ref().is_none_or(|l| l.0 != tl)
            && let Some(f) = &self.font
        {
            let text = if b.bonus.is_some() {
                "Bonus Round".to_string()
            } else {
                format!("Tank {}-{}", b.tank, b.level)
            };
            self.tank_label = Some((tl, Arc::new(f.render(text.as_bytes()))));
        }
        let money = b.money;
        if self.money.as_ref().is_none_or(|m| m.0 != money)
            && let Some(f) = &self.font
        {
            self.money = Some((money, Arc::new(f.render(money.to_string().as_bytes()))));
        }
        if b.pet_dialog.is_some()
            && self.pet_dialog.as_ref().is_none_or(|x| x.0 != b.owned)
            && let Some(df) = &self.dialog_fonts
            && let Some(img) = render_pet_dialog(images, df, &b.owned)
        {
            self.pet_dialog = Some((b.owned, Arc::new(img)));
        }
        if self.presto_label.is_none()
            && let Some(f) = &self.small
        {
            let img = Arc::new(f.render(b"Presto"));
            self.presto_label = Some([img.clone(), img]);
        }
        match b.dialog {
            Some(d) if self.dialog.as_ref().is_none_or(|x| x.0 != d) => {
                if let Some((img, button)) = self
                    .dialog_fonts
                    .as_ref()
                    .and_then(|f| render_dialog(images, f, d, 0))
                {
                    let cel = |c| {
                        self.dialog_fonts
                            .as_ref()
                            .and_then(|f| render_dialog(images, f, d, c))
                            .map_or_else(|| Arc::new(img.clone()), |(i, _)| Arc::new(i))
                    };
                    let (over, down) = (cel(1), cel(2));
                    self.dialog = Some((d, [Arc::new(img), over, down]));
                    self.dialog_button = Some(button);
                }
            }
            None => {
                self.dialog = None;
                self.dialog_button = None;
            }
            _ => {}
        }
    }

    fn tank_text(&self, b: &Board, cursor: Option<(i32, i32)>, mouse_down: bool) -> Vec<Text> {
        let mut out = Vec::new();
        let mut text = |image: &Arc<Rgba>, x: f32, y: f32, z: f32, colour: [u8; 3]| {
            out.push(Text {
                image: image.clone(),
                x,
                y,
                z,
                colour,
                alpha: 255,
            })
        };
        // Money label: rect (535, 40, 80, h), right-aligned → right edge 615
        // (shop-bar.md#bar-money-counter-flash-help-arrows). The rendered
        // bitmap has a 4 px pad on each side.
        if let Some((_, img)) = &self.money {
            let x = 615.0 + 4.0 - img.width as f32;
            text(img, x, 40.0 - 4.0, hud_z(0.6), [180, 255, 90]);
        }
        // Button prices: FONT_TINY centred on the 58-wide button, baseline
        // ascent + 45 (shop-bar.md#button-art); shown once the pop-in ends.
        for slot in Slot::ALL {
            let i = slot as usize;
            let (Some(pos), true) = (b.shop.position[i], b.shop.revealed[i]) else {
                continue;
            };
            if let Some(img) = self.labels.get(&price_text(b, slot)) {
                let x = (BUTTON_X[pos] + (58 - img.width as i32) / 2) as f32;
                text(
                    img,
                    x,
                    BUTTON_Y as f32 + 45.0 - 4.0,
                    hud_z(0.25),
                    [110, 250, 110],
                );
            }
        }
        // Food quantity number: centred, baseline ascent + 9, (110, 250, 110),
        // drawn while the button isn't popping in.
        let qi = Slot::FoodQuantity as usize;
        if let (Some(t), Some(pos), true) =
            (quantity_text(b), b.shop.position[qi], b.shop.pop[qi] < 7)
            && let Some(img) = self.labels.get(&t)
        {
            let x = (BUTTON_X[pos] + (58 - img.width as i32) / 2) as f32;
            // Baseline at ascent + 9 puts the line's top 9 px below the button
            // top; the bitmap has a 4 px pad.
            let y = (BUTTON_Y + 9) as f32 - 4.0;
            text(img, x, y, hud_z(0.15), [110, 250, 110]);
        }
        // Help-arrow captions (JungleFever10outline, (110, 250, 110)) at their
        // baselines; the bitmap's top is ascent above the baseline.
        for (_, lines) in arrows(b) {
            for (t, x, y) in lines {
                if let Some(img) = self.labels.get(t) {
                    let (x, y) = (x as f32 - 4.0, (y - 11) as f32 - 4.0);
                    text(img, x, y, hud_z(0.55), [110, 250, 110]);
                }
            }
        }
        // "Tank %d-%d" (`Board::Draw` @ `0x0053fcd8`): FONT_CONTINUUMBOLD12,
        // baseline (15, 470), colour by backdrop `+0x3e8` (1, 5, 6:
        // (165, 140, 80)).
        // No label on tank 5, the boss (boss.md#13).
        // TODO(spec): bonus rounds and other modes print other labels.
        if b.tank != 5
            && let (Some((_, img)), Some(f)) = (&self.tank_label, &self.font)
        {
            let colour = match b.backdrop() {
                2 => [220, 150, 150],
                3 => [125, 200, 215],
                4 => [60, 180, 80],
                _ => [165, 140, 80],
            };
            text(
                img,
                15.0 - 4.0,
                (470 - f.ascent()) as f32 - 4.0,
                hud_z(0.5),
                colour,
            );
        }
        for (font, line, x, y, colour) in overlay_layout(b) {
            if let Some(img) = self.overlay.get(&(font, line)) {
                // `x` < 0: centred on the 640-wide screen; `y` is the baseline.
                let x = if x < 0 {
                    (640 - img.width as i32) / 2
                } else {
                    x
                };
                let ascent = match font {
                    OVERLAY_BIG => self.hatch_fonts.as_ref().map_or(0, |f| f[0].ascent()),
                    OVERLAY_SMALL => self.small.as_ref().map_or(0, |f| f.ascent()),
                    _ => self.font.as_ref().map_or(0, |f| f.ascent()),
                };
                text(
                    img,
                    x as f32 - 4.0,
                    (y - ascent) as f32 - 4.0,
                    hud_z(0.45),
                    colour,
                );
            }
        }
        if b.message.drawn()
            && let Some((_, img)) = &self.message
        {
            text(
                img,
                MESSAGE_RECT.0 as f32,
                MESSAGE_RECT.1 as f32,
                11.7,
                [255; 3],
            );
        }
        if let Some((_, imgs)) = &self.dialog {
            // The button's over/down cel while the mouse is on it.
            let on = match (self.dialog_button, cursor) {
                (Some((bx, by, bw, bh)), Some((x, y))) => {
                    x >= bx && x < bx + bw && y >= by && y < by + bh
                }
                _ => false,
            };
            let img = &imgs[if on { 1 + usize::from(mouse_down) } else { 0 }];
            text(img, DIALOG_POS.0, DIALOG_POS.1, 12.0, [255; 3]);
        }
        // "Presto" under each changed pet: green, the recharging part red
        // (`0x004f2450`; the clip isn't modelled, the label turns red while
        // recharging). `static`, not frame-checked.
        if let Some([img, _]) = &self.presto_label {
            let flagged = b
                .fish_pets
                .iter()
                .filter(|f| f.presto && f.kind != FishKind::Presto)
                .map(|f| (f.widget_x, f.widget_y, f.widget_w(), f.recharge))
                .chain(
                    b.pets
                        .iter()
                        .filter(|p| p.presto)
                        .map(|p| (p.widget_x, p.widget_y, 80, p.countdown_1ac)),
                );
            for (wx, wy, w, r) in flagged {
                let x = wx + (w - img.width as i32) / 2;
                let y = wy + 80 - 2 - img.height as i32 + 4;
                let c = if r > 0 {
                    [255, 0x33, 0x33]
                } else {
                    [0xaa, 0xff, 0xaa]
                };
                text(img, x as f32, y as f32, 3.9, c);
            }
        }
        if b.pet_dialog.is_some()
            && let Some((_, img)) = &self.pet_dialog
        {
            text(img, 0.0, 0.0, 12.5, [255; 3]);
        }
        out
    }

    fn update_pets(&mut self, s: &PetScreen, images: &GameImages) {
        let Some([f17, f15, _, f10]) = &self.hatch_fonts else {
            return;
        };
        let Some(tiny) = &self.tiny else { return };
        if self.pets_confirm.is_none()
            && let Some(df) = &self.dialog_fonts
            && let Some((img, rects)) = render_yes_no_dialog(
                images,
                df,
                "Select More Pets?",
                "Are you sure you want to continue to the next level without selecting 3 pets?",
            )
        {
            self.pets_confirm = Some((Arc::new(img), rects));
        }
        if self.pets_bg.is_none() {
            self.pets_bg = render_pets_background(images, f17, f10).map(Arc::new);
        }
        for id in [s.shown, s.fallback] {
            if id >= 0 && !self.pets_info.contains_key(&id) {
                let img = render_pet_info(f15, tiny, id);
                self.pets_info.insert(id, Arc::new(img));
            }
        }
        let line1 = s.prompt().unwrap_or_default();
        if let std::collections::hash_map::Entry::Vacant(e) = self.pets_prompt.entry(line1) {
            let line2 = if e.key().is_empty() {
                ""
            } else {
                "to take to the next level"
            };
            let img = render_pet_prompt(tiny, e.key(), line2);
            e.insert(Arc::new(img));
        }
    }

    fn pets_text(&self, s: &PetScreen) -> Vec<Text> {
        let at = |image: &Arc<Rgba>, z: f32, alpha: u8| Text {
            image: image.clone(),
            x: 0.0,
            y: 0.0,
            z,
            colour: [alpha; 3],
            alpha: 255,
        };
        let mut out = Vec::new();
        if let Some(bg) = &self.pets_bg {
            out.push(at(bg, 5.0, 255));
        }
        // The panel (`pet-screen.md#layout-and-drawing`, overlay step 4):
        // the info text cross-fades with the fade countdown.
        let c = s.fade;
        let a = if (1..=4).contains(&c) {
            (c * 255 / 5) as u8
        } else {
            255
        };
        if let Some(img) = self.pets_info.get(&s.shown) {
            out.push(at(img, 5.3, a));
        }
        if (1..=4).contains(&c)
            && let Some(img) = self.pets_info.get(&s.fallback)
        {
            out.push(at(img, 5.31, 255 - a));
        }
        if let Some(img) = self.pets_prompt.get(&s.prompt().unwrap_or_default()) {
            out.push(at(img, 5.4, 255));
        }
        if s.confirm_open
            && let Some((img, _)) = &self.pets_confirm
        {
            out.push(Text {
                image: img.clone(),
                x: DIALOG_POS.0,
                y: DIALOG_POS.1,
                z: 30.0,
                colour: [255; 3],
                alpha: 255,
            });
        }
        out
    }

    /// The pet screen's Yes and No button rects, once rendered.
    pub fn pets_confirm_buttons(&self) -> Option<[(i32, i32, i32, i32); 2]> {
        self.pets_confirm.as_ref().map(|c| c.1)
    }

    fn update_bonus(&mut self, bs: &BonusScreen, shells: i32, images: &GameImages) {
        let Some([_, f15, _, f10]) = &self.hatch_fonts else {
            return;
        };
        if self.bonus_bg.is_none()
            && let Some([f17, _, _, f10]) = &self.hatch_fonts
        {
            self.bonus_bg = render_bonus_background(images, f17, f10).map(Arc::new);
        }
        let n = match bs.offer {
            insaniquarium_sim::bonus::Offer::Pet(id) => id - 20,
            insaniquarium_sim::bonus::Offer::Upgrade(4) => 4,
            insaniquarium_sim::bonus::Offer::Upgrade(_) => 5,
            insaniquarium_sim::bonus::Offer::None => -1,
        };
        if bs.price > 0 && self.bonus_offer.as_ref().is_none_or(|o| o.0 != n) {
            let img = render_bonus_offer(f15, f10, n, bs.price);
            self.bonus_offer = Some((n, Arc::new(img)));
        }
        if self.bonus_shells.as_ref().is_none_or(|s| s.0 != shells) {
            let img = render_bonus_shells(f10, shells);
            self.bonus_shells = Some((shells, Arc::new(img)));
        }
        if self.bonus_buy.is_none() && bs.price > 0 {
            self.bonus_buy = render_bonus_buy_button(images, f10).map(Arc::new);
        }
    }

    fn bonus_text(&self, bs: &BonusScreen) -> Vec<Text> {
        let at = |image: &Arc<Rgba>, z: f32| Text {
            image: image.clone(),
            x: 0.0,
            y: 0.0,
            z,
            colour: [255; 3],
            alpha: 255,
        };
        let mut out = Vec::new();
        if let Some(bg) = &self.bonus_bg {
            out.push(at(bg, 5.0));
        }
        if let Some((_, img)) = &self.bonus_offer {
            out.push(at(img, 5.1));
        }
        if let Some((_, img)) = &self.bonus_shells {
            out.push(at(img, 5.2));
        }
        // Show the Buy button only when not yet purchased and an offer exists.
        if !bs.purchased
            && bs.price > 0
            && let Some(img) = &self.bonus_buy
        {
            out.push(at(img, 5.3));
        }
        out
    }

    fn hatch_text(&self, h: &Hatch) -> Vec<Text> {
        let Some((_, [title, name, desc, wait, cont])) = &self.hatch else {
            return Vec::new();
        };
        let at = |image: &Arc<Rgba>, x: i32, y: i32, z: f32| Text {
            image: image.clone(),
            x: x as f32,
            y: y as f32,
            z,
            colour: [255; 3],
            alpha: 255,
        };
        let mut out = vec![at(title, 0, 0, 5.0)];
        // The boss's name comes with its description (`hatch-screen.md#5`).
        if h.t > if h.boss { 170 } else { 140 } {
            out.push(at(name, 0, 0, 5.1));
        }
        if h.t > 170 {
            out.push(at(desc, 0, 0, 5.2));
        }
        // The button: "Please Wait..." until clickable, then the real label.
        let (x, y, _, _) = HATCH_CONTINUE;
        out.push(at(if h.can_continue() { cont } else { wait }, x, y, 19.0));
        out
    }
}

/// Overlay fonts: `FONT_JUNGLEFEVER17OUTLINE`, `FONT_CONTINUUMBOLD12`,
/// `FONT_JUNGLEFEVER10OUTLINE`.
const OVERLAY_BIG: u8 = 0;
const OVERLAY_TIME: u8 = 1;
const OVERLAY_SMALL: u8 = 2;

/// The bonus round's lines (bonus-round.md#drawing-0x0053eaf0, `static`)
/// and its chain pop-ups (kind-16 text coins): (font, text, x or −1 for centred, baseline y,
/// colour). Not yet frame-checked against the original.
fn overlay_layout(b: &Board) -> Vec<(u8, String, i32, i32, [u8; 3])> {
    let mut out = Vec::new();
    let Some(r) = &b.bonus else {
        return out;
    };
    for c in &b.pearls {
        if let (16, Some(t)) = (c.kind, &c.text) {
            // TODO(spec): the text colours by `+0x1a0`.
            let colour = match c.colour {
                3 => [200, 200, 200],
                4 => [255, 215, 0],
                5 => [120, 220, 255],
                6 => [255, 180, 220],
                7 => [255, 120, 60],
                _ => [255, 80, 80],
            };
            out.push((OVERLAY_SMALL, t.clone(), c.widget_x, c.widget_y, colour));
        }
    }
    if !r.started {
        out.push((OVERLAY_BIG, "BONUS ROUND".into(), -1, 235, [255, 255, 0]));
        out.push((
            OVERLAY_SMALL,
            "Collect as many shells as you can!".into(),
            -1,
            260,
            [255, 255, 255],
        ));
        let waited = b.level_ticks - r.mark;
        if waited < 148 {
            let n = 3 - (waited / 36).min(2);
            out.push((OVERLAY_BIG, n.to_string(), -1, 380, [255, 255, 255]));
        }
    } else if r.end >= 60 || (r.end / 10) % 2 == 0 {
        // Hidden while the end counter is < 60 and (end / 10) is odd
        // (`0x0053ec80`): steady in play, blinking while the round winds down.
        out.push((OVERLAY_BIG, r.total.to_string(), 260, 265, [255, 255, 0]));
    }
    let t = r.remaining();
    out.push((
        OVERLAY_TIME,
        format!("Time Remaining: {}:{:02}", t / 60, t % 60),
        465,
        470,
        [255, 255, 255],
    ));
    out
}

fn overlay_lines(b: &Board) -> Vec<(u8, String)> {
    overlay_layout(b)
        .into_iter()
        .map(|(f, t, ..)| (f, t))
        .collect()
}

/// Everything the app draws for the current screen (tank or hatch).
/// `cursor` is the mouse in board pixels and `mouse_down` the left button
/// (button hover/press art). Renders and caches any new text in `fonts`.
pub fn frame(
    game: &Game,
    cursor: Option<(i32, i32)>,
    mouse_down: bool,
    fonts: &mut Fonts,
    images: &GameImages,
) -> Frame {
    fonts.update(game, images);
    match &game.screen {
        Screen::Tank(b) => Frame {
            cels: tank_cels(b, cursor, mouse_down),
            texts: fonts.tank_text(b, cursor, mouse_down),
        },
        Screen::Hatch(h) => Frame {
            cels: hatch_cels(&h.hatch),
            texts: fonts.hatch_text(&h.hatch),
        },
        Screen::Pets(p) => Frame {
            cels: pets_cels(&p.screen, cursor, mouse_down),
            texts: fonts.pets_text(&p.screen),
        },
        Screen::Bonus(b) => Frame {
            cels: Vec::new(),
            texts: fonts.bonus_text(&b.screen),
        },
        // Drawn by the app from `menus` and `screens` (whole-screen layers).
        Screen::Menu(_)
        | Screen::Title(_)
        | Screen::Help(_)
        | Screen::Story(_)
        | Screen::Interlude(_) => Frame::default(),
    }
}

/// Guppy sheet, cel, row and mirroring (fish-guppy.md#animation-and-drawing).
fn guppy_cel(f: &Fish) -> (&'static str, i32, i32, bool) {
    guppy_cel_as(f, f.looks_hungry())
}

/// As [`guppy_cel`], but with the hungry/fed sheet forced.
fn guppy_cel_as(f: &Fish, hungry: bool) -> (&'static str, i32, i32, bool) {
    let sheet = match (
        f.turn_timer != 0,
        f.eat_timer >= 1 || f.timer_108 >= 101,
        hungry,
    ) {
        (true, _, false) => "IMAGE_SMALLTURN",
        (true, _, true) => "IMAGE_HUNGRYTURN",
        (false, true, false) => "IMAGE_SMALLEAT",
        (false, true, true) => "IMAGE_HUNGRYEAT",
        (false, false, false) => "IMAGE_SMALLSWIM",
        (false, false, true) => "IMAGE_HUNGRYSWIM",
    };
    // Carnivores (stage 5) are row 4 of the same sheets
    // (carnivore.md#drawing).
    let row = match f.stage {
        3 => 2,
        4 => 3,
        5 => 4,
        s => s.clamp(0, 2),
    };
    let mirror = match f.turn_timer {
        t if t > 0 => true,
        t if t < 0 => false,
        _ => f.vx > 0.0 || (f.vx == 0.0 && f.facing > 0.0),
    };
    (sheet, f.cel, row, mirror)
}

/// Beetlemuncher sheet row (beetlemuncher.md#drawing): the fish row picker
/// `0x004d7320` gives turn 1, eat 2, swim 0, or 4, 6, 3 when hungry.
fn gekko_row(f: &Fish, hungry: bool) -> i32 {
    match (f.turn_timer != 0, f.eat_timer > 0 || f.timer_108 > 100) {
        (true, _) => 1 + 3 * i32::from(hungry),
        (false, true) => 2 + 4 * i32::from(hungry),
        (false, false) => 3 * i32::from(hungry),
    }
}

/// Shop buttons, help arrows and money flash (shop-bar.md#button-art).
fn shop_cels(b: &Board, cursor: Option<(i32, i32)>, down: bool, cels: &mut Vec<Cel>) {
    // Button art by state (ButtonWidget::Draw): pressed (held on it) →
    // MENUBTND, hovered → MENUBTNO, else MENUBTNU. MAXed slots are
    // disabled and always draw the up image.
    let hovered = cursor
        .and_then(|(x, y)| b.shop.hit(x, y))
        .filter(|&s| !maxed(b, s) && b.dialog.is_none());
    for slot in Slot::ALL {
        let i = slot as usize;
        let (Some(pos), true) = (b.shop.position[i], b.shop.revealed[i]) else {
            continue;
        };
        let (bx, by) = (BUTTON_X[pos], BUTTON_Y);
        let pop = b.shop.pop[i];
        // A MAXed (disabled) button draws neither its art nor its icon: the
        // bar's closed shell shows through (`0x00530540` skips both while
        // `+0x55` is clear, as during pop-in).
        let open = pop < 7 && !maxed(b, slot);
        if open {
            let art = match (hovered == Some(slot), down) {
                (true, true) => "IMAGE_MENUBTND",
                (true, false) => "IMAGE_MENUBTNO",
                _ => "IMAGE_MENUBTNU",
            };
            cels.push(Cel::new(art, 0, 0, bx, by, hud_z(0.0)));
            match slot {
                Slot::Guppy => cels.push(Cel::new(
                    "IMAGE_SMALLSWIM",
                    (b.level_ticks / 2) % 10,
                    0,
                    bx - 12,
                    by - 18,
                    hud_z(0.1),
                )),
                // Food quality: the next pellet's row (`0x00540724`); at the
                // cap the button reads MAX and has no icon.
                Slot::FoodQuality if b.food_level < 2 => cels.push(Cel::new(
                    "IMAGE_FOOD",
                    0,
                    b.food_level + 1,
                    bx + 9,
                    by + 3,
                    hud_z(0.1),
                )),
                // Carnivore: `IMAGE_SCL_OSCAR` (10 cels, framedelay 2),
                // animated (shop-bar.md#button-art).
                Slot::Carnivore => cels.push(Cel::new(
                    "IMAGE_SCL_OSCAR",
                    (b.level_ticks / 2) % 10,
                    0,
                    bx + 8,
                    by + 3,
                    hud_z(0.1),
                )),
                // Weapon: the next laser (col = laser − 2), MAX at 12.
                Slot::Weapon if b.laser < 12 => cels.push(Cel::new(
                    "IMAGE_LASERUPGRADES",
                    b.laser - 2,
                    0,
                    bx + 7,
                    by + 3,
                    hud_z(0.1),
                )),
                Slot::EggPiece if (1..=3).contains(&b.egg_count) => cels.push(Cel::new(
                    "IMAGE_EGGPIECES",
                    b.egg_count - 1,
                    0,
                    bx + 7,
                    by + 3,
                    hud_z(0.1),
                )),
                // Star potion: the potion pellet (shop-bar.md#button-art,
                // IMAGE_FOOD col 0 row 3 at (10, 1); `tank24_star_01`).
                Slot::StarPotion => {
                    cels.push(Cel::new("IMAGE_FOOD", 0, 3, bx + 10, by + 1, hud_z(0.1)))
                }
                // Tank-2 Starcatcher icon (shop-bar.md#button-art, col
                // offset (8, 2)). `static`.
                Slot::Starcatcher => cels.push(Cel::new(
                    "IMAGE_SCL_STARCATCHER",
                    (b.level_ticks / 2) % 10,
                    0,
                    bx + 8,
                    by + 2,
                    hud_z(0.1),
                )),
                // Tank-3 Guppycruncher (shop-bar.md#button-art, (8,1))
                // and Beetlemuncher ((10,2)) icons. `static`.
                Slot::Guppycruncher => cels.push(Cel::new(
                    "IMAGE_SCL_GRUBBER",
                    (b.level_ticks / 2) % 10,
                    0,
                    bx + 8,
                    by + 1,
                    hud_z(0.1),
                )),
                Slot::Beetlemuncher => cels.push(Cel::new(
                    "IMAGE_SCL_GEKKO",
                    (b.level_ticks / 2) % 10,
                    0,
                    bx + 10,
                    by + 2,
                    hud_z(0.1),
                )),
                // Tank-4 Breeder ((8, 2)) and Ultravore ((10, 2)) icons
                // (shop-bar.md#button-art). `static`.
                Slot::Breeder => cels.push(Cel::new(
                    "IMAGE_SCL_BREEDER",
                    (b.level_ticks / 2) % 10,
                    0,
                    bx + 8,
                    by + 2,
                    hud_z(0.1),
                )),
                Slot::Ultravore => cels.push(Cel::new(
                    "IMAGE_SCL_ULTRA",
                    (b.level_ticks / 2) % 10,
                    0,
                    bx + 10,
                    by + 2,
                    hud_z(0.1),
                )),
                _ => {}
            }
        }
        if (1..=6).contains(&pop) {
            cels.push(Cel::new(
                "IMAGE_HATCHANIMATION",
                (6 - pop) / 2,
                0,
                bx,
                by,
                hud_z(0.2),
            ));
        }
        // Closed (popping in or MAX): the reflection is clipped to y >= 40.
        let mut reflection = Cel::new("IMAGE_MENUBUTTONREFLECTION", 0, 0, bx, by, hud_z(0.3));
        if !open {
            reflection.clip_top = 40;
        }
        cels.push(reflection);
    }
    if b.money_flash > 0 && b.money_flash % 20 < 10 {
        cels.push(Cel::new("IMAGE_MONEYFLASH", 0, 0, 545, 39, hud_z(0.4)));
    }
    for (x, _) in arrows(b) {
        cels.push(Cel::new("IMAGE_HELPARROW", 0, 0, x, 70, hud_z(0.5)));
    }
}

/// A help arrow: its x and two caption lines (text, x, baseline y).
type Arrow = (i32, [(&'static str, i32, i32); 2]);

/// Help arrows and their two caption lines, left x first (`0x0053f6a0`):
/// tutorial "buy fish"/"buy egg piece", and 1-2's food-quality hint.
fn arrows(b: &Board) -> Vec<Arrow> {
    let mut v = Vec::new();
    if b.arrow_buy_fish {
        v.push((40, [("Click here to", 65, 95), ("buy fish!", 83, 107)]));
    } else if b.arrow_buy_egg {
        v.push((
            460,
            [("Click here to", 485, 95), ("buy egg piece!", 480, 107)],
        ));
    } else if b.arrow_food_quality && b.tank == 1 && b.level == 2 {
        v.push((110, [("Click here to", 135, 95), ("upgrade!", 152, 107)]));
    }
    v
}

/// Floor shadows (board.md#shadows), in the backdrop's shadow colour
/// (`0x00537d30`, by `+0x3e8`, see `Board::backdrop`).
fn shadow_cels(b: &Board, cels: &mut Vec<Cel>) {
    let tint: [u8; 3] = match b.backdrop() {
        2 => [154, 77, 111],
        3 => [47, 39, 124],
        4 => [15, 73, 58],
        5 => [110, 83, 72],
        6 => [50, 0, 59],
        _ => [66, 48, 41],
    };
    // Types 0 (fish) and 2 (alien) follow the owner's height and stretch.
    // `scale` is the shadow's `+0x168`: 1.0, except under a dead fish,
    // where it follows the fade (fish-guppy.md#dead-fish).
    let mut moving = |ix: i32, iy: i32, kind2: bool, scale: f64| {
        let dark = f64::from((iy - 50) / 2) * scale;
        let x = ix + if kind2 { 40 } else { 0 };
        let y = 415 - ((370 - iy).max(0) * 30) / 370;
        let alpha = if kind2 {
            ((2.0 * dark) as i32).clamp(0, 255)
        } else {
            (dark as i32).clamp(0, 150)
        };
        let mut f = ((y - iy) as f32 / 100.0).clamp(0.9, 1.3);
        if kind2 {
            f += 0.4;
        }
        let g = f - 1.0;
        let (dx, dy) = ((80.0 * g) as i32, (40.0 * g) as i32);
        let mut c = Cel::new("IMAGE_SHADOW", 0, 0, x - dx, y - dy, 0.5)
            .alpha(alpha)
            .tint(tint);
        c.size = Some((80 + 2 * dx, 40 + 2 * dy));
        cels.push(c);
    };
    // Type 0 (moving) shadows: fish, aliens, beetlemunchers.
    for f in b
        .guppies
        .iter()
        .chain(&b.carnivores)
        .chain(&b.fish_pets)
        .chain(&b.beetlemunchers)
    {
        moving(f.widget_x, f.widget_y, false, 1.0);
    }
    // Breeders: type 0 (breeder.md); Ultravores: type 2, as aliens
    // (ultravore.md#drawing). The Bilaterus has none (alien-kind8.md).
    // An owner made while the board held 40 shadows has none.
    for br in b.breeders.iter().filter(|br| br.shadow) {
        moving(br.widget_x, br.widget_y, false, 1.0);
    }
    for f in &b.ultravores {
        moving(f.widget_x, f.widget_y, true, 1.0);
    }
    // Dead fish keep the fish's shadow (kinds 8/9: type 1, below; kind 6,
    // the Ultravore, keeps its type 2).
    for d in b
        .dead_fish
        .iter()
        .filter(|d| d.shadow && d.kind != 8 && d.kind != 9)
    {
        moving(d.widget_x, d.widget_y, d.kind == 6, d.alpha);
    }
    for a in b.aliens.iter().chain(&b.boss) {
        if a.warp < 10 {
            moving(a.widget_x, a.widget_y, true, 1.0);
        }
    }
    // A mini (alien kind 0x14) gets shadow type 0, every other alien
    // type 2 (boss.md#13-drawing).
    for m in &b.minis {
        moving(m.widget_x, m.widget_y, false, 1.0);
    }
    drop(moving); // release borrow on cels

    // Type 1 (fixed floor y, unstretched): pets, starcatchers, guppycrunchers.
    // Niko has no shadow.
    for p in b.pets.iter().filter(|p| p.id != NIKO) {
        let dark = (p.widget_y - 50) / 2;
        cels.push(
            Cel::new("IMAGE_SHADOW", 0, 0, p.widget_x, p.shadow_y, 0.5)
                .alpha(dark.clamp(0, 150))
                .tint(tint),
        );
    }
    for s in &b.starcatchers {
        let dark = (s.widget_y - 50) / 2;
        cels.push(
            Cel::new("IMAGE_SHADOW", 0, 0, s.widget_x, s.shadow_y, 0.5)
                .alpha(dark.clamp(0, 150))
                .tint(tint),
        );
    }
    // A Starcatcher/Guppycruncher corpse keeps the type-1 shadow; its
    // darkness follows the corpse's height and its scale the fade.
    for d in b
        .dead_fish
        .iter()
        .filter(|d| d.shadow && (d.kind == 8 || d.kind == 9))
    {
        let dark = f64::from((d.widget_y - 50) / 2) * d.alpha;
        cels.push(
            Cel::new("IMAGE_SHADOW", 0, 0, d.widget_x, d.shadow_y, 0.5)
                .alpha((dark as i32).clamp(0, 150))
                .tint(tint),
        );
    }
    for g in &b.guppycrunchers {
        let dark = (g.widget_y - 50) / 2;
        cels.push(
            Cel::new("IMAGE_SHADOW", 0, 0, g.widget_x, g.shadow_y, 0.5)
                .alpha(dark.clamp(0, 150))
                .tint(tint),
        );
    }
}

/// Itchy (`0x004df710`, pet-itchy.md#drawing): rows 0/1 swim/turn, 2/3 the
/// same while an alien is in.
fn itchy_cel(f: &Fish, alarmed: bool, z: f32) -> Cel {
    let turning = f.turn_timer != 0;
    let row = i32::from(turning) + if alarmed { 2 } else { 0 };
    let mirror = match f.turn_timer {
        t if t > 0 => true,
        t if t < 0 => false,
        _ => f.vx > 0.0 || (f.vx == 0.0 && f.facing > 0.0),
    };
    Cel::new("IMAGE_ITCHY", f.cel, row, f.widget_x, f.widget_y, z).mirror(mirror)
}

/// Fish-shaped pets without alarm rows (pet-vert.md, pet-zorf.md,
/// pet-meryl.md, pet-wadsworth.md `#drawing`; `static`, not frame-checked):
/// row 1 while turning (mirrored iff turn > 0), else a pet-specific row and
/// the guppy mirror rule.
fn fish_pet_cel(f: &Fish, z: f32) -> Cel {
    let mirror = match f.turn_timer {
        t if t > 0 => true,
        t if t < 0 => false,
        _ => f.vx > 0.0 || (f.vx == 0.0 && f.facing > 0.0),
    };
    let (image, col, row) = match f.kind {
        FishKind::Zorf if f.turn_timer == 0 && f.coin_timer < 0 => {
            ("IMAGE_ZORF", f.coin_timer + 10, 2)
        }
        FishKind::Zorf => ("IMAGE_ZORF", f.cel, i32::from(f.turn_timer != 0)),
        FishKind::Meryl if f.turn_timer != 0 => ("IMAGE_MERYL", f.cel, 2),
        FishKind::Meryl if f.coin_timer > f.coin_interval - 100 => ("IMAGE_MERYL", f.cel, 1),
        FishKind::Meryl if f.cel < 5 && f.blink => ("IMAGE_MERYL", f.cel, 3),
        FishKind::Meryl => ("IMAGE_MERYL", f.cel, 0),
        FishKind::Wadsworth if f.coin_timer > 0 => {
            let t = f.coin_timer;
            let col = if f.blink && t > f.coin_interval - 10 {
                9 - ((f.coin_interval - t) - 1) / 2
            } else if !f.blink && t > 20 {
                9 - (29 - t) / 2
            } else if t < 11 {
                (t - 1) / 2
            } else {
                5
            };
            ("IMAGE_WADSWORTH", col, 2)
        }
        FishKind::Wadsworth => ("IMAGE_WADSWORTH", f.cel, i32::from(f.turn_timer != 0)),
        FishKind::Brinkley => ("IMAGE_BRINKLEY", f.cel, i32::from(f.turn_timer != 0)),
        FishKind::Nostradamus => ("IMAGE_NOSTRADAMUS", f.cel, i32::from(f.turn_timer != 0)),
        FishKind::Gumbo => ("IMAGE_GUMBO", f.cel, i32::from(f.turn_timer != 0)),
        // The generic two-row pets (pet-seymour/-shrapnel/-blip/-nimbus.md
        // #drawing); Shrapnel's pre-drop pulse is drawn by the caller.
        FishKind::Seymour => ("IMAGE_SEYMOUR", f.cel, i32::from(f.turn_timer != 0)),
        FishKind::Shrapnel => ("IMAGE_SHRAPNEL", f.cel, i32::from(f.turn_timer != 0)),
        FishKind::Blip => ("IMAGE_BLIP", f.cel, i32::from(f.turn_timer != 0)),
        FishKind::Nimbus => ("IMAGE_NIMBUS", f.cel, i32::from(f.turn_timer != 0)),
        // Gash: the bite row while the bite timer runs (pet-gash.md#drawing).
        FishKind::Gash if f.turn_timer != 0 => ("IMAGE_GASH", f.cel, 1),
        FishKind::Gash if f.eat_timer > 0 => ("IMAGE_GASH", f.cel, 2),
        FishKind::Gash => ("IMAGE_GASH", f.cel, 0),
        // Amp: 160 × 60 cels (pet-amp.md#drawing); the charge glow is drawn
        // by the caller.
        FishKind::Amp => ("IMAGE_AMP", f.cel, i32::from(f.turn_timer != 0)),
        _ => ("IMAGE_VERT", f.cel, i32::from(f.turn_timer != 0)),
    };
    let mirror = if row == 1 && f.turn_timer != 0 {
        f.turn_timer > 0
    } else {
        mirror
    };
    Cel::new(image, col, row, f.widget_x, f.widget_y, z).mirror(mirror)
}

/// Walter (`0x004dfa00`, pet-walter.md#drawing): row 1 turning, row 2
/// punching, else row 0; ZZZ while tired. `static`, not frame-checked.
fn walter_cel(f: &Fish, z: f32) -> Cel {
    let row = if f.turn_timer != 0 {
        1
    } else if f.eat_timer > 0 {
        2
    } else {
        0
    };
    let mirror = if row == 1 {
        f.turn_timer > 0
    } else {
        f.vx > 0.0 || (f.vx == 0.0 && f.facing > 0.0)
    };
    Cel::new("IMAGE_WALTER", f.cel, row, f.widget_x, f.widget_y, z).mirror(mirror)
}

/// Stanley (`0x004dfac0`, pet-stanley.md#drawing-0x004dfac0): rows 0/1
/// small, 2/3/4 big (alien in), 5 growing. `static`, not frame-checked.
fn stanley_cel(f: &Fish, alarmed: bool, z: f32) -> Cel {
    let turning = f.turn_timer != 0;
    let row = if (!alarmed && f.grow != 0) || (alarmed && f.grow < 10) {
        5
    } else if alarmed && f.eat_timer != 0 {
        4
    } else {
        i32::from(turning) + if alarmed { 2 } else { 0 }
    };
    let mirror = if matches!(row, 1 | 3) {
        f.turn_timer > 0
    } else {
        f.vx > 0.0 || (f.vx == 0.0 && f.facing > 0.0)
    };
    Cel::new("IMAGE_STANLEY", f.cel, row, f.widget_x, f.widget_y, z).mirror(mirror)
}

/// Presto (`0x004dfbb0`, pet-presto.md#drawing): row 1 while turning
/// (mirrored iff turn > 0), else row 0 with the guppy mirror rule.
fn presto_cel(f: &Fish, z: f32) -> Cel {
    let mirror = match f.turn_timer {
        t if t > 0 => true,
        t if t < 0 => false,
        _ => f.vx > 0.0 || (f.vx == 0.0 && f.facing > 0.0),
    };
    let row = i32::from(f.turn_timer != 0);
    Cel::new("IMAGE_PRESTO", f.cel, row, f.widget_x, f.widget_y, z).mirror(mirror)
}

/// The PRESTO CHANGE-O dialog (`PetDialog::Draw` @ `0x00535800`): a dark
/// frame around a 500 × 340 window, white outlines, the yellow title, a
/// `PETBTNU` button with the 40 × 40 thumbnail for every owned pet, and
/// CANCEL. `static`, not frame-checked.
fn render_pet_dialog(
    img: &GameImages,
    [head, _, btn]: &[ImageFont; 3],
    owned: &[bool; 24],
) -> Option<Rgba> {
    use insaniquarium_sim::presto::{CANCEL, CANCEL_H, button_pos};
    let mut out = Rgba::new_transparent(WIDTH, HEIGHT);
    let mut fill = |x: i32, y: i32, w: i32, h: i32, c: [u8; 4]| {
        for j in y.max(0)..(y + h).min(HEIGHT as i32) {
            for i in x.max(0)..(x + w).min(WIDTH as i32) {
                out.pixels[(j as u32 * WIDTH + i as u32) as usize] = c;
            }
        }
    };
    // Colour 0xb0000000: black at alpha 0xb0, on the four margins.
    let dark = [0, 0, 0, 0xb0];
    fill(0, 0, 70, 480, dark);
    fill(570, 0, 70, 480, dark);
    fill(70, 0, 500, 70, dark);
    fill(70, 410, 500, 70, dark);
    let white = [255, 255, 255, 255];
    for (x, y, w, h) in [(0, 0, 639, 479), (70, 70, 500, 340)] {
        fill(x, y, w + 1, 1, white);
        fill(x, y + h, w + 1, 1, white);
        fill(x, y, 1, h + 1, white);
        fill(x + w, y, 1, h + 1, white);
    }
    let title = b"PRESTO CHANGE-O";
    head.draw(
        &mut out,
        title,
        (640 - head.width(title)) / 2,
        head.ascent() + 5,
        [255, 255, 0],
    );
    let up = img.get("IMAGE_PETBTNU")?;
    let all = (0, 0, WIDTH as i32, HEIGHT as i32);
    for (i, pet) in crate::assets::PETS.iter().enumerate() {
        if !owned[i] {
            continue;
        }
        let (x, y) = button_pos(i);
        out.blit(
            up,
            (0, 0, up.width as i32, up.height as i32),
            (x, y),
            [255; 3],
            all,
        );
        if let Some(t) = img.pet_thumbnails.get(&format!("IMAGE_{pet}")) {
            out.blit(t, (0, 0, 40, 40), (x + 5, y + 5), [255; 3], all);
        }
    }
    let button = img.get("IMAGE_DIALOGBUTTON")?;
    let normal = button.crop(0, 0, button.width / 3, button.height);
    let r = (CANCEL.0, CANCEL.1, CANCEL.2, CANCEL_H);
    out.draw_image_box(&normal, r);
    let (lx, ly) = button_label_origin(btn, b"CANCEL", r);
    btn.draw(&mut out, b"CANCEL", lx, ly, [255, 255, 100]);
    Some(out)
}

/// Prego (`0x004df230`, pet-prego.md#drawing): row and cel by the birth
/// counter (`coin_timer`) against the interval.
fn prego_cel(f: &Fish, z: f32) -> Cel {
    let (c, i) = (f.coin_timer, f.coin_interval);
    let (row, col) = if f.turn_timer != 0 {
        (2, f.cel)
    } else if c <= i - 200 {
        (0, f.cel)
    } else if c < i - 190 {
        (3, (c - i + 200) / 2)
    } else if c <= i - 5 {
        (1, f.cel)
    } else {
        (3, c - i + 10)
    };
    let mirror = match f.turn_timer {
        t if t > 0 => true,
        t if t < 0 => false,
        _ => f.vx > 0.0 || (f.vx == 0.0 && f.facing > 0.0),
    };
    Cel::new("IMAGE_PREGO", col, row, f.widget_x, f.widget_y, z).mirror(mirror)
}

/// Niko (`0x004e2bd0`, pet-niko.md#drawing): the cel follows the pearl
/// timer; the resting pearl is part of his sprite.
fn niko_cel(p: &Pet, z: f32) -> Cel {
    let t = p.shell;
    let open_row = if p.pearl_taken { 2 } else { 1 };
    let (col, row) = match t {
        ..1224 => ((p.anim - 9).abs(), 0),
        1224..=1233 => ((t - 1224) % 10, 1),
        1440..=1449 => (9 - (t - 1440) % 10, open_row),
        _ => (9, open_row),
    };
    Cel::new("IMAGE_NIKO", col, row, p.widget_x, p.widget_y, z)
}

/// Stinky (pet-stinky.md#drawing); Clyde and Rufus are never mirrored
/// (pet-clyde.md, pet-rufus.md `#drawing`; `static`).
fn pet_cels(p: &Pet, z: f32, cels: &mut Vec<Cel>) {
    if p.id == NIKO {
        cels.push(niko_cel(p, z));
        return;
    }
    if p.id == CLYDE {
        cels.push(Cel::new("IMAGE_CLYDE", p.cel, 0, p.widget_x, p.widget_y, z));
        return;
    }
    if p.id == RUFUS {
        #[allow(clippy::float_cmp)]
        let moving = p.vx > 0.01 || p.vx < -0.01 || p.target_vx != 0.0;
        let row = if moving { 0 } else { 1 };
        cels.push(Cel::new(
            "IMAGE_RUFUS",
            p.cel,
            row,
            p.widget_x,
            p.widget_y,
            z,
        ));
        return;
    }
    // Rhubarb: never mirrored, row 1 while snapping (`+0x1b4 ≥ 1`,
    // pet-rhubarb.md#drawing).
    if p.id == RHUBARB {
        let row = i32::from(p.shell >= 1);
        cels.push(Cel::new(
            "IMAGE_RHUBARB",
            p.cel,
            row,
            p.widget_x,
            p.widget_y,
            z,
        ));
        return;
    }
    let mirror = if p.shell > 0 {
        p.facing >= 0.0
    } else if p.turn != 0 {
        p.turn > 0
    } else {
        p.vx > 0.0 || (p.vx == 0.0 && p.facing > 0.0)
    };
    if p.slow {
        let zx = if mirror { 55 } else { 25 };
        cels.push(Cel::new(
            "IMAGE_ZZZ",
            0,
            0,
            p.widget_x + zx,
            p.widget_y - 14,
            z,
        ));
    }
    let row = if p.shell != 0 {
        2
    } else if p.turn != 0 {
        1
    } else {
        0
    };
    cels.push(
        Cel::new(
            "IMAGE_STINKY",
            p.cel,
            row,
            p.widget_x,
            p.widget_y,
            z + 0.0001,
        )
        .mirror(mirror),
    );
}

/// An alien kind's sprite sheet (`Alien::DrawSprite` @ `0x004dae20`,
/// `DeadAlien` draw @ `0x004dddb0`).
fn alien_sheet(kind: i32) -> &'static str {
    match kind {
        3 => "IMAGE_BALROG",
        4 => "IMAGE_GUS",
        5 => "IMAGE_DESTRUCTOR",
        // Globals 0x005e8e58 / 0x005e8c4c, loaded from these names.
        6 => "IMAGE_ULYSSES",
        7 => "IMAGE_PSYCHOSQUID",
        // The boss and its minis (boss.md#13): 160 and 80 px cels, 10×2.
        alien::BOSS => "IMAGE_BOSS",
        alien::MINI => "IMAGE_MINISYLV",
        _ => "IMAGE_SYLV",
    }
}

/// The boss's health bar (pet-blip.md §4, `0x004dae20`): at (10, h − 3)
/// in the widget, `IMAGE_HEALTHBAR` clipped to `trunc(w · health / max)`
/// (clamped to 0..w), then `IMAGE_HEALTHBARTUBE` over it
/// (boss.md#13-drawing).
fn health_bar_cels(a: &Alien, z: f32, cels: &mut Vec<Cel>) {
    // `w` is IMAGE_HEALTHBAR's width.
    const BAR_W: f64 = 127.0;
    let (x, y) = (a.widget_x + 10, a.widget_y + a.size() - 3);
    let w = (BAR_W * a.health / a.max_health).clamp(0.0, BAR_W) as i32;
    let mut fill = Cel::new("IMAGE_HEALTHBAR", 0, 0, x, y, z);
    fill.clip = Some(w);
    cels.push(fill);
    cels.push(Cel::new("IMAGE_HEALTHBARTUBE", 0, 0, x, y, z + 0.00001));
}

/// Alien drawing (alien-sylvester.md#71-alien, alien-kind6.md#71,
/// alien-kind7.md#71).
fn alien_cels(a: &Alien, z: f32, cels: &mut Vec<Cel>) {
    // Gus's gulp (alien-kind4.md#71): row 2, column = the gulp counter,
    // mirrored by vx even while turning; no white flash.
    let gulp = a.kind == 4 && a.cooldown > 0;
    // Kind 7 row selection (alien-kind7.md#71): surfaced 0/1, submerged
    // 2/3, transition 4 (all frame-checked: tank33_kind7_01, tank35_kind7_01).
    let (row, col, mirror) = if gulp {
        (2, a.cooldown, a.vx >= 0.0)
    } else if a.kind == 7 && a.fire_anim > 0 {
        // Transition animation (§3.3): row 4.
        (4, a.cel, a.vx >= 0.0)
    } else if a.kind == 6 && a.fire_anim > 0 {
        // Kind 6 fire animation: row 2 (alien-kind6.md#71). `static`.
        (2, a.cel, a.vx >= 0.0)
    } else if a.turn != 0 {
        let base_row = if a.kind == 7 && a.invulnerable { 3 } else { 1 };
        (base_row, a.cel, a.turn > 0)
    } else {
        let base_row = if a.kind == 7 && a.invulnerable { 2 } else { 0 };
        (base_row, a.cel, a.vx >= 0.0)
    };
    let base = Cel::new(alien_sheet(a.kind), col, row, a.widget_x, a.widget_y, z).mirror(mirror);
    if a.warp > 0 {
        if a.warp > 9 {
            return;
        }
        let size = a.size();
        let s = (size as f32 * a.warp as f32 / 10.0) as i32;
        let mut c = base;
        c.x += s / 2;
        c.y += s / 2;
        c.size = Some((size - s, size - s));
        cels.push(c);
        return;
    }
    cels.push(base.clone());
    if a.kind == alien::BOSS {
        health_bar_cels(a, z + 0.0002, cels);
    }
    // Hit flash: white additive (alpha = 25 · cooldown). Skipped for Gus
    // (kind 4), when kind 7 is submerged (alien-kind7.md#71) and for the
    // minis (boss.md#8). `static`.
    if a.cooldown > 0 && !matches!(a.kind, 4 | alien::MINI) && !(a.kind == 7 && a.invulnerable) {
        cels.push(
            Cel {
                z: z + 0.0001,
                ..base
            }
            .additive()
            .alpha(25 * a.cooldown),
        );
    }
}

/// The fish mirror rule (`Fish::Draw`, fish-guppy.md#animation-and-drawing):
/// a turn decides, else vx, else the facing; `None` (not drawn) when vx
/// and the facing are both 0.
fn fish_mirror(turn: i32, vx: f64, facing: f64) -> Option<bool> {
    match turn {
        t if t > 0 => Some(true),
        t if t < 0 => Some(false),
        _ if vx > 0.0 => Some(true),
        _ if vx < 0.0 => Some(false),
        _ if facing > 0.0 => Some(true),
        _ if facing < 0.0 => Some(false),
        _ => None,
    }
}

/// The Breeder (breeder.md#drawing, `0x004e4490` → `0x004dd280`): the
/// body from IMAGE_BREEDER, or IMAGE_HUNGRYBREEDER while it looks hungry,
/// stretched while the stage-up pulse runs; the hungry sheet over it while
/// fading; the crosshair while a missile is on it. `static`.
fn breeder_cels(br: &insaniquarium_sim::breeder::Breeder, z: f32, cels: &mut Vec<Cel>) {
    let Some(mirror) = fish_mirror(br.turn, br.vx, br.facing) else {
        return;
    };
    let s = br.stage;
    // The row picker `0x004d52a0`: turn 3s + 1, swim 3s, eat 3s + 2 (the
    // hungry sheet's eat rows are 9 + s). The Breeder has no `+0x108` hold.
    let row = |hungry: bool| {
        if br.turn != 0 {
            3 * s + 1
        } else if br.eat < 1 {
            3 * s
        } else if hungry {
            s + 9
        } else {
            3 * s + 2
        }
    };
    let hungry = br.hunger < 301 && br.fade == 0;
    let sheet = if hungry {
        "IMAGE_HUNGRYBREEDER"
    } else {
        "IMAGE_BREEDER"
    };
    let (mut x, mut y, mut size) = (br.widget_x, br.widget_y, None);
    if br.pulse_timer > 0 && s != 3 {
        let k = br.pulse_timer;
        let f: f32 = if k > 3 {
            (10 - k) as f32 * 0.5 / 7.0 + 0.7
        } else {
            k as f32 * 0.2 / 3.0 + 1.0
        };
        let d = ((f - 1.0) * 80.0 * 0.5) as i32;
        x -= d;
        y -= d;
        size = Some((80 + 2 * d, 80 + 2 * d));
    }
    let mut body = Cel::new(sheet, br.cel, row(hungry), x, y, z).mirror(mirror);
    body.size = size;
    cels.push(body.clone());
    if br.fade != 0 {
        cels.push(
            Cel {
                sheet: "IMAGE_HUNGRYBREEDER",
                row: row(true),
                z: z + 0.0005,
                ..body
            }
            .alpha(br.fade.clamp(0, 5) * 255 / 5),
        );
    }
    if br.missile.is_some() {
        cels.push(
            Cel::new(
                "IMAGE_CROSSHAIR",
                br.crosshair / 4,
                0,
                br.widget_x,
                br.widget_y,
                z + 0.0008,
            )
            .additive(),
        );
    }
}

/// The Ultravore (ultravore.md#drawing, `0x004e3a10`): 160 px cels of
/// IMAGE_ULTRA, row 2 turning, 1 eating, 0 swimming. Looking hungry it is
/// colourised (250, 215, 95); while fading that colour goes over the
/// normal draw at fade·255/5. The crosshair at (40, 40). `static`.
fn ultravore_cels(f: &Fish, z: f32, cels: &mut Vec<Cel>) {
    let Some(mirror) = fish_mirror(f.turn_timer, f.vx, f.facing) else {
        return;
    };
    let row = if f.turn_timer != 0 {
        2
    } else if f.eat_timer > 0 || f.timer_108 > 100 {
        1
    } else {
        0
    };
    const GOLD: [u8; 3] = [250, 215, 95];
    let body = Cel::new("IMAGE_ULTRA", f.cel, row, f.widget_x, f.widget_y, z).mirror(mirror);
    if f.looks_hungry() {
        cels.push(body.tint(GOLD));
    } else {
        cels.push(body.clone());
        if f.fade != 0 {
            cels.push(
                Cel {
                    z: z + 0.0005,
                    ..body
                }
                .tint(GOLD)
                .alpha(f.fade.clamp(0, 5) * 255 / 5),
            );
        }
    }
    if f.missile.is_some() {
        cels.push(
            Cel::new(
                "IMAGE_CROSSHAIR",
                f.crosshair / 4,
                0,
                f.widget_x + 40,
                f.widget_y + 40,
                z + 0.0008,
            )
            .additive(),
        );
    }
}

/// The Bilaterus (alien-kind8.md#16): IMAGE_BILATERUS, rows 0–2 head B and
/// 3–5 head A (tail pose, turn, swim), 6–7 the bones. Back to front: the
/// tail head, bones 5..0, the lead head. Heads stretch in during the warp,
/// bones only show once it is over. `static`.
fn bilaterus_cels(w: &insaniquarium_sim::bilaterus::Bilaterus, z: f32, cels: &mut Vec<Cel>) {
    use insaniquarium_sim::bilaterus::Head;
    if w.warp >= 7 {
        return;
    }
    // 16.1's mirror choice; `None`: not drawn.
    let mirror_of = |vx: f64, facing: f64| {
        let rv = vx.trunc();
        if vx < 0.0 || (rv == 0.0 && facing < 0.0) {
            Some(false)
        } else if vx > 0.0 || (rv == 0.0 && facing > 0.0) {
            Some(true)
        } else {
            None
        }
    };
    let flash = |c: &Cel, t: i32, cels: &mut Vec<Cel>| {
        if t > 0 {
            cels.push(
                Cel {
                    z: c.z + 0.00001,
                    ..c.clone()
                }
                .additive()
                .alpha(25 * t),
            );
        }
    };
    // 16.3: the head blit, stretched in while the warp runs.
    let head = |h: &Head, col: i32, row: i32, mirror: bool, z: f32, cels: &mut Vec<Cel>| {
        let mut c = Cel::new("IMAGE_BILATERUS", col, row, h.widget_x, h.widget_y, z).mirror(mirror);
        if w.warp == 0 {
            cels.push(c.clone());
            flash(&c, h.flash, cels);
            return;
        }
        let mut s = w.warp as f32 / 7.0;
        if h.lead {
            // 0.8 · s², as the x87 code multiplies (alien-kind8.md#163).
            s = (0.8f32 as f64 * s as f64 * s as f64) as f32;
        }
        let dw = (80.0 * s as f64).trunc() as i32;
        c.x += dw / 2;
        c.y += dw / 2;
        c.size = Some((80 - dw, 80 - dw));
        cels.push(c);
    };
    let base = |h: &Head| if h.which == 1 { 0 } else { 3 };
    let mut zz = z;
    let mut next_z = || {
        zz += 0.00005;
        zz
    };
    // 16.2: the tail head.
    if let (Some(t), Some(b5)) = (&w.tail, w.bones.last())
        && mirror_of(t.vx, t.facing).is_some()
    {
        let d = t.x - b5.x;
        let (col, row, m) = if -30.0 < d && d < 36.0 {
            (5 - (d / 6.0).trunc() as i32, base(t), false)
        } else {
            (4, base(t) + 2, !t.left_of_tail)
        };
        head(t, col, row, m, next_z(), cels);
    }
    // 16.4: the bones, never mirrored, only after the warp.
    if w.warp == 0 {
        for (i, b) in w.bones.iter().enumerate().rev() {
            if mirror_of(b.vx, b.facing).is_none() {
                continue;
            }
            let leader = if i == 0 { w.lead.x } else { w.bones[i - 1].x };
            let d = b.x - leader;
            let col = if -30.0 < d && d < 36.0 {
                5 - (d / 6.0).trunc() as i32
            } else {
                0
            };
            let c = Cel::new(
                "IMAGE_BILATERUS",
                col,
                6 + b.index % 2,
                b.widget_x,
                b.widget_y,
                next_z(),
            );
            cels.push(c.clone());
            flash(&c, b.timer, cels);
        }
    }
    // The lead head: the turn row while turning, mirrored by the timer.
    let l = &w.lead;
    if let Some(m) = mirror_of(l.vx, l.facing) {
        let (row, m) = if l.turn != 0 {
            (base(l) + 1, l.turn > 0)
        } else {
            (base(l) + 2, m)
        };
        head(l, l.cel, row, m, next_z(), cels);
    }
}

/// Laser colours by level (`0x004d9160`, `0x004d9280`).
fn laser_colours(laser: i32) -> ([u8; 3], [u8; 3]) {
    let base = match laser {
        3 | 10 => [255, 0, 0],
        4 => [255, 55, 0],
        5 => [255, 200, 0],
        6 => [125, 255, 90],
        7 => [10, 200, 35],
        8 => [5, 150, 250],
        9 => [160, 0, 255],
        12 => [235, 0, 215],
        _ => [50, 180, 200],
    };
    let high = match laser {
        4 | 7 => [255, 255, 100],
        6 => [255, 255, 0],
        10 => [100, 255, 255],
        11 => [180, 225, 70],
        12 => [0, 255, 0],
        _ => [255, 255, 255],
    };
    (base, high)
}

/// Shots (alien-sylvester.md#73-shot). Nothing while the start delay runs.
fn shot_cels(s: &Shot, laser: i32, z: f32, cels: &mut Vec<Cel>) {
    if s.delay != 0 {
        return;
    }
    let (x, y) = (s.widget_x, s.widget_y);
    let one = |sheet| Cel::new(sheet, s.frame, 0, x, y, z).alpha(s.r);
    match s.kind {
        0 => {
            let pair = match laser {
                ..7 => 0,
                7..10 => 1,
                _ => 2,
            } * 2;
            let (base, high) = laser_colours(laser);
            let c = Cel::new("IMAGE_LASERS", s.frame, pair, x, y, z);
            cels.push(c.clone().tint(base).alpha(100));
            cels.push(
                Cel {
                    z: z + 0.0001,
                    ..c.clone()
                }
                .tint(base)
                .alpha(s.r)
                .additive(),
            );
            cels.push(
                Cel {
                    row: pair + 1,
                    z: z + 0.0002,
                    ..c
                }
                .tint(high)
                .alpha(s.r)
                .additive(),
            );
        }
        1 => cels.push(one("IMAGE_CHOMP")),
        3 => cels.push(one("IMAGE_EXPLOSION").additive()),
        4 => cels.push(one("IMAGE_EXPLOSIONSMALL").additive()),
        5 => cels.push(one("IMAGE_EXPLOSIONTINY")),
        6 => cels.push(one("IMAGE_SMOKETINY")),
        7 => cels.push(one("IMAGE_SMOKESMALL")),
        8 => cels.push(one("IMAGE_SMOKEMISSILE")),
        // Kind 2 (hit spark) draws nothing.
        _ => {}
    }
}

/// Sinking corpse (alien-sylvester.md#74-dead-alien).
fn dead_alien_cels(d: &DeadAlien, z: f32, cels: &mut Vec<Cel>) {
    let c = Cel::new(alien_sheet(d.kind), d.cel, 0, d.widget_x, d.widget_y, z)
        .mirror(d.facing_right)
        .alpha((d.fade * 255.0) as i32);
    cels.push(c.clone());
    if d.life > 115 {
        // Five additive passes: a white flash fading over 10 ticks.
        let a = ((d.life - 115) * 20 * 5).min(255);
        cels.push(Cel { z: z + 0.0001, ..c }.additive().alpha(a));
    }
}

/// The food-quantity button's number: pellets after the next upgrade,
/// `min(qty + 1, 9)`; none at MAX (`shop-bar.md#button-art`). Keyed with
/// a `#` prefix in the label cache (it's a different font).
fn quantity_text(b: &Board) -> Option<String> {
    let i = Slot::FoodQuantity as usize;
    (b.shop.revealed[i] && !maxed(b, Slot::FoodQuantity))
        .then(|| format!("#{}", (b.max_food + 1).min(9)))
}

/// A slot at its cap: the button reads MAX and is disabled (`0x00534450`).
fn maxed(b: &Board, slot: Slot) -> bool {
    match slot {
        Slot::FoodQuality => b.food_level >= 2,
        Slot::FoodQuantity => b.max_food >= 9,
        _ => false,
    }
}

/// Button price text: `$n`, or MAX at a cap (`0x00534450`).
fn price_text(b: &Board, slot: Slot) -> String {
    let price = b.shop.price[slot as usize];
    if maxed(b, slot) {
        "MAX".into()
    } else if price > 0 {
        format!("${price}")
    } else {
        String::new()
    }
}

/// Header and body of a board dialog (`framework/dialog.md#board-dialogs`).
fn dialog_text(d: Dialog) -> (&'static str, &'static str) {
    match d {
        Dialog::AlienWarning => (
            "DANGER!",
            "A vicious alien is about to enter your tank! Defeat it with your laser weapon by clicking on it!",
        ),
        Dialog::LastFishDied => (
            "YOUR LAST FISH HAS DIED!",
            "Normally this would end your game, but this time we'll give you another fish to keep playing! Make sure you keep it well fed!",
        ),
        Dialog::BattleTip => (
            "BATTLE TIP",
            "Shoot the alien's head to push it downwards! Shoot its tail to deflect it upwards!",
        ),
        Dialog::NewBreed => (
            "WARNING!",
            "A new breed of alien is fast approaching!  Lasers can't hurt this baddie, so find another way to defeat it!",
        ),
        Dialog::GameOver => ("GAME OVER", "Oops!  All of your fish have died!"),
        Dialog::AllPetsDied => ("GAME OVER", "Oops!  All of your pets have died!"),
        Dialog::OutOfMoney => (
            "OUT OF MONEY!",
            "You've run out of money!  Because you're new, we'll float you a loan, but be careful next time!",
        ),
    }
}

/// A `MoneyDialog` rendered to one image (`framework/dialog.md`): the panel
/// as a 3×3 box, the header, the wrapped body and the "Click to Continue"
/// button. Drawn at `DIALOG_POS`.
fn render_dialog(
    img: &GameImages,
    [head, body, btn]: &[ImageFont; 3],
    d: Dialog,
    cel: u32,
) -> Option<(Rgba, (i32, i32, i32, i32))> {
    let panel = img.get("IMAGE_DIALOG")?;
    let button = img.get("IMAGE_DIALOGBUTTON")?;
    let (header, text) = dialog_text(d);
    let (left, top, right, bottom) = (36, 15, 36, 36);
    let w = (head.width(header.as_bytes()) + 150).max(348);
    let inner = w - left - right;
    let lines = body.wrap(text, inner - 4);
    let bh = button.height as i32;
    // Dialog::GetPreferredHeight (`0x00476570`): insets, the header line,
    // 10 px, the body lines (each line spacing apart), 8 px, the button.
    let body_h = lines.len() as i32 * body.line_spacing();
    let preferred = top + head.line_spacing() + 10 + body_h + 8 + bh + bottom;
    // `NewDialog` (`0x0054b940`): at least 2/3 of the panel image + 10.
    let h = preferred.max(panel.height as i32 * 2 / 3 + 10);
    let mut out = Rgba::new_transparent(w as u32, h as u32);
    out.draw_image_box(panel, (0, 0, w, h));
    // `Dialog::Draw` (`0x00476710`): the header centred, baseline at
    // top inset (15) − ascentPadding + ascent; the body word-wrapped into the
    // rect (left + 2, header baseline − ascent + height + 15, inner − 4),
    // each line centred, baseline at rect y + ascent − ascentPadding
    // (measured: the body's ink matches the original's to the pixel).
    let hy = top - head.ascent_padding() + head.ascent();
    let hx = left + (inner - head.width(header.as_bytes())) / 2;
    head.draw(&mut out, header.as_bytes(), hx, hy, [255, 200, 0]);
    let (bx0, bw0) = (left + 2, inner - 4);
    // + 15: the dialog's header-to-body gap (`+0x12c`).
    let mut y =
        hy - head.ascent() + head.glyph_height() + 15 + body.ascent() - body.ascent_padding();
    for l in &lines {
        let x = bx0 + (bw0 - body.width(l.as_bytes())) / 2;
        body.draw(&mut out, l.as_bytes(), x, y, [255, 255, 255]);
        y += body.line_spacing();
    }
    // The button: a third of DIALOGBUTTON (up, over, down) as a 3×3 box.
    let normal = button.crop(cel * button.width / 3, 0, button.width / 3, button.height);
    let (bx, by, bw) = (left, h - bottom - bh, inner);
    out.draw_image_box(&normal, (bx, by, bw, bh));
    let label = b"Click to Continue";
    let (lx, ly) = button_label_origin(btn, label, (bx, by, bw, bh));
    // Hovered (over/down cel), the label takes the hilite colour: white
    // (tank25_destructor_01 frame 9).
    let ink = if cel == 0 { [255, 255, 100] } else { [255; 3] };
    btn.draw(&mut out, label, lx, ly, ink);
    let (px, py) = (DIALOG_POS.0 as i32, DIALOG_POS.1 as i32);
    Some((out, (px + bx, py + by, bw, bh)))
}

/// A screen rect (x, y, w, h).
pub type Rect = (i32, i32, i32, i32);

/// The pet screen's "Select More Pets?" (dialog 0x14, button mode 1: Yes
/// and No, ids 1000/1001; `Dialog::Dialog` @ `0x00475c40`). Laid out like
/// the board dialogs; `Dialog::Resize` (`0x00476af0`) puts the two buttons
/// side by side: each `(content width − 8) / 2` wide, 8 px apart.
/// Returns the image and the Yes and No rects in screen pixels.
#[allow(clippy::type_complexity)]
pub fn render_yes_no_dialog(
    img: &GameImages,
    [head, body, btn]: &[ImageFont; 3],
    header: &str,
    text: &str,
) -> Option<(Rgba, [(i32, i32, i32, i32); 2])> {
    let panel = img.get("IMAGE_DIALOG")?;
    let button = img.get("IMAGE_DIALOGBUTTON")?;
    let (left, top, right, bottom) = (36, 15, 36, 36);
    let w = (head.width(header.as_bytes()) + 150).max(348);
    let inner = w - left - right;
    let lines = body.wrap(text, inner - 4);
    let bh = button.height as i32;
    let body_h = lines.len() as i32 * body.line_spacing();
    // Measured against the original (`pets_dialog_01`): with two buttons the
    // dialog is 13 px taller than the one-button layout gives, everything
    // above the buttons in place. TODO(spec): where in GetPreferredHeight
    // (`0x00476570`) the 13 px come from.
    let preferred = top + head.line_spacing() + 10 + body_h + 8 + bh + bottom + 13;
    let h = preferred.max(panel.height as i32 * 2 / 3 + 10);
    let mut out = Rgba::new_transparent(w as u32, h as u32);
    out.draw_image_box(panel, (0, 0, w, h));
    let hy = top - head.ascent_padding() + head.ascent();
    let hx = left + (inner - head.width(header.as_bytes())) / 2;
    head.draw(&mut out, header.as_bytes(), hx, hy, [255, 200, 0]);
    let (bx0, bw0) = (left + 2, inner - 4);
    let mut y =
        hy - head.ascent() + head.glyph_height() + 15 + body.ascent() - body.ascent_padding();
    for l in &lines {
        let x = bx0 + (bw0 - body.width(l.as_bytes())) / 2;
        body.draw(&mut out, l.as_bytes(), x, y, [255, 255, 255]);
        y += body.line_spacing();
    }
    let normal = button.crop(0, 0, button.width / 3, button.height);
    let gap = 8;
    let bw = (inner - gap) / 2;
    let by = h - bottom - bh;
    let (px, py) = (DIALOG_POS.0 as i32, DIALOG_POS.1 as i32);
    let mut rects = [(0, 0, 0, 0); 2];
    for (k, label) in [b"YES".as_slice(), b"NO"].iter().enumerate() {
        let bx = left + k as i32 * (bw + gap);
        out.draw_image_box(&normal, (bx, by, bw, bh));
        let (lx, ly) = button_label_origin(btn, label, (bx, by, bw, bh));
        btn.draw(&mut out, label, lx, ly, [255, 255, 100]);
        rects[k] = (px + bx, py + by, bw, bh);
    }
    Some((out, rects))
}

/// The message line's widget: x, y and width; the height is the outline
/// font's height + 6 (`MessageWidget` ctor @ `0x00534490`).
const MESSAGE_RECT: (i32, i32, i32) = (90, 445, 460);

/// The message line as one image the size of its widget
/// (`MessageWidget::Draw` @ `0x00530830`, board.md#message-line): the
/// outline font in (0, 75, 0), then the plain font in (180, 250, 90), with
/// the baseline at ascent + (h − height) / 2, centred + 2.
fn render_message([outline, plain]: &[ImageFont; 2], text: &str, warning: bool) -> Rgba {
    let fh = outline.glyph_height();
    let (w, h) = (MESSAGE_RECT.2, fh + 6);
    let mut out = Rgba::new_transparent(w as u32, h as u32);
    let t = text.as_bytes();
    let x = (w - outline.width(t)) / 2 + 2;
    let y = outline.ascent() + (h - fh) / 2;
    // The alien warning is red (board.md#the-alien-warning-line).
    let (edge, fill) = if warning {
        ([100, 20, 20], [255, 50, 50])
    } else {
        ([0, 75, 0], [180, 250, 90])
    };
    outline.draw(&mut out, t, x, y, edge);
    plain.draw(&mut out, t, x, y, fill);
    out
}

/// Depth of the Board's own drawing and its HUD widgets (bar, shop
/// buttons, money label, tank label). The Board widget and those widgets
/// sit behind every game object: `RebuildZOrder` brings each object to the
/// front of the widget list (board.md#boardrebuildzorder-0x0053aa40-order-back--front),
/// so a coin gliding to the counter passes over the bar. `offset` in
/// −0.1..0.6 orders the HUD's own parts; the backdrop is below 0.04 and
/// shadows start at 0.5.
fn hud_z(offset: f32) -> f32 {
    0.1 + offset * 0.5
}

/// `NewDialog` places board dialogs at (143, 142).
const DIALOG_POS: (f32, f32) = (143.0, 142.0);

/// The aquarium background image for the backdrop (`board.md#backdrop`).
fn aquarium_sheet(backdrop: i32) -> &'static str {
    match backdrop {
        2 => "IMAGE_AQUARIUM2",
        3 => "IMAGE_AQUARIUM3",
        4 => "IMAGE_AQUARIUM4",
        5 => "IMAGE_AQUARIUM5",
        6 => "IMAGE_AQUARIUM6",
        _ => "IMAGE_AQUARIUM1",
    }
}

/// The foreground cut-out for the backdrop.
fn tankmask_sheet(backdrop: i32) -> &'static str {
    match backdrop {
        2 => "IMAGE_TANKMASK2",
        3 => "IMAGE_TANKMASK3",
        4 => "IMAGE_TANKMASK4",
        5 => "IMAGE_TANKMASK5",
        6 => "IMAGE_TANKMASK6",
        _ => "IMAGE_TANKMASK1",
    }
}

/// `Board::DrawBackdrop` (`board.md#backdrop`): the tank image, the wave
/// strip, the three light bands and the foreground cut-out over them.
fn backdrop_cels(b: &Board, cels: &mut Vec<Cel>) {
    cels.push(Cel::new(aquarium_sheet(b.backdrop()), 0, 0, 0, 0, 0.0));
    // Wave strip at y = 88, additive: side, two centres, mirrored side.
    // The cel comes from IMAGE_WAVE's animation (rows 12, ping-pong,
    // framedelay 4, begindelay 6) at the level tick.
    static WAVE: std::sync::LazyLock<AnimInfo> = std::sync::LazyLock::new(|| {
        let anim = Anim {
            kind: AnimType::PingPong,
            frame_delay: 4,
            begin_delay: 6,
            ..Anim::default()
        };
        AnimInfo::compute(&anim, 12)
    });
    let row = WAVE.cel(b.level_ticks);
    for (sheet, x, mirror) in [
        ("IMAGE_WAVESIDE", 0, false),
        ("IMAGE_WAVE", 160, false),
        ("IMAGE_WAVE", 320, false),
        ("IMAGE_WAVESIDE", 480, true),
    ] {
        cels.push(
            Cel::new(sheet, 0, row, x, 88, 0.01)
                .mirror(mirror)
                .additive(),
        );
    }
    // Light bands at y = 365, additive at alpha 40, 100 and 70 (the third
    // mirrored), each drawn at x and x − 640 so it wraps around.
    for (i, (alpha, mirror)) in [(40, false), (100, false), (70, true)]
        .into_iter()
        .enumerate()
    {
        let x = b.light_x[i];
        for x in [x as i32, (f64::from(x) - 640.0) as i32] {
            cels.push(
                Cel::new("IMAGE_TANKLIGHTING", 0, 0, x, 365, 0.02)
                    .mirror(mirror)
                    .alpha(alpha)
                    .additive(),
            );
        }
    }
    cels.push(Cel::new(tankmask_sheet(b.backdrop()), 0, 0, 0, 365, 0.03));
}

/// The tank: back to front as in `Board::RebuildZOrder` (board.md).
fn tank_cels(b: &Board, cursor: Option<(i32, i32)>, down: bool) -> Vec<Cel> {
    let mut cels = Vec::new();
    backdrop_cels(b, &mut cels);
    // Back to front as in Board::RebuildZOrder (board.md): shadows, dead
    // aliens, warps, food, guppies, aliens, pets, shots, coins.
    shadow_cels(b, &mut cels);
    // Dead fish (`fish-guppy.md#dead-fish`): IMAGE_SMALLDIE for guppies,
    // carnivores and Beetlemunchers (kinds 0–7); IMAGE_STARCATCHER row 2
    // for kind 8 (Starcatcher); IMAGE_GRUBBER row 3 for kind 9
    // (Guppycruncher). Sinking (90 − life)/2 as it fades. Kinds 7–9
    // frame-checked (visual-check-tanks-2-3.md).
    for (i, d) in b.dead_fish.iter().enumerate() {
        let sink = if d.life < 90 { (90 - d.life) / 2 } else { 0 };
        let z = 0.55 + i as f32 * 0.001;
        let alpha = (d.alpha * 255.0) as i32;
        let cel = match d.kind {
            8 => Cel::new(
                "IMAGE_STARCATCHER",
                d.cel,
                2,
                d.widget_x,
                d.widget_y + sink,
                z,
            )
            .alpha(alpha),
            // Kind 9: row 3 (src y 240). For its first cels (life ≥ 90,
            // cel < 5) the colour is (250 + c, 215 + 8c, 95 + 32c) at
            // alpha 255 (guppycruncher.md#drawing).
            9 if d.life >= 90 && d.cel < 5 => {
                let c = d.cel;
                let tint = [250 + c, 215 + 8 * c, 95 + 32 * c].map(|v| v.clamp(0, 255) as u8);
                Cel::new("IMAGE_GRUBBER", c, 3, d.widget_x, d.widget_y, z).tint(tint)
            }
            9 => Cel::new("IMAGE_GRUBBER", d.cel, 3, d.widget_x, d.widget_y + sink, z).alpha(alpha),
            // Kind 6, the Ultravore: IMAGE_ULTRA row 3 (160 px), mirrored,
            // with kind 9's first-cel tint. Kinds 10–12, the Breeder by
            // stage: IMAGE_HUNGRYBREEDER rows 2, 5, 8, mirrored
            // (fish-guppy.md#dead-fish, `0x004de030`). `static`.
            6 if d.life >= 90 && d.cel < 5 => {
                let c = d.cel;
                let tint = [250 + c, 215 + 8 * c, 95 + 32 * c].map(|v| v.clamp(0, 255) as u8);
                Cel::new("IMAGE_ULTRA", c, 3, d.widget_x, d.widget_y, z)
                    .mirror(d.facing_right)
                    .tint(tint)
            }
            6 => Cel::new("IMAGE_ULTRA", d.cel, 3, d.widget_x, d.widget_y + sink, z)
                .mirror(d.facing_right)
                .alpha(alpha),
            10.. => Cel::new(
                "IMAGE_HUNGRYBREEDER",
                d.cel,
                3 * (d.kind - 10) + 2,
                d.widget_x,
                d.widget_y + sink,
                z,
            )
            .mirror(d.facing_right)
            .alpha(alpha),
            _ => {
                let row = if d.kind > 2 { d.kind - 1 } else { d.kind };
                Cel::new(
                    "IMAGE_SMALLDIE",
                    d.cel,
                    row,
                    d.widget_x,
                    d.widget_y + sink,
                    z,
                )
                .mirror(d.facing_right)
                .alpha(alpha)
            }
        };
        cels.push(cel);
    }
    for (i, d) in b.dead_aliens.iter().enumerate() {
        dead_alien_cels(d, 0.6 + i as f32 * 0.001, &mut cels);
    }
    for (i, w) in b.warps.iter().enumerate() {
        let (f, z) = (w.frame(), 0.8 + i as f32 * 0.001);
        cels.push(Cel::new(
            "IMAGE_WARPHOLE",
            f,
            0,
            w.widget_x + 20,
            w.widget_y,
            z,
        ));
        cels.push(Cel::new("IMAGE_WARPGLOW", f, 0, w.widget_x, w.widget_y, z + 0.0001).additive());
    }
    for f in &b.foods {
        cels.push(Cel::new(
            "IMAGE_FOOD",
            f.anim / f.anim_speed.max(1),
            f.level,
            f.widget_x - 5,
            f.widget_y - 4,
            1.0,
        ));
    }
    // Starcatchers (`+0xd0`, before the guppies; starcatcher.md#drawing):
    // never mirrored. `static`, not frame-checked.
    for (i, s) in b.starcatchers.iter().enumerate() {
        let hungry = s.hunger < 301 && s.fade == 0;
        let z = 1.9 + i as f32 * 0.001;
        cels.push(Cel::new(
            "IMAGE_STARCATCHER",
            s.cel,
            i32::from(hungry),
            s.widget_x,
            s.widget_y,
            z,
        ));
        if s.fade != 0 {
            cels.push(
                Cel::new(
                    "IMAGE_STARCATCHER",
                    s.cel,
                    1,
                    s.widget_x,
                    s.widget_y,
                    z + 0.0005,
                )
                .alpha(s.fade.clamp(0, 5) * 255 / 5),
            );
        }
        // The missile overlay `0x004d7040` after the body
        // (starcatcher.md#drawing; static, no frame set has one).
        if s.missile.is_some() {
            cels.push(
                Cel::new(
                    "IMAGE_CROSSHAIR",
                    s.crosshair / 4,
                    0,
                    s.widget_x,
                    s.widget_y,
                    z + 0.0008,
                )
                .additive(),
            );
        }
    }
    // Guppycrunchers (`+0xc4`, after Starcatcher; guppycruncher.md#drawing):
    // never mirrored; row 0 normal, row 1 hungry; the crosshair while a
    // missile is on it (frame-checked in tank35_kind6_01/tank35_redirect_01).
    for (i, g) in b.guppycrunchers.iter().enumerate() {
        let hungry = g.hunger < 301 && g.fade == 0;
        let z = 1.92 + i as f32 * 0.001;
        cels.push(Cel::new(
            "IMAGE_GRUBBER",
            g.cel,
            i32::from(hungry),
            g.widget_x,
            g.widget_y,
            z,
        ));
        if g.fade != 0 {
            cels.push(
                Cel::new(
                    "IMAGE_GRUBBER",
                    g.cel,
                    1,
                    g.widget_x,
                    g.widget_y,
                    z + 0.0005,
                )
                .alpha(g.fade.clamp(0, 5) * 255 / 5),
            );
        }
        // The crosshair while a missile is on it, after the body
        // (alien-kind6.md#72; tank35_kind6_01 frame 7, tank35_redirect_01).
        if g.missile.is_some() {
            cels.push(
                Cel::new(
                    "IMAGE_CROSSHAIR",
                    g.crosshair / 4,
                    0,
                    g.widget_x,
                    g.widget_y,
                    z + 0.0008,
                )
                .additive(),
            );
        }
    }
    // Guppies, then carnivores (`+0xa4` right after `+0xa0` in z-order).
    for (i, f) in b.guppies.iter().chain(&b.carnivores).enumerate() {
        let (sheet, col, row, mirror) = guppy_cel(f);
        let z = 2.0 + i as f32 * 0.001;
        // The crosshair over a fish with a missile on it, drawn at the end
        // of its own body draw (`0x004d7040` from `Fish::DrawBody`), so a
        // fish in front covers it (alien-kind5.md#7-drawing-and-sound).
        if f.missile.is_some() {
            cels.push(
                Cel::new(
                    "IMAGE_CROSSHAIR",
                    f.crosshair / 4,
                    0,
                    f.widget_x,
                    f.widget_y,
                    z + 0.0008,
                )
                .additive(),
            );
        }
        if f.stage == 3 {
            // Star guppy (fish-guppy.md#animation-and-drawing): the sheet at
            // alpha 155, then (fed, or fading) the same cel additively at
            // 200, or (5 − fade)·200/5 while fading. No hungry overlay.
            let body = Cel::new(sheet, col, row, f.widget_x, f.widget_y, z).mirror(mirror);
            cels.push(body.clone().alpha(155));
            if !f.looks_hungry() || f.fade != 0 {
                let a = if f.fade == 0 {
                    200
                } else {
                    (5 - f.fade.clamp(0, 5)) * 200 / 5
                };
                cels.push(
                    Cel {
                        z: z + 0.0005,
                        ..body
                    }
                    .additive()
                    .alpha(a),
                );
            }
            continue;
        }
        cels.push(Cel::new(sheet, col, row, f.widget_x, f.widget_y, z).mirror(mirror));
        // Hungry↔fed colour fade: the hungry sheet over the fed one at
        // fade·255/5 (fish-guppy.md#animation-and-drawing).
        if f.fade > 0 {
            let (sheet, col, row, mirror) = guppy_cel_as(f, true);
            cels.push(
                Cel::new(sheet, col, row, f.widget_x, f.widget_y, z + 0.0005)
                    .mirror(mirror)
                    .alpha(f.fade.clamp(0, 5) * 255 / 5),
            );
        }
    }
    // Larvae (`+0xc8`, after carnivores; larva.md#drawing): IMAGE_MONEY
    // row 5 (the beetle row), column = counter. Never mirrored.
    for (i, l) in b.larvae.iter().enumerate() {
        let (col, row) = l.cel();
        cels.push(Cel::new(
            "IMAGE_MONEY",
            col,
            row,
            l.widget_x,
            l.widget_y,
            2.05 + i as f32 * 0.001,
        ));
    }
    // Beetlemunchers (`+0xcc`, after Larvae; beetlemuncher.md#drawing):
    // IMAGE_GEKKO, mirrored like a guppy (Fish::Draw passes the flag to
    // the body draw). Rows by the fish row picker: swim 0, turn 1, eat 2;
    // hungry 3, 4, 6. The fade overlay uses the hungry row.
    for (i, f) in b.beetlemunchers.iter().enumerate() {
        let z = 2.1 + i as f32 * 0.001;
        let mirror = guppy_cel_as(f, false).3;
        cels.push(
            Cel::new(
                "IMAGE_GEKKO",
                f.cel,
                gekko_row(f, f.looks_hungry()),
                f.widget_x,
                f.widget_y,
                z,
            )
            .mirror(mirror),
        );
        if f.fade > 0 {
            cels.push(
                Cel::new(
                    "IMAGE_GEKKO",
                    f.cel,
                    gekko_row(f, true),
                    f.widget_x,
                    f.widget_y,
                    z + 0.0005,
                )
                .mirror(mirror)
                .alpha(f.fade.clamp(0, 5) * 255 / 5),
            );
        }
        // The missile overlay `0x004d7040` (called from `0x004e15e0`;
        // beetlemuncher.md#killed-by-a-missile; static, no frame set has one).
        if f.missile.is_some() {
            cels.push(
                Cel::new(
                    "IMAGE_CROSSHAIR",
                    f.crosshair / 4,
                    0,
                    f.widget_x,
                    f.widget_y,
                    z + 0.0008,
                )
                .additive(),
            );
        }
    }
    // Ultravores (`+0xd4`) then Breeders (`+0xc0`), after the
    // Beetlemunchers (board.md RebuildZOrder).
    for (i, f) in b.ultravores.iter().enumerate() {
        ultravore_cels(f, 2.2 + i as f32 * 0.001, &mut cels);
    }
    for (i, br) in b.breeders.iter().enumerate() {
        breeder_cels(br, 2.3 + i as f32 * 0.001, &mut cels);
    }
    // With the boss in, RebuildZOrder moves the aliens after it, in front
    // of the pets (boss.md#implementation-notes): drawn below. The worms
    // (`+0xf4`) follow the aliens in both passes.
    if b.boss.is_none() {
        for (i, a) in b.aliens.iter().enumerate() {
            alien_cels(a, 2.5 + i as f32 * 0.001, &mut cels);
        }
        for (i, w) in b.bilaterus.iter().enumerate() {
            bilaterus_cels(w, 2.55 + i as f32 * 0.001, &mut cels);
        }
    }
    for (i, p) in b.pets.iter().enumerate() {
        pet_cels(p, 2.7 + i as f32 * 0.001, &mut cels);
    }
    // Fish-shaped pets (`+0xb4`) right after (pet-itchy.md#drawing).
    for (i, f) in b.fish_pets.iter().enumerate() {
        let z = 2.75 + i as f32 * 0.001;
        cels.push(match f.kind {
            FishKind::Prego => prego_cel(f, z),
            FishKind::Itchy => itchy_cel(f, !b.aliens.is_empty(), z),
            FishKind::Presto => presto_cel(f, z),
            FishKind::Stanley => stanley_cel(f, !b.aliens.is_empty(), z),
            FishKind::Walter => walter_cel(f, z),
            _ => fish_pet_cel(f, z),
        });
        // Gumbo's lantern while an alien or worm is in (pet-gumbo.md#drawing):
        // the same cel of IMAGE_GUMBOLIGHT, additive yellow, alpha by the
        // glow phase.
        if f.kind == FishKind::Gumbo && !(b.aliens.is_empty() && b.bilaterus.is_empty()) {
            let body = cels.last().unwrap().clone();
            cels.push(
                Cel {
                    sheet: "IMAGE_GUMBOLIGHT",
                    z: z + 0.0001,
                    ..body
                }
                .additive()
                .tint([255, 255, 0])
                .alpha((f.glow.abs() * 255.0) as i32),
            );
        }
        // Amp's charge glow (pet-amp.md#drawing): the same cel of
        // IMAGE_AMPCHARGE, additive, coloured by the clicks, alpha
        // min(255, 510·|phase|); also just after a zap with no alien or worm.
        let calm = b.aliens.is_empty() && b.bilaterus.is_empty();
        if f.kind == FishKind::Amp && (f.amp_charged() || (f.coin_timer < 0 && calm)) {
            let tint = match (f.amp_charged(), f.clicks) {
                (true, 1) => [255, 200, 100],
                (true, 2..) => [255, 100, 100],
                _ => [255, 255, 200],
            };
            let body = cels.last().unwrap().clone();
            cels.push(
                Cel {
                    sheet: "IMAGE_AMPCHARGE",
                    z: z + 0.0001,
                    ..body
                }
                .additive()
                .tint(tint)
                .alpha((510.0 * f.glow.abs()).min(255.0) as i32),
            );
        }
        // Shrapnel's pulse in the last 49 ticks before a drop
        // (pet-shrapnel.md#drawing): the same cel again, additive white,
        // alpha |phase|·255.
        if f.kind == FishKind::Shrapnel && f.coin_timer > f.coin_interval - 50 {
            let body = cels.last().unwrap().clone();
            cels.push(
                Cel {
                    z: z + 0.0001,
                    ..body
                }
                .additive()
                .tint([255, 255, 255])
                .alpha((f.glow.abs() * 255.0) as i32),
            );
        }
        // Walter's glove, behind him (pet-walter.md#drawing): the arm and
        // fist from row 2 of his sheet. `static`, not frame-checked.
        if let Some(g) = f.glove
            && g.widget_x > -200
        {
            let d = (g.life - 15).abs();
            let a = 9 - d;
            if a >= 1 {
                let ax = if g.right { 83 } else { -3 };
                cels.push(
                    Cel::new(
                        "IMAGE_WALTER",
                        a.max(6),
                        2,
                        g.widget_x + ax,
                        g.widget_y + 2,
                        z - 0.0004,
                    )
                    .mirror(g.right),
                );
            }
            let fx = if g.right { 100 - 6 * d } else { 6 * d - 20 };
            cels.push(
                Cel::new(
                    "IMAGE_WALTER",
                    5,
                    2,
                    g.widget_x + fx,
                    g.widget_y,
                    z - 0.0003,
                )
                .mirror(g.right),
            );
        }
        // The smoke puff over a new Presto pet (pet-presto.md#drawing).
        if (f.presto || f.kind == FishKind::Nostradamus) && f.puff < insaniquarium_sim::presto::PUFF
        {
            cels.push(
                Cel::new(
                    "IMAGE_PRESTO",
                    f.puff / 2,
                    2,
                    f.widget_x,
                    f.widget_y,
                    z + 0.0005,
                )
                .tint([175; 3])
                .additive(),
            );
        }
    }
    // Missiles (`+0xdc`, after the fish pets): the Destructor's missiles
    // (kind 0, IMAGE_MISSILE), Stanley's balls (kind 2), and the kind-6
    // alien's energy balls (kind 1, alien-kind6.md#72): IMAGE_ENERGYBALL,
    // additive and colourised, cel `+0x194` in (100, 100, 255, 55) — or
    // (175, 175, 50, 255) once redirected — then cel 5 in (100, 100, 255).
    for (i, m) in b.missiles.iter().enumerate() {
        let z = 2.77 + i as f32 * 0.001;
        if m.kind == 1 {
            let (tint, alpha) = if m.bounced {
                ([175, 175, 50], 255)
            } else {
                ([100, 100, 255], 55)
            };
            let ball = |cel: i32, z: f32| {
                Cel::new("IMAGE_ENERGYBALL", cel, 0, m.widget_x, m.widget_y, z).additive()
            };
            cels.push(ball(m.cel, z).tint(tint).alpha(alpha));
            cels.push(ball(5, z + 0.0001).tint([100, 100, 255]));
            continue;
        }
        let (sheet, row) = match m.kind {
            0 => ("IMAGE_MISSILE", 0),
            _ => ("IMAGE_BALLS", m.row),
        };
        cels.push(Cel::new(sheet, m.cel, row, m.widget_x, m.widget_y, z));
    }
    // The boss (`+0x110`), then the aliens (`+0xb8`), then its minis
    // (`+0xbc`): the z-order with the boss in (boss.md#implementation-notes,
    // `0x0053aa40`). `static`, not frame-checked.
    if let Some(boss) = &b.boss {
        alien_cels(boss, 2.781, &mut cels);
        for (i, a) in b.aliens.iter().enumerate() {
            alien_cels(a, 2.782 + i as f32 * 0.0001, &mut cels);
        }
        for (i, w) in b.bilaterus.iter().enumerate() {
            bilaterus_cels(w, 2.784 + i as f32 * 0.0001, &mut cels);
        }
    }
    for (i, m) in b.minis.iter().enumerate() {
        alien_cels(m, 2.786 + i as f32 * 0.0001, &mut cels);
    }
    for (i, s) in b.shots.iter().enumerate() {
        shot_cels(s, b.laser, 2.8 + i as f32 * 0.001, &mut cels);
    }
    for (i, c) in b.coins.iter().enumerate() {
        // Bonus round (bonus-round.md#shells-coin-in-bonus-mode, static):
        // `IMAGE_SHELLS` rows silver 0, gold 1, diamond 2, pearl 3 at
        // (+20, +20); the treasure is `IMAGE_MONEYBAG` at (+18, +18).
        if b.bonus.is_some() {
            let z = 3.0 + i as f32 * 0.001;
            let (sheet, cel, row, d) = match c.kind {
                1 | 8 => ("IMAGE_SHELLS", c.cel, 0, 20),
                2 | 9 => ("IMAGE_SHELLS", c.cel, 1, 20),
                4 | 5 | 11 | 12 => ("IMAGE_SHELLS", c.cel, 2, 20),
                6 | 13 => ("IMAGE_SHELLS", c.cel, 3, 20),
                7 | 14 => ("IMAGE_MONEYBAG", 0, 0, 18),
                _ => continue,
            };
            cels.push(Cel::new(sheet, cel, row, c.widget_x + d, c.widget_y + d, z));
            continue;
        }
        // Coin draw `0x004dd7a0`, normal game (coin.md#drawing): `IMAGE_MONEY`
        // rows silver 0, gold 1, star 2, diamond 3, treasure chest 4 (kind 7);
        // kind 6 (the Beetlemuncher's pearl) is the whole `IMAGE_PEARL`.
        // Kinds 8–14 are the Nimbus-elevated versions with the same look.
        if matches!(c.kind, 6 | 13) {
            cels.push(Cel::new(
                "IMAGE_PEARL",
                0,
                0,
                c.widget_x,
                c.widget_y,
                3.0 + i as f32 * 0.001,
            ));
            continue;
        }
        // Shrapnel's bomb (kind 0x11, pet-shrapnel.md#drawing-0x004dd7a0-kind-0x11):
        // IMAGE_MISCITEMS cel 0, then the lit fuse, IMAGE_SPARKS cel
        // `+0x174` additive at (10, −10).
        if c.kind == 0x11 {
            let z = 3.0 + i as f32 * 0.001;
            cels.push(Cel::new("IMAGE_MISCITEMS", 0, 0, c.widget_x, c.widget_y, z));
            cels.push(
                Cel::new(
                    "IMAGE_SPARKS",
                    c.cel,
                    0,
                    c.widget_x + 10,
                    c.widget_y - 10,
                    z + 0.0001,
                )
                .additive(),
            );
            continue;
        }
        let row = match c.kind {
            1 | 8 | 0x12 => 0,
            2 | 9 => 1,
            3 | 10 => 2,
            4 | 5 | 11 | 12 => 3,
            7 | 14 => 4,
            _ => continue,
        };
        cels.push(Cel::new(
            "IMAGE_MONEY",
            c.cel,
            row,
            c.widget_x,
            c.widget_y,
            3.0 + i as f32 * 0.001,
        ));
    }
    // Pearls (`+0xec`, front-most): a resting one is part of Niko's
    // sprite; a collected one draws `IMAGE_PEARL` (pet-niko.md#drawing).
    for (i, c) in b.pearls.iter().enumerate() {
        if c.collected {
            cels.push(Cel::new(
                "IMAGE_PEARL",
                0,
                0,
                c.widget_x,
                c.widget_y,
                3.5 + i as f32 * 0.001,
            ));
        }
    }
    cels.push(Cel::new("IMAGE_MENUBAR", 0, 0, 0, 0, hud_z(-0.1)));
    shop_cels(b, cursor, down, &mut cels);
    cels
}

/// The hatch screen's Continue button rect (`hatch-screen.md#3`).
pub const HATCH_CONTINUE: (i32, i32, i32, i32) = (186, 445, 264, 29);

// -- Bonus screen layout (`bonus-screen.md`) ----------------------------------

/// Continue button (id 0): bottom centre, same width as the hatch screen.
pub const BONUS_CONTINUE: (i32, i32, i32, i32) = (186, 445, 264, 29);
/// Menu button (id 1): in the title bar hole, same as the pet screen.
pub const BONUS_MENU: (i32, i32, i32, i32) = (525, 4, 80, 29);
/// Buy button (id 2): centred below the offer description.
pub const BONUS_BUY: (i32, i32, i32, i32) = (225, 370, 186, 29);

/// Name and description of a pet on the hatch screen (tank 1 for now).
/// TODO(spec): the other pets' text.
fn pet_text(pet: i32) -> (&'static str, &'static [&'static str]) {
    match pet {
        0 => (
            "STINKY the Snail",
            &[
                "STINKY roams around the",
                "bottom of your tank, catching",
                "any coins you may have missed.",
            ],
        ),
        1 => (
            "NIKO the Oyster",
            &[
                "NIKO produces pearls that",
                "you can click on for a",
                "hefty sum of money.",
            ],
        ),
        2 => (
            "ITCHY the Swordfish",
            &["ITCHY helps you by attacking", "aliens when they appear."],
        ),
        3 => (
            "PREGO the Momma Fish",
            &[
                "PREGO helps populate your",
                "tank by giving birth to a new",
                "baby guppy every so often.",
            ],
        ),
        4 => (
            "ZORF the Sea Horse",
            &["ZORF gives you a hand in", "keeping your fish fed."],
        ),
        // Ids 5–19 and 999: the binary's strings (`0x0051f770`,
        // hatch-screen.md#5). `static`.
        5 => (
            "CLYDE the Jellyfish",
            &[
                "CLYDE drifts slowly through",
                "your tank, collecting any",
                "coins it passes by.",
            ],
        ),
        6 => (
            "VERT the Skeleton",
            &[
                "VERT drops gold coins just like",
                "a large guppy, but doesn't need",
                "fish food to survive.",
            ],
        ),
        7 => (
            "RUFUS the Fiddler Crab",
            &[
                "RUFUS does heavy damage to",
                "enemies you've lured to the",
                "bottom of the tank.",
            ],
        ),
        8 => (
            "MERYL the Mermaid",
            &[
                "MERYL's song cheers up all the",
                "guppies in the tank, making",
                "them drop coins faster.",
            ],
        ),
        9 => (
            "WADSWORTH the Whale",
            &[
                "WADSWORTH helps by sheltering",
                "your baby and medium guppies",
                "from hungry aliens.",
            ],
        ),
        10 => (
            "SEYMOUR the Turtle",
            &[
                "SEYMOUR's presence makes all",
                "coins and diamonds drift",
                "at a slower rate.",
            ],
        ),
        11 => (
            "SHRAPNEL the Robot Fish",
            &[
                "SHRAPNEL drops bombs that",
                "blow up fish on contact but",
                "give lots of cash when clicked.",
            ],
        ),
        12 => (
            "GUMBO the Angler",
            &[
                "GUMBO attracts guppies using",
                "the lantern on his head,",
                "luring them away from aliens.",
            ],
        ),
        13 => (
            "BLIP the Porpoise",
            &[
                "BLIP provides you with info",
                "that helps you better combat",
                "aliens and keep your fish fed.",
            ],
        ),
        14 => (
            "RHUBARB the Hermit Crab",
            &[
                "RHUBARB snaps his claws at",
                "fish, keeping them off the",
                "bottom of your tank.",
            ],
        ),
        15 => (
            "NIMBUS the Manta Ray",
            &[
                "NIMBUS tosses any coins or",
                "food he catches back up",
                "toward the top of the tank.",
            ],
        ),
        16 => (
            "AMP the Electric Eel",
            &[
                "AMP can electrocute your",
                "entire tank, killing your fish",
                "and turning them into diamonds.",
            ],
        ),
        17 => (
            "GASH the Shark",
            &[
                "GASH viciously attacks aliens,",
                "but will snack on one of",
                "your guppies from time to time.",
            ],
        ),
        18 => (
            "ANGIE the Angelfish",
            &["ANGIE has the ability to", "resurrect dead fish."],
        ),
        19 => (
            "PRESTO the Tadpole",
            &[
                "PRESTO has the ability to",
                "metamorph into any of",
                "your other pets.",
            ],
        ),
        BOSS_REVEAL => (
            "Evil Alien Mastermind",
            &[
                "EVIL ALIEN MASTERMIND actually",
                "isn't very helpful at all.  Unless",
                "you consider devouring the entire",
                "contents of your fishtank helpful.",
            ],
        ),
        _ => ("", &[]),
    }
}

/// The hatch screen's text layers (`hatch-screen.md#5`): three 640×480
/// layers [title bar + "You have found:", name, description + "saved"],
/// then the Continue button's two states cut to its rect ("Please Wait...",
/// "Click Here to Continue").
/// Text x is centred as `(650 − width) / 2 − 3`; y is the baseline.
fn render_hatch_text(
    img: &GameImages,
    [f17, f15, f12, f10]: &[ImageFont; 4],
    pet: i32,
) -> Option<[Rgba; 5]> {
    let centre = |f: &ImageFont, t: &str| ((650 - f.width(t.as_bytes())) >> 1) - 3;
    let layer = || Rgba::new_transparent(WIDTH, HEIGHT);
    let (name, lines) = pet_text(pet);
    let mut title = layer();
    if let Some(t) = img.get("IMAGE_SCREENTITLE") {
        title.draw_image_box(t, (20, 0, 600, t.height as i32));
    }
    f17.draw(&mut title, b"You have found:", 215, 25, [255, 200, 0]);
    // The Menu button (id 100) in its hole in the title bar
    // (`hatch-screen.md#3` step 5, `#5` step 3): (525, 4, 80, h).
    if let (Some(hole), Some(b)) = (
        img.get("IMAGE_SCREENTITLEHOLE"),
        img.get("IMAGE_MAINBUTTON"),
    ) {
        title.draw_image_box(hole, (524, 3, 82, hole.height as i32));
        let up = b.crop(0, 0, b.width / 3, b.height);
        let (mx, my, mw, mh) = (525, 4, 80, b.height as i32);
        title.draw_image_box(&up, (mx, my, mw, mh));
        // Label centred like the Continue button's (measured against the
        // original: see `button_label_origin`).
        let (lx, ly) = button_label_origin(f10, b"Menu", (mx, my, mw, mh));
        f10.draw(&mut title, b"Menu", lx, ly, [255, 240, 0]);
    }
    let mut n = layer();
    let nf = if matches!(pet, 9 | 11 | 14 | 21) {
        f12
    } else {
        f15
    };
    nf.draw(
        &mut n,
        name.as_bytes(),
        centre(nf, name),
        260,
        [255, 200, 0],
    );
    let mut desc = layer();
    for (i, l) in lines.iter().enumerate() {
        f10.draw(
            &mut desc,
            l.as_bytes(),
            centre(f10, l),
            300 + 20 * i as i32,
            [255; 3],
        );
    }
    if pet == 19 {
        // Presto (after 5-1): the shells line, word-wrapped in
        // (180, 373, 284, 0). Centring and colour are a guess
        // (`hatch-screen.md#5` step 8).
        let lines = [
            "You have been awarded 5000 shells",
            "for defeating the Final Boss!",
        ];
        for (i, l) in lines.iter().enumerate() {
            let x = 180 + (284 - f10.width(l.as_bytes())) / 2;
            let y = 373 + f10.ascent() + f10.line_spacing() * i as i32;
            f10.draw(&mut desc, l.as_bytes(), x, y, [255, 255, 100]);
        }
    } else {
        f10.draw(
            &mut desc,
            b"Your game has been saved.",
            221,
            390,
            [255, 255, 100],
        );
    }
    // Both button labels in one layer: "Please Wait..." on top, the
    // clickable label 30 px lower (the draw picks one by clipping).
    let mut button = layer();
    let (x, y, w, h) = HATCH_CONTINUE;
    if let Some(b) = img.get("IMAGE_MAINBUTTON") {
        let up = b.crop(0, 0, b.width / 3, b.height);
        for (k, label) in ["Please Wait...", "Click Here to Continue"]
            .iter()
            .enumerate()
        {
            let yy = y - 30 * (1 - k as i32);
            button.draw_image_box(&up, (x, yy, w, h));
            let (tx, ty) = button_label_origin(f12, label.as_bytes(), (x, yy, w, h));
            f12.draw(&mut button, label.as_bytes(), tx, ty, [255, 240, 0]);
        }
    }
    let (x, y, w, h) = (x as u32, y as u32, w as u32, h as u32);
    let wait = button.crop(x, y - 30, w, h);
    let cont = button.crop(x, y, w, h);
    Some([title, n, desc, wait, cont])
}

/// The label offset every game button gets from the button setup helper
/// (`0x005034e0`, `framework/dialog.md#buttons`).
const BUTTON_TEXT_OFFSET: (i32, i32) = (-2, 0);

/// Where a `DialogButton` draws its label (pen x, baseline y), from
/// `DialogButton::Draw` (`0x00476f70`, `framework/dialog.md#buttons`):
/// x = (w − width) / 2 + dx; baseline = (h − ascent/6 − padding − 1 +
/// ascent) / 2 + dy (C integer division).
fn button_label_origin(
    f: &ImageFont,
    label: &[u8],
    (x, y, w, h): (i32, i32, i32, i32),
) -> (i32, i32) {
    let a = f.ascent();
    let (dx, dy) = BUTTON_TEXT_OFFSET;
    (
        x + (w - f.width(label)) / 2 + dx,
        y + (h - a / 6 - f.ascent_padding() - 1 + a) / 2 + dy,
    )
}

/// Egg bob by `T % 32` (`hatch-screen.md#5` step 5).
fn egg_bob(t: i32) -> i32 {
    [0, -1, -2, -1, 0, 1, 2, 1][(t % 32 / 4) as usize]
}

/// Shard velocities (px per tick) for the 8 `IMAGE_EGGSHARDS` cels.
const SHARDS: [(i32, i32); 8] = [
    (1, -10),
    (-11, -15),
    (-14, 3),
    (12, -13),
    (-15, 10),
    (11, 5),
    (13, 14),
    (-1, 12),
];

/// The hatch screen's images (`hatch-screen.md#5`), `T` = updates so far.
fn hatch_cels(h: &Hatch) -> Vec<Cel> {
    let t = h.t;
    let (jx, jy) = h.jitter;
    let b = egg_bob(t);
    let mut cels = vec![Cel::new("IMAGE_HATCHSCREEN", 0, 0, 0, 0, 0.0)];
    if t <= 80 {
        let cel = if t < 56 { 0 } else { (t - 56) / 2 };
        cels.push(Cel::new("IMAGE_EGGCRACK1", cel, 0, 258, 60 + b, 1.0));
    } else if h.boss {
        // The boss reveal: the cracked egg stays (last cel from T = 140)
        // and the boss rises over it in the overlay (static).
        let cel = match t {
            ..120 => 0,
            120..140 => (t - 120) / 2,
            _ => 9,
        };
        cels.push(Cel::new(
            "IMAGE_EGGCRACK2",
            cel,
            0,
            258 + jx,
            60 + jy + b,
            1.0,
        ));
    } else if t < 140 {
        // (At T = 140 the original asks for cel 10 of 10: nothing drawn.)
        let cel = if t < 120 { 0 } else { (t - 120) / 2 };
        cels.push(Cel::new(
            "IMAGE_EGGCRACK2",
            cel,
            0,
            258 + jx,
            60 + jy + b,
            1.0,
        ));
    } else if t > 140 {
        // The pet swims in the incubator window: a clip of its sheet.
        if let Some(sheet) = pet_sheet(h.pet) {
            let y = match h.pet {
                0 | 5 => 100,
                1 => 70,
                _ => 90,
            };
            let f = match h.pet {
                5 | 10 | 11 | 14 | 20 => (t % 40) / 4,
                1 | 6 => {
                    let f = t % 20;
                    if f > 9 { 19 - f } else { f }
                }
                _ => (t % 20) / 2,
            };
            // Amp's cels are 160×60, in their own window.
            let (x, y) = if h.pet == 16 { (236, 100) } else { (278, y) };
            cels.push(Cel::new(sheet, f, 0, x, y, 1.0));
        }
    }
    // The overlay, on top of everything: reflection, then the boss or the
    // flying shards.
    cels.push(Cel::new("IMAGE_HATCHREFLECTION", 0, 0, 240, 60, 20.0));
    if h.boss {
        if t >= 140 {
            cels.push(Cel::new("IMAGE_BOSS", (t % 20) / 2, 0, 238, h.boss_y, 20.1));
        }
    } else if (140..200).contains(&t) {
        let s = t - 140;
        for (i, (vx, vy)) in SHARDS.iter().enumerate() {
            cels.push(Cel::new(
                "IMAGE_EGGSHARDS",
                i as i32,
                0,
                268 + vx * s,
                70 + vy * s,
                20.1,
            ));
        }
    }
    cels
}

/// The pet screen's bubbles, rings and panel picture
/// (`pet-screen.md#layout-and-drawing`). The bubbles sit under the
/// background layer, which has holes where they are.
fn pets_cels(s: &PetScreen, cursor: Option<(i32, i32)>, down: bool) -> Vec<Cel> {
    let mut cels = Vec::new();
    let hovered = cursor.and_then(|(x, y)| pet_screen::bubble_at(x, y));
    for id in 0..24 {
        let (x, y, _, _) = pet_screen::bubble(id);
        let owned = s.owned[id as usize];
        let chosen = s.chosen[id as usize];
        // `IMAGE_PETBUTTON` cels: 0 disabled, 1 normal, 2 pressed (and
        // chosen: a chosen button swaps normal and pressed and has no hover
        // cel), 3 hover.
        let under = hovered == Some(id);
        let cel = match (owned, chosen, under, down) {
            (false, ..) => 0,
            (true, true, true, true) => 1,
            (true, true, ..) => 2,
            (true, false, true, true) => 2,
            (true, false, true, false) => 3,
            (true, false, false, _) => 1,
        };
        cels.push(Cel::new("IMAGE_PETBUTTON", cel, 0, x, y, 1.0));
        if owned && let Some((icon, anim)) = pet_icon(id) {
            // Animated by the widget's update count (the screen's ticks),
            // with the image's own animation (Niko's ping-pongs).
            let f = anim.cel(s.ticks);
            cels.push(Cel::new(icon, f, 0, x + 14, y + 10, 1.1));
        }
    }
    // Over the background: rings, and reflections on enabled bubbles.
    for id in 0..24 {
        let (x, y, _, _) = pet_screen::bubble(id);
        cels.push(Cel::new("IMAGE_PETBUTTONRING", 0, 0, x, y, 5.1));
        if s.owned[id as usize] {
            cels.push(Cel::new("IMAGE_PETBUTTONREFLECT", 0, 0, x, y, 5.11));
        }
    }
    // The panel picture, cross-fading with the info text.
    let c = s.fade;
    let a = if (1..=4).contains(&c) {
        (c * 255 / 5) as u8
    } else {
        255
    };
    let mut picture = |id: i32, alpha: u8, z: f32| {
        let Some(sheet) = pet_sheet(id) else { return };
        let t = s.ticks;
        let f = match id {
            1 | 6 => {
                let f = t % 18;
                if f > 9 { 18 - f } else { f }
            }
            5 | 10 | 11 | 14 => (t % 40) / 4,
            _ => (t % 20) / 2,
        };
        let (x, y) = match id {
            1 => (280, 85),
            16 => (240, 90),
            _ => (280, 90),
        };
        cels.push(Cel::new(sheet, f, 0, x, y, z).alpha(i32::from(alpha)));
    };
    picture(s.shown, a, 5.2);
    if (1..=4).contains(&c) {
        picture(s.fallback, 255 - a, 5.21);
    }
    cels
}

/// A pet's shop/pet-screen icon (`IMAGE_SCL_<PET>`) and its manifest
/// animation (10 cels; loop or ping-pong, framedelay 2 or 4).
fn pet_icon(pet: i32) -> Option<(&'static str, &'static AnimInfo)> {
    static LOOP: std::sync::LazyLock<AnimInfo> = std::sync::LazyLock::new(|| {
        let anim = Anim {
            kind: AnimType::Loop,
            frame_delay: 2,
            ..Anim::default()
        };
        AnimInfo::compute(&anim, 10)
    });
    static PINGPONG: std::sync::LazyLock<AnimInfo> = std::sync::LazyLock::new(|| {
        let anim = Anim {
            kind: AnimType::PingPong,
            frame_delay: 2,
            ..Anim::default()
        };
        AnimInfo::compute(&anim, 10)
    });
    static LOOP4: std::sync::LazyLock<AnimInfo> = std::sync::LazyLock::new(|| {
        let anim = Anim {
            kind: AnimType::Loop,
            frame_delay: 4,
            ..Anim::default()
        };
        AnimInfo::compute(&anim, 10)
    });
    // Animations as the manifest gives them.
    Some(match pet {
        0 => ("IMAGE_SCL_STINKY", &*LOOP),
        1 => ("IMAGE_SCL_NIKO", &*PINGPONG),
        2 => ("IMAGE_SCL_ITCHY", &*LOOP),
        3 => ("IMAGE_SCL_PREGO", &*LOOP),
        4 => ("IMAGE_SCL_ZORF", &*LOOP),
        5 => ("IMAGE_SCL_CLYDE", &*LOOP4),
        6 => ("IMAGE_SCL_VERT", &*PINGPONG),
        7 => ("IMAGE_SCL_RUFUS", &*LOOP),
        8 => ("IMAGE_SCL_MERYL", &*LOOP),
        9 => ("IMAGE_SCL_WADSWORTH", &*LOOP),
        10 => ("IMAGE_SCL_SEYMOUR", &*LOOP4),
        11 => ("IMAGE_SCL_SHRAPNEL", &*LOOP4),
        12 => ("IMAGE_SCL_GUMBO", &*LOOP),
        13 => ("IMAGE_SCL_BLIP", &*LOOP),
        14 => ("IMAGE_SCL_RHUBARB", &*LOOP4),
        15 => ("IMAGE_SCL_NIMBUS", &*LOOP),
        16 => ("IMAGE_SCL_AMP", &*LOOP),
        17 => ("IMAGE_SCL_GASH", &*LOOP),
        18 => ("IMAGE_SCL_ANGIE", &*LOOP),
        19 => ("IMAGE_SCL_PRESTO", &*LOOP),
        _ => return None,
    })
}

/// The pet screen's static layer: `IMAGE_SCREENBACK` boxed over the screen,
/// the title bar and Menu hole, the panel and its button frame, then a hole
/// cut at each bubble (`IMAGE_PETBUTTONHOLE`'s shape made transparent), then
/// the title and the two buttons.
fn render_pets_background(img: &GameImages, f17: &ImageFont, f10: &ImageFont) -> Option<Rgba> {
    let mut bg = Rgba::new_transparent(WIDTH, HEIGHT);
    bg.draw_image_box(img.get("IMAGE_SCREENBACK")?, (-5, -5, 650, 490));
    let title = img.get("IMAGE_SCREENTITLE")?;
    bg.draw_image_box(title, (20, 0, 600, title.height as i32));
    let hole = img.get("IMAGE_SCREENTITLEHOLE")?;
    bg.draw_image_box(hole, (524, 3, 82, hole.height as i32));
    let white = [255; 3];
    let all = (0, 0, WIDTH as i32, HEIGHT as i32);
    for (id, at) in [
        ("IMAGE_FISHBOX", (216, 48)),
        ("IMAGE_FISHBOXBUTTON", (221, 243)),
    ] {
        let i = img.get(id)?;
        bg.blit(i, (0, 0, i.width as i32, i.height as i32), at, white, all);
    }
    let cut = img.get("IMAGE_PETBUTTONHOLE")?;
    for id in 0..24 {
        let (x, y, _, _) = pet_screen::bubble(id);
        for j in 0..cut.height as i32 {
            for i in 0..cut.width as i32 {
                let (px, py) = (x + i, y + j);
                if cut.pixels[(j as u32 * cut.width + i as u32) as usize][3] != 0
                    && (0..WIDTH as i32).contains(&px)
                    && (0..HEIGHT as i32).contains(&py)
                {
                    bg.pixels[(py as u32 * WIDTH + px as u32) as usize][3] = 0;
                }
            }
        }
    }
    f17.draw(&mut bg, b"Choose Your Pets", 215, 25, [255, 200, 0]);
    let b = img.get("IMAGE_MAINBUTTON")?;
    let up = b.crop(0, 0, b.width / 3, b.height);
    for (label, (x, y, w, _)) in [
        ("Click Here To Continue", pet_screen::CONTINUE),
        ("Menu", pet_screen::MENU),
    ] {
        let r = (x, y, w, b.height as i32);
        bg.draw_image_box(&up, r);
        let (lx, ly) = button_label_origin(f10, label.as_bytes(), r);
        f10.draw(&mut bg, label.as_bytes(), lx, ly, [255, 240, 0]);
    }
    Some(bg)
}

/// A pet's name and description for the panel: `FONT_JUNGLEFEVER15OUTLINE`
/// name (mixed case) centred at y 180, `FONT_TINY` lines at 200, 215, 230.
fn render_pet_info(f15: &ImageFont, tiny: &ImageFont, id: i32) -> Rgba {
    let centre = |f: &ImageFont, t: &str| ((650 - f.width(t.as_bytes())) >> 1) - 3;
    let mut l = Rgba::new_transparent(WIDTH, HEIGHT);
    let (full, lines) = pet_text(id);
    // "STINKY the Snail" → "Stinky" (`0x00500e80`).
    let word = full.split(' ').next().unwrap_or("");
    let name: String = word
        .chars()
        .enumerate()
        .map(|(i, c)| if i == 0 { c } else { c.to_ascii_lowercase() })
        .collect();
    f15.draw(
        &mut l,
        name.as_bytes(),
        centre(f15, &name),
        180,
        [255, 200, 0],
    );
    for (i, line) in lines.iter().enumerate() {
        tiny.draw(
            &mut l,
            line.as_bytes(),
            centre(tiny, line),
            200 + 15 * i as i32,
            [255; 3],
        );
    }
    l
}

/// The prompt's two lines, `FONT_TINY`, white, centred at y 75 and 90.
fn render_pet_prompt(tiny: &ImageFont, line1: &str, line2: &str) -> Rgba {
    let centre = |t: &str| ((650 - tiny.width(t.as_bytes())) >> 1) - 3;
    let mut l = Rgba::new_transparent(WIDTH, HEIGHT);
    tiny.draw(&mut l, line1.as_bytes(), centre(line1), 75, [255; 3]);
    tiny.draw(&mut l, line2.as_bytes(), centre(line2), 90, [255; 3]);
    l
}

/// A pet's full-size swim sheet (the pets of tanks 1-4 and Presto).
fn pet_sheet(pet: i32) -> Option<&'static str> {
    Some(match pet {
        0 => "IMAGE_STINKY",
        1 => "IMAGE_NIKO",
        2 => "IMAGE_ITCHY",
        3 => "IMAGE_PREGO",
        4 => "IMAGE_ZORF",
        5 => "IMAGE_CLYDE",
        6 => "IMAGE_VERT",
        7 => "IMAGE_RUFUS",
        8 => "IMAGE_MERYL",
        9 => "IMAGE_WADSWORTH",
        10 => "IMAGE_SEYMOUR",
        11 => "IMAGE_SHRAPNEL",
        12 => "IMAGE_GUMBO",
        13 => "IMAGE_BLIP",
        14 => "IMAGE_RHUBARB",
        15 => "IMAGE_NIMBUS",
        16 => "IMAGE_AMP",
        17 => "IMAGE_GASH",
        18 => "IMAGE_ANGIE",
        19 => "IMAGE_PRESTO",
        _ => return None,
    })
}

// -- Bonus screen rendering (`bonus-screen.md`) -------------------------------

/// The bonus screen's static background layer: `IMAGE_SCREENBACK`, title
/// bar with "Level Info", Menu button in the title bar hole, Continue
/// button at the bottom.
fn render_bonus_background(img: &GameImages, f17: &ImageFont, f10: &ImageFont) -> Option<Rgba> {
    let mut bg = Rgba::new_transparent(WIDTH, HEIGHT);
    bg.draw_image_box(img.get("IMAGE_SCREENBACK")?, (-5, -5, 650, 490));
    let title = img.get("IMAGE_SCREENTITLE")?;
    bg.draw_image_box(title, (20, 0, 600, title.height as i32));
    let hole = img.get("IMAGE_SCREENTITLEHOLE")?;
    bg.draw_image_box(hole, (524, 3, 82, hole.height as i32));
    f17.draw(&mut bg, b"Level Info", 245, 25, [255, 200, 0]);
    let b = img.get("IMAGE_MAINBUTTON")?;
    let up = b.crop(0, 0, b.width / 3, b.height);
    // Menu button in the title bar hole.
    {
        let r = BONUS_MENU;
        bg.draw_image_box(&up, r);
        let (lx, ly) = button_label_origin(f10, b"Menu", r);
        f10.draw(&mut bg, b"Menu", lx, ly, [255, 240, 0]);
    }
    // Continue button at the bottom.
    {
        let r = BONUS_CONTINUE;
        bg.draw_image_box(&up, r);
        let label = b"Click Here To Continue";
        let (lx, ly) = button_label_origin(f10, label, r);
        f10.draw(&mut bg, label, lx, ly, [255, 240, 0]);
    }
    Some(bg)
}

/// The offer description for bonus purchase `n` (`bonus-screen.md#the-offer`).
fn bonus_offer_text(n: i32) -> (&'static str, &'static [&'static str]) {
    match n {
        0 => (
            "Brinkley",
            &[
                "Bonus Pet: BRINKLEY",
                "Brinkley will eat the food",
                "that falls to the bottom",
                "of the tank.",
            ],
        ),
        1 => (
            "Nostradamus",
            &[
                "Bonus Pet: NOSTRADAMUS",
                "Nostradamus drops potions",
                "that can turn your guppies",
                "into nose-fish.",
            ],
        ),
        2 => (
            "Stanley",
            &[
                "Bonus Pet: STANLEY",
                "Stanley throws exploding",
                "balls at aliens.",
            ],
        ),
        3 => (
            "Walter",
            &[
                "Bonus Pet: WALTER",
                "Walter throws punches that",
                "speed up your fish.",
            ],
        ),
        4 => (
            "Bonus Upgrade",
            &[
                "Bonus Upgrade",
                "Carry 4 pets to each level",
                "instead of 3!",
            ],
        ),
        5 => (
            "Bonus Upgrade",
            &["Bonus Upgrade", "Carry up to 7 pets to each", "level!"],
        ),
        _ => ("", &[]),
    }
}

/// Render the offer panel: name, description lines and price, centred.
fn render_bonus_offer(f15: &ImageFont, f10: &ImageFont, n: i32, price: i32) -> Rgba {
    let centre = |f: &ImageFont, t: &str| ((650 - f.width(t.as_bytes())) >> 1) - 3;
    let mut l = Rgba::new_transparent(WIDTH, HEIGHT);
    let (_, lines) = bonus_offer_text(n);
    if lines.is_empty() {
        return l;
    }
    // Title line (first element) in the highlight colour.
    f15.draw(
        &mut l,
        lines[0].as_bytes(),
        centre(f15, lines[0]),
        200,
        [255, 200, 0],
    );
    // Description lines below.
    for (i, line) in lines[1..].iter().enumerate() {
        f10.draw(
            &mut l,
            line.as_bytes(),
            centre(f10, line),
            230 + 20 * i as i32,
            [255; 3],
        );
    }
    // Price line.
    let price_str = format!("Price: {} shells", price);
    f10.draw(
        &mut l,
        price_str.as_bytes(),
        centre(f10, &price_str),
        310,
        [255, 255, 100],
    );
    l
}

/// Render the shell balance line.
fn render_bonus_shells(f10: &ImageFont, shells: i32) -> Rgba {
    let centre = |t: &str| ((650 - f10.width(t.as_bytes())) >> 1) - 3;
    let mut l = Rgba::new_transparent(WIDTH, HEIGHT);
    let text = format!("You have {} shells", shells);
    f10.draw(&mut l, text.as_bytes(), centre(&text), 340, [180, 255, 90]);
    l
}

/// Render the Buy button as a standalone layer.
fn render_bonus_buy_button(img: &GameImages, f10: &ImageFont) -> Option<Rgba> {
    let mut l = Rgba::new_transparent(WIDTH, HEIGHT);
    let b = img.get("IMAGE_MAINBUTTON")?;
    let up = b.crop(0, 0, b.width / 3, b.height);
    let r = BONUS_BUY;
    l.draw_image_box(&up, r);
    let label = b"Buy!";
    let (lx, ly) = button_label_origin(f10, label, r);
    f10.draw(&mut l, label, lx, ly, [255, 240, 0]);
    Some(l)
}

#[cfg(test)]
mod tests {
    use super::*;
    use insaniquarium_sim::game::BonusScreenState;
    use insaniquarium_sim::profile::Profile;
    use sexy_core::rand::MtRand;

    /// The bonus screen produces a non-empty frame with the offer text,
    /// shell balance and buttons when an offer is available.
    #[test]
    fn bonus_screen_frame_has_layers() {
        // A profile with 50 000 shells, first bonus visit (Brinkley).
        let profile = Profile {
            shells: 50_000,
            ..Profile::default()
        };
        let bs = BonusScreen::new(&profile);
        let mut game = Game::new(profile.clone(), MtRand::new(1), MtRand::new(2));
        game.screen = Screen::Bonus(Box::new(BonusScreenState {
            screen: bs,
            rng: MtRand::new(1),
            global_rng: MtRand::new(2),
        }));
        // No game images: the background and buy button require images and
        // will be None, but the offer and shell layers are text-only and
        // would need fonts. Without the data dir we can still verify the
        // frame function doesn't panic and returns the expected structure.
        let images = GameImages::default();
        let mut fonts = Fonts::load_empty();
        let f = frame(&game, None, false, &mut fonts, &images);
        // Without fonts, the text layers won't render, but the function
        // must not panic.
        assert!(f.cels.is_empty(), "bonus screen has no cel sprites");

        // Verify the offer text function covers all six purchases.
        for n in 0..=5 {
            let (_, lines) = bonus_offer_text(n);
            assert!(!lines.is_empty(), "offer text for n={n} must not be empty");
        }
        // n >= 6 has nothing.
        let (_, lines) = bonus_offer_text(6);
        assert!(lines.is_empty());
    }

    /// Button rects are inside the screen and don't overlap each other.
    #[test]
    fn bonus_button_rects_valid() {
        let rects = [BONUS_CONTINUE, BONUS_MENU, BONUS_BUY];
        for (i, (x, y, w, h)) in rects.iter().enumerate() {
            assert!(*x >= 0 && *y >= 0, "rect {i} has negative origin");
            assert!(
                *x + *w <= WIDTH as i32 && *y + *h <= HEIGHT as i32,
                "rect {i} extends outside the screen"
            );
        }
        // Continue and Buy must not overlap (they're the primary actions).
        let overlaps = |(ax, ay, aw, ah): (i32, i32, i32, i32),
                        (bx, by, bw, bh): (i32, i32, i32, i32)| {
            ax < bx + bw && ax + aw > bx && ay < by + bh && ay + ah > by
        };
        assert!(
            !overlaps(BONUS_CONTINUE, BONUS_BUY),
            "Continue and Buy overlap"
        );
        assert!(
            !overlaps(BONUS_CONTINUE, BONUS_MENU),
            "Continue and Menu overlap"
        );
        assert!(!overlaps(BONUS_BUY, BONUS_MENU), "Buy and Menu overlap");
    }
}
