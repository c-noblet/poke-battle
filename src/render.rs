//! Composes a battle image the way the original bot did.
use std::collections::BTreeMap;
use std::path::Path;

use anyhow::{Context, Result, ensure};
use image::imageops::{self, FilterType};
use image::{Rgba, RgbaImage};

use crate::draw::{CaptionStyle, Draw};
use crate::inventory::dirs;

const SPRITE_SCALE: f32 = 1.3;
const THUMBNAIL_SCALE: f32 = 0.5;
const CAPTION_X: i64 = 25;
const CAPTION_LINES: usize = 2;
/// Second line of the `Battle` caption; the other lines come from the name.
const BATTLE_TAIL: &str = "would like to battle!";
/// The challenger stands this far right of their Pokemon.
const CHALLENGER_OFFSET: i64 = 80;

/// Positions that depend on the generation of the background.
struct Layout {
    font: &'static str,
    stadium_scale: f32,
    caption_y: i64,
    /// Top left of the challenger's Pokemon.
    opponent: (i64, i64),
    /// Top left of the player.
    player: (i64, i64),
    /// The player's Pokemon stands this far right of the player.
    player_offset: i64,
}

const GEN3: Layout = Layout {
    font: "pokedex-white",
    stadium_scale: 1.2,
    caption_y: 365,
    opponent: (300, 108),
    player: (25, 248),
    player_offset: 90,
};
const GEN4: Layout = Layout {
    font: "pokedex-black",
    stadium_scale: 1.0,
    caption_y: 298,
    opponent: (240, 60),
    player: (-10, 189),
    player_offset: 80,
};
const GEN5: Layout = Layout {
    opponent: (240, 55),
    player: (10, 189),
    player_offset: 100,
    ..GEN4
};

/// The background's filename tells its generation; unmarked ones are generation 5.
fn layout_of(stadium: &str) -> Layout {
    if stadium.contains("gen3") {
        GEN3
    } else if stadium.contains("gen4") {
        GEN4
    } else {
        GEN5
    }
}

/// Double spaces: the bitmap font's space is very narrow.
fn spaced(text: &str) -> String {
    text.replace(' ', "  ")
}

/// The two lines of a caption, before spacing.
fn raw_lines(style: CaptionStyle, challenger_name: &str) -> [String; 2] {
    let name = challenger_name.to_uppercase();
    match style {
        CaptionStyle::Challenged => ["You are challenged by".to_owned(), format!("{name}!")],
        CaptionStyle::Battle => [name, BATTLE_TAIL.to_owned()],
    }
}

/// The sentence written on the image.
pub fn caption(style: CaptionStyle, challenger_name: &str) -> String {
    spaced(&raw_lines(style, challenger_name).join(" "))
}

/// Width left for the caption on an image `image_width` pixels wide.
#[expect(clippy::arithmetic_side_effects, reason = "baseline")]
pub fn caption_width(image_width: u32) -> i64 {
    i64::from(image_width) - 2 * CAPTION_X
}

#[derive(Clone, Copy)]
struct Glyph {
    x: u32,
    y: u32,
    width: u32,
    height: u32,
    x_offset: i64,
    y_offset: i64,
    advance: i64,
}

/// A BMFont text font and its page image.
pub struct Font {
    glyphs: BTreeMap<char, Glyph>,
    page: RgbaImage,
    line_height: i64,
}

impl Font {
    /// Loads `<name>.fnt` and `<name>.png` from `dir`.
    pub fn load(dir: &Path, name: &str) -> Result<Self> {
        let fnt = dir.join(format!("{name}.fnt"));
        let text =
            std::fs::read_to_string(&fnt).with_context(|| format!("reading {}", fnt.display()))?;
        let mut glyphs = BTreeMap::new();
        let mut line_height = 0;
        for line in text.lines() {
            let fields: BTreeMap<&str, i64> = line
                .split_whitespace()
                .filter_map(|f| f.split_once('='))
                .filter_map(|(k, v)| Some((k, v.parse().ok()?)))
                .collect();
            let get = |key: &str| {
                fields
                    .get(key)
                    .copied()
                    .with_context(|| format!("no {key}"))
            };
            if line.starts_with("common ") {
                line_height = get("lineHeight")?;
            } else if line.starts_with("char ") {
                let id = char::from_u32(get("id")?.try_into()?).context("bad char id")?;
                let glyph = Glyph {
                    x: get("x")?.try_into()?,
                    y: get("y")?.try_into()?,
                    width: get("width")?.try_into()?,
                    height: get("height")?.try_into()?,
                    x_offset: get("xoffset")?,
                    y_offset: get("yoffset")?,
                    advance: get("xadvance")?,
                };
                glyphs.insert(id, glyph);
            }
        }
        let page = open(&dir.join(format!("{name}.png")))?;
        Ok(Self {
            glyphs,
            page,
            line_height,
        })
    }

