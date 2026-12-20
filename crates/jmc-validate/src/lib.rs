//! Content validation for JMC Academics.
//!
//! The rules mirror `samples/check_samples.py` (the executable specification
//! from Phase 0) and add the two site rules from `docs/markdown-syntax.md`:
//! raw HTML is rejected, and content is checked structurally before any build.
//!
//! [`validate_folder`] is the entry point used by `jmc validate` and by
//! `jmc build` (a build must validate first and refuse to write on errors).

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use comrak::nodes::NodeValue;
use comrak::{parse_document, Arena};
use jmc_models::FrontMatter;
use serde_json::Value;

const FRONT_MATTER_SCHEMA: &str = include_str!("../../../schemas/frontmatter.schema.json");
const QUIZ_SCHEMA: &str = include_str!("../../../schemas/quiz.schema.json");

/// Results of validating every Markdown file under one content folder.
#[derive(Debug, Clone)]
pub struct ValidationReport {
    /// One entry per Markdown file, sorted by path.
    pub files: Vec<FileValidation>,
    /// Every `id` declared anywhere in the folder (even in invalid files), so
    /// `related` can be checked across the whole library.
    pub all_ids: BTreeSet<String>,
}

/// Validation result for one Markdown file.
#[derive(Debug, Clone)]
pub struct FileValidation {
    pub path: PathBuf,
    /// Human-readable problems. Empty means the file is `OK`.
    pub issues: Vec<String>,
    /// Parsed YAML front matter (when the block exists and parses).
    pub front_matter: Option<Value>,
    /// Typed front matter, present when the front matter passed its schema.
    pub parsed: Option<FrontMatter>,
}

impl ValidationReport {
    pub fn error_files(&self) -> usize {
        self.files.iter().filter(|f| !f.issues.is_empty()).count()
    }

    pub fn has_errors(&self) -> bool {
        self.files.iter().any(|f| !f.issues.is_empty())
    }

    pub fn total_issues(&self) -> usize {
        self.files.iter().map(|f| f.issues.len()).sum()
    }
}

/// A parsed front matter block and the Markdown body after it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FrontMatterSplit<'a> {
    /// Raw YAML between the opening and closing `---` fences.
    pub yaml: &'a str,
    /// Markdown body after the closing fence.
    pub body: &'a str,
    /// Byte offset of `body` in the original file (used for line numbers).
    pub body_offset: usize,
}

/// One fenced ```quiz block found in a Markdown body.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuizBlock {
    /// 1-based line number of the opening fence within the body.
    pub start_line: usize,
    /// Raw YAML inside the fences.
    pub yaml: String,
}

/// Splits the leading YAML front matter block from a Markdown document.
///
/// The opening fence must be the first line (`---`) and the closing fence must
/// be a line containing only `---` followed by a newline. Returns `None` when
/// either is missing, matching the reference validator.
pub fn split_front_matter(source: &str) -> Option<FrontMatterSplit<'_>> {
    let (bom_len, src) = match source.strip_prefix('\u{feff}') {
        Some(rest) => (source.len() - rest.len(), rest),
        None => (0, source),
    };
    let first_nl = src.find('\n')?;
    let first_line = src[..first_nl]
        .strip_suffix('\r')
        .unwrap_or(&src[..first_nl]);
    if first_line != "---" {
        return None;
    }
    let yaml_start = first_nl + 1;
    let mut pos = yaml_start;
    while pos < src.len() {
        let rest = &src[pos..];
        let nl = rest.find('\n')?;
        let line = &rest[..nl];
        let line = line.strip_suffix('\r').unwrap_or(line);
        if line == "---" {
            let yaml = &src[yaml_start..pos];
            let body_start = pos + nl + 1;
            return Some(FrontMatterSplit {
                yaml,
                body: &src[body_start..],
                body_offset: bom_len + body_start,
            });
        }
        pos += nl + 1;
    }
    None
}

/// Parses a YAML document into a `serde_json::Value`, mapping an empty
/// document to an empty object (as the Python reference's `or {}` does).
pub fn parse_yaml_value(raw: &str) -> Result<Value, yaml_serde::Error> {
    let value: Value = yaml_serde::from_str(raw)?;
    Ok(if value.is_null() {
        Value::Object(serde_json::Map::new())
    } else {
        value
    })
}

