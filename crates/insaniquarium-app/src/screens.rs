//! The title, Instructions/Help, story and ending screens, drawn from the
//! sim's screen state. Specs: `docs/re/screens/title-screen.md`,
//! `docs/re/screens/help-screen.md`, `docs/re/screens/story-screens.md`.
//!
//! Text the original draws (help pages, story bodies, the ending and
//! credits) is game content, so it is read at runtime from the user's own
//! `Insaniquarium.exe` ([`ExeText`]). Without a matching exe the pages show
//! short descriptions in our own words. Layout marked `guess` in the specs
//! (Help pages 2–8, the ending's scroll) is our own.

use std::collections::HashMap;
use std::sync::Arc;

use insaniquarium_sim::game::{Game, HelpInput, Screen, StoryInput};
use insaniquarium_sim::profile::Profile;
use insaniquarium_sim::screens::{
    BAR_WIDTH, CROSSFADE, HelpScreen, InterludeScreen, STINKY_HIDE_X, StoryScreen, TitleScreen,
};
use sexy_core::data_dir::DataDir;
use sexy_core::image::Rgba;

use crate::assets::GameImages;
use crate::menus::{Btn, Rect};
use crate::scene::{Cel, Frame, HEIGHT, Sheets, Text, WIDTH};
use crate::text::ImageFont;

/// `IMAGE_MAINBUTTON`'s height.
const BTN_H: i32 = 29;
/// The play link: the bar (`title-screen.md#draw`).
pub const TITLE_PLAY: Rect = (180, 415, BAR_WIDTH, 31);
const BUTTON_LABEL: [u8; 3] = [255, 240, 0];

/// Strings read from the user's game binary by virtual address.
pub struct ExeText {
    bytes: Vec<u8>,
    /// (va, size, file offset) per section.
    sections: Vec<(u32, u32, usize)>,
}

impl ExeText {
    /// The exe in the install. The shipped exe wraps the game in the DRM
    /// loader: the game's own PE follows the `!popcapdrmprotect!` marker.
    /// Only the reference build is used (its "Insaniquarium Help" string is
    /// where `help-screen.md` says).
    pub fn load(data: &DataDir) -> Option<Self> {
        ["Insaniquarium.exe", "InsaniquariumDeluxe.exe"]
            .iter()
            .filter_map(|n| std::fs::read(data.find(n)?).ok())
            .filter_map(Self::parse)
            .find(|t| t.cstr(0x5a4700).as_deref() == Some("Insaniquarium Help"))
    }

    fn parse(bytes: Vec<u8>) -> Option<Self> {
        let find = |pat: &[u8], from: usize| {
            bytes
                .get(from..)?
                .windows(pat.len())
                .position(|w| w == pat)
                .map(|p| p + from)
        };
        let start = find(b"!popcapdrmprotect!", 0)
            .and_then(|m| find(b"MZ", m))
            .unwrap_or(0);
        let u16_at = |o: usize| Some(u16::from_le_bytes(bytes.get(o..o + 2)?.try_into().ok()?));
        let u32_at = |o: usize| Some(u32::from_le_bytes(bytes.get(o..o + 4)?.try_into().ok()?));
        let pe = start + u32_at(start + 0x3c)? as usize;
        let count = u16_at(pe + 6)? as usize;
        let opt = u16_at(pe + 20)? as usize;
        let base = u32_at(pe + 24 + 28)?;
        let mut sections = Vec::new();
        for i in 0..count {
            let s = pe + 24 + opt + 40 * i;
            let (vsize, va, raw) = (u32_at(s + 8)?, u32_at(s + 12)?, u32_at(s + 20)?);
            sections.push((base + va, vsize, start + raw as usize));
        }
        Some(ExeText { bytes, sections })
    }

    /// The NUL-terminated string at `va` (Latin-1).
    pub fn cstr(&self, va: u32) -> Option<String> {
        let &(a, _, raw) = self
            .sections
            .iter()
            .find(|&&(a, size, _)| (a..a + size).contains(&va))?;
        let from = raw + (va - a) as usize;
        let tail = self.bytes.get(from..)?;
        let end = tail.iter().position(|&b| b == 0)?;
        Some(tail[..end].iter().map(|&b| b as char).collect())
    }

    /// The `i`th pointer of the u32 table at `table`, followed.
    fn table(&self, table: u32, i: u32) -> Option<String> {
        let &(a, _, raw) = self
            .sections
            .iter()
            .find(|&&(a, size, _)| (a..a + size).contains(&table))?;
        let o = raw + (table - a + 4 * i) as usize;
        let ptr = u32::from_le_bytes(self.bytes.get(o..o + 4)?.try_into().ok()?);
        self.cstr(ptr)
    }
}

/// Instructions captions: heading and lines per panel
/// (`help-screen.md#page-0-instructions`).
const CAPTIONS: [(u32, &[u32]); 3] = [
    (0x5a34a0, &[0x5a348c, 0x5a347c, 0x5a346c]),
    (0x5a34c8, &[0x5a34b4, 0x5a34a8]),
    (0x5a351c, &[0x5a3504, 0x5a34f4, 0x5a34e0, 0x5a34d0]),
];
/// Our words when the exe isn't there.
const CAPTIONS_OWN: [(&str, &[&str]); 3] = [
    ("FEED", &["Click in the tank", "to feed your fish."]),
    ("DEFEND", &["Click on aliens", "to shoot them."]),
    ("COLLECT", &["Buy three egg pieces", "to win the level."]),
];

/// A Help page's intro pair and numbered rows (two lines each). Page 1 is
/// `static`; pages 2–7 group the strings the same way, rows in the
/// reverse of their order in the binary, as page 1's are (`guess`).
type PageText = ([u32; 2], [[u32; 2]; 4]);
const PAGES: [PageText; 7] = [
    (
        [0x5a3708, 0x5a3758],
        [
            [0x5a368c, 0x5a36cc],
            [0x5a361c, 0x5a3658],
            [0x5a3590, 0x5a35d8],
            [0x5a3524, 0x5a3560],
        ],
    ),
    (
        [0x5a3998, 0x5a39e0],
        [
            [0x5a3918, 0x5a3958],
            [0x5a389c, 0x5a38dc],
            [0x5a3830, 0x5a386c],
            [0x5a37c0, 0x5a37fc],
        ],
    ),
    (
        [0x5a3c08, 0x5a3c58],
        [
            [0x5a3b88, 0x5a3bcc],
            [0x5a3b14, 0x5a3b50],
            [0x5a3aac, 0x5a3ae0],
            [0x5a3a28, 0x5a3a68],
        ],
    ),
    (
        [0x5a3e74, 0x5a3eb4],
        [
            [0x5a3e08, 0x5a3e3c],
            [0x5a3da8, 0x5a3ddc],
            [0x5a3d30, 0x5a3d68],
            [0x5a3cbc, 0x5a3cf8],
        ],
    ),
    (
        [0x5a40b0, 0x5a40f0],
        [
            [0x5a4048, 0x5a4080],
            [0x5a3fdc, 0x5a4010],
            [0x5a3f68, 0x5a3fa4],
            [0x5a3ef4, 0x5a3f2c],
        ],
    ),
    (
        [0x5a4300, 0x5a4344],
        [
            [0x5a4284, 0x5a42c0],
            [0x5a4214, 0x5a424c],
            [0x5a4198, 0x5a41d8],
            [0x5a4128, 0x5a4160],
        ],
    ),
    (
        [0x5a4534, 0x5a4568],
        [
            [0x5a44b4, 0x5a44f0],
            [0x5a4454, 0x5a4490],
            [0x5a43d8, 0x5a441c],
            [0x5a4364, 0x5a43a0],
        ],
    ),
];
const PAGES_OWN: [&str; 7] = [
    "Feed your fish, collect their coins and shoot the aliens.",
    "Spend coins on fish, better food, more food and a stronger gun.",
    "Pets help in the tank; take up to three into a level.",
    "Adventure, Time Trial, Challenge and Virtual Tank.",
    "Virtual Tank: spend shells in a store that changes every day.",
    "Virtual Tank fish never die, but like to be fed three times a day.",
    "Virtual Tank can be set up as your screensaver.",
];

