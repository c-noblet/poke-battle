//! The static gallery: today's battle, past battles, one page per day.
use std::fs;
use std::path::Path;

use anyhow::{Context, Result};

use crate::draw::Draw;
use crate::render::{render, thumbnail};

const STYLE: &str = include_str!("style.css");

/// Writes the whole site for `draws` (oldest first) into `out`.
pub fn build(assets: &Path, draws: &[Draw], out: &Path) -> Result<()> {
    let today = draws.last().context("no draw to publish")?;
    for dir in ["img", "thumb", "day"] {
        fs::create_dir_all(out.join(dir))?;
    }

    for draw in draws {
        let image = render(assets, draw).with_context(|| format!("rendering {}", draw.date))?;
        image.save(out.join(format!("img/{}.png", draw.date)))?;
        thumbnail(&image).save(out.join(format!("thumb/{}.png", draw.date)))?;
    }
    // Fixed URL for embedding elsewhere.
    fs::copy(
        out.join(format!("img/{}.png", today.date)),
        out.join("today.png"),
    )?;

    for (index, draw) in draws.iter().enumerate() {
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
            battle(draw, "../", "Battle of")
        );
        let html = page(&format!("Battle of {}", draw.date), "../", &body);
        fs::write(out.join(format!("day/{}.html", draw.date)), html)?;
    }

    let past: String = draws
        .iter()
        .rev()
        .skip(1)
        .map(|d| {
            format!(
                "<li><a href=\"day/{date}.html\"><img src=\"thumb/{date}.png\" width=\"241\" \
                 height=\"198\" loading=\"lazy\" alt=\"{}\">{date}</a></li>",
                escape(&alt(d)),
                date = d.date
            )
        })
        .collect();
    let mut body = battle(today, "", "Battle of the day,");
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
    .replace("  ", " ")
}

fn battle(draw: &Draw, root: &str, heading: &str) -> String {
    let date = draw.date;
    let description = escape(&alt(draw));
    format!(
        "<h2>{heading} <a href=\"{root}day/{date}.html\"><time>{date}</time></a></h2>\
         <figure><img src=\"{root}img/{date}.png\" width=\"482\" height=\"396\" \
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
         Pokemon © Nintendo / Game Freak / The Pokemon Company.</footer>\n</body>\n</html>\n"
    )
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}