/// Finds every fenced `quiz` code block in a Markdown body using the AST so
/// examples nested inside outer code fences or math blocks are ignored.
pub fn extract_quiz_blocks(body: &str) -> Vec<QuizBlock> {
    let extracted = jmc_render::math::extract_math_segments(body);
    let options = jmc_render::build_comrak_options(&jmc_render::RenderOptions::default());
    let arena = Arena::new();
    let root = parse_document(&arena, &extracted.masked_markdown, &options);
    extract_quiz_blocks_from_ast(root)
}

fn extract_quiz_blocks_from_ast<'a>(root: &'a comrak::nodes::AstNode<'a>) -> Vec<QuizBlock> {
    let mut blocks = Vec::new();
    for node in root.descendants() {
        let data = node.data.borrow();
        if let NodeValue::CodeBlock(ref code) = data.value {
            if code.fenced
                && code
                    .info
                    .split_whitespace()
                    .next()
                    .is_some_and(|lang| lang.eq_ignore_ascii_case("quiz"))
            {
                blocks.push(QuizBlock {
                    start_line: data.sourcepos.start.line.max(1),
                    yaml: code.literal.trim_end_matches('\n').to_owned(),
                });
            }
        }
    }
    blocks
}

fn compile_validator(schema: &str) -> jsonschema::Validator {
    let value: Value =
        serde_json::from_str(schema).expect("bundled JSON schema must be valid JSON");
    jsonschema::draft202012::new(&value).expect("bundled JSON schema must compile")
}

fn front_matter_validator() -> &'static jsonschema::Validator {
    static VALIDATOR: OnceLock<jsonschema::Validator> = OnceLock::new();
    VALIDATOR.get_or_init(|| compile_validator(FRONT_MATTER_SCHEMA))
}

fn quiz_validator() -> &'static jsonschema::Validator {
    static VALIDATOR: OnceLock<jsonschema::Validator> = OnceLock::new();
    VALIDATOR.get_or_init(|| compile_validator(QUIZ_SCHEMA))
}

/// Formats schema errors like the Python reference: `path: message`, with
/// `(root)` for errors on the document itself.
fn schema_errors(validator: &jsonschema::Validator, value: &Value) -> Vec<String> {
    validator
        .iter_errors(value)
        .map(|error| {
            let raw_path = error.instance_path().to_string();
            let path = if raw_path.is_empty() {
                "(root)".to_owned()
            } else {
                raw_path.trim_start_matches('/').to_owned()
            };
            format!("{path}: {error}")
        })
        .collect()
}

/// Validates every `*.md` file under `root` recursively (sorted by path).
///
/// Returns an I/O error only when the folder cannot be read at the top level;
/// unreadable individual files are reported as validation issues.
pub fn validate_folder(root: &Path) -> io::Result<ValidationReport> {
    if !root.exists() {
        return Err(io::Error::new(
            io::ErrorKind::NotFound,
            format!("content folder not found: {}", root.display()),
        ));
    }

    let mut paths: Vec<PathBuf> = Vec::new();
    let walker = walkdir::WalkDir::new(root)
        .follow_links(false)
        .into_iter()
        .filter_entry(|entry| {
            if entry.depth() == 0 {
                return true;
            }
            let Ok(rel) = entry.path().strip_prefix(root) else {
                return true;
            };
            let Some(first) = rel.components().next() else {
                return true;
            };
            let name = first.as_os_str().to_string_lossy();
            // Site pages (`pages/*.md`) are outside the library schema, and
            // hidden folders / dependencies are never content.
            if entry.depth() == 1 && name == "pages" {
                return false;
            }
            !(name.starts_with('.') || name == "node_modules")
        });
    for entry in walker {
        let entry = match entry {
            Ok(entry) => entry,
            Err(err) => {
                return Err(io::Error::other(format!(
                    "could not walk content folder: {err}"
                )))
            }
        };
        if entry.file_type().is_file()
            && entry
                .path()
                .extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("md"))
        {
            paths.push(entry.into_path());
        }
    }
    paths.sort_by_key(|a| normalize_key(a));

    // Pass 1: read sources and collect all declared IDs.
    struct SourceFile {
        path: PathBuf,
        source: Result<String, String>,
    }
    let mut sources = Vec::with_capacity(paths.len());
    let mut all_ids = BTreeSet::new();
    for path in paths {
        match fs::read_to_string(&path) {
            Ok(text) => {
                if let Some(split) = split_front_matter(&text) {
                    if let Ok(Value::Object(map)) = parse_yaml_value(split.yaml) {
                        if let Some(Value::String(id)) = map.get("id") {
                            all_ids.insert(id.clone());
                        }
                    }
                }
                sources.push(SourceFile {
                    path,
                    source: Ok(text),
                });
            }
            Err(err) => sources.push(SourceFile {
                path,
                source: Err(format!("could not read file: {err}")),
            }),
        }
    }

    // Pass 2: validate each file in sorted order so duplicates are reported on
    // the later file only.
    let mut seen_ids: BTreeMap<String, String> = BTreeMap::new();
    let mut files = Vec::with_capacity(sources.len());
    for file in sources {
        let file_name = file
            .path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        let validation = match &file.source {
            Ok(source) => validate_source_with_context(
                source,
                &file_name,
                &mut seen_ids,
                &all_ids,
                Some((&file.path, root)),
            ),
            Err(message) => FileValidation {
                path: file.path.clone(),
                issues: vec![message.clone()],
                front_matter: None,
                parsed: None,
            },
        };
        files.push(FileValidation {
            path: file.path,
            ..validation
        });
    }

    Ok(ValidationReport { files, all_ids })
}