/// Help page 8's 11 entries, role and names, in `0x005239d0`'s order.
/// The last has no role: QA's second line of names.
const CREDITS: [(u32, u32); 11] = [
    (0x5a46e8, 0x5a46f4),
    (0x5a46dc, 0x5a46bc),
    (0x5a46b0, 0x5a4688),
    (0x5a4670, 0x5a4660),
    (0x5a465c, 0x5a4640),
    (0x5a462c, 0x5a46f4),
    (0x5a4624, 0x5a4608),
    (0x5a45f4, 0x5a45d8),
    (0x5a45d0, 0x5a45c4),
    (0x5a45c0, 0x5a45a4),
    (0, 0x5a4588),
];

/// Pages 1–8 (`help-screen.md#draw-frame`).
const PAGE_TITLES: [&str; 8] = [
    "THE BASICS",
    "UPGRADES",
    "PETS",
    "GAME MODES",
    "VIRTUAL TANK",
    "VIRTUAL TANK FISH",
    "CONFIGURING VIRTUAL TANK",
    "CREDITS",
];

/// Story portraits by page (`story-screens.md#pages`): the pets in pet
/// order, then the aliens. Matched by name; the original's image ids
/// don't line up with our resource order (`guess`).
const STORY_SHEETS: [&str; 33] = [
    "IMAGE_STINKY",
    "IMAGE_NIKO",
    "IMAGE_ITCHY",
    "IMAGE_PREGO",
    "IMAGE_ZORF",
    "IMAGE_CLYDE",
    "IMAGE_VERT",
    "IMAGE_RUFUS",
    "IMAGE_MERYL",
    "IMAGE_WADSWORTH",
    "IMAGE_SEYMOUR",
    "IMAGE_SHRAPNEL",
    "IMAGE_GUMBO",
    "IMAGE_BLIP",
    "IMAGE_RHUBARB",
    "IMAGE_NIMBUS",
    "IMAGE_AMP",
    "IMAGE_GASH",
    "IMAGE_ANGIE",
    "IMAGE_PRESTO",
    "IMAGE_BRINKLEY",
    "IMAGE_NOSTRADAMUS",
    "IMAGE_STANLEY",
    "IMAGE_WALTER",
    "IMAGE_SYLV",
    "IMAGE_BALROG",
    "IMAGE_GUS",
    "IMAGE_DESTRUCTOR",
    "IMAGE_ULYSSES",
    "IMAGE_PSYCHOSQUID",
    "IMAGE_BILATERUS",
    "IMAGE_MINISYLV",
    "IMAGE_BOSS",
];

const PET_NAMES: [&str; 24] = [
    "STINKY",
    "NIKO",
    "ITCHY",
    "PREGO",
    "ZORF",
    "CLYDE",
    "VERT",
    "RUFUS",
    "MERYL",
    "WADSWORTH",
    "SEYMOUR",
    "SHRAPNEL",
    "GUMBO",
    "BLIP",
    "RHUBARB",
    "NIMBUS",
    "AMP",
    "GASH",
    "ANGIE",
    "PRESTO",
    "BRINKLEY",
    "NOSTRADAMUS",
    "STANLEY",
    "WALTER",
];

/// The ending's cast before the pets: name, sheet, row.
const CAST: [(&str, &str, i32); 15] = [
    ("Guppy", "IMAGE_SMALLSWIM", 0),
    ("Carnivore", "IMAGE_SMALLSWIM", 4),
    ("Starcatcher", "IMAGE_STARCATCHER", 0),
    ("Guppycruncher", "IMAGE_GRUBBER", 0),
    ("Beetlemuncher", "IMAGE_GEKKO", 0),
    ("Breeder", "IMAGE_BREEDER", 0),
    ("Ultravore", "IMAGE_ULTRA", 0),
    ("Sylvester", "IMAGE_SYLV", 0),
    ("Balrog", "IMAGE_BALROG", 0),
    ("Gus", "IMAGE_GUS", 0),
    ("Destructor", "IMAGE_DESTRUCTOR", 0),
    ("Ulysses", "IMAGE_ULYSSES", 0),
    ("Psychosquid", "IMAGE_PSYCHOSQUID", 0),
    ("Bilaterus", "IMAGE_BILATERUS", 0),
    ("Cyrax", "IMAGE_BOSS", 0),
];

/// The ending's text lines, in drawing order (`story-screens.md#interlude-the-ending`).
const ENDING_INTRO: [u32; 10] = [
    0x5a248c, 0x5a4e70, 0x5a4e44, 0x5a4e28, 0x5a4e04, 0x5a4df0, 0x5a4dbc, 0x5a4d9c, 0x5a4d6c,
    0x5a4d38,
];
/// The comment on the number of pets lost, by bracket: 0, 1, 2–3, 4–5, 6–10.
const ENDING_COMMENTS: [&[u32]; 5] = [
    &[
        0x5a4d1c, 0x5a4d00, 0x5a4ce8, 0x5a4cd0, 0x5a4cb8, 0x5a4ca0, 0x5a4c84,
    ],
    &[0x5a4c68, 0x5a4c50, 0x5a4c38, 0x5a4c18, 0x5a4c00],
    &[0x5a4bec, 0x5a4bd8, 0x5a4bc4, 0x5a4bac],
    &[0x5a4b8c, 0x5a4b70, 0x5a4b60],
    &[0x5a4b30, 0x5a4b24],
];
const ENDING_THANKS: [u32; 3] = [0x5a4b10, 0x5a4af4, 0x5a4ad8];
const ENDING_SPECIAL: [u32; 6] = [0x5a48d4, 0x5a48f8, 0x5a48e4, 0x5a48c0, 0x5a48b0, 0x5a48a4];
const ENDING_LAST: [u32; 5] = [0x5a4894, 0x5a4880, 0x5a4864, 0x5a4860, 0x5bfe98];
/// The ending's line spacing (`+0xb0`) and first line y (`+0xac`).
const LINE: i32 = 35;
const ENDING_TOP: i32 = 540;

