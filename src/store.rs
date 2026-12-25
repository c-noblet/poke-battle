//! Committed draws: one JSON file per day, written once.
use std::fs::{self, OpenOptions};
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, ensure};
use chrono::{DateTime, NaiveDate, Utc};
use chrono_tz::Europe::Paris;

use crate::draw::Draw;

/// The calendar day in Europe/Paris at `now`.
pub fn paris_date(now: DateTime<Utc>) -> NaiveDate {
    now.with_timezone(&Paris).date_naive()
}

/// Where the draw of `date` lives.
pub fn path_for(dir: &Path, date: NaiveDate) -> PathBuf {
    dir.join(format!("{date}.json"))
}

/// Writes the draw unless its day already has one. Returns whether it wrote.
pub fn write_once(dir: &Path, draw: &Draw) -> Result<bool> {
    fs::create_dir_all(dir)?;
    let json = serde_json::to_string_pretty(draw)? + "\n";
    let path = path_for(dir, draw.date);
    match OpenOptions::new().write(true).create_new(true).open(&path) {
        Ok(mut file) => {
            file.write_all(json.as_bytes())?;
            Ok(true)
        }
        Err(error) if error.kind() == ErrorKind::AlreadyExists => Ok(false),
        Err(error) => Err(error).with_context(|| format!("creating {}", path.display())),
    }
}

/// Every committed draw, oldest first.
pub fn load_all(dir: &Path) -> Result<Vec<Draw>> {
    let mut draws = Vec::new();
    for entry in fs::read_dir(dir).with_context(|| format!("reading {}", dir.display()))? {
        let path = entry?.path();
        if path.extension().is_none_or(|e| e != "json") {
            continue;
        }
        let draw: Draw = serde_json::from_str(&fs::read_to_string(&path)?)
            .with_context(|| format!("parsing {}", path.display()))?;
        ensure!(
            path == path_for(dir, draw.date),
            "{} does not match its date",
            path.display()
        );
        draws.push(draw);
    }
    draws.sort_by_key(|d| d.date);
    Ok(draws)
}
