//! Build-time image handling: SVGs are copied (with a size ceiling); rasters
//! wider than the configured limit are resized, and oversized PNG/JPEG files
//! are re-encoded before the per-image budget is enforced.

use std::fs;
use std::io::Cursor;
use std::path::Path;

use image::codecs::png::{CompressionType, FilterType, PngEncoder};
use image::{ImageFormat, ImageReader};

use crate::build::config::SiteConfig;

pub struct ImageAsset {
    pub bytes: Vec<u8>,
    pub width: Option<u32>,
    pub height: Option<u32>,
}

/// Processes one image file into its published bytes and dimensions.
pub fn process_image(source: &Path, key: &str, config: &SiteConfig) -> Result<ImageAsset, String> {
    let bytes = fs::read(source)
        .map_err(|err| format!("image {key}: could not read {}: {err}", source.display()))?;
    let extension = source
        .extension()
        .and_then(|ext| ext.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    let budget_bytes = config.image_budget_kb.saturating_mul(1024);

    if extension == "svg" {
        let svg_budget = config.svg_budget_kb.saturating_mul(1024);
        if bytes.len() as u64 > svg_budget {
            return Err(format!(
                "image {key} is {} KB; SVG files must be at most {} KB (an embedded photo is the usual cause)",
                ceil_kb(bytes.len() as u64),
                config.svg_budget_kb
            ));
        }
        let (width, height) = svg_dimensions(&bytes);
        return Ok(ImageAsset {
            bytes,
            width,
            height,
        });
    }

    let format = image::guess_format(&bytes)
        .map_err(|err| format!("image {key}: unrecognised image format ({err})"))?;
    let reader = ImageReader::new(Cursor::new(&bytes))
        .with_guessed_format()
        .map_err(|err| format!("image {key}: could not read image header ({err})"))?;
    let (original_width, original_height) = reader
        .into_dimensions()
        .map_err(|err| format!("image {key}: could not read image dimensions ({err})"))?;

    let needs_resize = original_width > config.max_image_width;
    let over_budget = bytes.len() as u64 > budget_bytes;
    let mut out_bytes = bytes.clone();
    let mut out_width = original_width;
    let mut out_height = original_height;

    if (needs_resize || over_budget) && matches!(format, ImageFormat::Png | ImageFormat::Jpeg) {
        let decoded = image::load_from_memory_with_format(&bytes, format)
            .map_err(|err| format!("image {key}: could not decode image ({err})"))?;
        let decoded = if needs_resize {
            let target_width = config.max_image_width.max(1);
            let target_height = ((original_height as f64) * (target_width as f64)
                / (original_width as f64))
                .round()
                .max(1.0) as u32;
            decoded.resize_exact(
                target_width,
                target_height,
                image::imageops::FilterType::Lanczos3,
            )
        } else {
            decoded
        };
        let mut cursor = Cursor::new(Vec::new());
        match format {
            ImageFormat::Png => {
                // The default PNG encoder is tuned for speed (over 40% larger
                // files on the real notes) and adaptive filtering hurts flat
                // diagrams, so build output uses best compression without
                // per-row filtering.
                let encoder = PngEncoder::new_with_quality(
                    &mut cursor,
                    CompressionType::Best,
                    FilterType::NoFilter,
                );
                decoded
                    .write_with_encoder(encoder)
                    .map_err(|err| format!("image {key}: could not re-encode PNG ({err})"))?;
            }
            ImageFormat::Jpeg => {
                let mut encoder =
                    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut cursor, 82);
                encoder
                    .encode_image(&decoded)
                    .map_err(|err| format!("image {key}: could not re-encode JPEG ({err})"))?;
            }
            _ => {}
        }
        out_bytes = cursor.into_inner();
        out_width = decoded.width();
        out_height = decoded.height();
    }

    if out_bytes.len() as u64 > budget_bytes {
        return Err(format!(
            "image {key} is {} KB after processing; the limit is {} KB",
            ceil_kb(out_bytes.len() as u64),
            config.image_budget_kb
        ));
    }

    Ok(ImageAsset {
        bytes: out_bytes,
        width: Some(out_width),
        height: Some(out_height),
    })
}

fn ceil_kb(bytes: u64) -> u64 {
    bytes.div_ceil(1024)
}

