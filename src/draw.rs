//! The random choices that define a battle.
use anyhow::{Context, Result};
use chrono::NaiveDate;
use rand::{Rng, RngExt, seq::IndexedRandom};
use serde::{Deserialize, Serialize};

use crate::inventory::{Inventory, dirs};
use crate::roster::{Species, allowed};
use crate::trainer::{Classifier, Gender, RosterSpec, Trainer};

/// One chance in this many for a Pokemon to be shiny.
const SHINY_ODDS: u32 = 8192;

/// A trainer's Pokemon as drawn.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pokemon {
    /// Display name.
    pub name: String,
    /// Sprite path relative to the assets folder.
    pub sprite: String,
    /// Rare colour variant.
    pub shiny: bool,
}

/// One side of the battle.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Side {
    /// Trainer sprite path relative to the assets folder.
    pub trainer: String,
    /// The trainer's Pokemon.
    pub pokemon: Pokemon,
}

/// The two-line sentence written on the image.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CaptionStyle {
    /// "You are challenged by" / "CLASS NAME!"
    #[default]
    Challenged,
    /// "CLASS NAME" / "would like to battle!"
    Battle,
}

/// Everything needed to render the battle of a day.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Draw {
    /// Calendar day in Europe/Paris.
    pub date: NaiveDate,
    /// Background path relative to the assets folder.
    pub stadium: String,
    /// Trainer seen from behind.
    pub player: Side,
    /// Trainer seen from the front.
    pub challenger: Side,
    /// Challenger class and name.
    pub challenger_name: String,
    /// Wording of the caption. Draws written before this field used `Challenged`.
    #[serde(default)]
    pub caption_style: CaptionStyle,
}

/// Draws the battle for `date`. All randomness comes from `rng`.
pub fn draw(
    date: NaiveDate,
    inventory: &Inventory,
    dex: &[Species],
    classifier: &Classifier,
    rng: &mut impl Rng,
) -> Result<Draw> {
    let stadium = pick(&inventory.stadiums, rng)?;
    let front = pick(&inventory.trainers_front, rng)?;
    let back = pick(&inventory.trainers_back, rng)?;

    let (title, name, front_spec) = identify(classifier.challenger(front)?, classifier, rng)?;
    let back_spec = classifier.player(back)?;
    let challenger_name = format!("{title} {name}");
    let caption_style = if rng.random_bool(0.5) {
        CaptionStyle::Battle
    } else {
        CaptionStyle::Challenged
    };

    Ok(Draw {
        date,
        stadium: format!("{}/{stadium}", dirs::STADIUMS),
        challenger: Side {
            trainer: format!("{}/{front}", dirs::TRAINERS_FRONT),
            pokemon: pokemon(
                &allowed(dex, front_spec.as_ref())?,
                &inventory.pokemon_front,
                (dirs::POKEMON_FRONT, "Spr_DP_"),
                rng,
            )?,
        },
        player: Side {
            trainer: format!("{}/{back}", dirs::TRAINERS_BACK),
            pokemon: pokemon(
                &allowed(dex, Some(&back_spec))?,
                &inventory.pokemon_back,
                (dirs::POKEMON_BACK, "Spr_b_DP_"),
                rng,
            )?,
        },
        challenger_name,
        caption_style,
    })
}

fn pick<'a, T>(items: &'a [T], rng: &mut impl Rng) -> Result<&'a T> {
    items.choose(rng).context("nothing to pick from")
}

fn identify(
    trainer: Trainer,
    classifier: &Classifier,
    rng: &mut impl Rng,
) -> Result<(String, String, Option<RosterSpec>)> {
    match trainer {
        Trainer::Character {
            title,
            name,
            roster,
        } => Ok((title, name, Some(roster))),
        Trainer::Generic { class, people } => {
            let names = &classifier.names;
            let mut chosen: Vec<&str> = Vec::new();
            for gender in people {
                let gender = gender.unwrap_or_else(|| {
                    if rng.random_bool(0.5) {
                        Gender::Female
                    } else {
                        Gender::Male
                    }
                });
                let list = match gender {
                    Gender::Female => &names.female,
                    Gender::Male => &names.male,
                };
                let free: Vec<&String> = list
                    .iter()
                    .filter(|n| !chosen.contains(&n.as_str()))
                    .collect();
                chosen.push(pick(&free, rng)?);
            }
            Ok((class, chosen.join(" and "), None))
        }
    }
}

/// Picks a species, then its gender variant if any, then rolls for shiny.
fn pokemon(
    roster: &[&Species],
    files: &[String],
    (dir, prefix): (&str, &str),
    rng: &mut impl Rng,
) -> Result<Pokemon> {
    let species = *pick(roster, rng)?;
    let stem = format!("{prefix}{:03}", species.id);
    let variants: Vec<String> = ["", "_f", "_m"]
        .iter()
        .map(|suffix| format!("{stem}{suffix}"))
        .filter(|v| files.binary_search(&format!("{v}.png")).is_ok())
        .collect();
    let variant = pick(&variants, rng).with_context(|| format!("no sprite for {stem}"))?;

    let shiny = rng.random_ratio(1, SHINY_ODDS);
    let file = format!("{variant}{}.png", if shiny { "_s" } else { "" });
    files
        .binary_search(&file)
        .ok()
        .with_context(|| format!("missing sprite {file}"))?;

    Ok(Pokemon {
        name: species.display_name(),
        sprite: format!("{dir}/{file}"),
        shiny,
    })
}
