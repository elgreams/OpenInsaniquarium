//! The title, Help/Instructions, story and ending screens render from the
//! game data (skipped without it). `RENDER_OUT=1` writes each to
//! `target/screen-*.png`.

use insaniquarium_app::assets::GameImages;
use insaniquarium_app::render::render;
use insaniquarium_app::scene;
use insaniquarium_app::screens::{self, ScreenArt};
use insaniquarium_sim::game::{Game, Screen};
use insaniquarium_sim::profile::Profile;
use insaniquarium_sim::screens::{HelpScreen, InterludeScreen, StoryScreen, TitleScreen};
use sexy_core::data_dir::test_data_dir;
use sexy_core::rand::MtRand;
use sexy_core::resources::Manifest;

#[test]
fn renders_the_screens() {
    let Some(data) = test_data_dir() else { return };
    let src = std::fs::read_to_string(data.join("properties/resources.xml")).unwrap();
    let manifest = Manifest::parse(&src).unwrap();
    let images = GameImages::load(&data, &manifest).unwrap();
    let sheets = scene::sheets(&images, &manifest);
    let mut art = ScreenArt::load(&data);

    let profile = Profile {
        story_pages: (1 << 0) | (1 << 7),
        ..Profile::default()
    };
    let mut game = Game::title(profile.clone());
    let mut title = TitleScreen::default();
    for _ in 0..40 {
        title.update(0.5, false, 640);
    }
    let mut help = HelpScreen::help(None);
    help.next();
    let ending = InterludeScreen {
        counter: 500,
        ..InterludeScreen::new(vec![0, 3])
    };
    let screens = [
        ("title", Screen::Title(title)),
        (
            "instructions",
            Screen::Help(Box::new(HelpScreen::instructions(
                MtRand::new(1),
                MtRand::new(2),
            ))),
        ),
        ("help1", Screen::Help(Box::new(HelpScreen::help(None)))),
        ("help2", Screen::Help(Box::new(help))),
        (
            "story",
            Screen::Story(StoryScreen::new(&profile, Some(7), 0)),
        ),
        ("ending", Screen::Interlude(Box::new(ending.clone()))),
        (
            "ending2",
            Screen::Interlude(Box::new(InterludeScreen {
                counter: 1400,
                ..ending
            })),
        ),
    ];
    for (name, screen) in screens {
        game.screen = screen;
        let frame = screens::frame(&game, None, false, &mut art, &images, &sheets).expect(name);
        assert!(
            !frame.cels.is_empty() || !frame.texts.is_empty(),
            "{name} draws"
        );
        let img = render(&frame, &sheets);
        assert_eq!((img.width, img.height), (640, 480));
        if std::env::var_os("RENDER_OUT").is_some() {
            let out = format!(
                "{}/../../target/screen-{name}.png",
                env!("CARGO_MANIFEST_DIR")
            );
            image::save_buffer(
                out,
                img.as_bytes(),
                img.width,
                img.height,
                image::ExtendedColorType::Rgba8,
            )
            .unwrap();
        }
    }
    game.screen = Screen::Menu(Default::default());
    assert!(screens::frame(&game, None, false, &mut art, &images, &sheets).is_none());
}

/// Help pages 1–8 against the original's screenshots
/// (`traces/frames/help_01/p<N>.png`, `help-screen.md`). Bubbles, the
/// shimmering text phase and the animated icons differ frame to frame, so
/// the bubble/text areas are compared region by region with a budget, and
/// the frame, squares and buttons must match. Skips without the frames.
#[test]
fn help_pages_match_original() {
    use insaniquarium_app::framediff;
    let Some(data) = test_data_dir() else { return };
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../traces/frames/help_01");
    if !dir.join("p1.png").exists() {
        eprintln!("skip: no help_01 frames");
        return;
    }
    let src = std::fs::read_to_string(data.join("properties/resources.xml")).unwrap();
    let manifest = Manifest::parse(&src).unwrap();
    let images = GameImages::load(&data, &manifest).unwrap();
    let sheets = scene::sheets(&images, &manifest);
    let mut art = ScreenArt::load(&data);
    let mut game = Game::title(Profile::default());
    let mut help = HelpScreen::help(None);
    let mut worst = Vec::new();
    // The counter phase (mod 200) each screenshot's row-text shimmer fits
    // (`help-screen.md#page-1-the-basics`); page 8's fits the wobble.
    let phase = [73, 156, 11, 59, 113, 172, 21, 73];
    for page in 1..=8 {
        help.counter = phase[page - 1];
        game.screen = Screen::Help(Box::new(help.clone()));
        let frame = screens::frame(&game, None, false, &mut art, &images, &sheets).unwrap();
        let ours = render(&frame, &sheets);
        let orig = framediff::load_png(&dir.join(format!("p{page}.png"))).unwrap();
        let report = framediff::compare(&ours, &orig, |_, _| false);
        eprintln!("p{page}: {}", report.summary());
        if std::env::var_os("RENDER_OUT").is_some() {
            let out = format!(
                "{}/../../target/help-p{page}-sheet.png",
                env!("CARGO_MANIFEST_DIR")
            );
            framediff::save_png(
                &framediff::sheet(&ours, &orig, &report),
                std::path::Path::new(&out),
            )
            .unwrap();
        }
        worst.push((page, report.bad));
        help.next();
    }
    // Bubbles and the text shimmer's phase leave a few percent.
    for (page, bad) in worst {
        assert!(
            bad < 0.05,
            "help page {page}: {:.1}% pixels differ",
            bad * 100.0
        );
    }
}