/// The fonts these screens use and their cached layers.
pub struct ScreenArt {
    f10: Option<ImageFont>,
    f17: Option<ImageFont>,
    c14: Option<ImageFont>,
    c14_outline: Option<ImageFont>,
    c12: Option<ImageFont>,
    text: Option<ExeText>,
    images: HashMap<&'static str, Arc<Rgba>>,
    layers: HashMap<String, Arc<Rgba>>,
    labels: HashMap<(String, u8), Arc<Rgba>>,
    ending: Option<(Vec<i32>, Vec<Item>)>,
}

/// One entry of the ending's scroll.
#[derive(Clone)]
enum Item {
    Line {
        y: i32,
        text: String,
        colour: [u8; 3],
    },
    Sprite {
        y: i32,
        x: i32,
        sheet: &'static str,
        row: i32,
        amp: bool,
    },
}

impl ScreenArt {
    pub fn load(data: &DataDir) -> Self {
        let f = |p: &str| ImageFont::load(data, p).ok();
        ScreenArt {
            f10: f("data/JungleFever10outline.txt"),
            f17: f("data/JungleFever17outline.txt"),
            c14: f("data/ContinuumBold14.txt"),
            c14_outline: f("data/ContinuumBold14outback.txt"),
            c12: f("data/ContinuumBold12.txt"),
            text: ExeText::load(data),
            images: HashMap::new(),
            layers: HashMap::new(),
            labels: HashMap::new(),
            ending: None,
        }
    }

    fn s(&self, va: u32) -> String {
        self.text
            .as_ref()
            .and_then(|t| t.cstr(va))
            .unwrap_or_default()
    }

    fn image(&mut self, img: &GameImages, id: &'static str) -> Option<Arc<Rgba>> {
        if let Some(i) = self.images.get(id) {
            return Some(i.clone());
        }
        let i = Arc::new(img.get(id)?.clone());
        self.images.insert(id, i.clone());
        Some(i)
    }

    /// A white text image (font 0 = JF10, 1 = JF17, 2 = CB14, 3 = CB12,
    /// 4 = CB14's outline) placed with
    /// its baseline at `y`, centred on `cx` (`None`: left edge at `x`).
    fn label(
        &mut self,
        font: u8,
        text: &str,
        x: i32,
        y: i32,
        centre: bool,
        z: f32,
    ) -> Option<Text> {
        let f = match font {
            0 => self.f10.as_ref(),
            1 => self.f17.as_ref(),
            3 => self.c12.as_ref(),
            4 => self.c14_outline.as_ref(),
            _ => self.c14.as_ref(),
        }?;
        let w = f.width(text.as_bytes());
        let ascent = f.ascent();
        let key = (text.to_owned(), font);
        let image = match self.labels.get(&key) {
            Some(i) => i.clone(),
            None => {
                let i = Arc::new(f.render(text.as_bytes()));
                if self.labels.len() > 256 {
                    self.labels.clear();
                }
                self.labels.insert(key, i.clone());
                i
            }
        };
        let x = if centre { x - w / 2 } else { x };
        Some(Text {
            image,
            x: (x - 4) as f32,
            y: (y - ascent - 4) as f32,
            z,
            colour: [255; 3],
        })
    }

    /// A cached full-screen layer.
    fn layer(
        &mut self,
        key: String,
        build: impl FnOnce(&Self) -> Option<Rgba>,
    ) -> Option<Arc<Rgba>> {
        if let Some(l) = self.layers.get(&key) {
            return Some(l.clone());
        }
        let l = Arc::new(build(self)?);
        if self.layers.len() > 24 {
            self.layers.clear();
        }
        self.layers.insert(key, l.clone());
        Some(l)
    }
}

fn full(image: Arc<Rgba>, z: f32) -> Text {
    Text {
        image,
        x: 0.0,
        y: 0.0,
        z,
        colour: [255; 3],
    }
}

/// What one of these screens shows, or `None` for the other screens.
pub fn frame(
    game: &Game,
    cursor: Option<(i32, i32)>,
    down: bool,
    art: &mut ScreenArt,
    img: &GameImages,
    sheets: &Sheets,
) -> Option<Frame> {
    let mut f = Frame::default();
    match &game.screen {
        Screen::Title(t) => title(t, cursor, down, art, img, &mut f),
        Screen::Help(h) => help(h, cursor, down, art, img, sheets, &mut f),
        Screen::Story(s) => story(s, &game.profile, cursor, down, art, img, sheets, &mut f),
        Screen::Interlude(s) => ending(s, &game.profile, cursor, art, sheets, &mut f),
        _ => return None,
    }
    Some(f)
}

/// `title-screen.md#draw`.
fn title(
    t: &TitleScreen,
    cursor: Option<(i32, i32)>,
    down: bool,
    art: &mut ScreenArt,
    img: &GameImages,
    f: &mut Frame,
) {
    let at = |image: Arc<Rgba>, x: i32, y: i32, z: f32| Text {
        image,
        x: x as f32,
        y: y as f32,
        z,
        colour: [255; 3],
    };
    if let Some(bg) = art.image(img, "IMAGE_TITLEPAGE") {
        f.texts.push(at(bg, 0, 0, 0.0));
    }
    // The bar fill; hovered: LOADERBAROVER, nudged 1 px when pressed (the
    // ids are a `guess` in the spec).
    let state = if t.finished {
        Btn::of(TITLE_PLAY, cursor, down)
    } else {
        Btn::Up
    };
    let (bar, nudge) = match state {
        Btn::Up => ("IMAGE_LOADERBAR", 0),
        Btn::Over => ("IMAGE_LOADERBAROVER", 0),
        Btn::Down => ("IMAGE_LOADERBAROVER", 1),
    };
    if let Some(b) = img.get(bar)
        && t.width > 0
    {
        let fill = b.crop(0, 0, t.width as u32, b.height);
        f.texts
            .push(at(Arc::new(fill), 180 + nudge, 415 + nudge, 1.0));
    }
    let loading = art.image(img, "IMAGE_LOADERBARLOADING");
    let play = art.image(img, "IMAGE_LOADERPLAY");
    if !t.finished {
        if let Some(l) = loading {
            f.texts.push(at(l, 230, 415, 2.0));
        }
    } else {
        let a = t.fade * 255 / CROSSFADE;
        if a > 0
            && let Some(l) = loading
        {
            f.texts.push(at(Arc::new(faded(&l, a)), 230, 415, 2.0));
        }
        if let Some(p) = play {
            let p = if a > 0 {
                Arc::new(faded(&p, 255 - a))
            } else {
                p
            };
            f.texts.push(at(p, 180, 415, 2.1));
        }
    }
    if t.stinky_x < STINKY_HIDE_X {
        f.cels.push(
            Cel::new(
                "IMAGE_STINKY",
                (t.steps / 4) % 10,
                0,
                t.stinky_x,
                415 - 30,
                3.0,
            )
            .mirror(true),
        );
    }
    if let Some(m) = art.image(img, "IMAGE_TITLEPAGEMASK") {
        f.texts.push(at(m, 384, 388, 4.0));
    }
    // The app's version string: ours (title-screen.md#deviations).
    let version = format!("Version {}", env!("CARGO_PKG_VERSION"));
    if let Some(w) = art.f10.as_ref().map(|f| f.width(version.as_bytes()))
        && let Some(l) = art.label(0, &version, WIDTH as i32 - 16 - w, 211, false, 5.0)
    {
        f.texts.push(l);
    }
}