/// Validates one Markdown source without touching the filesystem.
///
/// `file_name` is what duplicate-ID errors name; `seen_ids` maps an ID to the
/// first file that declared it; `all_ids` is the set of every ID in the
/// library (used for `related`).
pub fn validate_source(
    source: &str,
    file_name: &str,
    seen_ids: &mut BTreeMap<String, String>,
    all_ids: &BTreeSet<String>,
) -> FileValidation {
    validate_source_with_context(source, file_name, seen_ids, all_ids, None)
}

fn validate_source_with_context(
    source: &str,
    file_name: &str,
    seen_ids: &mut BTreeMap<String, String>,
    all_ids: &BTreeSet<String>,
    file_ctx: Option<(&Path, &Path)>,
) -> FileValidation {
    let mut issues = Vec::new();
    let mut parsed_front_matter = None;

    let Some(split) = split_front_matter(source) else {
        return FileValidation {
            path: PathBuf::new(),
            issues: vec!["no front matter block at the top of the file".to_owned()],
            front_matter: None,
            parsed: None,
        };
    };

    let fm = match parse_yaml_value(split.yaml) {
        Ok(value) => value,
        Err(err) => {
            return FileValidation {
                path: PathBuf::new(),
                issues: vec![format!("front matter is not valid YAML: {err}")],
                front_matter: None,
                parsed: None,
            };
        }
    };

    let fm_errors = schema_errors(front_matter_validator(), &fm);
    issues.extend(fm_errors.iter().cloned());
    if fm_errors.is_empty() {
        parsed_front_matter = serde_json::from_value::<FrontMatter>(fm.clone()).ok();
    }

    let obj = fm.as_object();
    let self_id = obj
        .and_then(|o| o.get("id"))
        .and_then(Value::as_str)
        .map(ToOwned::to_owned);

    if let Some(id) = self_id.as_deref() {
        let parts: Vec<&str> = id.split('.').collect();
        if parts.len() == 3 {
            let subject = obj.and_then(|o| o.get("subject")).and_then(Value::as_str);
            let topic = obj.and_then(|o| o.get("topic")).and_then(Value::as_str);
            if subject != Some(parts[0]) || topic != Some(parts[1]) {
                issues.push("id: first two segments must equal subject and topic".to_owned());
            }
        }
        if let Some(previous) = seen_ids.get(id) {
            issues.push(format!("id: duplicate of {previous}"));
        } else {
            seen_ids.insert(id.to_owned(), file_name.to_owned());
        }
    }

    if let Some(related) = obj.and_then(|o| o.get("related")).and_then(Value::as_array) {
        for rid in related {
            let is_self = matches!(rid, Value::String(s) if Some(s.as_str()) == self_id.as_deref());
            if is_self {
                issues.push("related: a resource cannot relate to itself".to_owned());
                continue;
            }
            let exists = match rid {
                Value::String(s) => all_ids.contains(s),
                _ => false,
            };
            if !exists {
                let shown = match rid {
                    Value::String(s) => s.clone(),
                    other => other.to_string(),
                };
                issues.push(format!("related: no resource has id {shown}"));
            }
        }
    }

    // Parse the body AST once for raw HTML, heading/code structure, quizzes, and assets.
    let extracted = jmc_render::math::extract_math_segments(split.body);
    let options = jmc_render::build_comrak_options(&jmc_render::RenderOptions::default());
    let arena = Arena::new();
    let root = parse_document(&arena, &extracted.masked_markdown, &options);

    // Raw HTML is not allowed in content (site rule; applied to the body).
    let line_offset = source[..split.body_offset].matches('\n').count();
    for (line, snippet) in jmc_render::find_raw_html_snippets(root) {
        issues.push(format!(
            "raw HTML is not allowed at line {}: {}",
            line + line_offset,
            snippet
        ));
    }

    // Heading hierarchy and fenced code blocks (docs/markdown-syntax.md §3).
    issues.extend(check_markdown_structure_in_ast(root, line_offset));

    // Relative images and internal links when validating from disk.
    if let Some((file_path, content_root)) = file_ctx {
        issues.extend(check_assets_in_ast(root, file_path, content_root));
    }

    // Quiz blocks inside the body (extracted from the AST so nested examples are ignored).
    let mut qids: BTreeSet<String> = BTreeSet::new();
    for block in extract_quiz_blocks_from_ast(root) {
        let quiz: Value = match yaml_serde::from_str(&block.yaml) {
            Ok(value) => value,
            Err(err) => {
                issues.push(format!("quiz block is not valid YAML: {err}"));
                continue;
            }
        };
        let quiz_obj = quiz.as_object();
        let quiz_id = quiz_obj
            .and_then(|o| o.get("id"))
            .map(display_yaml_value)
            .unwrap_or_else(|| "?".to_owned());
        for error in schema_errors(quiz_validator(), &quiz) {
            issues.push(format!("quiz {quiz_id}: {error}"));
        }
        let Some(quiz_obj) = quiz_obj else {
            continue;
        };
        if let Some(Value::String(qid)) = quiz_obj.get("id") {
            if !qids.insert(qid.clone()) {
                issues.push(format!("quiz {qid}: duplicate question id in this file"));
            }
        }
        let options_len = quiz_obj
            .get("options")
            .and_then(Value::as_array)
            .map(Vec::len);
        match quiz_obj.get("type").and_then(Value::as_str) {
            Some("single-choice") => {
                if let (Some(len), Some(answer)) =
                    (options_len, quiz_obj.get("answer").and_then(Value::as_i64))
                {
                    if answer > len as i64 {
                        issues.push(format!(
                            "quiz {quiz_id}: answer {answer} is outside the {len} options"
                        ));
                    }
                }
            }
            Some("multiple-select") => {
                if let (Some(len), Some(answers)) = (
                    options_len,
                    quiz_obj.get("answer").and_then(Value::as_array),
                ) {
                    if answers
                        .iter()
                        .filter_map(Value::as_i64)
                        .any(|answer| answer > len as i64)
                    {
                        issues.push(format!(
                            "quiz {quiz_id}: an answer is outside the {len} options"
                        ));
                    }
                }
            }
            _ => {}
        }
    }

    FileValidation {
        path: PathBuf::new(),
        issues,
        front_matter: Some(fm),
        parsed: parsed_front_matter,
    }
}