fn svg_dimensions(bytes: &[u8]) -> (Option<u32>, Option<u32>) {
    let head = String::from_utf8_lossy(&bytes[..bytes.len().min(8192)]);
    // Skip an XML declaration and DOCTYPE before the root `<svg>` element.
    let Some(svg_start) = head.find("<svg") else {
        return (None, None);
    };
    let after_svg = &head[svg_start..];
    let Some(open_end) = after_svg.find('>') else {
        return (None, None);
    };
    let tag = &after_svg[..open_end];

    let view_box = svg_attr(tag, &["viewBox", "viewbox"]).and_then(|value| {
        let numbers: Vec<f64> = value
            .split(|c: char| c.is_ascii_whitespace() || c == ',')
            .filter(|part| !part.is_empty())
            .filter_map(|part| part.parse::<f64>().ok())
            .collect();
        if numbers.len() == 4 && numbers[2] > 0.0 && numbers[3] > 0.0 {
            Some((numbers[2], numbers[3]))
        } else {
            None
        }
    });

    let width = svg_attr(tag, &["width"]).and_then(|value| parse_svg_length(&value));
    let height = svg_attr(tag, &["height"]).and_then(|value| parse_svg_length(&value));
    match (width, height) {
        (Some(w), Some(h)) if w > 0.0 && h > 0.0 => {
            // Round the width and derive the height from the same aspect
            // ratio so rounding never distorts the image.
            let rounded_w = w.round().max(1.0);
            let rounded_h = (rounded_w * h / w).round().max(1.0);
            (Some(rounded_w as u32), Some(rounded_h as u32))
        }
        _ => view_box
            .map(|(w, h)| (Some(w.round() as u32), Some(h.round() as u32)))
            .unwrap_or((None, None)),
    }
}

/// Finds `name="..."` or `name='...'` in an SVG opening tag.
fn svg_attr(tag: &str, names: &[&str]) -> Option<String> {
    for name in names {
        let mut search_from = 0;
        while let Some(rel) = tag[search_from..].find(name) {
            let start = search_from + rel;
            search_from = start + name.len();
            let before_ok = start == 0
                || tag[..start]
                    .chars()
                    .next_back()
                    .is_some_and(|c| c.is_ascii_whitespace());
            if !before_ok {
                continue;
            }
            let rest = tag[search_from..].trim_start();
            let Some(after_eq) = rest.strip_prefix('=') else {
                continue;
            };
            let value_part = after_eq.trim_start();
            let quote = value_part.chars().next()?;
            if quote != '"' && quote != '\'' {
                continue;
            }
            let value_rest = &value_part[quote.len_utf8()..];
            let end = value_rest.find(quote)?;
            return Some(value_rest[..end].to_owned());
        }
    }
    None
}

fn parse_svg_length(value: &str) -> Option<f64> {
    let trimmed = value.trim();
    if trimmed.is_empty() || trimmed.ends_with('%') {
        return None;
    }
    let (number, scale) = if let Some(number) = trimmed.strip_suffix("px") {
        (number, 1.0)
    } else if let Some(number) = trimmed.strip_suffix("pt") {
        (number, 96.0 / 72.0)
    } else if let Some(number) = trimmed.strip_suffix("pc") {
        (number, 16.0)
    } else if let Some(number) = trimmed.strip_suffix("in") {
        (number, 96.0)
    } else if let Some(number) = trimmed.strip_suffix("cm") {
        (number, 96.0 / 2.54)
    } else if let Some(number) = trimmed.strip_suffix("mm") {
        (number, 96.0 / 25.4)
    } else {
        (trimmed, 1.0)
    };
    let parsed: f64 = number.trim().parse().ok()?;
    if parsed <= 0.0 || !parsed.is_finite() {
        return None;
    }
    Some(parsed * scale)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_svg_dimensions_after_xml_prolog_and_converts_points() {
        let svg = br#"<?xml version="1.0"?>
<!DOCTYPE svg PUBLIC "-//W3C//DTD SVG 1.1//EN" "http://www.w3.org/Graphics/SVG/1.1/DTD/svg11.dtd">
<svg xmlns="http://www.w3.org/2000/svg" width="96pt" height="48pt" viewBox="0 0 128 64"></svg>"#;
        let (width, height) = svg_dimensions(svg);
        assert_eq!((width, height), (Some(128), Some(64)));
    }

    #[test]
    fn reads_svg_dimensions_from_viewbox_without_absolute_size() {
        let svg = br#"<svg xmlns="http://www.w3.org/2000/svg" width="100%" height="100%" viewBox="0 0 123.483 88.466"></svg>"#;
        let (width, height) = svg_dimensions(svg);
        assert_eq!((width, height), (Some(123), Some(88)));
    }

    #[test]
    fn unknown_svg_dimensions_are_none() {
        let svg = b"<svg xmlns=\"http://www.w3.org/2000/svg\"></svg>";
        assert_eq!(svg_dimensions(svg), (None, None));
    }

    #[test]
    fn unicode_svg_declaration_does_not_panic() {
        let svg =
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<svg width=\"10\" height=\"20\"></svg>"
                .as_bytes();
        assert_eq!(svg_dimensions(svg), (Some(10), Some(20)));
    }
}
