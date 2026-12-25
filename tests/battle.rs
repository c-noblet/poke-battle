// Tests may panic: that is how they fail.
#![allow(missing_docs, clippy::unwrap_used, clippy::panic)]

use std::path::{Path, PathBuf};

use chrono::{NaiveDate, TimeZone, Utc};
use poke_battle::draw::{Draw, draw};
use poke_battle::inventory::Inventory;
use poke_battle::render::{Font, render};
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
fn gym_leader_keeps_name_and_type() {
    let dex = pokedex().unwrap();
    let rock: Vec<String> = allowed(&dex, Some(&RosterSpec::Type("rock".into())))
        .unwrap()
        .iter()
        .map(|s| s.display_name())
        .collect();
    for seed in 0..50 {
        let battle = drawn("Spr_DP_Roark_Gym Leader.png", "Pt_Dawn_Back.png", seed);
        assert_eq!(
            battle.caption,
            "You  are  challenged  by  Gym Leader  Roark!"
        );
        assert!(rock.contains(&battle.challenger.pokemon.name));
    }
}

#[test]
fn character_player_uses_their_team() {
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
fn every_roster_is_usable() {
    let dex = pokedex().unwrap();
    assert_eq!(dex.len(), 493);
    for character in Classifier::load().unwrap().characters().values() {
        allowed(&dex, Some(&character.roster)).unwrap();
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
fn every_challenger_caption_fits_and_renders() {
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
            let name = vec!["Christopher"; people.len()].join("  and  ");
            battle.caption = format!("You  are  challenged  by  {class}  {name}!");
        }
        for font in &fonts {
            font.wrap(&battle.caption)
                .unwrap_or_else(|e| panic!("{e:#}"));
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