/// Checks heading rules and fenced code block rules from `docs/markdown-syntax.md`.
///
/// Math segments are masked first so `#` or fences inside maths are never
/// mistaken for headings or code. The template supplies the page's only H1,
/// so the body starts at level 2 and may not skip levels.
#[cfg(test)]
fn check_markdown_structure(body: &str, line_offset: usize) -> Vec<String> {
    let extracted = jmc_render::math::extract_math_segments(body);
    let options = jmc_render::build_comrak_options(&jmc_render::RenderOptions::default());
    let arena = Arena::new();
    let root = parse_document(&arena, &extracted.masked_markdown, &options);
    check_markdown_structure_in_ast(root, line_offset)
}

fn check_markdown_structure_in_ast<'a>(
    root: &'a comrak::nodes::AstNode<'a>,
    line_offset: usize,
) -> Vec<String> {
    let mut issues = Vec::new();
    let mut previous_level: u8 = 1;
    for node in root.descendants() {
        let data = node.data.borrow();
        match &data.value {
            NodeValue::Heading(heading) => {
                let line = data.sourcepos.start.line + line_offset;
                if heading.level == 1 {
                    issues.push(format!(
                        "heading: H1 is not allowed at line {line}; the title comes from front matter"
                    ));
                    previous_level = 1;
                } else {
                    if heading.level > previous_level + 1 {
                        issues.push(format!(
                            "heading: skipped from level {previous_level} to level {} at line {line}",
                            heading.level
                        ));
                    }
                    previous_level = heading.level;
                }
            }
            NodeValue::CodeBlock(code) => {
                let line = data.sourcepos.start.line + line_offset;
                if !code.fenced {
                    issues.push(format!(
                        "code block at line {line} must be fenced with a language name"
                    ));
                } else if code.info.trim().is_empty() {
                    issues.push(format!(
                        "code block at line {line} needs a language name after the opening fence"
                    ));
                }
            }
            _ => {}
        }
    }
    issues
}

