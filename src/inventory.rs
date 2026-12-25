//! Lists the sprites available in the assets folder.
use std::path::Path;

use anyhow::{Context, Result, ensure};

/// Folder names inside the assets directory.
pub mod dirs {
    /// Backgrounds.
    pub const STADIUMS: &str = "stadiums";
    /// Challenger sprites.
    pub const TRAINERS_FRONT: &str = "trainers-front";
    /// Player sprites.
    pub const TRAINERS_BACK: &str = "trainers-back";
    /// Pokemon seen from the front.
    pub const POKEMON_FRONT: &str = "pkmns-front/4g";
    /// Pokemon seen from behind.
    pub const POKEMON_BACK: &str = "pkmns-back/4g";
    /// Bitmap fonts.
    pub const FONT: &str = "font";
}

/// Sorted file names of each sprite folder.
#[derive(Debug, Clone, Default)]
pub struct Inventory {
    /// Backgrounds.
    pub stadiums: Vec<String>,
    /// Challenger sprites.
    pub trainers_front: Vec<String>,
    /// Player sprites.
    pub trainers_back: Vec<String>,
    /// Front Pokemon sprites.
    pub pokemon_front: Vec<String>,
    /// Back Pokemon sprites.
    pub pokemon_back: Vec<String>,
}

impl Inventory {
    /// Reads every folder under `assets`.
    pub fn scan(assets: &Path) -> Result<Self> {
        Ok(Self {
            stadiums: pngs(&assets.join(dirs::STADIUMS))?,
            trainers_front: pngs(&assets.join(dirs::TRAINERS_FRONT))?,
            trainers_back: pngs(&assets.join(dirs::TRAINERS_BACK))?,
            pokemon_front: pngs(&assets.join(dirs::POKEMON_FRONT))?,
            pokemon_back: pngs(&assets.join(dirs::POKEMON_BACK))?,
        })
    }
}

fn pngs(dir: &Path) -> Result<Vec<String>> {
    let mut names = Vec::new();
    for entry in std::fs::read_dir(dir).with_context(|| format!("reading {}", dir.display()))? {
        let name = entry?
            .file_name()
            .into_string()
            .ok()
            .context("non UTF-8 file name")?;
        if name.ends_with(".png") {
            names.push(name);
        }
    }
    ensure!(!names.is_empty(), "no png in {}", dir.display());
    names.sort();
    Ok(names)
}