fn faded(src: &Rgba, a: i32) -> Rgba {
    let mut out = src.clone();
    for p in &mut out.pixels {
        p[3] = (i32::from(p[3]) * a.clamp(0, 255) / 255) as u8;
    }
    out
}

/// Blend a translucent colour over a rect.
fn fill(img: &mut Rgba, (x, y, w, h): Rect, [r, g, b, a]: [u8; 4]) {
    let a = u32::from(a);
    for j in y.max(0)..(y + h).min(img.height as i32) {
        for i in x.max(0)..(x + w).min(img.width as i32) {
            let d = &mut img.pixels[(j as u32 * img.width + i as u32) as usize];
            for (k, c) in [r, g, b].into_iter().enumerate() {
                d[k] = ((u32::from(c) * a + u32::from(d[k]) * (255 - a)) / 255) as u8;
            }
            d[3] = (a + u32::from(d[3]) * (255 - a) / 255) as u8;
        }
    }
}

fn outline(img: &mut Rgba, (x, y, w, h): Rect, rgb: [u8; 3]) {
    let c = [rgb[0], rgb[1], rgb[2], 255];
    fill(img, (x, y, w, 1), c);
    fill(img, (x, y + h - 1, w, 1), c);
    fill(img, (x, y, 1, h), c);
    fill(img, (x + w - 1, y, 1, h), c);
}

/// HSL (0..=255 each) to RGB; the Help gradient's `0x00489530` (`static`
/// that it is HSL: the arguments look like hue/saturation/lightness).
fn hsl(h: u8, s: u8, l: u8) -> [u8; 3] {
    let (h, s, l) = (
        f32::from(h) / 255.0 * 6.0,
        f32::from(s) / 255.0,
        f32::from(l) / 255.0,
    );
    let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
    let x = c * (1.0 - (h % 2.0 - 1.0).abs());
    let (r, g, b) = match h as i32 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    let m = l - c / 2.0;
    [r, g, b].map(|v| ((v + m) * 255.0).round().clamp(0.0, 255.0) as u8)
}

/// A MAINBUTTON button with its label (`0x00506820`).
fn button(out: &mut Rgba, img: &GameImages, f10: &ImageFont, label: &str, r: Rect, state: Btn) {
    let Some(b) = img.get("IMAGE_MAINBUTTON") else {
        return;
    };
    let cel = match state {
        Btn::Up => 0,
        Btn::Over => 1,
        Btn::Down => 2,
    };
    out.draw_image_box(&b.crop(cel * b.width / 3, 0, b.width / 3, b.height), r);
    let colour = if state == Btn::Up {
        BUTTON_LABEL
    } else {
        [255; 3]
    };
    let a = f10.ascent();
    let lx = r.0 + (r.2 - f10.width(label.as_bytes())) / 2 - 2;
    let ly = r.1 + (r.3 - a / 6 - f10.ascent_padding() - 1 + a) / 2;
    f10.draw(out, label.as_bytes(), lx, ly, colour);
}

fn centred(out: &mut Rgba, f: &ImageFont, text: &str, cx: i32, y: i32, rgb: [u8; 3]) {
    f.draw(
        out,
        text.as_bytes(),
        cx - f.width(text.as_bytes()) / 2,
        y,
        rgb,
    );
}

/// The Help screen's buttons (`help-screen.md#widgets`). Next sits 20 px
/// right of Previous (`guess`).
pub fn help_buttons(h: &HelpScreen) -> Vec<(HelpInput, &'static str, Rect)> {
    let mut v = vec![if h.behind.is_some() {
        (HelpInput::Menu, "Back to Game", (480, 4, 125, BTN_H))
    } else {
        (HelpInput::Menu, "Menu", (525, 4, 80, BTN_H))
    }];
    if h.instructions {
        v.push((
            HelpInput::Continue,
            "Click Here To Continue",
            (210, 415, 220, BTN_H),
        ));
    } else {
        v.push((HelpInput::Previous, "Previous", (190, 430, 120, BTN_H)));
        v.push((HelpInput::Next, "Next", (330, 430, 120, BTN_H)));
    }
    v
}

fn hot<T: Copy>(
    buttons: &[(T, &str, Rect)],
    cursor: Option<(i32, i32)>,
    down: bool,
) -> Option<(usize, Btn)> {
    buttons
        .iter()
        .enumerate()
        .find_map(|(k, b)| match Btn::of(b.2, cursor, down) {
            Btn::Up => None,
            s => Some((k, s)),
        })
}

fn help(
    h: &HelpScreen,
    cursor: Option<(i32, i32)>,
    down: bool,
    art: &mut ScreenArt,
    img: &GameImages,
    sheets: &Sheets,
    f: &mut Frame,
) {
    let buttons = help_buttons(h);
    let hot = hot(&buttons, cursor, down);
    let key = format!("help {} {} {hot:?}", h.page, h.behind.is_some());
    if let Some(l) = art.layer(key, |art| help_layer(h, &buttons, hot, art, img)) {
        f.texts.push(full(l, 0.0));
    }
    let c = h.counter;
    match h.page {
        0 => instructions_demos(c, art, img, f),
        1 => {
            // Row icons (`help-screen.md#page-1-the-basics`, `0x00521660`);
            // the icon centre is (59, 185 + 65i).
            f.cels.push(Cel::new(
                "IMAGE_HUNGRYSWIM",
                (c / 3) % 10,
                0,
                59 - 40,
                185 - 40,
                1.0,
            ));
            f.cels.push(Cel::new(
                "IMAGE_MONEY",
                (c / 2) % 10,
                1,
                59 - 36,
                250 - 36,
                1.0,
            ));
            // The alien bobs: x + 2·cos(2c°), y + 3·sin(4c°), centred in the
            // icon square (f32 then truncated, as the original).
            if let Some(a) = art.image(img, "IMAGE_HELPALIEN") {
                let rad = |d: i32| d as f32 * std::f32::consts::PI / 180.0;
                let xb = (75 - a.width as i32) / 2 + 22;
                let yb = (42 - a.height as i32) / 2 + 294;
                f.texts.push(Text {
                    x: (xb as f32 + 2.0 * rad(2 * c).cos()) as i32 as f32,
                    y: (yb as f32 + 3.0 * rad(4 * c).sin()) as i32 as f32,
                    image: a,
                    z: 1.0,
                    colour: [255; 3],
                });
            }
            f.cels.push(Cel::new(
                "IMAGE_EGGPIECES",
                (c / 9) % 3,
                0,
                59 - 23,
                380 - 18,
                1.0,
            ));
            help_rows(h.page, c, art, f);
        }
        2..=7 => {
            help_icons(h.page, c, sheets, f);
            help_rows(h.page, c, art, f);
        }
        8 => help_credits(c, art, f),
        _ => {}
    }
}

/// `t = (c + y) % 200` folded at 100, as the Help text colours use it.
fn shimmer(v: i32) -> i32 {
    let t = v.rem_euclid(200);
    if t > 100 { 200 - t } else { t }
}

/// The row text's colour `0x005184e0(y)` (`help-screen.md#page-1-the-basics`).
fn row_colour(c: i32, y: i32) -> [u8; 3] {
    hsl(0x9f, 0x77, (180 + shimmer(c + y) * 70 / 100) as u8)
}