/// Checks that images and internal links in a parsed AST point at real files
/// inside the content root.
///
/// Only relative paths are supported for images; external image URLs and paths
/// escaping the content root are rejected because the site must not make
/// third-party requests or leak local files.
fn check_assets_in_ast<'a>(
    root: &'a comrak::nodes::AstNode<'a>,
    file_path: &Path,
    content_root: &Path,
) -> Vec<String> {
    let base_dir = file_path.parent().unwrap_or_else(|| Path::new("."));
    let canonical_root = content_root.canonicalize().ok();
    let mut issues = Vec::new();

    for node in root.descendants() {
        let data = node.data.borrow();
        match &data.value {
            NodeValue::Image(image) => {
                let url = image.url.as_str();
                if is_external_url(url) {
                    issues.push(format!("image: external image URL is not allowed: {url}"));
                    continue;
                }
                if url.starts_with('/') {
                    issues.push(format!("image: path must be relative to the note: {url}"));
                    continue;
                }
                let alt = collect_plain_text(node);
                if alt.trim().is_empty() {
                    issues.push(format!("image: alt text is required: {url}"));
                }
                let target = strip_fragment_and_query(url);
                if target.is_empty() {
                    issues.push(format!("image: file not found: {url}"));
                    continue;
                }
                let decoded = percent_decode(target);
                let candidate = base_dir.join(decoded);
                match candidate.canonicalize() {
                    Ok(canonical) if canonical.is_file() => {
                        if let Some(root_path) = canonical_root.as_deref() {
                            if !canonical.starts_with(root_path) {
                                issues.push(format!(
                                    "image: file is outside the content folder: {url}"
                                ));
                            }
                        }
                    }
                    _ => {
                        issues.push(format!("image: file not found: {url}"));
                    }
                }
            }
            NodeValue::Link(link) => {
                let url = link.url.as_str();
                if url.is_empty()
                    || url.starts_with('#')
                    || url.starts_with('/')
                    || is_external_url(url)
                {
                    continue;
                }
                let target = strip_fragment_and_query(url);
                if target.is_empty() {
                    continue;
                }
                let decoded = percent_decode(target);
                let candidate = base_dir.join(decoded);
                if !candidate.exists() {
                    issues.push(format!("link target not found: {url}"));
                }
            }
            _ => {}
        }
    }
    issues
}

fn collect_plain_text<'a>(node: &'a comrak::nodes::AstNode<'a>) -> String {
    let mut out = String::new();
    for child in node.children() {
        for descendant in child.descendants() {
            let data = descendant.data.borrow();
            match &data.value {
                NodeValue::Text(t) => out.push_str(t),
                NodeValue::Code(c) => out.push_str(&c.literal),
                _ => {}
            }
        }
    }
    out
}

fn strip_fragment_and_query(url: &str) -> &str {
    let end = url.find(['#', '?']).unwrap_or(url.len());
    &url[..end]
}

