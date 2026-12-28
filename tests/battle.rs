// Tests may panic: that is how they fail.
#![allow(missing_docs, clippy::unwrap_used, clippy::panic, reason = "baseline")]

use std::path::{Path, PathBuf};

use chrono::{NaiveDate, TimeZone, Utc};
use poke_battle::draw::{CaptionStyle, Draw, draw};
use poke_battle::inventory::Inventory;
use poke_battle::render::{Font, caption, caption_width, render};
use poke_battle::roster::{allowed, pokedex};
use poke_battle::store;
use poke_battle::trainer::{Classifier, Gender, RosterSpec, Trainer};
use rand::{SeedableRng, rngs::StdRng};

/// The private sprites, when present. CI without the secret skips those tests.
fn assets() -> Option<PathBuf> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets");
    if dir.join("trainers-front").is_dir() {
        return Some(dir);
    }
    eprintln!("skipped: no assets folder");
    None
}

fn date() -> NaiveDate {
    NaiveDate::from_ymd_opt(2026, 12, 25).unwrap()
}

fn inventory(front: &str, back: &str) -> Inventory {
    let sprites = |prefix: &str| {
        let mut files: Vec<String> = (1..=493)
            .flat_map(|id| {
                [
                    format!("{prefix}{id:03}.png"),
                    format!("{prefix}{id:03}_s.png"),
                ]
            })
            .collect();
        files.sort();
        files
    };
    Inventory {
        stadiums: vec!["bg-gen4.png".into()],
        trainers_front: vec![front.into()],
        trainers_back: vec![back.into()],
        pokemon_front: sprites("Spr_DP_"),
        pokemon_back: sprites("Spr_b_DP_"),
    }
}

fn drawn(front: &str, back: &str, seed: u64) -> Draw {
    draw(
        date(),
        &inventory(front, back),
        &pokedex().unwrap(),
        &Classifier::load().unwrap(),
        &mut StdRng::seed_from_u64(seed),
    )
    .unwrap()
}

#[test]
fn leader_keeps_name_and_type() {
    let dex = pokedex().unwrap();
    let rock: Vec<String> = allowed(&dex, Some(&RosterSpec::Type("rock".into())))
        .unwrap()
        .iter()
        .map(|s| s.display_name())
        .collect();
    for seed in 0..50 {
        let battle = drawn("Spr_DP_Roark_Gym Leader.png", "Pt_Dawn_Back.png", seed);
        assert_eq!(battle.challenger_name, "Gym Leader Roark");
        assert!(rock.contains(&battle.challenger.pokemon.name));
    }
}

#[test]
fn player_uses_their_team() {
    for seed in 0..50 {
        let battle = drawn("Spr_DP_Lass_F.png", "DP_Buck_Back.png", seed);
        assert_eq!(battle.player.pokemon.name, "Claydol");
    }
}

#[test]
fn shiny_sprite_stays_on_its_own_side() {
    let mut shiny_backs = 0;
    for seed in 0..40_000 {
        let battle = drawn("Spr_DP_Lass_F.png", "DP_Buck_Back.png", seed);
        for side in [&battle.player, &battle.challenger] {
            assert_eq!(side.pokemon.sprite.ends_with("_s.png"), side.pokemon.shiny);
        }
        assert!(battle.player.pokemon.sprite.starts_with("pkmns-back/"));
        assert!(battle.challenger.pokemon.sprite.starts_with("pkmns-front/"));
        shiny_backs += u32::from(battle.player.pokemon.shiny);
    }
    assert!((1..20).contains(&shiny_backs), "{shiny_backs}");
}

#[test]
fn messy_filenames_are_understood() {
    let classifier = Classifier::load().unwrap();
    let title = |file: &str| match classifier.challenger(file).unwrap() {
        Trainer::Character { title, name, .. } => format!("{title} {name}"),
        Trainer::Generic { class, .. } => class,
    };
    assert_eq!(title("Spr_E_Roxanne_Gymm Leader.png"), "Gym Leader Roxanne");
    assert_eq!(title("Spr_E_Shelly_Teamm Aqua.png"), "Team Aqua Shelly");
    assert_eq!(title("Spr_E_Sidney_Gym Leader.png"), "Elite Four Sidney");
    assert_eq!(title("Spr_DP_Cynthia_Champion_Pt.png"), "Champion Cynthia");
    assert_eq!(title("Spr_E_Rich_Boy_Trainer.png"), "Rich Boy");
    assert_eq!(
        classifier.challenger("Spr_B2W2_Backers_Duo2.png").unwrap(),
        Trainer::Generic {
            class: "Backers".into(),
            people: vec![None, None]
        }
    );
    assert_eq!(
        classifier.challenger("Spr_B2W2_Clerk_M_B.png").unwrap(),
        Trainer::Generic {
            class: "Clerk".into(),
            people: vec![Some(Gender::Male)]
        }
    );
    assert!(
        classifier
            .challenger("Spr_DP_Nobody_Hall Matron.png")
            .is_err()
    );
}

#[test]
fn caption_is_uppercase_and_spaced() {
    assert_eq!(
        caption(CaptionStyle::Challenged, "Gym Leader Roark"),
        "You  are  challenged  by  GYM  LEADER  ROARK!"
    );
    assert_eq!(
        caption(CaptionStyle::Battle, "Gym Leader Roark"),
        "GYM  LEADER  ROARK  would  like  to  battle!"
    );
}

