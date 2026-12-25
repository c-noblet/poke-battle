//! Species data and the Pokemon each roster allows.
use anyhow::{Context, Result, ensure};
use serde::Deserialize;

use crate::trainer::RosterSpec;

const POKEDEX: &str = include_str!("../data/pokemon.json");

/// A species of generations 1 to 4, with its generation 4 types.
#[derive(Debug, Clone, Deserialize)]
pub struct Species {
    /// National dex number.
    pub id: u16,
    /// PokeAPI slug.
    pub name: String,
    /// One or two types.
    pub types: Vec<String>,
}

impl Species {
    /// Human readable name, e.g. `mr-mime` as `Mr Mime`.
    pub fn display_name(&self) -> String {
        match self.name.as_str() {
            "nidoran-f" => "Nidoran♀".to_owned(),
            "nidoran-m" => "Nidoran♂".to_owned(),
            "ho-oh" => "Ho-Oh".to_owned(),
            "porygon-z" => "Porygon-Z".to_owned(),
            "mr-mime" => "Mr. Mime".to_owned(),
            "mime-jr" => "Mime Jr.".to_owned(),
            name => {
                let mut chars = name.chars();
                chars
                    .next()
                    .map(|c| c.to_uppercase().chain(chars).collect())
                    .unwrap_or_default()
            }
        }
    }
}

/// The committed species list.
pub fn pokedex() -> Result<Vec<Species>> {
    serde_json::from_str(POKEDEX).context("data/pokemon.json")
}

/// Species a roster allows; `None` means any.
pub fn allowed<'a>(dex: &'a [Species], spec: Option<&RosterSpec>) -> Result<Vec<&'a Species>> {
    let found: Vec<&Species> = match spec {
        None | Some(RosterSpec::Any(_)) => dex.iter().collect(),
        Some(RosterSpec::Type(kind)) => dex.iter().filter(|s| s.types.contains(kind)).collect(),
        Some(RosterSpec::Team(names)) => names
            .iter()
            .map(|name| {
                dex.iter()
                    .find(|s| &s.name == name)
                    .with_context(|| format!("unknown species {name}"))
            })
            .collect::<Result<_>>()?,
    };
    ensure!(!found.is_empty(), "empty roster: {spec:?}");
    Ok(found)
}
