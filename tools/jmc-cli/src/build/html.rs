//! HTML post-processing for built pages: table wrappers, image rewriting
//! (local assets, dimensions, lazy loading), internal Markdown link rewriting,
//! templates, and small text helpers shared by page templates.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};

use crate::build::config::SiteConfig;
use crate::build::images::{process_image, ImageAsset};

pub fn escape_html(input: &str) -> String {
    let mut out = String::with_capacity(input.len() + 8);
    for ch in input.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(ch),
        }
    }
    out
}

pub fn escape_attr(input: &str) -> String {
    escape_html(input)
}

/// Replaces `{{name}}` placeholders in a single pass. Unknown placeholders are
/// left untouched, and replacement values are never re-scanned.
pub fn fill_template(template: &str, values: &[(&str, String)]) -> String {
    let map: HashMap<&str, &str> = values
        .iter()
        .map(|(key, value)| (*key, value.as_str()))
        .collect();
    let mut out = String::with_capacity(template.len() + 256);
    let mut cursor = 0;
    while let Some(rel) = template[cursor..].find("{{") {
        let start = cursor + rel;
        out.push_str(&template[cursor..start]);
        let Some(end_rel) = template[start + 2..].find("}}") else {
            out.push_str(&template[start..]);
            return out;
        };
        let end = start + 2 + end_rel;
        let key = template[start + 2..end].trim();
        if let Some(value) = map.get(key) {
            out.push_str(value);
        } else {
            out.push_str(&template[start..end + 2]);
        }
        cursor = end + 2;
    }
    out.push_str(&template[cursor..]);
    out
}

/// Turns a slug such as `trig-and-calculus` into `Trig and Calculus`.
pub fn title_case_slug(slug: &str) -> String {
    const SMALL_WORDS: &[&str] = &[
        "a", "an", "and", "as", "at", "but", "by", "for", "in", "of", "on", "or", "the", "to",
        "with",
    ];
    let parts: Vec<&str> = slug.split('-').filter(|part| !part.is_empty()).collect();
    let mut out = String::new();
    for (index, part) in parts.iter().enumerate() {
        let mut chars = part.chars();
        let Some(first) = chars.next() else {
            continue;
        };
        if index > 0 {
            out.push(' ');
        }
        if index > 0 && SMALL_WORDS.contains(&part.to_ascii_lowercase().as_str()) {
            out.push_str(&part.to_ascii_lowercase());
        } else {
            out.push(first.to_ascii_uppercase());
            out.push_str(&chars.as_str().to_ascii_lowercase());
        }
    }
    out
}

pub fn is_external_url(url: &str) -> bool {
    if url.starts_with("//") {
        return true;
    }
    let Some(colon) = url.find(':') else {
        return false;
    };
    let scheme = &url[..colon];
    !scheme.is_empty()
        && scheme
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.'))
        && scheme
            .chars()
            .next()
            .is_some_and(|c| c.is_ascii_alphabetic())
}

pub fn strip_fragment_and_query(url: &str) -> &str {
    let end = url.find(['#', '?']).unwrap_or(url.len());
    &url[..end]
}

