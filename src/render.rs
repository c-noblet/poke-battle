//! Composes a battle image the way the original bot did.
use std::collections::BTreeMap;
use std::path::Path;

use anyhow::{Context, Result, ensure};
use image::imageops::{self, FilterType};
use image::{Rgba, RgbaImage};

use crate::draw::Draw;
use crate::inventory::dirs;

const SPRITE_SCALE: f32 = 1.3;
const SCENE_SCALE: f32 = 1.1;
const CAPTION_X: i64 = 25;
const CAPTION_WIDTH: i64 = 400;
const CAPTION_LINES: usize = 2;
const PLAYER_Y: i64 = 189;

/// Positions that differ between the generation 3 backgrounds and the others.
struct Layout {
    font: &'static str,
    front_y: i64,
    caption_y: i64,
    back_x: i64,
}

const GEN3: Layout = Layout {
    font: "pokedex-white",
    front_y: 74,
    caption_y: 334,
    back_x: 10,
};
const OTHER: Layout = Layout {
    font: "pokedex-black",
    front_y: 60,
    caption_y: 331,
    back_x: 3,
};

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

    /// The glyph for `c`; the font has no accented letters, so `é` draws as `e`.
    fn glyph(&self, c: char) -> Result<Glyph> {
        let c = if c == 'é' { 'e' } else { c };
        self.glyphs
            .get(&c)
            .copied()
            .with_context(|| format!("font has no glyph for {c:?}"))
    }

    fn width(&self, text: &str) -> Result<i64> {
        text.chars()
            .try_fold(0, |sum, c| Ok(sum + self.glyph(c)?.advance))
    }

    /// Greedy word wrap; fails if the caption would leave the image.
    pub fn wrap(&self, text: &str) -> Result<Vec<String>> {
        let mut lines: Vec<String> = Vec::new();
        for word in text.split(' ') {
            ensure!(self.width(word)? <= CAPTION_WIDTH, "word too wide: {word}");
            match lines.last_mut() {
                Some(line)
                    if self.width(line)? + self.width(&format!(" {word}"))? <= CAPTION_WIDTH =>
                {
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
    clippy::cast_precision_loss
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
pub fn render(assets: &Path, draw: &Draw) -> Result<RgbaImage> {
    let layout = if draw.stadium.contains("gen3") {
        GEN3
    } else {
        OTHER
    };
    let mut scene = open(&assets.join(&draw.stadium))?;
    let sprites = [
        (&draw.challenger.trainer, 310, layout.front_y),
        (&draw.challenger.pokemon.sprite, 245, layout.front_y),
        (&draw.player.pokemon.sprite, layout.back_x + 80, PLAYER_Y),
        (&draw.player.trainer, layout.back_x, PLAYER_Y),
    ];
    for (file, x, y) in sprites {
        let sprite = scale(&open(&assets.join(file))?, SPRITE_SCALE);
        imageops::overlay(&mut scene, &sprite, x, y);
    }

    let mut image = scale(&scene, SCENE_SCALE);
    for pixel in image.pixels_mut() {
        // Some backgrounds are translucent; publish opaque images.
        let Rgba([r, g, b, _]) = *pixel;
        *pixel = Rgba([r, g, b, u8::MAX]);
    }
    let font = Font::load(&assets.join(dirs::FONT), layout.font)?;
    let mut y = layout.caption_y;
    for line in font.wrap(&draw.caption)? {
        font.print(&mut image, CAPTION_X, y, &line)?;
        y += font.line_height;
    }
    Ok(image)
}

/// Half size preview for the gallery grid.
pub fn thumbnail(image: &RgbaImage) -> RgbaImage {
    scale(image, 0.5)
}