    /// The glyph for `c`; the font has no accented letters.
    fn glyph(&self, c: char) -> Result<Glyph> {
        let c = match c {
            'é' => 'e',
            'É' => 'E',
            other => other,
        };
        self.glyphs
            .get(&c)
            .copied()
            .with_context(|| format!("font has no glyph for {c:?}"))
    }

    /// Advance width of `text` in pixels.
    #[expect(clippy::arithmetic_side_effects, reason = "baseline")]
    pub fn width(&self, text: &str) -> Result<i64> {
        text.chars()
            .try_fold(0, |sum, c| Ok(sum + self.glyph(c)?.advance))
    }

    /// The caption's lines for `width` pixels: one line each when both fit, the
    /// greedy wrap of the whole sentence otherwise.
    pub fn caption_lines(
        &self,
        style: CaptionStyle,
        challenger_name: &str,
        width: i64,
    ) -> Result<Vec<String>> {
        let [first, second] = raw_lines(style, challenger_name).map(|l| spaced(&l));
        if self.width(&first)? <= width && self.width(&second)? <= width {
            return Ok(vec![first, second]);
        }
        self.wrap(&caption(style, challenger_name), width)
    }

    /// Greedy word wrap; fails if the caption would leave the image.
    #[expect(clippy::arithmetic_side_effects, reason = "baseline")]
    pub fn wrap(&self, text: &str, width: i64) -> Result<Vec<String>> {
        let mut lines: Vec<String> = Vec::new();
        for word in text.split(' ') {
            ensure!(self.width(word)? <= width, "word too wide: {word}");
            match lines.last_mut() {
                Some(line) if self.width(line)? + self.width(&format!(" {word}"))? <= width => {
                    line.push(' ');
                    line.push_str(word);
                }
                Some(_) | None => lines.push(word.to_owned()),
            }
        }
        let lines: Vec<String> = lines
            .iter()
            .map(|l| l.trim().to_owned())
            .filter(|l| !l.is_empty())
            .collect();
        ensure!(lines.len() <= CAPTION_LINES, "caption too long: {text}");
        Ok(lines)
    }

    #[expect(clippy::arithmetic_side_effects, reason = "baseline")]
    fn print(&self, image: &mut RgbaImage, x: i64, y: i64, text: &str) -> Result<()> {
        let mut cursor = x;
        for c in text.chars() {
            let g = self.glyph(c)?;
            if g.width > 0 && g.height > 0 {
                let sprite = imageops::crop_imm(&self.page, g.x, g.y, g.width, g.height).to_image();
                imageops::overlay(image, &sprite, cursor + g.x_offset, y + g.y_offset);
            }
            cursor += g.advance;
        }
        Ok(())
    }
}

fn open(path: &Path) -> Result<RgbaImage> {
    Ok(image::open(path)
        .with_context(|| format!("opening {}", path.display()))?
        .to_rgba8())
}

// Sprite sizes are a few hundred pixels: the float round trip is exact enough.
#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss,
    reason = "baseline"
)]
fn scale(image: &RgbaImage, factor: f32) -> RgbaImage {
    let side = |v: u32| (v as f32 * factor).round() as u32;
    imageops::resize(
        image,
        side(image.width()),
        side(image.height()),
        FilterType::Nearest,
    )
}

/// Renders one draw from the sprites under `assets`.
#[expect(clippy::arithmetic_side_effects, reason = "baseline")]
pub fn render(assets: &Path, draw: &Draw) -> Result<RgbaImage> {
    let layout = layout_of(&draw.stadium);
    let mut image = scale(&open(&assets.join(&draw.stadium))?, layout.stadium_scale);
    let (opponent_x, opponent_y) = layout.opponent;
    let (player_x, player_y) = layout.player;
    let sprites = [
        (
            &draw.challenger.trainer,
            opponent_x + CHALLENGER_OFFSET,
            opponent_y,
        ),
        (&draw.challenger.pokemon.sprite, opponent_x, opponent_y),
        (
            &draw.player.pokemon.sprite,
            player_x + layout.player_offset,
            player_y,
        ),
        (&draw.player.trainer, player_x, player_y),
    ];
    for (file, x, y) in sprites {
        let sprite = scale(&open(&assets.join(file))?, SPRITE_SCALE);
        imageops::overlay(&mut image, &sprite, x, y);
    }

    for pixel in image.pixels_mut() {
        // Some backgrounds are translucent; publish opaque images.
        let Rgba([r, g, b, _]) = *pixel;
        *pixel = Rgba([r, g, b, u8::MAX]);
    }
    let font = Font::load(&assets.join(dirs::FONT), layout.font)?;
    let width = caption_width(image.width());
    let mut y = layout.caption_y;
    for line in font.caption_lines(draw.caption_style, &draw.challenger_name, width)? {
        font.print(&mut image, CAPTION_X, y, &line)?;
        y += font.line_height;
    }
    Ok(image)
}

/// Half size preview for the gallery grid.
pub(crate) fn thumbnail(image: &RgbaImage) -> RgbaImage {
    scale(image, THUMBNAIL_SCALE)
}