/// The gold of page 4's words and page 8's roles (`0x00518120`, `0x005181a0`).
fn gold(t: i32) -> [u8; 3] {
    hsl(0x28, 200, (180 + shimmer(t) * 70 / 100) as u8)
}

/// Rows' two text lines (`0x0051bd10`): JF10OUTLINE at (120, row y + 20 / + 35)
/// in the shimmering row colour. The row number goes to x −100, off screen,
/// so it isn't drawn.
fn help_rows(page: i32, c: i32, art: &mut ScreenArt, f: &mut Frame) {
    if art.text.is_none() {
        return;
    }
    let (_, rows) = PAGES[(page - 1) as usize];
    for (i, row) in rows.iter().enumerate() {
        for (k, &v) in row.iter().enumerate() {
            let y = 160 + 65 * i as i32 + 20 + 15 * k as i32;
            let s = art.s(v);
            if let Some(mut t) = art.label(0, &s, 120, y, false, 1.0) {
                t.colour = row_colour(c, y);
                f.texts.push(t);
            }
        }
    }
    if page == 4 {
        // The mode names in the icon squares, CONTINUUMBOLD12, centred.
        let words: [(&str, i32, i32); 5] = [
            ("Adventure", 0, 30),
            ("Time Trial", 1, 30),
            ("Challenge", 2, 30),
            ("Virtual", 3, 18),
            ("Tank", 3, 37),
        ];
        for (w, i, dy) in words {
            let y = 164 + 65 * i + dy;
            if let Some(mut t) = art.label(3, w, 22 + 75 / 2, y, true, 1.0) {
                t.colour = gold(c + y);
                f.texts.push(t);
            }
        }
    }
}

/// Pages 2–7's icons (`help-screen.md#pages-28`, `static`).
fn help_icons(page: i32, c: i32, sheets: &Sheets, f: &mut Frame) {
    let cxy = |i: i32| (59, 185 + 65 * i);
    let iy = |i: i32| 164 + 65 * i;
    // Centred in the icon square, +`dy`.
    let centred = |f: &mut Frame, sheet: &'static str, col: i32, i: i32, dy: i32| {
        if let Some(sh) = sheets.get(sheet) {
            let (w, h) = (sh.cel.0 as i32, sh.cel.1 as i32);
            f.cels.push(Cel::new(
                sheet,
                col,
                0,
                22 + (75 - w) / 2,
                iy(i) + (42 - h) / 2 + dy,
                1.0,
            ));
        }
    };
    // A Virtual Tank fish: layer 1 normal, layers 2 and 3 additive and
    // colourised, at (20, iy − 19).
    let sim_fish = |f: &mut Frame, sheets: [&'static str; 3], col, row, i, tints: [[u8; 3]; 2]| {
        let (x, y) = (20, iy(i) - 19);
        f.cels.push(Cel::new(sheets[0], col, row, x, y, 1.0));
        for (s, t) in sheets[1..].iter().zip(tints) {
            f.cels
                .push(Cel::new(s, col, row, x, y, 1.0).additive().tint(t));
        }
    };
    const SWIM: [&str; 3] = ["IMAGE_SIMSWIM1", "IMAGE_SIMSWIM2", "IMAGE_SIMSWIM3"];
    const EAT: [&str; 3] = ["IMAGE_SIMEAT1", "IMAGE_SIMEAT2", "IMAGE_SIMEAT3"];
    match page {
        2 => {
            let (x0, y0) = cxy(0);
            f.cels.push(Cel::new(
                "IMAGE_SMALLSWIM",
                (c / 3) % 10,
                0,
                x0 - 40,
                y0 - 40,
                1.0,
            ));
            // Pellets bob 3 px on a sine, 5° per tick (f32 as the original).
            let deg = (c * 5) as f32 * std::f32::consts::PI / 180.0;
            let bob = |a: f32| (3.0 * a.sin()) as i32;
            let (x, y) = cxy(1);
            let phases = [deg, deg + 30.017_454, deg + 60.034_91];
            let cols = [(c / 3) % 10, (c / 4) % 10, (c / 3) % 10];
            for k in 0..3 {
                f.cels.push(Cel::new(
                    "IMAGE_FOOD",
                    cols[k],
                    k as i32,
                    x - 40 + 20 * k as i32,
                    y - 20 + bob(phases[k]),
                    1.0,
                ));
            }
            let (x, y) = cxy(2);
            let psi = deg + 60.0;
            let phases = [psi, psi + 0.087_266, 2.0 * psi + 0.087_266];
            let cols = [(c / 3) % 10, (c / 4 + 3) % 10, (c / 3 + 6) % 10];
            for k in 0..3 {
                f.cels.push(Cel::new(
                    "IMAGE_FOOD",
                    cols[k],
                    0,
                    x - 40 + 20 * k as i32,
                    y - 20 + bob(phases[k]),
                    1.0,
                ));
            }
            let (x, y) = cxy(3);
            f.cels.push(Cel::new(
                "IMAGE_LASERUPGRADES",
                (c / 9) % 3,
                0,
                x - 23,
                y - 18,
                1.0,
            ));
        }
        3 => {
            let (x, y) = cxy(0);
            f.cels
                .push(Cel::new("IMAGE_EGGPIECES", 2, 0, x - 23, y - 18, 1.0));
            for (i, s) in [(1, "IMAGE_SCL_ITCHY"), (2, "IMAGE_SCL_STINKY")] {
                let (x, y) = cxy(i);
                f.cels
                    .push(Cel::new(s, (c / 4) % 10, 0, x - 30, y - 30, 1.0));
            }
            centred(f, "IMAGE_HELPPETCHOOSE", 0, 3, 2);
        }
        5 => {
            centred(f, "IMAGE_TROPHYBUTTONS", 2, 0, 0);
            centred(f, "IMAGE_HELPSHELL", 0, 1, 0);
            sim_fish(
                f,
                SWIM,
                (c / 2) % 10,
                0,
                2,
                [[50, 100, 200], [255, 245, 65]],
            );
            f.cels
                .push(Cel::new("IMAGE_BALLS", (c / 4) % 10, 0, 34, iy(3) - 4, 1.0));
        }
        6 => {
            let tints = [[35, 85, 130], [180, 245, 180]];
            let phase = (c / 2) % 27;
            if phase < 10 {
                sim_fish(f, EAT, phase, 0, 0, tints);
            } else {
                sim_fish(f, SWIM, (phase + 3) % 10, 0, 0, tints);
            }
            sim_fish(f, SWIM, (c / 2) % 10, 1, 1, tints);
            centred(f, "IMAGE_TROPHYBUTTONS", 1, 2, 2);
            f.cels
                .push(Cel::new("IMAGE_SMALLDIE", 9, 0, 20, iy(3) - 19, 1.0));
        }
        7 => {
            centred(f, "IMAGE_TROPHYBUTTONS", 3, 0, 3);
            centred(f, "IMAGE_TROPHYBUTTONS", 4, 1, 0);
            centred(f, "IMAGE_TROPHYBUTTONS", 5, 2, 0);
            centred(f, "IMAGE_HELPSCREENSAVER", 0, 3, 2);
        }
        _ => {}
    }
}

