use std::collections::HashMap;
use std::path::Path;

use image::{RgbaImage, imageops};

use crate::{RenderError, Result};

#[derive(Debug, Clone, Copy)]
struct Glyph {
    x: u32,
    y: u32,
    width: u32,
    height: u32,
    xoffset: i32,
    yoffset: i32,
    xadvance: i32,
}

#[derive(Debug)]
pub struct BitmapFont {
    image: RgbaImage,
    line_height: u32,
    quality: u32,
    glyphs: HashMap<u32, Glyph>,
}

impl BitmapFont {
    pub fn quality(&self) -> u32 {
        self.quality
    }

    pub fn load(directory: impl AsRef<Path>, font_id: u32) -> Result<Self> {
        let directory = directory.as_ref();
        let stem = if font_id == 0 {
            "bigFont".to_owned()
        } else {
            format!("gjFont{font_id:02}")
        };
        let mut last_error = String::new();
        for suffix in ["-hd", "-uhd", ""] {
            let fnt_path = directory.join(format!("{stem}{suffix}.fnt"));
            let png_path = directory.join(format!("{stem}{suffix}.png"));
            if !fnt_path.exists() || !png_path.exists() {
                continue;
            }
            match Self::load_files(&fnt_path, &png_path, suffix) {
                Ok(font) => return Ok(font),
                Err(error) => last_error = error.to_string(),
            }
        }
        Err(RenderError::Asset(format!(
            "no usable bitmap font {stem} in {}: {last_error}",
            directory.display()
        )))
    }

    fn load_files(fnt_path: &Path, png_path: &Path, suffix: &str) -> Result<Self> {
        let text = std::fs::read_to_string(fnt_path)
            .map_err(|error| RenderError::Asset(format!("{}: {error}", fnt_path.display())))?;
        let image = image::open(png_path)
            .map_err(|error| RenderError::Asset(format!("{}: {error}", png_path.display())))?
            .to_rgba8();
        let mut line_height = 60u32;
        let mut glyphs = HashMap::new();
        for line in text.lines() {
            if line.starts_with("common ") {
                if let Some(value) = field_value(line, "lineHeight") {
                    line_height = value.parse().unwrap_or(line_height);
                }
            } else if line.starts_with("char ") {
                let id = field_value(line, "id").and_then(|value| value.parse::<u32>().ok());
                let glyph = Glyph {
                    x: number_field(line, "x").unwrap_or(0) as u32,
                    y: number_field(line, "y").unwrap_or(0) as u32,
                    width: number_field(line, "width").unwrap_or(0) as u32,
                    height: number_field(line, "height").unwrap_or(0) as u32,
                    xoffset: number_field(line, "xoffset").unwrap_or(0),
                    yoffset: number_field(line, "yoffset").unwrap_or(0),
                    xadvance: number_field(line, "xadvance").unwrap_or(0),
                };
                if let Some(id) = id {
                    glyphs.insert(id, glyph);
                }
            }
        }
        if glyphs.is_empty() {
            return Err(RenderError::Asset(format!(
                "{} contains no glyph entries",
                fnt_path.display()
            )));
        }
        Ok(Self {
            image,
            line_height,
            quality: match suffix {
                "-uhd" => 4,
                "-hd" => 2,
                _ => 1,
            },
            glyphs,
        })
    }

    /// Rasterize centered lines using the same advance/offset layout as the reconstructed
    /// viewer. The returned image is in font atlas pixels; callers divide by `quality`.
    pub fn rasterize(&self, text: &str) -> RgbaImage {
        let lines: Vec<&str> = text.split('\n').collect();
        let widths: Vec<i32> = lines
            .iter()
            .map(|line| {
                line.chars()
                    .filter_map(|character| self.glyphs.get(&(character as u32)))
                    .map(|glyph| glyph.xadvance)
                    .sum()
            })
            .collect();
        let width = widths.iter().copied().max().unwrap_or(1).max(1) as u32;
        let height = (self.line_height as usize * lines.len()).max(1) as u32;
        let mut output = RgbaImage::new(width, height);
        for (line_index, (line, line_width)) in lines.iter().zip(widths).enumerate() {
            let mut pen_x = (width as i32 - line_width) / 2;
            let line_y = line_index as u32 * self.line_height;
            for character in line.chars() {
                let Some(glyph) = self.glyphs.get(&(character as u32)) else {
                    continue;
                };
                if glyph.width > 0 && glyph.height > 0 {
                    let glyph_image = imageops::crop_imm(
                        &self.image,
                        glyph.x,
                        glyph.y,
                        glyph.width,
                        glyph.height,
                    )
                    .to_image();
                    let x = pen_x + glyph.xoffset;
                    let y = line_y as i32 + glyph.yoffset;
                    imageops::overlay(&mut output, &glyph_image, x as i64, y as i64);
                }
                pen_x += glyph.xadvance;
            }
        }
        output
    }
}

fn field_value<'a>(line: &'a str, wanted: &str) -> Option<&'a str> {
    line.split_whitespace().find_map(|part| {
        let (key, value) = part.split_once('=')?;
        (key == wanted).then_some(value)
    })
}

fn number_field(line: &str, wanted: &str) -> Option<i32> {
    field_value(line, wanted)?.parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rasterizes_centered_text() {
        let directory = std::path::Path::new("/home/ubuntu/repos/gd-level-viewer/assets");
        if !directory.join("bigFont-hd.fnt").exists() {
            return;
        }
        let font = BitmapFont::load(directory, 0).unwrap();
        let image = font.rasterize("A");
        assert!(image.width() > 0);
        assert!(image.height() > 0);
        assert!(image.pixels().any(|pixel| pixel[3] != 0));
    }
}
