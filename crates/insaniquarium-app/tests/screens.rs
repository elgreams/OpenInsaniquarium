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
    game.screen = Screen::PreviewEnd;
    assert!(screens::frame(&game, None, false, &mut art, &images, &sheets).is_none());
}