/// Page 8, the credits (`0x005239d0`): 11 entries from y 150, 25 px apart
/// (7 less before the entry with no role). Roles in CONTINUUMBOLD14 over its
/// outline at x 20, gold; names in the row font and colour at x 300. With
/// 3D acceleration on, each line wobbles 3·sin(2y° + 3c°) px in y; the
/// screenshots show it, so we always draw it.
fn help_credits(c: i32, art: &mut ScreenArt, f: &mut Frame) {
    if art.text.is_none() {
        if let Some(t) = art.label(
            0,
            "Credits are read from the game's exe.",
            320,
            140,
            true,
            1.0,
        ) {
            f.texts.push(t);
        }
        return;
    }
    let mut y = 150;
    for (role, name) in CREDITS {
        let wob = ((2 * y + 3 * c) as f32 * std::f32::consts::PI / 180.0).sin();
        if role == 0 {
            y -= 7;
        }
        let ly = y + (3.0 * wob) as i32;
        if role != 0 {
            let s = art.s(role);
            if let Some(mut t) = art.label(4, &s, 20, ly, false, 1.0) {
                t.colour = [0; 3];
                f.texts.push(t);
            }
            if let Some(mut t) = art.label(2, &s, 20, ly, false, 1.1) {
                t.colour = gold(c + y);
                f.texts.push(t);
            }
        }
        let s = art.s(name);
        if let Some(mut t) = art.label(0, &s, 300, ly, false, 1.0) {
            t.colour = row_colour(c, y);
            f.texts.push(t);
        }
        y += 25;
    }
}

/// The three Instructions panels' animations (`help-screen.md#page-0-instructions`).
fn instructions_demos(c: i32, art: &mut ScreenArt, img: &GameImages, f: &mut Frame) {
    // Feeding demo: a 115-tick loop; the guppy turns every loop. The
    // cursor's path is ours (`guess`).
    let t = c % 115;
    let flip = (c / 115) % 2 == 1;
    let (gx, gy) = (30 + 92 - 40, 230);
    let (sheet, cel) = match t {
        45..=64 => ("IMAGE_SMALLTURN", (t - 45) / 2),
        75..=94 => ("IMAGE_SMALLEAT", (t - 75) / 2),
        _ => ("IMAGE_SMALLSWIM", (c / 2) % 10),
    };
    f.cels
        .push(Cel::new(sheet, cel, 0, gx, gy - 40, 1.0).mirror(flip));
    if (40..85).contains(&t) {
        let y = 100 + (t - 40) * (gy - 100) / 45;
        f.cels
            .push(Cel::new("IMAGE_FOOD", 0, 0, gx + 20, y - 20, 1.1));
    }
    let cursor = art.image(img, "IMAGE_CURSOR_POINTER");
    if let Some(p) = &cursor {
        f.texts.push(Text {
            image: p.clone(),
            x: (gx + 40) as f32,
            y: 90.0,
            z: 1.2,
            colour: [255; 3],
        });
    }
    // Alien demo: Sylvester, a white flash as he is hit.
    let (ax, ay) = (227 + 92 - 80, 110);
    let cel = (c / 3) % 10;
    f.cels.push(Cel::new("IMAGE_SYLV", cel, 0, ax, ay, 1.0));
    let t = c % 40 - 20;
    if (0..10).contains(&t) {
        f.cels.push(
            Cel::new("IMAGE_SYLV", cel, 0, ax, ay, 1.1)
                .additive()
                .alpha((10 - t) * 10),
        );
    }
    if let Some(p) = cursor {
        f.texts.push(Text {
            image: p,
            x: (ax + 80) as f32,
            y: (ay + 70) as f32,
            z: 1.2,
            colour: [255; 3],
        });
    }
    if let Some(e) = art.image(img, "IMAGE_EGGPIECES") {
        f.texts.push(Text {
            x: (424 + 92 - e.width as i32 / 2) as f32,
            y: (70 + 80 - e.height as i32 / 2) as f32,
            image: e,
            z: 1.0,
            colour: [255; 3],
        });
    }
}

/// The static part of a Help page: background, page text, frame, buttons.
fn help_layer(
    h: &HelpScreen,
    buttons: &[(HelpInput, &str, Rect)],
    hot: Option<(usize, Btn)>,
    art: &ScreenArt,
    img: &GameImages,
) -> Option<Rgba> {
    let (f10, f17, c14) = (art.f10.as_ref()?, art.f17.as_ref()?, art.c14.as_ref()?);
    let mut out = Rgba::new_transparent(WIDTH, HEIGHT);
    if h.page == 0 {
        out.draw_image_box(img.get("IMAGE_SCREENBACK")?, (-5, -5, 650, 490));
        instructions_panels(&mut out, art, img, f10, c14);
    } else {
        // A gradient in 4-px rows, one lightness step per row down to the
        // floor (the step is a `guess`).
        for row in 0..(HEIGHT as i32 / 4) {
            let v = (0x6b - row).max(0x32) as u8;
            let [r, g, b] = hsl(0x97, 0x8a, v);
            fill(&mut out, (0, row * 4, WIDTH as i32, 4), [r, g, b, 255]);
        }
        help_page(&mut out, h.page, art, f10);
        let title = PAGE_TITLES[(h.page - 1) as usize];
        if let Some(o) = &art.c14_outline {
            centred(&mut out, o, title, 320, 60, [0; 3]);
        }
        centred(&mut out, c14, title, 320, 60, [255; 3]);
        let page = format!("Page {} of 8", h.page);
        if let Some(o) = &art.c14_outline {
            centred(&mut out, o, &page, 320, 80, [0; 3]);
        }
        centred(&mut out, c14, &page, 320, 80, [255; 3]);
    }
    let title = img.get("IMAGE_SCREENTITLE")?;
    out.draw_image_box(title, (20, 0, 600, title.height as i32));
    let menu = buttons[0].2;
    let hole = img.get("IMAGE_SCREENTITLEHOLE")?;
    out.draw_image_box(
        hole,
        (menu.0 - 1, menu.1 - 1, menu.2 + 2, hole.height as i32),
    );
    let heading = if h.instructions {
        "Instructions"
    } else {
        "Insaniquarium Help"
    };
    // Centred as (640 − w) / 2, one pixel left of 320 − w / 2 for odd widths
    // (`help_01`).
    let w = f17.width(heading.as_bytes());
    f17.draw(
        &mut out,
        heading.as_bytes(),
        (640 - w) / 2,
        25,
        [255, 200, 0],
    );
    for (k, (_, label, r)) in buttons.iter().enumerate() {
        let state = hot.filter(|h| h.0 == k).map_or(Btn::Up, |h| h.1);
        button(&mut out, img, f10, label, *r, state);
    }
    Some(out)
}