fn is_external_url(url: &str) -> bool {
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

fn percent_decode(input: &str) -> String {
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

fn display_yaml_value(value: &Value) -> String {
    match value {
        Value::String(s) => s.clone(),
        Value::Null => "?".to_owned(),
        other => other.to_string(),
    }
}

fn normalize_key(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/")
}

#[cfg(test)]
fn find_raw_html_hits(body: &str) -> Vec<(usize, String)> {
    let extracted = jmc_render::math::extract_math_segments(body);
    let options = jmc_render::build_comrak_options(&jmc_render::RenderOptions::default());
    let arena = Arena::new();
    let root = parse_document(&arena, &extracted.masked_markdown, &options);
    jmc_render::find_raw_html_snippets(root)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_front_matter_and_body() {
        let source = "---\nid: a.b.c\n---\n\n## Heading\n";
        let split = split_front_matter(source).expect("front matter");
        assert_eq!(split.yaml, "id: a.b.c\n");
        assert_eq!(split.body, "\n## Heading\n");
        assert_eq!(split.body_offset, source.find("\n## Heading").unwrap());
    }

    #[test]
    fn rejects_missing_closing_fence() {
        assert!(split_front_matter("---\nid: a.b.c\n").is_none());
        assert!(split_front_matter("no front matter\n").is_none());
    }

    #[test]
    fn extracts_quiz_blocks() {
        let body = "Intro\n\n```quiz\nid: q1\ntype: true-false\nquestion: Hi\nanswer: true\n```\n\nAfter\n";
        let blocks = extract_quiz_blocks(body);
        assert_eq!(blocks.len(), 1);
        assert_eq!(blocks[0].start_line, 3);
        assert!(blocks[0].yaml.starts_with("id: q1"));
    }

    #[test]
    fn flags_raw_html_including_orphan_closing_tags_but_not_autolinks_or_math() {
        assert!(!find_raw_html_hits("<div>bad</div>\n").is_empty());
        assert_eq!(
            find_raw_html_hits("Text <span class=\"x\">bad</span>\n").len(),
            1
        );
        assert_eq!(find_raw_html_hits("Orphan </div>\n").len(), 1);
        assert_eq!(find_raw_html_hits("Orphan </span>\n").len(), 1);
        assert!(
            find_raw_html_hits("Contact <someone@example.org> or <https://example.org>\n")
                .is_empty()
        );
        assert!(find_raw_html_hits("Value $a < b$ and `<b>`.\n").is_empty());
    }

    #[test]
    fn quiz_blocks_inside_outer_code_fences_are_ignored() {
        let body = "````markdown\n```quiz\nid: example\n```\n````\n\n```quiz\nid: real\ntype: true-false\nquestion: Ok?\nanswer: true\n```\n";
        let blocks = extract_quiz_blocks(body);
        assert_eq!(blocks.len(), 1);
        assert!(blocks[0].yaml.contains("id: real"));
    }

    #[test]
    fn enforces_heading_hierarchy_from_the_template_h1() {
        assert!(check_markdown_structure("## Start\n\n### Sub\n\n## Next\n", 10).is_empty());
        let issues = check_markdown_structure("# Body H1\n\n## Fine\n", 10);
        assert_eq!(issues.len(), 1);
        assert!(
            issues[0].contains("H1 is not allowed at line 11"),
            "{issues:?}"
        );
        let issues = check_markdown_structure("### Starts too deep\n\n## Later\n\n#### Jump\n", 0);
        assert_eq!(issues.len(), 2, "{issues:?}");
        assert!(issues[0].contains("skipped from level 1 to level 3"));
        assert!(issues[1].contains("skipped from level 2 to level 4"));
    }

    #[test]
    fn math_and_code_do_not_trigger_structure_checks() {
        let body = "## Maths\n\n$$\n# not a heading\n```\n$$\n\n```rust\n// ```\n# not a heading\n```\n\n~~~\nno language\n~~~\n";
        let issues = check_markdown_structure(body, 0);
        assert_eq!(issues.len(), 1, "{issues:?}");
        assert!(issues[0].contains("needs a language name"), "{issues:?}");
    }

    #[test]
    fn heading_issues_are_reported_by_validate_source() {
        let source = "---\nid: mathematics.calculus.bad-heading\ntitle: Bad heading\nsubject: mathematics\ntopic: calculus\nresource_type: notes\nstatus: draft\nlanguage: en\ndescription: A file with a body H1.\n---\n\n# Bad\n";
        let mut seen = BTreeMap::new();
        let all = BTreeSet::new();
        let result = validate_source(source, "bad.md", &mut seen, &all);
        assert!(
            result
                .issues
                .iter()
                .any(|issue| issue.contains("H1 is not allowed at line 12")),
            "{:?}",
            result.issues
        );
    }
}