#[test]
fn battle_caption_puts_the_name_first() {
    let Some(white) = font("pokedex-white") else {
        return;
    };
    assert_eq!(
        white
            .caption_lines(CaptionStyle::Battle, "Trainer Ethan", caption_width(526))
            .unwrap(),
        ["TRAINER  ETHAN", "would  like  to  battle!"]
    );
    assert_eq!(
        white
            .caption_lines(CaptionStyle::Battle, "Trainer Ethan", caption_width(438))
            .unwrap(),
        ["TRAINER  ETHAN", "would  like  to  battle!"]
    );
}

#[test]
fn both_caption_styles_are_drawn() {
    let styles: Vec<CaptionStyle> = (0..60)
        .map(|seed| drawn("Spr_DP_Lass_F.png", "DP_Buck_Back.png", seed).caption_style)
        .collect();
    assert!(styles.contains(&CaptionStyle::Challenged));
    assert!(styles.contains(&CaptionStyle::Battle));
}

#[test]
fn draws_without_a_caption_style_keep_the_first() {
    let frozen = Path::new(env!("CARGO_MANIFEST_DIR")).join("draws/2026-12-25.json");
    let draw: Draw = serde_json::from_str(&std::fs::read_to_string(frozen).unwrap()).unwrap();
    assert_eq!(draw.caption_style, CaptionStyle::Challenged);
}

fn font(name: &str) -> Option<Font> {
    let dir = assets()?.join("font");
    Some(Font::load(&dir, name).unwrap())
}

#[test]
fn name_line_uses_the_image_width() {
    let Some(white) = font("pokedex-white") else {
        return;
    };
    // The gen3 background is 438 px wide, scaled by 1.2.
    let gen3 = caption_width(526);
    assert_eq!(gen3, 476);
    assert_eq!(
        white
            .caption_lines(CaptionStyle::Challenged, "Trainer Ethan", gen3)
            .unwrap(),
        ["You  are  challenged  by", "TRAINER  ETHAN!"]
    );
    // Gen4 and gen5 backgrounds are 438 px wide.
    let gen4 = caption_width(438);
    assert_eq!(gen4, 388);
    assert_eq!(
        white
            .caption_lines(CaptionStyle::Challenged, "Trainer Ethan", gen4)
            .unwrap(),
        ["You  are  challenged  by", "TRAINER  ETHAN!"]
    );
}

#[test]
fn long_names_stay_in_the_box() {
    let Some(black) = font("pokedex-black") else {
        return;
    };
    for width in [caption_width(438), caption_width(526)] {
        for name in [
            "Young Couple Jacqueline and Jacqueline",
            "Schoolgirls Jacqueline and Jacqueline",
            "Interviewer Jacqueline and Jacqueline",
        ] {
            for style in [CaptionStyle::Challenged, CaptionStyle::Battle] {
                let lines = black.caption_lines(style, name, width).unwrap();
                assert!(lines.len() <= 2, "{lines:?}");
                for line in &lines {
                    assert!(black.width(line).unwrap() <= width, "{line:?}");
                }
            }
        }
    }
}

#[test]
fn every_trainer_file_is_classified() {
    let Some(assets) = assets() else { return };
    let classifier = Classifier::load().unwrap();
    let inventory = Inventory::scan(&assets).unwrap();
    for file in &inventory.trainers_front {
        classifier
            .challenger(file)
            .unwrap_or_else(|e| panic!("{e:#}"));
    }
    for file in &inventory.trainers_back {
        classifier.player(file).unwrap_or_else(|e| panic!("{e:#}"));
    }
}

#[test]
fn every_caption_fits() {
    let Some(assets) = assets() else { return };
    let real = Inventory::scan(&assets).unwrap();
    let (dex, classifier) = (pokedex().unwrap(), Classifier::load().unwrap());
    let fonts = ["pokedex-black", "pokedex-white"]
        .map(|name| Font::load(&assets.join("font"), name).unwrap());
    for (seed, front) in (0..).zip(&real.trainers_front) {
        let mut only = real.clone();
        only.trainers_front = vec![front.clone()];
        let mut rng = StdRng::seed_from_u64(seed);
        let mut battle = draw(date(), &only, &dex, &classifier, &mut rng).unwrap();
        // Worst case: the widest names the generic lists can produce.
        if let Trainer::Generic { class, people } = classifier.challenger(front).unwrap() {
            let name = vec!["Christopher"; people.len()].join(" and ");
            battle.challenger_name = format!("{class} {name}");
        }
        for font in &fonts {
            for width in [caption_width(438), caption_width(526)] {
                for style in [CaptionStyle::Challenged, CaptionStyle::Battle] {
                    font.caption_lines(style, &battle.challenger_name, width)
                        .unwrap_or_else(|e| panic!("{e:#}"));
                }
            }
        }
        render(&assets, &battle).unwrap();
    }
}

#[test]
fn day_changes_at_paris_midnight() {
    let at = |h| store::paris_date(Utc.with_ymd_and_hms(2026, 7, 1, h, 5, 0).unwrap());
    assert_eq!(at(21).to_string(), "2026-07-01");
    assert_eq!(at(22).to_string(), "2026-07-02");
}

#[test]
fn a_written_draw_is_never_rewritten() {
    let dir = std::env::temp_dir().join(format!("poke-battle-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let first = drawn("Spr_DP_Lass_F.png", "DP_Buck_Back.png", 1);
    let second = drawn("Spr_DP_Lass_F.png", "DP_Buck_Back.png", 2);
    assert!(store::write_once(&dir, &first).unwrap());
    assert!(!store::write_once(&dir, &second).unwrap());
    assert_eq!(store::load_all(&dir).unwrap(), vec![first]);
    std::fs::remove_dir_all(&dir).unwrap();
}