fn instructions_panels(
    out: &mut Rgba,
    art: &ScreenArt,
    img: &GameImages,
    f10: &ImageFont,
    c14: &ImageFont,
) {
    for (k, x) in [30, 227, 424].into_iter().enumerate() {
        if let Some(b) = img.get("IMAGE_FISHBOX") {
            out.draw_image_box(b, (x, 70, 185, 320));
        }
        let (heading, lines): (String, Vec<String>) = if art.text.is_some() {
            let (h, l) = CAPTIONS[k];
            (art.s(h), l.iter().map(|&v| art.s(v)).collect())
        } else {
            let (h, l) = CAPTIONS_OWN[k];
            (h.into(), l.iter().map(|s| (*s).to_owned()).collect())
        };
        let cx = x + 185 / 2 - 5;
        let y = 70 + 320 - 100;
        centred(out, c14, &heading, cx, y, [255, 255, 0]);
        for (i, l) in lines.iter().enumerate() {
            centred(out, f10, l, cx, y + 25 + 15 * i as i32, [255; 3]);
        }
    }
    if let Some(c) = img.get("IMAGE_HORZCREASE") {
        for x in [13, 209, 406, 603] {
            out.draw_image_box(c, (x, 230, 24, c.height as i32));
        }
    }
    if let Some(c) = img.get("IMAGE_VERTCREASE") {
        for x in [120, 515] {
            out.draw_image_box(c, (x, 33, c.width as i32, 40));
            out.draw_image_box(c, (x, 386, c.width as i32, 83));
        }
    }
    if let Some(b) = img.get("IMAGE_BOLT") {
        for x in [105, 135, 500, 530] {
            for y in [53, 406] {
                out.blit(
                    b,
                    (0, 0, b.width as i32, b.height as i32),
                    (x, y),
                    [255; 3],
                    (0, 0, WIDTH as i32, HEIGHT as i32),
                );
            }
        }
    }
}

/// The static part of pages 1–7 (`help-screen.md#page-1-the-basics`):
/// the intro pair and the icon squares. The row text shimmers, so it is
/// drawn per frame ([`help_rows`]); page 8 has nothing static.
fn help_page(out: &mut Rgba, page: i32, art: &ScreenArt, f10: &ImageFont) {
    if page == 8 {
        return;
    }
    let (intro, _) = PAGES[(page - 1) as usize];
    if art.text.is_none() {
        centred(
            out,
            f10,
            PAGES_OWN[(page - 1) as usize],
            320,
            120,
            [255, 255, 170],
        );
    } else {
        for (i, &v) in intro.iter().enumerate() {
            centred(
                out,
                f10,
                &art.s(v),
                320,
                121 + 15 * i as i32,
                [255, 255, 170],
            );
        }
    }
    // The block: the four rows (10, 160 + 65i, 620, 50) grown by 7, black
    // at alpha 30 with a 0x88aaaa outline, and a 1 px line between rows.
    fill(out, (10, 153, 620, 259), [0, 0, 0, 30]);
    // `DrawRect` covers w + 1 × h + 1 pixels: x 10..630, y 153..412.
    outline(out, (10, 153, 621, 260), [0x88, 0xaa, 0xaa]);
    for y in [217, 282, 347] {
        fill(out, (10, y, 620, 1), [0x88, 0xaa, 0xaa, 255]);
    }
    for i in 0..4 {
        let (x, y) = (22, 164 + 65 * i);
        fill(out, (x, y, 75, 42), [0, 0, 0, 0x60]);
        outline(out, (x, y, 76, 43), [0x31, 0x65, 0x84]);
    }
}

/// The story screen's buttons (`story-screens.md#story-screen`). Sizes and
/// the back button's label are ours (`guess`).
pub fn story_buttons(p: &Profile) -> Vec<(StoryInput, &'static str, Rect)> {
    let mut v = vec![(
        StoryInput::Menu,
        "Main Menu",
        (630 - 120, 460 - BTN_H / 2, 120, BTN_H),
    )];
    if StoryScreen::can_browse(p) {
        v.push((
            StoryInput::Previous,
            "Previous",
            (220 - 100, 15, 100, BTN_H),
        ));
        v.push((StoryInput::Next, "Next", (420, 15, 100, BTN_H)));
    }
    v
}

#[allow(clippy::too_many_arguments)]
fn story(
    s: &StoryScreen,
    p: &Profile,
    cursor: Option<(i32, i32)>,
    down: bool,
    art: &mut ScreenArt,
    img: &GameImages,
    sheets: &Sheets,
    f: &mut Frame,
) {
    let buttons = story_buttons(p);
    let hot = hot(&buttons, cursor, down);
    let key = format!("story {} {} {hot:?}", s.page, buttons.len());
    let page = s.page;
    if let Some(l) = art.layer(key, |art| {
        let (f10, f17, c14) = (art.f10.as_ref()?, art.f17.as_ref()?, art.c14.as_ref()?);
        let mut out = Rgba::new_transparent(WIDTH, HEIGHT);
        fill(
            &mut out,
            (0, 0, WIDTH as i32, HEIGHT as i32),
            [25, 105, 195, 255],
        );
        centred(&mut out, f17, "The Story Of", 320, 80, [215, 255, 255]);
        let t = art.text.as_ref();
        let title = t
            .and_then(|t| t.table(0x5e1698, page as u32))
            .unwrap_or_else(|| PET_NAMES.get(page as usize).copied().unwrap_or("?").into());
        centred(&mut out, f17, &title, 320, 110, [150, 250, 250]);
        let body = t
            .and_then(|t| t.table(0x5e1610, page as u32))
            .unwrap_or_else(|| "The story text is read from the game's exe.".into());
        for (i, line) in c14.wrap(&body, 540).iter().enumerate() {
            let y = 280 + c14.ascent() + c14.line_spacing() * i as i32;
            c14.draw(&mut out, line.as_bytes(), 50, y, [255; 3]);
        }
        fill(&mut out, (0, 0, WIDTH as i32, 40), [0, 0, 0, 255]);
        fill(
            &mut out,
            (0, HEIGHT as i32 - 40, WIDTH as i32, 40),
            [0, 0, 0, 255],
        );
        centred(
            &mut out,
            f10,
            &format!("{} of 33", page + 1),
            320,
            465,
            [255; 3],
        );
        for (k, (_, label, r)) in buttons.iter().enumerate() {
            let state = hot.filter(|h| h.0 == k).map_or(Btn::Up, |h| h.1);
            button(&mut out, img, f10, label, *r, state);
        }
        Some(out)
    }) {
        f.texts.push(full(l, 0.0));
    }
    // The portrait, centred at (320, 190); row 1 for Rufus. The cel speed
    // is ours (`guess`).
    let sheet = STORY_SHEETS[s.page as usize];
    if let Some(sh) = sheets.get(sheet) {
        let (w, h) = (sh.cel.0 as i32, sh.cel.1 as i32);
        let row = i32::from(s.page == 7);
        f.cels.push(Cel::new(
            sheet,
            (s.counter / 2) % 10,
            row,
            320 - w / 2,
            190 - h / 2,
            0.5,
        ));
    }
}

/// The ending's "Back To Main Menu" link (`story-screens.md#interlude-the-ending`).
pub fn ending_link(art: &ScreenArt) -> Option<Rect> {
    let f = art.f10.as_ref()?;
    let w = f.width(b"Back To Main Menu") + 20;
    let h = f.height();
    Some((630 - w, 460 - h / 2, w, h))
}