pub fn percent_decode(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            let hex = std::str::from_utf8(&bytes[i + 1..i + 3]).ok();
            if let Some(byte) = hex.and_then(|h| u8::from_str_radix(h, 16).ok()) {
                out.push(byte);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// Percent-encodes a relative path for use in a URL, keeping `/` separators.
pub fn encode_path(path: &str) -> String {
    let mut out = String::with_capacity(path.len() + 16);
    for &byte in path.as_bytes() {
        let allowed =
            byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~' | b'/');
        if allowed {
            out.push(byte as char);
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

/// Holds processed images once and rewrites rendered fragments to reference
/// them, recording build errors instead of failing midway through a page.
pub struct FragmentRewriter<'a> {
    root: &'a Path,
    config: &'a SiteConfig,
    pub images: BTreeMap<String, ImageAsset>,
    pub errors: Vec<String>,
    failed_images: BTreeSet<String>,
    failed_links: BTreeSet<String>,
    failed_alts: BTreeSet<String>,
}

impl<'a> FragmentRewriter<'a> {
    pub fn new(root: &'a Path, config: &'a SiteConfig) -> Self {
        Self {
            root,
            config,
            images: BTreeMap::new(),
            errors: Vec::new(),
            failed_images: BTreeSet::new(),
            failed_links: BTreeSet::new(),
            failed_alts: BTreeSet::new(),
        }
    }

    /// Rewrites one rendered HTML fragment or page body.
    ///
    /// `source_file` is the canonical path of the Markdown file, used to
    /// resolve relative images and links. `link_map` maps canonical Markdown
    /// file paths to their built page URLs.
    pub fn rewrite(
        &mut self,
        html: &str,
        source_file: &Path,
        link_map: &HashMap<PathBuf, String>,
        file_label: &str,
    ) -> String {
        let mut out = String::with_capacity(html.len() + 64);
        let mut cursor = 0;
        while let Some(rel) = html[cursor..].find('<') {
            let lt = cursor + rel;
            out.push_str(&html[cursor..lt]);
            let rest = &html[lt..];
            if tag_starts(rest, "img") {
                if let Some(end) = find_tag_end(html, lt) {
                    let tag = &html[lt..=end];
                    out.push_str(&self.rebuild_img(tag, source_file, file_label));
                    cursor = end + 1;
                    continue;
                }
            } else if tag_starts(rest, "a") {
                if let Some(end) = find_tag_end(html, lt) {
                    let tag = &html[lt..=end];
                    out.push_str(&self.rebuild_a(tag, source_file, link_map, file_label));
                    cursor = end + 1;
                    continue;
                }
            } else if tag_starts(rest, "table") {
                if let Some(end) = find_tag_end(html, lt) {
                    out.push_str("<div class=\"table-scroll\" tabindex=\"0\">");
                    out.push_str(&html[lt..=end]);
                    cursor = end + 1;
                    continue;
                }
            } else if rest.starts_with("</table") {
                if let Some(end) = find_tag_end(html, lt) {
                    out.push_str(&html[lt..=end]);
                    out.push_str("</div>");
                    cursor = end + 1;
                    continue;
                }
            }
            let Some(ch) = rest.chars().next() else {
                break;
            };
            out.push(ch);
            cursor = lt + ch.len_utf8();
        }
        out.push_str(&html[cursor..]);
        out
    }

    fn rebuild_img(&mut self, tag: &str, source_file: &Path, file_label: &str) -> String {
        let inner = tag_inner(tag, "img");
        let attrs = parse_attrs(inner);
        let mut src: Option<String> = None;
        let mut alt = String::new();
        let mut title: Option<String> = None;
        for (name, value) in attrs {
            match name.as_str() {
                "src" => src = value,
                "alt" => alt = value.unwrap_or_default(),
                "title" => title = value,
                _ => {}
            }
        }
        let Some(src) = src else {
            return tag.to_owned();
        };

        if alt.trim().is_empty() && self.failed_alts.insert(src.clone()) {
            self.errors
                .push(format!("{file_label}: image: alt text is required: {src}"));
        }

        let (new_src, dimensions) = match self.resolve_image(&src, source_file, file_label) {
            Some((key, canonical)) => {
                if !self.images.contains_key(&key) && self.failed_images.insert(key.clone()) {
                    match process_image(&canonical, &key, self.config) {
                        Ok(asset) => {
                            self.failed_images.remove(&key);
                            self.images.insert(key.clone(), asset);
                        }
                        Err(message) => {
                            self.errors.push(format!("{file_label}: {message}"));
                        }
                    }
                }
                let dimensions = self
                    .images
                    .get(&key)
                    .and_then(|asset| asset.width.zip(asset.height));
                (format!("/assets/images/{}", encode_path(&key)), dimensions)
            }
            None => (src.clone(), None),
        };

        let mut out = format!(
            "<img src=\"{}\" alt=\"{}\"",
            escape_attr(&new_src),
            escape_attr(&alt)
        );
        if let Some(title) = title {
            out.push_str(&format!(" title=\"{}\"", escape_attr(&title)));
        }
        if let Some((width, height)) = dimensions {
            out.push_str(&format!(" width=\"{width}\" height=\"{height}\""));
        }
        out.push_str(" loading=\"lazy\" decoding=\"async\">");
        out
    }

    fn resolve_image(
        &mut self,
        src: &str,
        source_file: &Path,
        file_label: &str,
    ) -> Option<(String, PathBuf)> {
        if is_external_url(src) {
            if self.failed_images.insert(format!("src:{src}")) {
                self.errors.push(format!(
                    "{file_label}: image: external image URL is not allowed: {src}"
                ));
            }
            return None;
        }
        if src.starts_with('/') {
            if self.failed_images.insert(format!("src:{src}")) {
                self.errors.push(format!(
                    "{file_label}: image: path must be relative to the note: {src}"
                ));
            }
            return None;
        }
        let target = strip_fragment_and_query(src);
        if target.is_empty() {
            if self.failed_images.insert(format!("src:{src}")) {
                self.errors
                    .push(format!("{file_label}: image: file not found: {src}"));
            }
            return None;
        }
        let decoded = percent_decode(target);
        let candidate = source_file.parent().unwrap_or(self.root).join(decoded);
        let canonical = match candidate.canonicalize() {
            Ok(path) if path.is_file() => path,
            _ => {
                if self.failed_images.insert(format!("src:{src}")) {
                    self.errors
                        .push(format!("{file_label}: image: file not found: {src}"));
                }
                return None;
            }
        };
        let Ok(relative) = canonical.strip_prefix(self.root) else {
            if self.failed_images.insert(format!("src:{src}")) {
                self.errors.push(format!(
                    "{file_label}: image: file is outside the content folder: {src}"
                ));
            }
            return None;
        };
        let key = relative
            .components()
            .map(|component| component.as_os_str().to_string_lossy().into_owned())
            .collect::<Vec<_>>()
            .join("/");
        Some((key, canonical))
    }

    fn rebuild_a(
        &mut self,
        tag: &str,
        source_file: &Path,
        link_map: &HashMap<PathBuf, String>,
        file_label: &str,
    ) -> String {
        let attrs = parse_attrs(tag_inner(tag, "a"));
        let Some(href_index) = attrs.iter().position(|(name, _)| name == "href") else {
            return tag.to_owned();
        };
        let Some(original_href) = attrs[href_index].1.as_deref() else {
            return tag.to_owned();
        };
        let Some(new_href) = self.rewrite_href(original_href, source_file, link_map, file_label)
        else {
            return tag.to_owned();
        };

        let mut out = String::from("<a");
        for (index, (name, value)) in attrs.iter().enumerate() {
            match value {
                Some(value) => {
                    let value = if index == href_index {
                        new_href.as_str()
                    } else {
                        value.as_str()
                    };
                    out.push_str(&format!(" {}=\"{}\"", name, escape_attr(value)));
                }
                None => {
                    out.push(' ');
                    out.push_str(name);
                }
            }
        }
        out.push('>');
        out
    }

    fn rewrite_href(
        &mut self,
        href: &str,
        source_file: &Path,
        link_map: &HashMap<PathBuf, String>,
        file_label: &str,
    ) -> Option<String> {
        if href.is_empty()
            || href.starts_with('#')
            || href.starts_with('/')
            || is_external_url(href)
        {
            return None;
        }
        let (path_part, anchor) = match href.find('#') {
            Some(index) => (&href[..index], Some(&href[index..])),
            None => (href, None),
        };
        let target = strip_fragment_and_query(path_part);
        if target.is_empty() {
            return None;
        }
        let candidate = source_file
            .parent()
            .unwrap_or(self.root)
            .join(percent_decode(target));
        match candidate.canonicalize() {
            Ok(canonical) => {
                if let Some(url) = link_map.get(&canonical) {
                    let mut new_href = url.clone();
                    if let Some(anchor) = anchor {
                        new_href.push_str(anchor);
                    }
                    return Some(new_href);
                }
                if canonical
                    .extension()
                    .is_some_and(|ext| ext.eq_ignore_ascii_case("md"))
                {
                    if self
                        .failed_links
                        .insert(format!("href:{href}@{file_label}"))
                    {
                        self.errors.push(format!(
                            "{file_label}: link target has no built page: {href}"
                        ));
                    }
                }
                None
            }
            Err(_) => {
                if self
                    .failed_links
                    .insert(format!("href:{href}@{file_label}"))
                {
                    self.errors
                        .push(format!("{file_label}: link target not found: {href}"));
                }
                None
            }
        }
    }
}

/// Replaces comrak's empty heading anchor links
/// (`<h2><a href="#x" aria-hidden="true" class="anchor" id="x"></a>Title</h2>`)
/// with a plain `id` on the heading. This keeps the anchor target while
/// removing a focusable element hidden from assistive technology.
pub fn strip_heading_anchors(html: &str) -> String {
    let mut out = String::with_capacity(html.len());
    let mut cursor = 0;
    while cursor < html.len() {
        let rest = &html[cursor..];
        if let Some(level) = plain_heading_open(rest) {
            let heading_end = cursor + 3; // points at '>'
            let anchor_start = heading_end + 1;
            if html[anchor_start..].starts_with("<a ") {
                if let Some(rel_end) = html[anchor_start..].find('>') {
                    let anchor_end = anchor_start + rel_end;
                    let tag = &html[anchor_start..=anchor_end];
                    let attrs = parse_attrs(tag_inner(tag, "a"));
                    let attr = |name: &str| {
                        attrs
                            .iter()
                            .find(|(key, _)| key == name)
                            .and_then(|(_, value)| value.as_deref())
                    };
                    let id = attr("id");
                    let href = attr("href");
                    let is_anchor = attr("class") == Some("anchor")
                        && attr("aria-hidden") == Some("true")
                        && id.is_some()
                        && href == id.map(|value| format!("#{value}")).as_deref();
                    let close_start = anchor_end + 1;
                    if is_anchor && html[close_start..].starts_with("</a>") {
                        out.push_str(&format!(
                            "<h{level} id=\"{}\">",
                            escape_attr(id.unwrap_or(""))
                        ));
                        cursor = close_start + 4;
                        continue;
                    }
                }
            }
        }
        let Some(ch) = rest.chars().next() else {
            break;
        };
        out.push(ch);
        cursor += ch.len_utf8();
    }
    out
}

fn plain_heading_open(rest: &str) -> Option<u8> {
    let bytes = rest.as_bytes();
    if bytes.len() >= 4
        && bytes[0] == b'<'
        && bytes[1] == b'h'
        && (b'1'..=b'6').contains(&bytes[2])
        && bytes[3] == b'>'
    {
        Some(bytes[2] - b'0')
    } else {
        None
    }
}

fn tag_starts(rest: &str, name: &str) -> bool {
    let Some(after_lt) = rest.strip_prefix('<') else {
        return false;
    };
    let Some(after_name) = after_lt.strip_prefix(name) else {
        return false;
    };
    after_name.is_empty()
        || after_name
            .chars()
            .next()
            .is_some_and(|c| c.is_ascii_whitespace() || c == '/' || c == '>')
}

fn find_tag_end(html: &str, lt: usize) -> Option<usize> {
    let bytes = html.as_bytes();
    let mut quote: Option<u8> = None;
    let mut index = lt + 1;
    while index < bytes.len() {
        let byte = bytes[index];
        match quote {
            Some(q) if byte == q => quote = None,
            Some(_) => {}
            None if byte == b'"' || byte == b'\'' => quote = Some(byte),
            None if byte == b'>' => return Some(index),
            None => {}
        }
        index += 1;
    }
    None
}

fn tag_inner<'a>(tag: &'a str, name: &str) -> &'a str {
    let mut inner = tag
        .strip_prefix('<')
        .and_then(|rest| rest.strip_prefix(name))
        .unwrap_or("");
    if let Some(stripped) = inner.strip_suffix('>') {
        inner = stripped;
    }
    if let Some(stripped) = inner.strip_suffix('/') {
        inner = stripped;
    }
    inner
}

fn parse_attrs(inner: &str) -> Vec<(String, Option<String>)> {
    let bytes = inner.as_bytes();
    let mut attrs = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        while i < bytes.len() && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        if i >= bytes.len() {
            break;
        }
        let name_start = i;
        while i < bytes.len()
            && !bytes[i].is_ascii_whitespace()
            && bytes[i] != b'='
            && bytes[i] != b'/'
        {
            i += 1;
        }
        if i == name_start {
            i += 1;
            continue;
        }
        let name = inner[name_start..i].to_ascii_lowercase();
        while i < bytes.len() && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        if i >= bytes.len() || bytes[i] != b'=' {
            attrs.push((name, None));
            continue;
        }
        i += 1;
        while i < bytes.len() && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        if i >= bytes.len() {
            attrs.push((name, Some(String::new())));
            break;
        }
        if bytes[i] == b'"' || bytes[i] == b'\'' {
            let quote = bytes[i];
            i += 1;
            let value_start = i;
            while i < bytes.len() && bytes[i] != quote {
                i += 1;
            }
            let value = unescape_attr(&inner[value_start..i]);
            if i < bytes.len() {
                i += 1;
            }
            attrs.push((name, Some(value)));
        } else {
            let value_start = i;
            while i < bytes.len() && !bytes[i].is_ascii_whitespace() {
                i += 1;
            }
            attrs.push((name, Some(unescape_attr(&inner[value_start..i]))));
        }
    }
    attrs
}

fn unescape_attr(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = String::with_capacity(input.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'&' {
            if let Some(semi_rel) = input[i..].find(';') {
                let entity = &input[i + 1..i + semi_rel];
                let decoded = match entity {
                    "amp" => Some('&'),
                    "lt" => Some('<'),
                    "gt" => Some('>'),
                    "quot" => Some('"'),
                    "apos" | "#39" | "#x27" => Some('\''),
                    "nbsp" => Some('\u{a0}'),
                    _ => entity
                        .strip_prefix("#x")
                        .or_else(|| entity.strip_prefix("#X"))
                        .and_then(|hex| u32::from_str_radix(hex, 16).ok())
                        .or_else(|| {
                            entity
                                .strip_prefix('#')
                                .and_then(|dec| dec.parse::<u32>().ok())
                        })
                        .and_then(char::from_u32),
                };
                if let Some(ch) = decoded {
                    out.push(ch);
                    i += semi_rel + 1;
                    continue;
                }
            }
        }
        let Some(ch) = input[i..].chars().next() else {
            break;
        };
        out.push(ch);
        i += ch.len_utf8();
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strips_comrak_heading_anchor_and_keeps_id() {
        let html = "<h2><a href=\"#the-idea\" aria-hidden=\"true\" class=\"anchor\" id=\"the-idea\"></a>The idea</h2>\n";
        assert_eq!(
            strip_heading_anchors(html),
            "<h2 id=\"the-idea\">The idea</h2>\n"
        );
    }

    #[test]
    fn strips_all_heading_levels_and_keeps_other_links() {
        let html = "<h3><a href=\"#a\" aria-hidden=\"true\" class=\"anchor\" id=\"a\"></a>A</h3>\n<p><a href=\"#a\" aria-hidden=\"true\" class=\"anchor\" id=\"a\"></a></p>";
        assert_eq!(
            strip_heading_anchors(html),
            "<h3 id=\"a\">A</h3>\n<p><a href=\"#a\" aria-hidden=\"true\" class=\"anchor\" id=\"a\"></a></p>"
        );
    }

    #[test]
    fn leaves_headings_without_comrak_anchor_alone() {
        let html = "<h2 id=\"custom\">Title</h2>\n<h2>Another</h2>";
        assert_eq!(strip_heading_anchors(html), html);
    }

    #[test]
    fn heading_anchor_with_mismatched_id_is_not_stripped() {
        let html =
            "<h2><a href=\"#one\" aria-hidden=\"true\" class=\"anchor\" id=\"two\"></a>Title</h2>";
        assert_eq!(strip_heading_anchors(html), html);
    }

    #[test]
    fn template_placeholders_are_replaced_once() {
        let out = fill_template(
            "<title>{{title}}</title><p>{{body}}</p>",
            &[
                ("title", "A & B".to_owned()),
                ("body", "{{title}}".to_owned()),
            ],
        );
        assert_eq!(out, "<title>A & B</title><p>{{title}}</p>");
    }
}
