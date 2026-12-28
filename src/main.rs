//! `poke-battle draw` records today's battle, `poke-battle build` publishes the site.
use std::path::Path;

use anyhow::{Context, Result, bail};
use chrono::{NaiveDate, Utc};
use poke_battle::{draw, inventory::Inventory, roster, site, store, trainer::Classifier};

const USAGE: &str = "usage: poke-battle draw [YYYY-MM-DD] | build [OUT_DIR]";
const ASSETS: &str = "assets";
const DRAWS: &str = "draws";

#[allow(clippy::print_stdout, reason = "baseline")] // Command line feedback is the point of the binary.
fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let (assets, draws) = (Path::new(ASSETS), Path::new(DRAWS));
    match args.as_slice() {
        ["draw", date @ ..] if date.len() <= 1 => {
            let date = match date.first() {
                Some(text) => text.parse::<NaiveDate>().context(USAGE)?,
                None => store::paris_date(Utc::now()),
            };
            if store::path_for(draws, date).exists() {
                println!("{date} is already drawn");
                return Ok(());
            }
            let battle = draw::draw(
                date,
                &Inventory::scan(assets)?,
                &roster::pokedex()?,
                &Classifier::load()?,
                &mut rand::rng(),
            )?;
            store::write_once(draws, &battle)?;
            println!("{date}: {}", battle.challenger_name);
        }
        ["build", out @ ..] if out.len() <= 1 => {
            let out = Path::new(out.first().copied().unwrap_or("site"));
            site::build(assets, &store::load_all(draws)?, out)?;
            println!("site written to {}", out.display());
        }
        _ => bail!(USAGE),
    }
    Ok(())
}