/// The scroll's items; built once per ending.
fn ending_items(art: &ScreenArt, s: &InterludeScreen, p: &Profile) -> Vec<Item> {
    let yellow = [255, 255, 136];
    let white = [255; 3];
    let mut items = Vec::new();
    let mut y = ENDING_TOP;
    let line = |items: &mut Vec<Item>, y: &mut i32, text: String, colour| {
        items.push(Item::Line {
            y: *y,
            text,
            colour,
        });
        *y += LINE;
    };
    let known = art.text.is_some();
    for (i, &v) in ENDING_INTRO.iter().enumerate() {
        let text = if known {
            art.s(v)
        } else if i == 0 {
            "Well done!".into()
        } else {
            String::new()
        };
        line(
            &mut items,
            &mut y,
            text,
            if i == 0 { yellow } else { white },
        );
    }
    // The pets lost in the boss fight, five a row.
    for chunk in s.lost.chunks(5) {
        y += LINE;
        let n = chunk.len() as i32;
        for (k, &id) in chunk.iter().enumerate() {
            items.push(Item::Sprite {
                y,
                x: 320 + (k as i32 * 2 - (n - 1)) * 55,
                sheet: STORY_SHEETS[id as usize],
                row: 0,
                amp: false,
            });
        }
        y += 90;
    }
    let lost = s.lost.len();
    let bracket = match lost {
        0 => Some(0),
        1 => Some(1),
        2..=3 => Some(2),
        4..=5 => Some(3),
        6..=10 => Some(4),
        _ => None,
    };
    if let Some(b) = bracket
        && known
    {
        y += LINE;
        for &v in ENDING_COMMENTS[b] {
            line(
                &mut items,
                &mut y,
                art.s(v).replace("%d", &lost.to_string()),
                white,
            );
        }
    }
    y += LINE;
    for v in ENDING_THANKS {
        line(
            &mut items,
            &mut y,
            if known { art.s(v) } else { String::new() },
            yellow,
        );
    }
    // The cast: name, then the animated sprite.
    y += LINE;
    if known {
        line(&mut items, &mut y, art.s(0x5a4ad0), yellow);
    }
    let pets = PET_NAMES.iter().enumerate().map(|(id, &name)| {
        let named = !(20..24).contains(&id) || p.pets[id];
        let name = if named { name.to_owned() } else { "?".into() };
        (name, STORY_SHEETS[id], 0, id == 16, named)
    });
    let cast = CAST
        .iter()
        .map(|&(n, s, r)| (n.to_owned(), s, r, false, true))
        .chain(pets);
    for (name, sheet, row, amp, show) in cast {
        line(&mut items, &mut y, name, white);
        if show {
            items.push(Item::Sprite {
                y,
                x: 320,
                sheet,
                row,
                amp,
            });
        }
        y += 120;
    }
    if known {
        y += LINE;
        line(&mut items, &mut y, art.s(0x5a49bc), yellow);
        for (role, name) in CREDITS {
            if role != 0 {
                line(&mut items, &mut y, art.s(role), yellow);
            }
            line(&mut items, &mut y, art.s(name), white);
        }
        for (i, v) in ENDING_SPECIAL.into_iter().enumerate() {
            let c = if i == 0 || i == 3 { yellow } else { white };
            line(&mut items, &mut y, art.s(v), c);
        }
        y += LINE;
        for v in ENDING_LAST {
            line(&mut items, &mut y, art.s(v), white);
        }
    }
    items
}

/// `story-screens.md#interlude-the-ending`. The text scrolls up 1 px per
/// tick and stops with the counter (the scroll formula is unread: `guess`).
fn ending(
    s: &InterludeScreen,
    p: &Profile,
    cursor: Option<(i32, i32)>,
    art: &mut ScreenArt,
    sheets: &Sheets,
    f: &mut Frame,
) {
    if art.ending.as_ref().is_none_or(|e| e.0 != s.lost) {
        let items = ending_items(art, s, p);
        art.ending = Some((s.lost.clone(), items));
    }
    if let Some(bg) = art.layer("ending".into(), |_| {
        let mut out = Rgba::new_transparent(WIDTH, HEIGHT);
        fill(
            &mut out,
            (0, 0, WIDTH as i32, HEIGHT as i32),
            [25, 105, 195, 255],
        );
        Some(out)
    }) {
        f.texts.push(full(bg, 0.0));
    }
    // The last item stops just above the middle of the screen.
    let items = art.ending.as_ref().map(|e| e.1.clone()).unwrap_or_default();
    let last = items
        .iter()
        .map(|i| match i {
            Item::Line { y, .. } | Item::Sprite { y, .. } => *y,
        })
        .max()
        .unwrap_or(0);
    let scroll = s.counter.min(last - 200);
    for item in items {
        match item {
            Item::Line { y, text, colour } => {
                let y = y - scroll;
                if (-40..HEIGHT as i32 + 40).contains(&y)
                    && !text.is_empty()
                    && let Some(mut t) = art.label(0, &text, 320, y, true, 1.0)
                {
                    t.colour = colour;
                    f.texts.push(t);
                }
            }
            Item::Sprite {
                y,
                x,
                sheet,
                row,
                amp,
            } => {
                let y = y - scroll;
                if !(-200..HEIGHT as i32 + 40).contains(&y) {
                    continue;
                }
                let Some(sh) = sheets.get(sheet) else {
                    continue;
                };
                let (w, h) = (sh.cel.0 as i32, sh.cel.1 as i32);
                let cel = (s.counter / 2) % sh.grid.0 as i32;
                let mut c = Cel::new(sheet, cel, row, x - w / 2, y + 60 - h / 2, 1.0);
                if amp {
                    c = c.additive().alpha((s.fade * 255.0) as i32);
                }
                f.cels.push(c);
            }
        }
    }
    if let Some(r) = ending_link(art) {
        let over = Btn::of(r, cursor, false) != Btn::Up;
        if let Some(mut t) = art.label(0, "Back To Main Menu", r.0 + 10, r.1 + r.3 - 4, false, 2.0)
        {
            t.colour = if over { [255; 3] } else { [0x80; 3] };
            f.texts.push(t);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hsl_matches_known_colours() {
        assert_eq!(hsl(0, 255, 128), [255, 1, 1]);
        assert_eq!(hsl(0, 0, 255), [255, 255, 255]);
        let [r, g, b] = hsl(0x97, 0x8a, 0x6b);
        assert!(b > g && g > r, "the Help gradient is blue: {r} {g} {b}");
    }

    #[test]
    fn help_buttons_follow_the_mode() {
        let h = HelpScreen::help(None);
        let b = help_buttons(&h);
        assert_eq!(b.len(), 3);
        assert_eq!(b[0].2, (525, 4, 80, BTN_H));
        assert_eq!(b[1].2, (190, 430, 120, BTN_H));
    }

    /// The text reader on the user's exe, when the install is there.
    #[test]
    fn exe_text_reads_the_help_strings() {
        let Ok(data) = DataDir::resolve(None) else {
            eprintln!("skip: no game data");
            return;
        };
        let Some(t) = ExeText::load(&data) else {
            eprintln!("skip: no reference exe");
            return;
        };
        assert_eq!(t.cstr(0x5a4724).as_deref(), Some("Page %d of 8"));
        assert_eq!(t.cstr(0x5a3440).as_deref(), Some("Next"));
        assert!(
            t.table(0x5e1698, 0)
                .is_some_and(|s| s.starts_with("STINKY"))
        );
    }
}
