//! The static gallery: today's battle, past battles, one page per day.
use std::fs;
use std::path::Path;

use anyhow::{Context, Result};

use crate::draw::Draw;
use crate::render::{render, thumbnail};

const STYLE: &str = include_str!("style.css");

/// Writes the whole site for `draws` (oldest first) into `out`.
#[expect(clippy::arithmetic_side_effects, reason = "baseline")]
pub fn build(assets: &Path, draws: &[Draw], out: &Path) -> Result<()> {
    let today = draws.last().context("no draw to publish")?;
    for dir in ["img", "thumb", "day"] {
        fs::create_dir_all(out.join(dir))?;
    }

    let mut sizes = Vec::new();
    for draw in draws {
        let image = render(assets, draw).with_context(|| format!("rendering {}", draw.date))?;
        image.save(out.join(format!("img/{}.png", draw.date)))?;
        let thumb = thumbnail(&image);
        thumb.save(out.join(format!("thumb/{}.png", draw.date)))?;
        sizes.push((image.dimensions(), thumb.dimensions()));
    }
    // Fixed URL for embedding elsewhere.
    fs::copy(
        out.join(format!("img/{}.png", today.date)),
        out.join("today.png"),
    )?;

    for (index, (draw, &(size, _))) in draws.iter().zip(&sizes).enumerate() {
        let previous = index.checked_sub(1).and_then(|i| draws.get(i));
        let next = draws.get(index + 1);
        let links: String = [(previous, "Previous"), (next, "Next")]
            .iter()
            .filter_map(|(d, label)| {
                d.map(|d| format!("<a href=\"{}.html\">{label}: {}</a>", d.date, d.date))
            })
            .collect();
        let body = format!(
            "{}<nav>{links}<a href=\"../index.html\">All battles</a></nav>",
            battle(draw, size, "../", "Battle of")
        );
        let html = page(&format!("Battle of {}", draw.date), "../", &body);
        fs::write(out.join(format!("day/{}.html", draw.date)), html)?;
    }

    let past: String = draws
        .iter()
        .zip(&sizes)
        .rev()
        .skip(1)
        .map(|(d, &(_, (width, height)))| {
            format!(
                "<li><a href=\"day/{date}.html\"><img src=\"thumb/{date}.png\" width=\"{width}\" \
                 height=\"{height}\" loading=\"lazy\" alt=\"{}\">{date}</a></li>",
                escape(&alt(d)),
                date = d.date
            )
        })
        .collect();
    let &(size, _) = sizes.last().context("no draw to publish")?;
    let mut body = battle(today, size, "", "Battle of the day,");
    if !past.is_empty() {
        body.push_str(&format!(
            "<h2>Past battles</h2><ul class=\"grid\">{past}</ul>"
        ));
    }
    fs::write(out.join("index.html"), page("Battle of the day", "", &body))?;
    fs::write(out.join("style.css"), STYLE)?;
    Ok(())
}

fn alt(draw: &Draw) -> String {
    let shiny = |s: bool| if s { "shiny " } else { "" };
    format!(
        "{} with {}{} challenges a trainer with {}{}",
        draw.challenger_name,
        shiny(draw.challenger.pokemon.shiny),
        draw.challenger.pokemon.name,
        shiny(draw.player.pokemon.shiny),
        draw.player.pokemon.name,
    )
}

fn battle(draw: &Draw, (width, height): (u32, u32), root: &str, heading: &str) -> String {
    let date = draw.date;
    let description = escape(&alt(draw));
    format!(
        "<h2>{heading} <a href=\"{root}day/{date}.html\"><time>{date}</time></a></h2>\
         <figure><img src=\"{root}img/{date}.png\" width=\"{width}\" height=\"{height}\" \
         alt=\"{description}\"><figcaption>{description}.</figcaption></figure>"
    )
}

fn page(title: &str, root: &str, body: &str) -> String {
    format!(
        "<!doctype html>\n<html lang=\"en\">\n<head>\n<meta charset=\"utf-8\">\n\
         <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n\
         <title>{title} · Poke Battle</title>\n\
         <link rel=\"stylesheet\" href=\"{root}style.css\">\n</head>\n<body>\n\
         <header><h1><a href=\"{root}index.html\">Poke Battle</a></h1></header>\n\
         <main>{body}</main>\n\
         <footer>Unofficial fan project, not affiliated with or endorsed by the rights holders. \
         Pokemon © Nintendo / Game Freak / The Pokemon Company.<br>\
         Font: <a href=\"https://fontstruct.com/fontstructions/show/299827\">Pokemon Pixel Font</a> \
         by SpyroSteak, <a href=\"https://creativecommons.org/licenses/by-sa/3.0/\">CC BY-SA 3.0</a>, \
         rasterized and recolored.</footer>\n</body>\n</html>\n"
    )
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}
