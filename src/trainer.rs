//! Turns a trainer sprite filename into a character or a generic trainer.
use std::collections::BTreeMap;

use anyhow::{Context, Result, bail};
use serde::Deserialize;

const CHARACTERS: &str = include_str!("../data/characters.toml");
const FIRST_NAMES: &str = include_str!("../data/first_names.toml");
const GENERIC_CLASSES: &str = include_str!("../data/generic_classes.txt");

/// What limits the Pokemon a character may own.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RosterSpec {
    /// Every Pokemon of one type.
    Type(String),
    /// The species of the in-game team.
    Team(Vec<String>),
    /// No fixed team in the games.
    Any(bool),
}

/// An entry of `data/characters.toml`.
#[derive(Debug, Clone, Deserialize)]
pub struct Character {
    /// Roster rule.
    #[serde(flatten)]
    pub roster: RosterSpec,
    /// Replaces a wrong class in the filename.
    pub title: Option<String>,
}

/// Gender of an invented first name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Gender {
    /// Female name list.
    Female,
    /// Male name list.
    Male,
}

/// Who a challenger sprite shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Trainer {
    /// Keeps a real name and a roster.
    Character {
        /// Class shown in the caption.
        title: String,
        /// Real name.
        name: String,
        /// Roster rule.
        roster: RosterSpec,
    },
    /// Gets invented first names and any Pokemon.
    Generic {
        /// Class shown in the caption.
        class: String,
        /// One entry per person on the sprite; `None` lets the draw pick.
        people: Vec<Option<Gender>>,
    },
}

#[derive(Deserialize)]
pub(crate) struct FirstNames {
    pub(crate) female: Vec<String>,
    pub(crate) male: Vec<String>,
}

/// The classification tables and name lists.
pub struct Classifier {
    characters: BTreeMap<String, Character>,
    classes: Vec<&'static str>,
    pub(crate) names: FirstNames,
}

impl Classifier {
    /// Loads the committed tables.
    pub fn load() -> Result<Self> {
        Ok(Self {
            characters: toml::from_str(CHARACTERS).context("data/characters.toml")?,
            classes: GENERIC_CLASSES.lines().collect(),
            names: toml::from_str(FIRST_NAMES).context("data/first_names.toml")?,
        })
    }

    /// Classifies a front sprite such as `Spr_DP_Roark_Gym Leader.png`.
    pub fn challenger(&self, file: &str) -> Result<Trainer> {
        let stem = file.strip_suffix(".png").context("not a png")?;
        let mut parts: Vec<&str> = stem.split('_').collect();
        if parts.len() < 3 || parts.first() != Some(&"Spr") {
            bail!("unexpected trainer filename: {file}");
        }
        parts.drain(..2);

        let first = parts.first().copied().unwrap_or_default();
        if let Some(character) = self.characters.get(first) {
            let title = match &character.title {
                Some(title) => title.clone(),
                None => title_of(&parts[1..]),
            };
            return Ok(Trainer::Character {
                title,
                name: first.to_owned(),
                roster: character.roster.clone(),
            });
        }
        self.generic(&parts)
            .with_context(|| format!("unclassified trainer: {file}"))
    }

    /// Roster rule of a back sprite such as `FRLG_Old_man_Back.png`.
    pub fn player(&self, file: &str) -> Result<RosterSpec> {
        let name = file
            .strip_suffix("_Back.png")
            .and_then(|stem| stem.split_once('_'))
            .map(|(_, name)| name.replace('_', " "))
            .with_context(|| format!("unexpected back filename: {file}"))?;
        let character = self
            .characters
            .get(&name)
            .with_context(|| format!("unclassified player: {file}"))?;
        Ok(character.roster.clone())
    }

    fn generic(&self, parts: &[&str]) -> Result<Trainer> {
        // Duos are written `__Twins` or `Twins_Duo`.
        let (words, duo) = match parts {
            ["", rest @ ..] => (rest.to_vec(), true),
            _ => match parts.iter().position(|p| p.starts_with("Duo")) {
                Some(at) => (parts[..at].to_vec(), true),
                None => (parts.to_vec(), false),
            },
        };

        let marker = words.iter().position(|w| matches!(*w, "F" | "M"));
        let gender = marker.map(|at| {
            if words[at] == "F" {
                Gender::Female
            } else {
                Gender::Male
            }
        });
        let name = words[..marker.unwrap_or(words.len())].join(" ");

        let (class, people) = match name.as_str() {
            "Rich Boy Trainer" => ("Rich Boy", vec![Some(Gender::Male)]),
            "WorkerIce" => ("Worker", vec![gender]),
            "Belle and Pa" | "Young Couple" | "Old Couple" => (
                name.as_str(),
                vec![Some(Gender::Female), Some(Gender::Male)],
            ),
            "Schoolgirls" => ("Schoolgirls", vec![Some(Gender::Female); 2]),
            "Double Team" | "Interviewer" => (name.as_str(), vec![None; 2]),
            class if self.classes.contains(&class) => {
                (class, vec![gender; if duo { 2 } else { 1 }])
            }
            _ => bail!("unknown class {name:?}"),
        };
        Ok(Trainer::Generic {
            class: class.to_owned(),
            people,
        })
    }
}

/// Normalises the class words that follow a character's name.
fn title_of(words: &[&str]) -> String {
    let words: Vec<&str> = words
        .iter()
        .copied()
        .filter(|w| !matches!(*w, "Pt" | "2" | "RS"))
        .collect();
    match words.join(" ").as_str() {
        "Gymm Leader" | "GymLeader" => "Gym Leader".to_owned(),
        "Teamm Aqua" => "Team Aqua".to_owned(),
        other => other.to_owned(),
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, reason = "baseline")]
mod tests {
    use super::*;
    use crate::roster::{allowed, pokedex};

    #[test]
    fn every_roster_is_usable() {
        let dex = pokedex().unwrap();
        assert_eq!(dex.len(), 493);
        for character in Classifier::load().unwrap().characters.values() {
            allowed(&dex, Some(&character.roster)).unwrap();
        }
    }
}
