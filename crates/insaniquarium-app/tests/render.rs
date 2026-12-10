//! CPU rendering of a tank frame from the game data (skipped without it).
//! Set `RENDER_OUT=1` to also write the frame to `target/render-test.png`.

use insaniquarium_app::assets::GameImages;
use insaniquarium_app::render::render;
use insaniquarium_app::scene::{self, Fonts};
use insaniquarium_sim::game::{Game, Screen};
use insaniquarium_sim::profile::Profile;
use sexy_core::data_dir::test_data_dir;
use sexy_core::rand::MtRand;
use sexy_core::resources::Manifest;

#[test]
fn renders_tank_1_2() {
    let Some(data) = test_data_dir() else { return };
    let src = std::fs::read_to_string(data.join("properties/resources.xml")).unwrap();
    let manifest = Manifest::parse(&src).unwrap();
    let images = GameImages::load(&data, &manifest).unwrap();
    let sheets = scene::sheets(&images, &manifest);
    let mut fonts = Fonts::load(&data);

    // As the tank binary does with `--seed 1234 --level 2`.
    let mut global = MtRand::new(1234);
    let app_rng = MtRand::new(global.next_u31());
    let mut profile = Profile::default();
    profile.finish_level(1, 1);
    let mut game = Game::new(profile, app_rng, global);
    for _ in 0..100 {
        game.step_tank(&[]);
    }
    let Screen::Tank(b) = &game.screen else {
        panic!("not in the tank")
    };
    assert_eq!((b.tank, b.level), (1, 2));

    let frame = scene::frame(&game, None, false, &mut fonts, &images);
    assert!(!frame.cels.is_empty());
    assert!(!frame.texts.is_empty(), "money and prices are drawn");
    let img = render(&frame, &sheets);
    assert_eq!((img.width, img.height), (640, 480));
    let p = img.pixels[(240 * 640 + 320) as usize];
    assert_ne!(&p[..3], &[0, 0, 0], "backdrop drawn");

    // Same state, same frame (the font cache is warm the second time).
    let again = render(
        &scene::frame(&game, None, false, &mut fonts, &images),
        &sheets,
    );
    assert_eq!(img.as_bytes(), again.as_bytes());

    if std::env::var_os("RENDER_OUT").is_some() {
        let out = concat!(env!("CARGO_MANIFEST_DIR"), "/../../target/render-test.png");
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

/// 5-1: the boss (with its health bar) and a mini are drawn, and losing
/// every pet opens the all-pets-died dialog. `RENDER_OUT=1` writes the
/// boss frame to `target/render-boss.png`.
#[test]
fn renders_boss_and_minis() {
    let Some(data) = test_data_dir() else { return };
    let src = std::fs::read_to_string(data.join("properties/resources.xml")).unwrap();
    let manifest = Manifest::parse(&src).unwrap();
    let images = GameImages::load(&data, &manifest).unwrap();
    let sheets = scene::sheets(&images, &manifest);
    let mut fonts = Fonts::load(&data);

    let mut profile = Profile::default();
    (profile.tank, profile.level) = (5, 1);
    profile.pets[..19].fill(true);
    let mut game = Game::new(profile, MtRand::new(7), MtRand::new(8));
    game.last_level = (5, 1);
    // Countdown 300, the warp, then the first mini 75 ticks later.
    for _ in 0..450 {
        game.step_tank(&[]);
    }
    let Screen::Tank(b) = &game.screen else {
        panic!("not in the tank")
    };
    assert_eq!((b.tank, b.level), (5, 1));
    assert!(b.boss.is_some() && !b.minis.is_empty());

    let frame = scene::frame(&game, None, false, &mut fonts, &images);
    for sheet in ["IMAGE_BOSS", "IMAGE_MINISYLV", "IMAGE_HEALTHBAR"] {
        assert!(frame.cels.iter().any(|c| c.sheet == sheet), "{sheet} drawn");
        assert!(sheets.contains_key(sheet), "{sheet} loaded");
    }
    let img = render(&frame, &sheets);
    if std::env::var_os("RENDER_OUT").is_some() {
        let out = concat!(env!("CARGO_MANIFEST_DIR"), "/../../target/render-boss.png");
        image::save_buffer(
            out,
            img.as_bytes(),
            img.width,
            img.height,
            image::ExtendedColorType::Rgba8,
        )
        .unwrap();
    }

    // Every pet gone: GAME OVER, "All of your pets have died!".
    let Screen::Tank(b) = &mut game.screen else {
        unreachable!()
    };
    b.pets.clear();
    b.fish_pets.clear();
    game.step_tank(&[]);
    assert_eq!(
        game.board().unwrap().dialog,
        Some(insaniquarium_sim::board::Dialog::AllPetsDied)
    );
    scene::frame(&game, None, false, &mut fonts, &images);
    assert!(fonts.dialog_button().is_some(), "dialog rendered");
}

/// The menu's profile layers render, and their hit rects line up with
/// what's drawn. `RENDER_OUT=1` writes them to `target/profile-*.png`.
#[test]
fn renders_profile_dialogs() {
    use insaniquarium_app::menus::{Btn, Layer, MenuArt, ProfileDialog, Welcome};
    use insaniquarium_app::saves::{CREATE_ROW, Notice};
    let Some(data) = test_data_dir() else { return };
    let src = std::fs::read_to_string(data.join("properties/resources.xml")).unwrap();
    let manifest = Manifest::parse(&src).unwrap();
    let images = GameImages::load(&data, &manifest).unwrap();
    let mut art = MenuArt::load(&data);

    let welcome = Welcome {
        name: "Ann Bonny".into(),
        back: true,
        adventure: "Adventure",
        new_player: false,
        link_over: false,
    };
    let rows = vec![CREATE_ROW.to_owned(), "Ann Bonny".into(), "Bea".into()];
    let layers = [
        (
            "menu",
            Layer::Menu {
                hot: None,
                who: Some(welcome),
            },
        ),
        (
            "newuser",
            Layer::NewUser {
                text: "Ann".into(),
                hot: Some((0, Btn::Over)),
            },
        ),
        (
            "notice",
            Layer::Notice {
                notice: Notice::NameConflict,
                hot: Btn::Up,
            },
        ),
        (
            "who",
            Layer::WhoAreYou {
                rows: rows.clone(),
                selected: 1,
                hot: None,
            },
        ),
    ];
    for (name, l) in &layers {
        let (img, (x, y)) = art.layer(&images, l).expect(name);
        assert!(x >= 0 && y >= 0, "{name} on screen");
        assert!(x + img.width as i32 <= 640 && y + img.height as i32 <= 480);
        if std::env::var_os("RENDER_OUT").is_some() {
            let out = format!(
                "{}/../../target/profile-{name}.png",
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
    let g = art
        .profile_geom(&images, ProfileDialog::WhoAreYou { rows: rows.len() })
        .unwrap();
    assert_eq!(g.rows.len(), 3);
    let r = g.screen(g.rows[2]);
    assert_eq!(g.row_at((r.0 + 5, r.1 + 2)), Some(2));
    let ok = g.screen(g.buttons[0]);
    assert_eq!(g.button_at((ok.0 + 5, ok.1 + 5)), Some(0));
    assert!(art.link_rect().is_some());
}