/// The ending against `traces/frames/ending_01` (`story-screens.md#interlude-the-ending`).
/// The capture has no state, so each frame's counter was fitted (set
/// `ENDING_FIT=1` to rescan) and the lost pets read off the portraits:
/// Niko..Clyde, Vert, Meryl, Wadsworth, Seymour, Shrapnel, Gumbo (11, so
/// no comment). The frames from b_t40 on are the same frozen frame (the
/// CE window took focus). Bubbles aren't drawn, so a few percent differ.
#[test]
fn ending_matches_original() {
    use insaniquarium_app::framediff;
    let Some(data) = test_data_dir() else { return };
    let dir =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../traces/frames/ending_01");
    if !dir.join("b_t40.png").exists() {
        eprintln!("skip: no ending_01 frames");
        return;
    }
    let src = std::fs::read_to_string(data.join("properties/resources.xml")).unwrap();
    let manifest = Manifest::parse(&src).unwrap();
    let images = GameImages::load(&data, &manifest).unwrap();
    let sheets = scene::sheets(&images, &manifest);
    let mut art = ScreenArt::load(&data);
    let mut game = Game::title(Profile {
        pets: [true; 24],
        ..Profile::default()
    });
    let lost = vec![1, 2, 3, 4, 5, 6, 8, 9, 10, 11, 12];
    let fit = std::env::var_os("ENDING_FIT").is_some();
    // (frame, fitted counter)
    let frames = [
        ("b_t05", 224),
        ("b_t10", 412),
        ("b_t15", 601),
        ("b_t20", 790),
        ("b_t30", 1158),
        ("b_t40", 1285),
    ];
    let mut render_at = |counter: i32| {
        let mut s = InterludeScreen::new(lost.clone());
        // The fade as Update leaves it after `counter` ticks.
        for _ in 0..counter {
            s.fade += 0.01;
            if s.fade >= 1.0 {
                s.fade = -1.0;
            }
        }
        s.counter = counter;
        game.screen = Screen::Interlude(Box::new(s));
        let frame = screens::frame(&game, None, false, &mut art, &images, &sheets).unwrap();
        render(&frame, &sheets)
    };
    // b_t40 has the CE Lua window over the bottom bar's left side.
    let mut results = Vec::new();
    for (name, counter) in frames {
        let orig = framediff::load_png(&dir.join(format!("{name}.png"))).unwrap();
        let masked = name == "b_t40";
        let cmp = |ours: &_| framediff::compare(ours, &orig, |x, y| masked && y >= 440 && x < 485);
        let counter = if fit {
            let coarse = (0..1500)
                .step_by(5)
                .min_by_key(|&c| (cmp(&render_at(c)).bad * 1e6) as i64)
                .unwrap();
            let best = (coarse - 5..=coarse + 5)
                .min_by_key(|&c| (cmp(&render_at(c)).bad * 1e6) as i64)
                .unwrap();
            eprintln!("fit {name}: {best}");
            best
        } else {
            counter
        };
        let ours = render_at(counter);
        let report = cmp(&ours);
        eprintln!("{name} @ {counter}: {}", report.summary());
        if std::env::var_os("RENDER_OUT").is_some() {
            let out = format!(
                "{}/../../target/ending-{name}-sheet.png",
                env!("CARGO_MANIFEST_DIR")
            );
            framediff::save_png(
                &framediff::sheet(&ours, &orig, &report),
                std::path::Path::new(&out),
            )
            .unwrap();
        }
        results.push((name, counter, report.bad));
    }
    // Bubbles and the link's antialiasing leave under 1%.
    for (name, counter, bad) in results {
        assert!(
            bad < 0.015,
            "ending {name} at counter {counter}: {:.1}% pixels differ",
            bad * 100.0
        );
    }
}
